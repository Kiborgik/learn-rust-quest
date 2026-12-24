fn initial(name: &str) -> char {
    name[0]
}

fn rune_count(s: &str) -> usize {
    s.len()
}

fn reverse(s: &str) -> String {
    todo!()
}

fn acronym(phrase: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", initial("Ferris"));
    println!("{}", rune_count("🦀 crab"));
    println!("{}", reverse("stressed"));
    println!("{}", acronym("rust is fun"));
}
