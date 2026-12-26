---
skill: Commands as an enum | An enum lists all commands, and one `match` runs them.
must: matches!
---
# The Command Stone

> A magic stone understands five commands. With them you can move a hero and fight.

Many games and programs work like this: an `enum` lists all commands, and one `match` runs them. Here you write all of it.

The types are already there. Read them first.

## Task

- `parse_dir(word)` turns "n" or "north" into `Some(Dir::North)`, same for the other directions. Anything else is `None`.
- `Hero::new()` stands at 0, 0 with 50 HP and 10 mana.
- `hero.apply(&command)` runs one command and returns a message:

| Command | Does | Message |
|---|---|---|
| `Move` | north is `y` up, east is `x` up | "Moved to (3, 2)" |
| `Attack` | costs 2 mana | "Hit Slime for 10" |
| | power 50 and more | "CRITICAL hit on Hydra for 60!" |
| | less than 2 mana: nothing happens | "Too tired to attack Slime" |
| `Heal` | HP up, 100 at most | "Healed to 100" |
| `Rest` | mana back to 10 | "Rested" |
| `Quit` | nothing | "Farewell" |

- `run(commands)` makes a new hero, runs the commands until `Quit`, and returns the hero.
- `is_movement(command)` is true for `Move`. Use `matches!`.
- `last_target(commands)` is the target of the last `Attack`, or `None`. `commands.iter().rev()` starts at the end.

## Checks

```checks
fn attack(target: &str, power: u32) -> Command {
    Command::Attack { target: target.to_string(), power }
}

directions
    parse_dir("n") == Some(Dir::North)
    parse_dir("south") == Some(Dir::South)
    parse_dir("e") == Some(Dir::East)
    parse_dir("west") == Some(Dir::West)
    parse_dir("up") == None

moving
    let mut h = Hero::new();
    h == Hero { x: 0, y: 0, hp: 50, mana: 10 }
    h.apply(&Command::Move(Dir::East, 3)) == "Moved to (3, 0)"
    h.apply(&Command::Move(Dir::North, 2)) == "Moved to (3, 2)"
    h.apply(&Command::Move(Dir::West, 5)) == "Moved to (-2, 2)"
    h.apply(&Command::Move(Dir::South, 1)) == "Moved to (-2, 1)"

fighting
    let mut h = Hero::new();
    h.apply(&attack("Slime", 10)) == "Hit Slime for 10"
    h.mana == 8
    h.apply(&attack("Hydra", 60)) == "CRITICAL hit on Hydra for 60!"
    h.apply(&attack("Slime", 1));
    h.apply(&attack("Slime", 1));
    h.apply(&attack("Slime", 1));
    h.mana == 0
    h.apply(&attack("Slime", 1)) == "Too tired to attack Slime"
    h.mana == 0
    h.apply(&Command::Rest) == "Rested"
    h.mana == 10
    h.apply(&Command::Heal(70)) == "Healed to 100"
    h.apply(&Command::Quit) == "Farewell"

running
    let cmds = [Command::Move(Dir::North, 1), Command::Heal(5), Command::Quit, Command::Move(Dir::North, 100)];
    let h = run(&cmds);
    h.y == 1
    h.hp == 55

movement
    is_movement(&Command::Move(Dir::East, 1))
    !is_movement(&Command::Rest)
    !is_movement(&attack("x", 1))

who_was_hit_last
    let cmds = [attack("Slime", 1), Command::Rest, attack("Hydra", 2), Command::Heal(1)];
    last_target(&cmds) == Some("Hydra")
    last_target(&[Command::Rest]) == None
```

## Hints

- `match word { "n" | "north" => Some(Dir::North), ..., _ => None }`
- `Command::Move(dir, steps) => { match dir { Dir::North => self.y += steps, ... } format!("Moved to ({}, {})", self.x, self.y) }`
- Put the case with too little mana first, with a guard: `Command::Attack { target, .. } if self.mana < 2 => format!("Too tired to attack {target}")`
- `if let Command::Attack { target, .. } = command { return Some(target); }`

## Solution

```diff
     mana: u32,
 }

+fn parse_dir(word: &str) -> Option<Dir> {
+    match word {
+        "n" | "north" => Some(Dir::North),
+        "s" | "south" => Some(Dir::South),
+        "e" | "east" => Some(Dir::East),
+        "w" | "west" => Some(Dir::West),
+        _ => None,
+    }
+}
+
+impl Hero {
+    fn new() -> Self {
+        Hero { x: 0, y: 0, hp: 50, mana: 10 }
+    }
+
+    fn apply(&mut self, command: &Command) -> String {
+        match command {
+            Command::Move(dir, steps) => {
+                match dir {
+                    Dir::North => self.y += steps,
+                    Dir::South => self.y -= steps,
+                    Dir::East => self.x += steps,
+                    Dir::West => self.x -= steps,
+                }
+                format!("Moved to ({}, {})", self.x, self.y)
+            }
+            Command::Attack { target, .. } if self.mana < 2 => format!("Too tired to attack {target}"),
+            Command::Attack { target, power } => {
+                self.mana -= 2;
+                if *power >= 50 {
+                    format!("CRITICAL hit on {target} for {power}!")
+                } else {
+                    format!("Hit {target} for {power}")
+                }
+            }
+            Command::Heal(amount) => {
+                self.hp = (self.hp + amount).min(100);
+                format!("Healed to {}", self.hp)
+            }
+            Command::Rest => {
+                self.mana = 10;
+                String::from("Rested")
+            }
+            Command::Quit => String::from("Farewell"),
+        }
+    }
+}
+
+fn run(commands: &[Command]) -> Hero {
+    let mut hero = Hero::new();
+    for command in commands {
+        if *command == Command::Quit {
+            break;
+        }
+        hero.apply(command);
+    }
+    hero
+}
+
+fn is_movement(command: &Command) -> bool {
+    matches!(command, Command::Move(..))
+}
+
+fn last_target(commands: &[Command]) -> Option<&str> {
+    for command in commands.iter().rev() {
+        if let Command::Attack { target, .. } = command {
+            return Some(target);
+        }
+    }
+    None
+}
+
```

## Quiz

What is `matches!(Some(7), Some(x) if x > 5)`?

- [ ] `Some(7)`
- [x] `true`
- [ ] `false`
- [ ] an error

`matches!` always gives a `bool`. The pattern fits, and the guard is true.
