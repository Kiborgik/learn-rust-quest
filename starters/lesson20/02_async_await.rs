mod clockwork;

use clockwork::block_on;

async fn dig(depth: u32) -> u32 {
    depth * 10
}

async fn expedition() -> u32 {
    let first = dig(1);
    let second = dig(2).await;
    first + second
}

async fn total_depth(depths: &[u32]) -> u32 {
    todo!()
}

fn later(x: u32) -> impl Future<Output = u32> {
    todo!()
}

fn main() {
    println!("{}", block_on(expedition()));
}
