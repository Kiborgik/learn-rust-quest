mod clockwork;

use clockwork::block_on;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Countdown {
    left: u32,
    polls: u32,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<&'static str> {
        todo!()
    }
}

fn main() {
    println!("{}", block_on(Countdown { left: 3, polls: 0 }));
}
