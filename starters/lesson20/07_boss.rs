mod oracle;

use oracle::{Oracle, Question};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

fn ask_all(mut questions: Vec<Question>) -> Vec<u32> {
    let mut cx = Context::from_waker(Waker::noop());
    let mut answers = Vec::new();
    for question in &mut questions {
        loop {
            if let Poll::Ready(answer) = Pin::new(&mut *question).poll(&mut cx) {
                answers.push(answer);
                break;
            }
        }
    }
    answers
}

fn main() {
    let oracle = Oracle::default();
    println!("{:?}", ask_all(oracle.questions(3)));
    println!("{} looks", oracle.looks());
}
