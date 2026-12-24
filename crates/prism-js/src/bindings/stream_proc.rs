use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::async_state::{ProcessStreamEvent, ProcessStreamKind};
use crate::SharedState;

#[derive(serde::Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct SpawnOptions {
    #[serde(default)]
    cwd: Option<String>,
    #[serde(default)]
    env: HashMap<String, String>,
}

struct ActiveProcess {
    stdin: Option<ChildStdin>,
    child: Arc<Mutex<Child>>,
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let procs: Arc<Mutex<HashMap<u64, ActiveProcess>>> = Arc::new(Mutex::new(HashMap::new()));

    {
        let s = Arc::clone(state);
        let procs = Arc::clone(&procs);
        bind!(
            ctx,
            "__prism_process_spawn",
            move |proc_id: f64, cmd: String, args_json: String, opts_json: String| -> String {
                let id = proc_id as u64;
                let (allowed, allowlist, async_q) = {
                    let g = s.lock().unwrap();
                    (
                        g.permissions.process,
                        g.permissions.process_allowlist.clone(),
                        Arc::clone(&g.async_queue),
                    )
                };
                let permitted =
                    allowed && (allowlist.is_empty() || allowlist.iter().any(|entry| entry == &cmd));
                if !permitted {
                    let reason = if !allowed {
                        "enable permissions.process in prism.config.json".to_string()
                    } else {
                        format!("executable '{cmd}' is not in permissions.processAllowlist")
                    };
                    return format!("__ERR__:Permission denied: {reason}");
                }

                let args: Vec<String> = serde_json::from_str(&args_json).unwrap_or_default();
                let opts: SpawnOptions = serde_json::from_str(&opts_json).unwrap_or_default();

                let mut command = Command::new(&cmd);
                command
                    .args(&args)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped());

                if let Some(cwd) = &opts.cwd {
                    command.current_dir(cwd);
                }
                for (k, v) in &opts.env {
                    command.env(k, v);
                }

                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    const CREATE_NO_WINDOW: u32 = 0x08000000;
                    command.creation_flags(CREATE_NO_WINDOW);
                }

                let mut child = match command.spawn() {
                    Ok(c) => c,
                    Err(e) => return format!("__ERR__:{e}"),
                };

                let pid = child.id();
                let stdin = child.stdin.take();
                let stdout = child.stdout.take();
                let stderr = child.stderr.take();
                let child_arc = Arc::new(Mutex::new(child));

                procs.lock().unwrap().insert(
                    id,
                    ActiveProcess {
                        stdin,
                        child: Arc::clone(&child_arc),
                    },
                );

                if let Some(out) = stdout {
                    let q = Arc::clone(&async_q);
                    std::thread::spawn(move || {
                        let reader = BufReader::new(out);
                        for line in reader.lines().map_while(Result::ok) {
                            q.lock().unwrap().push_process_stream_event(ProcessStreamEvent {
                                id,
                                kind: ProcessStreamKind::Stdout(line),
                            });
                        }
                    });
                }

                if let Some(err) = stderr {
                    let q = Arc::clone(&async_q);
                    std::thread::spawn(move || {
                        let reader = BufReader::new(err);
                        for line in reader.lines().map_while(Result::ok) {
                            q.lock().unwrap().push_process_stream_event(ProcessStreamEvent {
                                id,
                                kind: ProcessStreamKind::Stderr(line),
                            });
                        }
                    });
                }

                let procs_cleanup = Arc::clone(&procs);
                std::thread::spawn(move || {
                    loop {
                        let status_opt = child_arc.lock().unwrap().try_wait();
                        match status_opt {
                            Ok(Some(status)) => {
                                async_q.lock().unwrap().push_process_stream_event(
                                    ProcessStreamEvent {
                                        id,
                                        kind: ProcessStreamKind::Exit(status.code().unwrap_or(-1)),
                                    },
                                );
                                break;
                            }
                            Ok(None) => {
                                std::thread::sleep(std::time::Duration::from_millis(25));
                            }
                            Err(e) => {
                                async_q.lock().unwrap().push_process_stream_event(
                                    ProcessStreamEvent {
                                        id,
                                        kind: ProcessStreamKind::Error(e.to_string()),
                                    },
                                );
                                break;
                            }
                        }
                    }
                    procs_cleanup.lock().unwrap().remove(&id);
                });

                pid.to_string()
            }
        );
    }

    {
        let procs = Arc::clone(&procs);
        bind!(
            ctx,
            "__prism_process_write",
            move |proc_id: f64, data: String| -> bool {
                let mut map = procs.lock().unwrap();
                let Some(entry) = map.get_mut(&(proc_id as u64)) else {
                    return false;
                };
                let Some(stdin) = entry.stdin.as_mut() else {
                    return false;
                };
                stdin
                    .write_all(data.as_bytes())
                    .and_then(|_| stdin.flush())
                    .is_ok()
            }
        );
    }

    {
        let procs = Arc::clone(&procs);
        bind!(ctx, "__prism_process_kill", move |proc_id: f64| -> bool {
            let child_opt = procs
                .lock()
                .unwrap()
                .get(&(proc_id as u64))
                .map(|p| Arc::clone(&p.child));
            let Some(child) = child_opt else {
                return false;
            };
            let ok = child.lock().unwrap().kill().is_ok();
            ok
        });
    }

    Ok(())
}
