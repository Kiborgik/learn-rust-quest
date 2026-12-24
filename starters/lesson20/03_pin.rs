mod clockwork;

use clockwork::block_on;

async fn dig(depth: u32) -> u32 {
    depth * 10
}

fn quests() -> Vec<Box<dyn Future<Output = u32>>> {
    vec![Box::new(dig(1)), Box::new(async { 5 }), Box::new(dig(3))]
}

async fn run_all(quests: Vec<Box<dyn Future<Output = u32>>>) -> u32 {
    let mut total = 0;
    for quest in quests {
        total += quest.await;
    }
    total
}

fn main() {
    println!("{}", block_on(run_all(quests())));
}
