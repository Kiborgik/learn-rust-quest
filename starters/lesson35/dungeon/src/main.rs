use dungeon::game::Game;
use dungeon::light::picture;
use dungeon::play::{Command, command, play};
use std::io::{self, Write};

const COLORS: [(char, &str); 9] = [
    ('@', "1;36"),
    ('r', "35"),
    ('o', "32"),
    ('D', "1;31"),
    ('$', "33"),
    ('!', "34"),
    ('k', "36"),
    ('*', "1;33"),
    ('#', "2"),
];

fn painted(picture: &str) -> String {
    if std::env::var_os("NO_COLOR").is_some() {
        return picture.to_string();
    }
    let paint = |sign: char| match COLORS.iter().find(|(known, _)| *known == sign) {
        Some((_, color)) => format!("\x1b[{color}m{sign}\x1b[0m"),
        None => sign.to_string(),
    };
    picture.chars().map(paint).collect()
}

fn ask(game: &Game) -> Command {
    let hero = &game.hero;
    println!("\n{}", painted(&picture(game)));
    println!(
        "depth {}   hp {}   gold {}   potions {}   keys {}",
        game.depth, hero.hp, hero.gold, hero.potions, hero.keys
    );
    for line in game.log.iter().rev().take(3).rev() {
        println!("  {line}");
    }
    loop {
        print!("> ");
        let _ = io::stdout().flush();
        let mut word = String::new();
        if io::stdin().read_line(&mut word).unwrap_or(0) == 0 {
            return Command::Leave;
        }
        if let Some(command) = command(word.trim()) {
            return command;
        }
        println!("w a s d to walk, q to drink, e to wait, x to leave");
    }
}

fn main() {
    let seed = std::env::args().nth(1).and_then(|seed| seed.parse().ok()).unwrap_or(1);
    println!("{:?}", play(seed, ask));
}
