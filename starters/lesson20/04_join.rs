mod clockwork;

use clockwork::{block_on, yield_now};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

struct Join<A: Future, B: Future> {
    a: Pin<Box<A>>,
    b: Pin<Box<B>>,
    a_out: Option<A::Output>,
    b_out: Option<B::Output>,
}

fn join<A: Future, B: Future>(a: A, b: B) -> Join<A, B> {
    Join { a: Box::pin(a), b: Box::pin(b), a_out: None, b_out: None }
}

impl<A: Future, B: Future> Future for Join<A, B>
where
    A::Output: Unpin,
    B::Output: Unpin,
{
    type Output = (A::Output, B::Output);

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Self::Output> {
        let this = self.get_mut();
        todo!()
    }
}

async fn worker(name: &str, steps: u32, log: Arc<Mutex<Vec<String>>>) -> u32 {
    for i in 1..=steps {
        log.lock().unwrap().push(format!("{name}{i}"));
        yield_now().await;
    }
    steps * 10
}

fn main() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let both = join(worker("a", 2, log.clone()), worker("b", 2, log.clone()));
    println!("{:?} {:?}", block_on(both), log.lock().unwrap());
}
