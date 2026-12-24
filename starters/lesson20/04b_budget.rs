mod clockwork;

use clockwork::{block_on, yield_now};
use std::pin::Pin;
use std::task::{Context, Poll};

async fn dig(steps: u32) -> u32 {
    for _ in 0..steps {
        yield_now().await;
    }
    steps * 10
}

fn main() {
    println!("{:?}", block_on(with_budget(3, dig(2))));
    println!("{:?}", block_on(with_budget(3, dig(5))));
}
