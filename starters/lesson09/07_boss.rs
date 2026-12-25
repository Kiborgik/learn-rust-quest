use std::collections::BTreeMap;

#[derive(Debug, Clone)]
struct Hit {
    hero: String,
    damage: u32,
    critical: bool,
}

fn total_damage(log: &[Hit]) -> u32 {
    let mut total = 0;
    for hit in log {
        total += hit.damage;
    }
    total
}

fn crit_report(log: &[Hit]) -> Vec<String> {
    let mut lines = Vec::new();
    for hit in log {
        if hit.critical {
            lines.push(format!("{} crit for {}", hit.hero, hit.damage));
        }
    }
    lines
}

fn damage_by_hero(log: &[Hit]) -> BTreeMap<String, u32> {
    let mut totals = BTreeMap::new();
    for hit in log {
        *totals.entry(hit.hero.clone()).or_insert(0) += hit.damage;
    }
    totals
}

fn top_hero(log: &[Hit]) -> Option<String> {
    let mut best = None;
    let mut most = 0;
    for (hero, damage) in damage_by_hero(log) {
        if damage >= most {
            most = damage;
            best = Some(hero);
        }
    }
    best
}

fn first_above(log: &[Hit], limit: u32) -> Option<usize> {
    let mut i = 0;
    while i < log.len() {
        if log[i].damage > limit {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn best_double_strike(log: &[Hit]) -> u32 {
    let mut best = 0;
    for i in 1..log.len() {
        best = best.max(log[i - 1].damage + log[i].damage);
    }
    best
}

fn scales(start: u32, count: usize) -> Vec<u32> {
    let mut sizes = Vec::new();
    let mut size = start;
    loop {
        if sizes.len() >= count {
            return sizes;
        }
        sizes.push(size);
        size = size * 3 % 100 + 1;
    }
}

fn main() {
    let log = [Hit { hero: String::from("Ferris"), damage: 40, critical: true }];
    println!("{} {:?} {:?}", total_damage(&log), crit_report(&log), top_hero(&log));
    println!("{:?} {} {:?}", first_above(&log, 10), best_double_strike(&log), scales(5, 4));
}
