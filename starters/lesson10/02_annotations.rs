fn stronger(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn first_rune(spell: &str, rune: &str) -> &str {
    for word in spell.split_whitespace() {
        if word.starts_with(rune) {
            return word;
        }
    }
    ""
}

fn pick<'a>(keep: &'a str, ignore: &'a str) -> &'a str {
    println!("ignoring {ignore}");
    keep
}

fn main() {
    println!("{}", stronger("fire", "ice"));
    println!("{}", first_rune("old mighty magic", "mi"));
}
