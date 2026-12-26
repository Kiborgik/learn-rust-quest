---
skill: Collecting results | `collect` stops at the first `Err` and returns it.
crates: rand
tests: tests/tower.rs
fight: phases 4 floors
---
# The Dice Tower

> The Dice Tower has four floors. But the builders went home, and all floors are empty.

```art
               ______
              /\ o  /\
             /o \__/ o\
             \  / o\  /
              \/____\/
            __|      |__
           |  4  [] []  |
           |____________|
           |  3  [] []  |
           |____________|
           |  2  [] []  |
           |____________|
           |  1  [_] [] |
        ___|____|_|_____|___
```

This is a library with three modules. The types and functions are there, but every body is `todo!()`. You work floor by floor. The next floor opens when you win the one before.

Dice are written like `2d6+3`: two dice with six sides, plus 3.

First fix this: the tests can't find the module `tower`.

## Task

**Floor 1, `dice.rs`.** `Die::new` gives `None` below 2 sides. `roll` gives a number from 1 to the number of sides.

**Floor 2, `notation.rs`.** `parse` reads "2d6+3", "d20" (one die) and "1d4-1". It checks for errors in this order:

| Text | Error |
|---|---|
| blank | `Empty` |
| no `d` | `MissingD` |
| the count, the sides or the bonus is no number, or the count is 0 | `BadNumber` with that part |
| fewer than 2 sides | `BadDie` with the sides |

**Floor 3, `notation.rs`.** `min`, `max` and `roll` for a whole `Roll`. `notation` turns it back into text: "2d6+3", "1d20" or "1d4-1".

**Floor 4, `tower.rs`.** `Tower::parse` reads "2d6+3, d20". `max_total` is the sum of all maxima. `roll_all` rolls everything in order.

## Checks

```checks
use l13_07_boss::dice::Die;

use l13_07_boss::notation::{ParseError, parse};

use l13_07_boss::tower::Tower;

use rand::{SeedableRng, rngs::StdRng};

phase_1_dice
    Die::new(1).is_none()
    Die::new(0).is_none()
    let d = Die::new(8).unwrap();
    d.sides() == 8
    let mut rng = StdRng::seed_from_u64(3);
    let mut seen = [false; 9];
    for _ in 0..5_000 {
        let n = d.roll(&mut rng);
        assert!((1..=8).contains(&n));
        seen[n as usize] = true;
    }
    seen[1..] == [true; 8]

phase_2_reading
    let r = parse("2d6+3").unwrap();
    (r.count, r.die.sides(), r.bonus) == (2, 6, 3)
    let r = parse(" d20 ").unwrap();
    (r.count, r.die.sides(), r.bonus) == (1, 20, 0)
    let r = parse("1d4-1").unwrap();
    (r.count, r.die.sides(), r.bonus) == (1, 4, -1)

phase_2_errors
    parse("   ") == Err(ParseError::Empty)
    parse("26") == Err(ParseError::MissingD)
    parse("xd6") == Err(ParseError::BadNumber("x".into()))
    parse("0d6") == Err(ParseError::BadNumber("0".into()))
    parse("2dz") == Err(ParseError::BadNumber("z".into()))
    parse("2d6+q") == Err(ParseError::BadNumber("q".into()))
    parse("2d1") == Err(ParseError::BadDie(1))

phase_3_rolls
    let r = parse("2d6+3").unwrap();
    (r.min(), r.max()) == (5, 15)
    let mut rng = StdRng::seed_from_u64(9);
    for _ in 0..2_000 {
        let n = r.roll(&mut rng);
        assert!((5..=15).contains(&n), "rolled {n}");
    }
    r.notation() == "2d6+3"
    parse("d20").unwrap().notation() == "1d20"
    parse("1d4-1").unwrap().notation() == "1d4-1"

phase_4_tower
    let t = Tower::parse("2d6+3, d20,1d4-1").unwrap();
    t.rolls.len() == 3
    t.max_total() == 15 + 20 + 3
    let mut rng = StdRng::seed_from_u64(5);
    let results = t.roll_all(&mut rng);
    results.len() == 3
    (5..=15).contains(&results[0])
    (1..=20).contains(&results[1])
    (0..=3).contains(&results[2])
    Tower::parse("d6, 2x8").unwrap_err() == ParseError::MissingD
```

## Hints

- `pub mod tower;` in `lib.rs`. Then `if sides >= 2 { Some(Die { sides }) } else { None }`
- `let (count, rest) = text.trim().split_once('d').ok_or(ParseError::MissingD)?;` after the check for blank text.
- Cut off the bonus: `match rest.find(['+', '-']) { Some(i) => rest.split_at(i), None => (rest, "") }`. An `i32` can parse "+3" and "-1" by itself.
- `collect` can stop at the first error: `text.split(',').map(parse).collect::<Result<Vec<_>, _>>()?`

## Solution

```diff src/lib.rs
 pub mod notation;
+pub mod tower;
```

```diff src/dice.rs
     pub fn new(sides: u32) -> Option<Die> {
-        todo!()
+        if sides >= 2 { Some(Die { sides }) } else { None }
@@
     pub fn roll(&self, rng: &mut impl Rng) -> u32 {
-        todo!()
+        rng.random_range(1..=self.sides)
```

```diff src/notation.rs
 pub fn parse(text: &str) -> Result<Roll, ParseError> {
-    todo!()
+    let text = text.trim();
+    if text.is_empty() {
+        return Err(ParseError::Empty);
+    }
+    let (count, rest) = text.split_once('d').ok_or(ParseError::MissingD)?;
+    let (sides, bonus) = match rest.find(['+', '-']) {
+        Some(i) => rest.split_at(i),
+        None => (rest, "0"),
+    };
+    let bad = |part: &str| ParseError::BadNumber(part.to_string());
+    let count = if count.is_empty() { 1 } else { count.parse().map_err(|_| bad(count))? };
+    if count == 0 {
+        return Err(bad("0"));
+    }
+    let sides = sides.parse().map_err(|_| bad(sides))?;
+    let bonus = bonus.parse().map_err(|_| bad(bonus.trim_prefix('+')))?;
+    let die = Die::new(sides).ok_or(ParseError::BadDie(sides))?;
+    Ok(Roll { count, die, bonus })
@@
     pub fn min(&self) -> i32 {
-        todo!()
+        self.count as i32 + self.bonus
@@
     pub fn max(&self) -> i32 {
-        todo!()
+        (self.count * self.die.sides()) as i32 + self.bonus
@@
     pub fn roll(&self, rng: &mut impl Rng) -> i32 {
-        todo!()
+        (0..self.count).map(|_| self.die.roll(rng) as i32).sum::<i32>() + self.bonus
@@
     pub fn notation(&self) -> String {
-        todo!()
+        let bonus = if self.bonus == 0 { String::new() } else { format!("{:+}", self.bonus) };
+        format!("{}d{}{bonus}", self.count, self.die.sides())
```

```diff src/tower.rs
     pub fn parse(text: &str) -> Result<Tower, ParseError> {
-        todo!()
+        Ok(Tower { rolls: text.split(',').map(parse).collect::<Result<_, _>>()? })
@@
     pub fn max_total(&self) -> i32 {
-        todo!()
+        self.rolls.iter().map(Roll::max).sum()
@@
     pub fn roll_all(&self, rng: &mut impl Rng) -> Vec<i32> {
-        todo!()
+        self.rolls.iter().map(|roll| roll.roll(rng)).collect()
```

## Quiz

What does `collect::<Result<Vec<T>, E>>()` do with a stream of `Result`s?

- [ ] it keeps only the good ones
- [x] it gives all values as `Ok`, or the first `Err`
- [ ] it panics at the first `Err`
- [ ] it gives a `Vec` of `Result`s

It works like a `?` for a whole iterator: it stops at the first error.
