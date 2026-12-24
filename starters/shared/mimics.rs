use std::panic::{self, AssertUnwindSafe};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
pub struct Confession {
    pub line: u32,
    pub message: String,
}

pub fn confession(job: impl FnOnce()) -> Option<Confession> {
    let heard = Arc::new(Mutex::new(None));
    let ears = heard.clone();
    let loud = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let line = info.location().map_or(0, |place| place.line());
        let message = info.payload_as_str().unwrap_or_default().to_string();
        *ears.lock().unwrap() = Some(Confession { line, message });
    }));
    let _ = panic::catch_unwind(AssertUnwindSafe(job));
    panic::set_hook(loud);
    heard.lock().unwrap().take()
}

pub fn is_caught(job: impl FnOnce()) -> bool {
    confession(job).is_some()
}
