use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

const THINKING: Duration = Duration::from_millis(30);

#[derive(Default)]
pub struct Oracle {
    looks: Arc<AtomicU32>,
}

impl Oracle {
    pub fn questions(&self, count: u32) -> Vec<Question> {
        (0..count).map(|number| Question { number, looks: self.looks.clone(), thought: None }).collect()
    }

    pub fn looks(&self) -> u32 {
        self.looks.load(Ordering::Relaxed)
    }
}

pub struct Question {
    number: u32,
    looks: Arc<AtomicU32>,
    thought: Option<Arc<Mutex<Thought>>>,
}

impl Future for Question {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<u32> {
        let this = self.get_mut();
        this.looks.fetch_add(1, Ordering::Relaxed);
        let mut thought = this.thought.get_or_insert_with(think).lock().unwrap();
        if thought.done {
            return Poll::Ready(this.number * 7);
        }
        thought.bell = Some(cx.waker().clone());
        Poll::Pending
    }
}

#[derive(Default)]
struct Thought {
    done: bool,
    bell: Option<Waker>,
}

fn think() -> Arc<Mutex<Thought>> {
    let ours = Arc::new(Mutex::new(Thought::default()));
    let theirs = ours.clone();
    thread::spawn(move || {
        thread::sleep(THINKING);
        let bell = {
            let mut thought = theirs.lock().unwrap();
            thought.done = true;
            thought.bell.take()
        };
        if let Some(bell) = bell {
            bell.wake();
        }
    });
    ours
}
