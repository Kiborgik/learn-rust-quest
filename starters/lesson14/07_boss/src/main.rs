mod config;

const FILES: [(&str, &str); 8] = [
    ("hero.cfg", "# my hero\nname = Ferris\n\n level=12 \ngold = 300"),
    ("slime.cfg", "name = Slimy\nlevel = 1"),
    ("oops.cfg", "name = Corro\nlevel 7"),
    ("typo.cfg", "name = Corro\nlevle = 7"),
    ("nobody.cfg", "level = 3"),
    ("ghost.cfg", "name = Boo"),
    ("words.cfg", "name = Corro\nlevel = seven"),
    ("giant.cfg", "name = Titan\nlevel = 120"),
];

fn main() {
    for (file, text) in FILES {
        match config::load(file, text) {
            Ok(hero) => println!("{file}: {}, level {}, {} gold", hero.name, hero.level, hero.gold),
            Err(problem) => println!("{problem:#}"),
        }
    }
}
