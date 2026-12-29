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
    turns: Arc<AtomicU32>,
}

impl Oracle {
    pub fn questions(&self, count: u32) -> Vec<Question> {
        let ask = |number| Question { number, looks: self.looks.clone(), turns: self.turns.clone(), thought: None };
        (0..count).map(ask).collect()
    }

    pub fn looks(&self) -> u32 {
        self.looks.load(Ordering::Relaxed)
    }

    pub fn turns(&self) -> u32 {
        self.turns.load(Ordering::Relaxed)
    }
}

pub struct Question {
    number: u32,
    looks: Arc<AtomicU32>,
    turns: Arc<AtomicU32>,
    thought: Option<Arc<Mutex<Thought>>>,
}

impl Future for Question {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<u32> {
        let this = self.get_mut();
        this.looks.fetch_add(1, Ordering::Relaxed);
        let start = || think(this.turns.load(Ordering::Relaxed) + 1);
        let mut thought = this.thought.get_or_insert_with(start).lock().unwrap();
        if thought.done {
            this.turns.fetch_max(thought.turn, Ordering::Relaxed);
            return Poll::Ready(this.number * 7);
        }
        thought.bell = Some(cx.waker().clone());
        Poll::Pending
    }
}

#[derive(Default)]
struct Thought {
    turn: u32,
    done: bool,
    bell: Option<Waker>,
}

fn think(turn: u32) -> Arc<Mutex<Thought>> {
    let ours = Arc::new(Mutex::new(Thought { turn, ..Thought::default() }));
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
