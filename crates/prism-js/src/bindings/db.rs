use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, Function};
use rusqlite::{types::Value as SqlVal, types::ValueRef, Connection};
use serde_json::{Map, Value as JsonVal};

use crate::SharedState;

fn json_to_sql(v: &JsonVal) -> SqlVal {
    match v {
        JsonVal::Null => SqlVal::Null,
        JsonVal::Bool(b) => SqlVal::Integer(if *b { 1 } else { 0 }),
        JsonVal::Number(n) => {
            if let Some(i) = n.as_i64() {
                SqlVal::Integer(i)
            } else {
                SqlVal::Real(n.as_f64().unwrap_or(0.0))
            }
        }
        JsonVal::String(s) => SqlVal::Text(s.clone()),
        other => SqlVal::Text(other.to_string()),
    }
}

fn sql_ref_to_json(v: ValueRef<'_>) -> JsonVal {
    match v {
        ValueRef::Null => JsonVal::Null,
        ValueRef::Integer(i) => JsonVal::from(i),
        ValueRef::Real(f) => JsonVal::from(f),
        ValueRef::Text(bytes) => JsonVal::String(String::from_utf8_lossy(bytes).into_owned()),
        ValueRef::Blob(bytes) => JsonVal::Array(bytes.iter().map(|&b| JsonVal::from(b)).collect()),
    }
}

pub fn register(ctx: &Ctx<'_>, _state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();
    let dbs: Arc<Mutex<HashMap<u64, Connection>>> = Arc::new(Mutex::new(HashMap::new()));
    let next_id: Arc<Mutex<u64>> = Arc::new(Mutex::new(1));

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

    {
        let dbs = Arc::clone(&dbs);
        let next_id = Arc::clone(&next_id);
        bind!("__prism_db_open", move |path: String| -> String {
            let conn = if path == ":memory:" {
                Connection::open_in_memory()
            } else {
                Connection::open(&path)
            };
            match conn {
                Ok(c) => {
                    let mut id_g = next_id.lock().unwrap();
                    let id = *id_g;
                    *id_g += 1;
                    dbs.lock().unwrap().insert(id, c);
                    id.to_string()
                }
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let dbs = Arc::clone(&dbs);
        bind!(
            "__prism_db_execute",
            move |db_id: f64, sql: String, params_json: String| -> String {
                let params: Vec<SqlVal> = serde_json::from_str::<Vec<JsonVal>>(&params_json)
                    .unwrap_or_default()
                    .iter()
                    .map(json_to_sql)
                    .collect();
                let guard = dbs.lock().unwrap();
                let Some(conn) = guard.get(&(db_id as u64)) else {
                    return "__ERR__:Invalid database handle".into();
                };
                match conn.execute(&sql, rusqlite::params_from_iter(params)) {
                    Ok(n) => n.to_string(),
                    Err(e) => format!("__ERR__:{e}"),
                }
            }
        );
    }

    {
        let dbs = Arc::clone(&dbs);
        bind!(
            "__prism_db_query",
            move |db_id: f64, sql: String, params_json: String| -> String {
                let params: Vec<SqlVal> = serde_json::from_str::<Vec<JsonVal>>(&params_json)
                    .unwrap_or_default()
                    .iter()
                    .map(json_to_sql)
                    .collect();
                let guard = dbs.lock().unwrap();
                let Some(conn) = guard.get(&(db_id as u64)) else {
                    return "__ERR__:Invalid database handle".into();
                };
                let mut stmt = match conn.prepare(&sql) {
                    Ok(s) => s,
                    Err(e) => return format!("__ERR__:{e}"),
                };
                let col_names: Vec<String> = stmt
                    .column_names()
                    .into_iter()
                    .map(String::from)
                    .collect();
                let rows_iter = match stmt.query_map(rusqlite::params_from_iter(params), |row| {
                    let mut obj = Map::new();
                    for (idx, name) in col_names.iter().enumerate() {
                        let val = row
                            .get_ref(idx)
                            .map(sql_ref_to_json)
                            .unwrap_or(JsonVal::Null);
                        obj.insert(name.clone(), val);
                    }
                    Ok(JsonVal::Object(obj))
                }) {
                    Ok(r) => r,
                    Err(e) => return format!("__ERR__:{e}"),
                };
                let rows: Vec<JsonVal> = rows_iter.flatten().collect();
                serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
            }
        );
    }

    {
        let dbs = Arc::clone(&dbs);
        bind!("__prism_db_close", move |db_id: f64| -> bool {
            dbs.lock().unwrap().remove(&(db_id as u64)).is_some()
        });
    }

    Ok(())
}
