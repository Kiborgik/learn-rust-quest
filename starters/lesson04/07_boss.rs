fn fight(hero: &mut Adventurer) -> u32 {
    let mut champion: u32 = 200;
    let mut round = 0;
    while hero.is_alive() {
        round += 1;
        champion = champion.saturating_sub(5 + 5 * hero.level);
        if champion == 0 {
            break;
        }
        hero.take_damage(14 + 2 * round);
        if hero.is_alive() {
            hero.heal(12);
            hero.gain_xp(50);
        }
    }
    champion
}

fn main() {
    let mut hero = Adventurer::new("Ferris");
    println!("{} steps into the ring.", hero.title());
    println!("The Champion has {} HP left.", fight(&mut hero));
}
