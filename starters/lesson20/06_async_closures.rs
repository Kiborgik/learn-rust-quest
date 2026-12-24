mod clockwork;

use clockwork::block_on;

async fn retry(tries: u32, mut attempt: impl AsyncFnMut() -> Result<u32, String>) -> Result<u32, String> {
    todo!()
}

fn main() {
    let mut calls = 0;
    let result = block_on(retry(5, async || {
        calls += 1;
        if calls < 3 { Err(format!("try {calls} failed")) } else { Ok(calls) }
    }));
    println!("{result:?}");
}
