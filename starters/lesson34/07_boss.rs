#[cfg(test)]
mod scales;
#[cfg(test)]
mod tally;

use std::collections::HashMap;

pub fn report(log: &str) -> String {
    let lines: Vec<String> = log.lines().map(|line| line.to_string()).collect();
    let mut damage: HashMap<String, u32> = HashMap::new();
    for line in lines.clone() {
        let words: Vec<String> = line.split(' ').map(|word| word.to_string()).collect();
        let hero = words[0].clone();
        let hit: u32 = words[4].to_string().parse().unwrap();
        let before = damage.clone().get(&hero).cloned().unwrap_or(0);
        damage.insert(hero.clone(), before + hit);
    }
    let mut ranking: Vec<(String, u32)> = damage.clone().into_iter().collect();
    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut text = String::new();
    for (hero, total) in ranking {
        text = text + &format!("{hero}: {total}\n");
    }
    text
}

fn main() {
    print!("{}", report("Ferris hits Slime for 12\nLumi hits Bat for 30\nFerris hits Bat for 5"));
}
