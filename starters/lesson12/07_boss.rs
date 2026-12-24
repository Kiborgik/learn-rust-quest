use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::Duration;

fn blink() {
    thread::sleep(Duration::from_millis(2));
}

fn count_wings(bees: u32) -> u32 {
    let wings = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..bees {
            s.spawn(|| {
                for _ in 0..20 {
                    let seen = wings.load(Ordering::SeqCst);
                    blink();
                    wings.store(seen + 2, Ordering::SeqCst);
                }
            });
        }
    });
    wings.into_inner()
}

struct Jar {
    honey: Mutex<u32>,
}

impl Jar {
    fn new(honey: u32) -> Self {
        Jar { honey: Mutex::new(honey) }
    }

    fn amount(&self) -> u32 {
        *self.honey.lock().unwrap()
    }

    fn add(&self, amount: u32) {
        *self.honey.lock().unwrap() += amount;
    }

    fn take(&self, amount: u32) -> bool {
        if self.amount() < amount {
            return false;
        }
        blink();
        let mut honey = self.honey.lock().unwrap();
        *honey = honey.saturating_sub(amount);
        true
    }
}

fn trade(from: &Jar, to: &Jar, amount: u32) -> bool {
    let mut from = from.honey.lock().unwrap();
    blink();
    let mut to = to.honey.lock().unwrap();
    if *from < amount {
        return false;
    }
    *from -= amount;
    *to += amount;
    true
}

fn melt(wax: Vec<u32>, bees: usize) -> u32 {
    let queue = Mutex::new(wax);
    let drops = AtomicU32::new(0);
    thread::scope(|s| {
        for _ in 0..bees {
            s.spawn(|| {
                while let Some(piece) = queue.lock().unwrap().pop() {
                    if piece > 1 {
                        queue.lock().unwrap().extend([piece / 2, piece - piece / 2]);
                    } else {
                        drops.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    drops.into_inner()
}

fn main() {
    println!("8 bees beat {} wings.", count_wings(8));
    let jar = Jar::new(50);
    jar.add(10);
    println!("Trade: {}, melted: {}", trade(&jar, &Jar::new(0), 10), melt(vec![1], 2));
}
