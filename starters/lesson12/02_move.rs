use std::thread;

fn pack_and_count() -> usize {
    let backpack = vec!["rope", "torch", "bread"];
    let handle = thread::spawn(|| backpack.len());
    handle.join().unwrap()
}

fn three_scouts(map: String) -> (Vec<String>, String) {
    let mut handles = Vec::new();
    for i in 0..3 {
        handles.push(thread::spawn(move || format!("{map} #{i}")));
    }
    let reports = handles.into_iter().map(|h| h.join().unwrap()).collect();
    (reports, map)
}

fn main() {
    println!("{}", pack_and_count());
    println!("{:?}", three_scouts(String::from("Hive map")));
}
