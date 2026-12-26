---
skill: Types with rules | The methods of a type decide what can happen to it.
fight: score 200 health
---
# The Guild Champion

> The Champion gives you a wooden sword. "Build your own hero," he says. "Then we fight."

```art
             |\
             | \        ___
             |  \     _/   \_
             |  |    | o   o |
             |  |    |  ---  |
             |  |   __\_____/__
             |  |  /  \   /  \ \
           __|__|_/ /\ \ /   |\ \
          |_______|/  \_V_/  | \_)
             |  |     |   |  |
             |__|     | | |
                     _|_|_|_
```

This time the test is a real fight. The function `fight` is ready. It uses the hero that **you** write. The HP bar shows how much HP the Champion has at the end.

Start simple. If `gain_xp` does nothing, your hero loses, but you see how far the hero came. Then make it better.

## Task

Write `struct Adventurer` with the fields `name: String`, and `level`, `hp`, `max_hp`, `xp`, all `u32`. It needs `Debug`, `Clone` and `PartialEq`. Then give it these methods:

- `new(name: &str)` starts at level 1 with 100 of 100 HP and no XP.
- `take_damage(amount)` lowers the HP, but never below 0. `a.saturating_sub(b)` stops at 0.
- `is_alive()` is true above 0 HP.
- `heal(amount)` raises the HP, but never above `max_hp`. `5.min(3)` is 3.
- `gain_xp(amount)`: the next level costs level × 100 XP. Each level up gives 10 more `max_hp` and full HP. The rest of the XP stays. A lot of XP can give **several** levels at once.
- `title()` returns "Ferris the Novice" up to level 4, "the Veteran" up to 9, and "the Legend" from 10.

## Checks

```checks
new
    let a = Adventurer::new("Ferris");
    a.name == "Ferris"
    (a.level, a.hp, a.max_hp, a.xp) == (1, 100, 100, 0)

damage
    let mut a = Adventurer::new("Ferris");
    a.take_damage(30);
    a.hp == 70
    a.is_alive()
    a.take_damage(500);
    a.hp == 0
    !a.is_alive()

heal
    let mut a = Adventurer::new("Ferris");
    a.take_damage(50);
    a.heal(20);
    a.hp == 70
    a.heal(1000);
    a.hp == 100

level_up
    let mut a = Adventurer::new("Ferris");
    a.take_damage(60);
    a.gain_xp(250);
    (a.level, a.xp, a.max_hp, a.hp) == (2, 150, 110, 110)
    a.gain_xp(50);
    (a.level, a.xp, a.max_hp) == (3, 0, 120)
    a.gain_xp(700);
    (a.level, a.xp) == (5, 0)

titles
    let mut a = Adventurer::new("Ferris");
    a.title() == "Ferris the Novice"
    a.level = 7;
    a.title() == "Ferris the Veteran"
    a.level = 12;
    a.title() == "Ferris the Legend"

snapshot
    let mut a = Adventurer::new("Ferris");
    let snapshot = a.clone();
    snapshot == a
    a.take_damage(1);
    snapshot != a

the_fight
    let mut hero = Adventurer::new("Ferris");
    HP: fight(&mut hero)
    hero.is_alive()
```

## Hints

- Begin with `#[derive(Debug, Clone, PartialEq)] struct Adventurer { ... }` and an `impl Adventurer` with `new`.
- `self.hp = self.hp.saturating_sub(amount);` and `self.hp = (self.hp + amount).min(self.max_hp);`
- Level up in a loop: `while self.xp >= self.level * 100 { self.xp -= self.level * 100; self.level += 1; self.max_hp += 10; self.hp = self.max_hp; }`
- `let rank = match self.level { 0..=4 => "Novice", 5..=9 => "Veteran", _ => "Legend" };` and then `format!`.

## Solution

```diff
+#[derive(Debug, Clone, PartialEq)]
+struct Adventurer {
+    name: String,
+    level: u32,
+    hp: u32,
+    max_hp: u32,
+    xp: u32,
+}
+
+impl Adventurer {
+    fn new(name: &str) -> Self {
+        Self { name: name.to_string(), level: 1, hp: 100, max_hp: 100, xp: 0 }
+    }
+
+    fn take_damage(&mut self, amount: u32) {
+        self.hp = self.hp.saturating_sub(amount);
+    }
+
+    fn is_alive(&self) -> bool {
+        self.hp > 0
+    }
+
+    fn heal(&mut self, amount: u32) {
+        self.hp = (self.hp + amount).min(self.max_hp);
+    }
+
+    fn gain_xp(&mut self, amount: u32) {
+        self.xp += amount;
+        while self.xp >= self.level * 100 {
+            self.xp -= self.level * 100;
+            self.level += 1;
+            self.max_hp += 10;
+            self.hp = self.max_hp;
+        }
+    }
+
+    fn title(&self) -> String {
+        let rank = match self.level {
+            0..=4 => "Novice",
+            5..=9 => "Veteran",
+            _ => "Legend",
+        };
+        format!("{} the {rank}", self.name)
+    }
+}
+
 fn fight(hero: &mut Adventurer) -> u32 {
```

## Quiz

What does this print?

```rust
let hp: u32 = 5;
println!("{}", hp.saturating_sub(9));
```

- [ ] `-4`
- [x] `0`
- [ ] nothing, it panics
- [ ] `4294967292`

A `u32` can't go below 0. A normal `5 - 9` panics in a debug build. `saturating_sub` stops at 0.
