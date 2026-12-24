#[cfg(test)]
mod scales;
#[cfg(test)]
mod tally;

struct Hero {
    name: &'static str,
    level: u32,
    gold: u32,
}

fn gold_of_the_strong(heroes: &[Hero]) -> u32 {
    let strong: Vec<&Hero> = heroes.iter().filter(|hero| hero.level >= 10).collect();
    let gold: Vec<u32> = strong.iter().map(|hero| hero.gold).collect();
    gold.iter().sum()
}

fn has_a_legend(heroes: &[Hero]) -> bool {
    let names: Vec<String> = heroes.iter().map(|hero| hero.name.to_lowercase()).collect();
    names.contains(&"ferris".to_string())
}

fn main() {
    let heroes = [Hero { name: "Lumi", level: 30, gold: 7 }, Hero { name: "Bo", level: 1, gold: 900 }];
    println!("{} {}", gold_of_the_strong(&heroes), has_a_legend(&heroes));
}
