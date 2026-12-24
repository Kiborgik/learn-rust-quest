#[derive(Debug, PartialEq)]
struct Hero {
    name: &'static str,
    hp: u32,
    potions: u32,
}

fn give_potion(from: &mut Hero, to: &mut Hero) -> bool {
    if from.potions == 0 {
        return false;
    }
    from.potions -= 1;
    to.hp += 20;
    true
}

fn trade_places(party: &mut [Hero], a: usize, b: usize) {
    let first = party[a];
    party[a] = party[b];
    party[b] = first;
}

fn help(party: &mut [Hero], helper: usize, friend: usize) -> bool {
    give_potion(&mut party[helper], &mut party[friend])
}

fn main() {
    let mut party = [Hero { name: "Ferris", hp: 90, potions: 2 }, Hero { name: "Lumi", hp: 5, potions: 0 }];
    help(&mut party, 0, 1);
    trade_places(&mut party, 0, 1);
    println!("{party:?}");
}
