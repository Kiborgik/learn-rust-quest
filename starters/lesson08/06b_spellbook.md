---
skill: Generic or dyn | Use `dyn` when one list needs different types.
---
# The Spellbook

> This is the last quest before the boss. You write a book that can store every kind of spell.

Here you use everything from this region: traits, default methods, generics and `dyn`. `Target` is ready. You write all other types.

## Task

- `trait Spell` has `name(&self) -> String`, `mana_cost(&self) -> u32` and `cast(&self, target: &mut Target)`. It also has a default method `describe`: "Fireball (20 mana)".
- Three spells:

| Spell | Cost | Effect |
|---|---|---|
| `Fireball { power }` | power / 2 | takes `power` HP, never below 0 |
| `Heal { amount }` | 10 | gives HP, never above `max_hp` |
| `Freeze` | 25 | `frozen` is `true`. Its `describe` is "Freeze (25 mana, stuns)" |

- `cheapest(spells)` takes a slice of **one** kind of spell and returns the one with the lowest cost, or `None`.
- `Spellbook` can hold different spells: `new()`, `add(spell: Box<dyn Spell>)`, `total_cost()` and `cast_all(target)`.
- A `Spellbook` prints one `describe` per line.

## Checks

```checks
describe
    Fireball { power: 40 }.describe() == "Fireball (20 mana)"
    Heal { amount: 5 }.describe() == "Heal (10 mana)"

casting
    let mut t = Target::new(100);
    Fireball { power: 30 }.cast(&mut t);
    t.hp == 70
    Heal { amount: 50 }.cast(&mut t);
    t.hp == 100
    Fireball { power: 500 }.cast(&mut t);
    t.hp == 0
    Freeze.cast(&mut t);
    t.frozen
    Freeze.describe() == "Freeze (25 mana, stuns)"

the_cheapest_spell
    let balls = [Fireball { power: 40 }, Fireball { power: 10 }, Fireball { power: 11 }];
    cheapest(&balls).unwrap().mana_cost() == 5
    let none: [Heal; 0] = [];
    cheapest(&none).is_none()

spellbook
    let mut book = Spellbook::new();
    book.add(Box::new(Fireball { power: 40 }));
    book.add(Box::new(Freeze));
    book.add(Box::new(Heal { amount: 15 }));
    book.total_cost() == 55
    let mut t = Target::new(100);
    book.cast_all(&mut t);
    t == Target { hp: 75, max_hp: 100, frozen: true }

display
    let mut book = Spellbook::new();
    book.add(Box::new(Heal { amount: 1 }));
    book.add(Box::new(Freeze));
    book.to_string() == "Heal (10 mana)\nFreeze (25 mana, stuns)"
```

## Hints

- `fn describe(&self) -> String { format!("{} ({} mana)", self.name(), self.mana_cost()) }` goes into the trait.
- `target.hp = target.hp.saturating_sub(self.power);` and `target.hp = (target.hp + self.amount).min(target.max_hp);`
- `fn cheapest<S: Spell>(spells: &[S]) -> Option<&S>`. Start with `let mut best = spells.first()?;` and loop.
- For `Display`, collect the lines in a `Vec` and write `lines.join("\n")`.

## Solution

```diff
     fn new(hp: u32) -> Self {
         Target { hp, max_hp: hp, frozen: false }
     }
 }

+trait Spell {
+    fn name(&self) -> String;
+    fn mana_cost(&self) -> u32;
+    fn cast(&self, target: &mut Target);
+
+    fn describe(&self) -> String {
+        format!("{} ({} mana)", self.name(), self.mana_cost())
+    }
+}
+
+struct Fireball {
+    power: u32,
+}
+
+impl Spell for Fireball {
+    fn name(&self) -> String {
+        String::from("Fireball")
+    }
+
+    fn mana_cost(&self) -> u32 {
+        self.power / 2
+    }
+
+    fn cast(&self, target: &mut Target) {
+        target.hp = target.hp.saturating_sub(self.power);
+    }
+}
+
+struct Heal {
+    amount: u32,
+}
+
+impl Spell for Heal {
+    fn name(&self) -> String {
+        String::from("Heal")
+    }
+
+    fn mana_cost(&self) -> u32 {
+        10
+    }
+
+    fn cast(&self, target: &mut Target) {
+        target.hp = (target.hp + self.amount).min(target.max_hp);
+    }
+}
+
+struct Freeze;
+
+impl Spell for Freeze {
+    fn name(&self) -> String {
+        String::from("Freeze")
+    }
+
+    fn mana_cost(&self) -> u32 {
+        25
+    }
+
+    fn cast(&self, target: &mut Target) {
+        target.frozen = true;
+    }
+
+    fn describe(&self) -> String {
+        format!("Freeze ({} mana, stuns)", self.mana_cost())
+    }
+}
+
+fn cheapest<S: Spell>(spells: &[S]) -> Option<&S> {
+    let mut best = spells.first()?;
+    for spell in spells {
+        if spell.mana_cost() < best.mana_cost() {
+            best = spell;
+        }
+    }
+    Some(best)
+}
+
+struct Spellbook {
+    spells: Vec<Box<dyn Spell>>,
+}
+
+impl Spellbook {
+    fn new() -> Self {
+        Spellbook { spells: Vec::new() }
+    }
+
+    fn add(&mut self, spell: Box<dyn Spell>) {
+        self.spells.push(spell);
+    }
+
+    fn total_cost(&self) -> u32 {
+        let mut total = 0;
+        for spell in &self.spells {
+            total += spell.mana_cost();
+        }
+        total
+    }
+
+    fn cast_all(&self, target: &mut Target) {
+        for spell in &self.spells {
+            spell.cast(target);
+        }
+    }
+}
+
+impl fmt::Display for Spellbook {
+    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
+        let mut lines = Vec::new();
+        for spell in &self.spells {
+            lines.push(spell.describe());
+        }
+        write!(f, "{}", lines.join("\n"))
+    }
+}
+
```

## Quiz

When is `Box<dyn Trait>` better than a generic?

- [ ] always, it is faster
- [x] when one list holds different types
- [ ] when the trait has default methods
- [ ] never

A generic is always one type, and the compiler knows it. With `dyn` you can mix types. Then the program looks for the right method while it runs. That costs very little.
