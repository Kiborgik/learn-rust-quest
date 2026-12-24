fn summon_name(level: u32) -> &str {
    let name = format!("Ghost of level {level}");
    &name
}

fn longest_scroll() -> usize {
    let short = String::from("boo");
    let best: &String;
    {
        let long = String::from("BOOOOOOO");
        best = if long.len() > short.len() { &long } else { &short };
    }
    best.len()
}

fn main() {
    println!("{}", summon_name(3));
    println!("{}", longest_scroll());
}
