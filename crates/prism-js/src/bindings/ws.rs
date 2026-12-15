use std::collections::HashMap;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rquickjs::{Ctx, Function};
use tungstenite::Message;

use crate::async_state::{WsEvent, WsEventKind};
use crate::SharedState;

enum WsCmd {
    Send(String),
    Close,
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();
    let sockets: Arc<Mutex<HashMap<u64, Sender<WsCmd>>>> = Arc::new(Mutex::new(HashMap::new()));

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

    {
        let s = Arc::clone(state);
        let sockets = Arc::clone(&sockets);
        bind!("__prism_ws_connect", move |ws_id: f64, url: String| {
            let id = ws_id as u64;
            let (allowed, async_q) = {
                let g = s.lock().unwrap();
                (g.permissions.http, Arc::clone(&g.async_queue))
            };
            if !allowed {
                async_q.lock().unwrap().push_ws_event(WsEvent {
                    id,
                    kind: WsEventKind::Error(
                        "Permission denied: enable permissions.http in prism.config.json".into(),
                    ),
                });
                return;
            }

            let (tx, rx) = mpsc::channel::<WsCmd>();
            sockets.lock().unwrap().insert(id, tx);
            let sockets_bg = Arc::clone(&sockets);

            std::thread::spawn(move || {
                let connected = tungstenite::connect(url.as_str());
                let (mut ws, _) = match connected {
                    Ok(pair) => pair,
                    Err(e) => {
                        async_q.lock().unwrap().push_ws_event(WsEvent {
                            id,
                            kind: WsEventKind::Error(e.to_string()),
                        });
                        sockets_bg.lock().unwrap().remove(&id);
                        return;
                    }
                };

                // Set non-blocking on underlying TCP stream when possible
                if let tungstenite::stream::MaybeTlsStream::Plain(tcp) = ws.get_mut() {
                    let _ = tcp.set_nonblocking(true);
                }

                async_q.lock().unwrap().push_ws_event(WsEvent {
                    id,
                    kind: WsEventKind::Open,
                });

                loop {
                    while let Ok(cmd) = rx.try_recv() {
                        match cmd {
                            WsCmd::Send(txt) => {
                                if let Err(e) = ws.send(Message::Text(txt.into())) {
                                    async_q.lock().unwrap().push_ws_event(WsEvent {
                                        id,
                                        kind: WsEventKind::Error(e.to_string()),
                                    });
                                }
                            }
                            WsCmd::Close => {
                                let _ = ws.close(None);
                                async_q.lock().unwrap().push_ws_event(WsEvent {
                                    id,
                                    kind: WsEventKind::Close,
                                });
                                sockets_bg.lock().unwrap().remove(&id);
                                return;
                            }
                        }
                    }

                    match ws.read() {
                        Ok(Message::Text(txt)) => {
                            async_q.lock().unwrap().push_ws_event(WsEvent {
                                id,
                                kind: WsEventKind::Message(txt.to_string()),
                            });
                        }
                        Ok(Message::Close(_)) => {
                            async_q.lock().unwrap().push_ws_event(WsEvent {
                                id,
                                kind: WsEventKind::Close,
                            });
                            break;
                        }
                        Ok(_) => {}
                        Err(tungstenite::Error::Io(ref e))
                            if e.kind() == std::io::ErrorKind::WouldBlock =>
                        {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Err(e) => {
                            async_q.lock().unwrap().push_ws_event(WsEvent {
                                id,
                                kind: WsEventKind::Error(e.to_string()),
                            });
                            break;
                        }
                    }
                }
                sockets_bg.lock().unwrap().remove(&id);
            });
        });
    }

    {
        let sockets = Arc::clone(&sockets);
        bind!("__prism_ws_send", move |ws_id: f64, msg: String| -> bool {
            sockets
                .lock()
                .unwrap()
                .get(&(ws_id as u64))
                .map(|tx| tx.send(WsCmd::Send(msg)).is_ok())
                .unwrap_or(false)
        });
    }

    {
        let sockets = Arc::clone(&sockets);
        bind!("__prism_ws_close", move |ws_id: f64| {
            if let Some(tx) = sockets.lock().unwrap().get(&(ws_id as u64)) {
                let _ = tx.send(WsCmd::Close);
            }
        });
    }

    Ok(())
}
