use std::sync::Arc;
use std::time::{Duration, Instant};

pub type WakeCallback = Arc<dyn Fn() + Send + Sync>;
const MAX_PENDING_EVENTS: usize = 4096;

#[derive(Debug, Clone)]
pub struct ScheduledTimer {
    pub id: u64,
    pub due: Instant,
    pub interval: Option<Duration>,
}

#[derive(Debug, Clone)]
pub struct HttpResult {
    pub id: u64,
    pub status: u16,
    pub body: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ProcessResult {
    pub id: u64,
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ProcessStreamKind {
    Stdout(String),
    Stderr(String),
    Exit(i32),
    Error(String),
}

#[derive(Debug, Clone)]
pub struct ProcessStreamEvent {
    pub id: u64,
    pub kind: ProcessStreamKind,
}

#[derive(Debug, Clone)]
pub struct FsWatchEvent {
    pub id: u64,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct NotificationEvent {
    pub title: String,
    pub body: String,
    pub action: String,
}

#[derive(Debug, Clone)]
pub enum WsEventKind {
    Open,
    Message(String),
    Close,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct WsEvent {
    pub id: u64,
    pub kind: WsEventKind,
}

#[derive(Default)]
pub struct AsyncQueue {
    timers: Vec<ScheduledTimer>,
    http_results: Vec<HttpResult>,
    process_results: Vec<ProcessResult>,
    process_stream_events: Vec<ProcessStreamEvent>,
    fs_events: Vec<FsWatchEvent>,
    ws_events: Vec<WsEvent>,
    notification_events: Vec<NotificationEvent>,
    waker: Option<WakeCallback>,
}

impl AsyncQueue {
    fn push_bounded<T>(queue: &mut Vec<T>, value: T) {
        if queue.len() >= MAX_PENDING_EVENTS {
            queue.remove(0);
        }
        queue.push(value);
    }

    pub fn set_waker(&mut self, waker: WakeCallback) {
        self.waker = Some(waker);
    }

    pub fn waker(&self) -> Option<WakeCallback> {
        self.waker.clone()
    }

    pub fn clear_waker(&mut self) {
        self.waker = None;
    }

    pub fn wake(&self) {
        if let Some(w) = &self.waker {
            w();
        }
    }

    pub fn clear(&mut self) {
        self.timers.clear();
        self.http_results.clear();
        self.process_results.clear();
        self.process_stream_events.clear();
        self.fs_events.clear();
        self.ws_events.clear();
        self.notification_events.clear();
    }

    pub fn schedule_timer(&mut self, id: u64, delay_ms: u64, repeat: bool) {
        let dur = Duration::from_millis(delay_ms.max(1));
        self.timers.retain(|t| t.id != id);
        self.timers.push(ScheduledTimer {
            id,
            due: Instant::now() + dur,
            interval: if repeat { Some(dur) } else { None },
        });
        self.wake();
    }

    pub fn cancel_timer(&mut self, id: u64) {
        self.timers.retain(|t| t.id != id);
    }

    pub fn next_due(&self) -> Option<Instant> {
        self.timers.iter().map(|t| t.due).min()
    }

    pub fn take_due_timers(&mut self) -> Vec<u64> {
        let now = Instant::now();
        let mut fired = Vec::new();
        let mut remaining = Vec::with_capacity(self.timers.len());

        for mut t in self.timers.drain(..) {
            if t.due <= now {
                fired.push(t.id);
                if let Some(interval) = t.interval {
                    t.due = now + interval;
                    remaining.push(t);
                }
            } else {
                remaining.push(t);
            }
        }
        self.timers = remaining;
        fired
    }

    pub fn push_http_result(&mut self, res: HttpResult) {
        Self::push_bounded(&mut self.http_results, res);
        self.wake();
    }

    pub fn take_http_results(&mut self) -> Vec<HttpResult> {
        std::mem::take(&mut self.http_results)
    }

    pub fn push_process_result(&mut self, res: ProcessResult) {
        Self::push_bounded(&mut self.process_results, res);
        self.wake();
    }

    pub fn take_process_results(&mut self) -> Vec<ProcessResult> {
        std::mem::take(&mut self.process_results)
    }

    pub fn push_process_stream_event(&mut self, ev: ProcessStreamEvent) {
        Self::push_bounded(&mut self.process_stream_events, ev);
        self.wake();
    }

    pub fn take_process_stream_events(&mut self) -> Vec<ProcessStreamEvent> {
        std::mem::take(&mut self.process_stream_events)
    }

    pub fn push_fs_event(&mut self, ev: FsWatchEvent) {
        Self::push_bounded(&mut self.fs_events, ev);
        self.wake();
    }

    pub fn take_fs_events(&mut self) -> Vec<FsWatchEvent> {
        std::mem::take(&mut self.fs_events)
    }

    pub fn push_ws_event(&mut self, ev: WsEvent) {
        Self::push_bounded(&mut self.ws_events, ev);
        self.wake();
    }

    pub fn take_ws_events(&mut self) -> Vec<WsEvent> {
        std::mem::take(&mut self.ws_events)
    }

    pub fn push_notification_event(&mut self, ev: NotificationEvent) {
        Self::push_bounded(&mut self.notification_events, ev);
        self.wake();
    }

    pub fn take_notification_events(&mut self) -> Vec<NotificationEvent> {
        std::mem::take(&mut self.notification_events)
    }
}
