use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

fn count_with_bees(bees: u32, trips: u32) -> u32 {
    let honey = Rc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..bees {
        let honey = Rc::clone(&honey);
        handles.push(thread::spawn(move || {
            for _ in 0..trips {
                *honey.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    *honey.lock().unwrap()
}

fn collect_names(bees: u32) -> Vec<String> {
    todo!()
}

fn main() {
    println!("{}", count_with_bees(8, 1000));
    println!("{:?}", collect_names(3));
}
