#[derive(Debug, Clone, PartialEq)]
struct Hero {
    name: &'static str,
    level: u32,
}

fn ranking(heroes: &mut [Hero]) {
    heroes.sort_by_key(|hero| hero.level);
}

fn by_time(times: &mut [f64]) {
    times.sort();
}

fn best_three(scores: &[u32]) -> Vec<u32> {
    todo!()
}

fn main() {
    let mut heroes = [Hero { name: "Lumi", level: 9 }, Hero { name: "Corro", level: 30 }];
    ranking(&mut heroes);
    println!("{heroes:?}");
    println!("{:?}", best_three(&[4, 9, 1, 7]));
}
