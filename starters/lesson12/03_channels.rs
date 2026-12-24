use std::sync::mpsc;
use std::thread;

fn gather_nectar(flowers: Vec<String>) -> usize {
    let (tx, rx) = mpsc::channel();

    for flower in flowers {
        thread::spawn(move || {
            tx.send(flower.len() * 10).unwrap();
        });
    }

    let mut total = 0;
    for nectar in rx {
        total += nectar;
    }
    total
}

fn main() {
    let flowers = vec![String::from("rose"), String::from("lily")];
    println!("{}", gather_nectar(flowers));
}
