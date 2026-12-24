mod clockwork;

use clockwork::yield_now;
use std::pin::Pin;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::task::{Context, Wake, Waker};

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

struct Task {
    future: Mutex<Option<BoxFuture>>,
    queue: Sender<Arc<Task>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        todo!()
    }
}

pub struct Executor {
    queue: Sender<Arc<Task>>,
    ready: Receiver<Arc<Task>>,
}

impl Executor {
    pub fn new() -> Self {
        let (queue, ready) = channel();
        Executor { queue, ready }
    }

    pub fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let task = Arc::new(Task { future: Mutex::new(Some(Box::pin(fut))), queue: self.queue.clone() });
        self.queue.send(task).unwrap();
    }

    pub fn run(&self) {
        todo!()
    }
}

fn main() {
    let ex = Executor::new();
    ex.spawn(async {
        yield_now().await;
        println!("hello from a task");
    });
    ex.run();
}
