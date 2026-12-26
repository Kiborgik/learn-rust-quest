---
skill: Loops as chains | A chain says what you want, a loop says how to get it.
fight: tests coils
ban: for * in, while, loop
golden: with .max_by_key
---
# The River Serpent

> A giant snake holds your code. Every loop in the code is one coil of its body.

```art
                                  ____
      ___         ___            / o  \__
     /   \       /   \          |      __>~
    / /~\ \     / /~\ \         | |\__/
   | |   | |   | |   | |        / /
   | |   | |   | |   | |   ____/ /
    \ \   \ \_/ /     \ \_/ ____/
     \_\   \___/       \___/
  ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~ ~
```

This code works. It has seven loops. Write each loop as an iterator chain. The HP bar counts what is left.

You already know most of the steps. Two are new:

```rust
let damage = [3, 9, 4];
let best_pair = damage.array_windows().map(|[a, b]| a + b).max();
let doubling: Vec<u32> = std::iter::successors(Some(1), |n| Some(n * 2)).take(5).collect();
println!("{best_pair:?} {doubling:?}");
```

`array_windows` gives you items that are next to each other. `[a, b]` means two at a time. `successors` makes each item from the one before.

## Task

No `for`, no `while`, no `loop`. The results stay the same.

## Checks

```checks
fn log() -> Vec<Hit> {
    let hit = |hero: &str, damage, critical| Hit { hero: hero.to_string(), damage, critical };
    vec![
        hit("Ferris", 10, false),
        hit("Corro", 25, false),
        hit("Ferris", 40, true),
        hit("Corro", 5, false),
        hit("Lumi", 30, true),
    ]
}

totals
    total_damage(&log()) == 110
    total_damage(&[]) == 0
    let by_hero: Vec<(String, u32)> = damage_by_hero(&log()).into_iter().collect();
    by_hero == [("Corro".into(), 30), ("Ferris".into(), 50), ("Lumi".into(), 30)]

heroes
    top_hero(&log()) == Some(String::from("Ferris"))
    top_hero(&[]) == None
    let tie: Vec<Hit> = log().into_iter().filter(|hit| hit.hero != "Ferris").collect();
    top_hero(&tie) == Some(String::from("Lumi"))
    crit_report(&log()) == ["Ferris crit for 40", "Lumi crit for 30"]

strikes
    first_above(&log(), 20) == Some(1)
    first_above(&log(), 99) == None
    best_double_strike(&log()) == 65
    best_double_strike(&[]) == 0

snake_scales
    scales(5, 5) == [5, 16, 49, 48, 45]
    scales(1, 3) == [1, 4, 13]
    scales(5, 0).is_empty()
```

## Hints

- `total_damage` is `map` and `sum`. `crit_report` is `filter`, `map` and `collect`.
- `log.iter().fold(BTreeMap::new(), |mut totals, hit| { *totals.entry(hit.hero.clone()).or_insert(0) += hit.damage; totals })`
- `damage_by_hero(log).into_iter().max_by_key(|(_, damage)| *damage).map(|(hero, _)| hero)` and `log.iter().position(|hit| hit.damage > limit)`
- `log.array_windows().map(|[a, b]| a.damage + b.damage).max().unwrap_or(0)` and `successors(Some(start), |n| Some(n * 3 % 100 + 1)).take(count).collect()`

## Solution

```diff
 fn total_damage(log: &[Hit]) -> u32 {
-    let mut total = 0;
-    for hit in log {
-        total += hit.damage;
-    }
-    total
+    log.iter().map(|hit| hit.damage).sum()
@@
 fn crit_report(log: &[Hit]) -> Vec<String> {
-    let mut lines = Vec::new();
-    for hit in log {
-        if hit.critical {
-            lines.push(format!("{} crit for {}", hit.hero, hit.damage));
-        }
-    }
-    lines
+    let crits = log.iter().filter(|hit| hit.critical);
+    crits.map(|hit| format!("{} crit for {}", hit.hero, hit.damage)).collect()
@@
 fn damage_by_hero(log: &[Hit]) -> BTreeMap<String, u32> {
-    let mut totals = BTreeMap::new();
-    for hit in log {
+    log.iter().fold(BTreeMap::new(), |mut totals, hit| {
         *totals.entry(hit.hero.clone()).or_insert(0) += hit.damage;
-    }
-    totals
+        totals
+    })
@@
 fn top_hero(log: &[Hit]) -> Option<String> {
-    let mut best = None;
-    let mut most = 0;
-    for (hero, damage) in damage_by_hero(log) {
-        if damage >= most {
-            most = damage;
-            best = Some(hero);
-        }
-    }
-    best
+    damage_by_hero(log).into_iter().max_by_key(|(_, damage)| *damage).map(|(hero, _)| hero)
@@
 fn first_above(log: &[Hit], limit: u32) -> Option<usize> {
-    let mut i = 0;
-    while i < log.len() {
-        if log[i].damage > limit {
-            return Some(i);
-        }
-        i += 1;
-    }
-    None
+    log.iter().position(|hit| hit.damage > limit)
@@
 fn best_double_strike(log: &[Hit]) -> u32 {
-    let mut best = 0;
-    for i in 1..log.len() {
-        best = best.max(log[i - 1].damage + log[i].damage);
-    }
-    best
+    log.array_windows().map(|[a, b]| a.damage + b.damage).max().unwrap_or(0)
@@
 fn scales(start: u32, count: usize) -> Vec<u32> {
-    let mut sizes = Vec::new();
-    let mut size = start;
-    loop {
-        if sizes.len() >= count {
-            return sizes;
-        }
-        sizes.push(size);
-        size = size * 3 % 100 + 1;
-    }
+    std::iter::successors(Some(start), |n| Some(n * 3 % 100 + 1)).take(count).collect()
```

## Quiz

Two heroes have the same damage. Which one does `max_by_key` return?

- [ ] the first one
- [x] the last one
- [ ] a random one
- [ ] `None`

If several items are the biggest, `max_by_key` returns the last one. `min_by_key` returns the first one.
