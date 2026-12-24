fn vowels(text: String) -> usize {
    let mut count = 0;
    for c in text.chars() {
        if "aeiou".contains(c) {
            count += 1;
        }
    }
    count
}

fn is_longer(text: String, other: String) -> bool {
    text.len() > other.len()
}

fn crown(name: String) -> String {
    let mut crowned = name.clone();
    crowned.push_str(" the Brave");
    crowned
}

fn carve(stone: String, line: String) -> String {
    let mut carved = stone.clone();
    carved.push_str(&line);
    carved.push('\n');
    carved
}

fn chronicle(hero: &String, weapon: &String) -> String {
    let mut stone = String::new();
    stone = carve(stone.clone(), crown(hero.clone()));
    let runes = vowels(hero.clone()) + vowels(weapon.clone());
    stone = carve(stone.clone(), format!("{runes} runes"));
    if is_longer(weapon.clone(), hero.clone()) {
        stone = carve(stone.clone(), String::from("a long blade"));
    }
    stone
}

fn main() {
    let hero = String::from("Ferris");
    let weapon = String::from("Rusty Blade");
    println!("{}", chronicle(&hero, &weapon));
}
