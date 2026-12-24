#[derive(Debug, Clone, Copy, PartialEq)]
enum Dir {
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone, PartialEq)]
enum Command {
    Move(Dir, i32),
    Attack { target: String, power: u32 },
    Heal(u32),
    Rest,
    Quit,
}

#[derive(Debug, PartialEq)]
struct Hero {
    x: i32,
    y: i32,
    hp: u32,
    mana: u32,
}

fn main() {
    println!("{:?}", parse_dir("north"));
}
