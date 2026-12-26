---
skill: Reports from chains | `into_grouping_map` makes groups without a loop.
crates: itertools regex
fight: tests tentacles
ban: let mut, for * in, while, loop, .push(
---
# The Ink Kraken

> A monster lives in the ink. It eats every variable that can change.

```art
                  .-"""""-.
                 /         \
                |  (o) (o)  |
                 \    ^    /
          _       \_______/       _
         ( \   __//|| ||\\__   / )
          \ \_/  / || || \  \_/ /
           \____/ / | | \ \____/
                 / /| |\ \
          (`````` / | | \ ``````)
                 (__/ \__)
```

Turn a battle log into a clean report. But you can't use `let mut`, loops or `push`. Write everything with iterators.

Only lines like these count. Ignore all others:

```text
[r1] Ferris hits Slime for 12
[r1] Corro hits Slime for 8 (crit)
[r12] Lumi hits Bat for 17 (crit)
```

One method is new. `into_grouping_map` makes groups from pairs:

```rust
use itertools::Itertools;

let gold = [("Lumi", 3), ("Corro", 4), ("Lumi", 5)];
let sums = gold.into_iter().into_grouping_map().sum();
println!("{}", sums["Lumi"]);
```

## Task

- `parse(log)` returns all hits. Put the pattern into a `LazyLock`. The **whole** line has to fit. "she said [r1] Ferris hits Slime for 12" doesn't count.
- `damage_by_hero`: the sum for each hero, the highest first. If two sums are equal, sort by name.
- `damage_per_round`: round and sum. The hits are already in order.
- `crit_heroes`: all heroes with a crit, sorted, each name only once, joined with ", ".
- `report(log)` has three lines: "rounds: 2", "top: Ferris (17)", "crits: Corro". For an empty log: 0, "nobody", "none".

## Checks

```checks
const LOG: &str = "\
[r1] Ferris hits Slime for 12
[r1] Corro hits Slime for 8 (crit)
a bird sings
[r2] Ferris hits Bat for 5
[r2] Lumi hits Bat for 17 (crit)
[r10] Corro hits Bat for 1 (crit)
";

reading
    let hits = parse(LOG);
    hits.len() == 5
    hits[1] == Hit { round: 1, hero: "Corro".into(), foe: "Slime".into(), damage: 8, crit: true }
    (hits[4].round, hits[0].crit) == (10, false)

lines_that_do_not_fit
    parse("she said [r1] Ferris hits Slime for 12").is_empty()
    parse("[r1] Ferris hits Slime for 12 (critical)").is_empty()
    parse("[rx] Ferris hits Slime for 12").is_empty()

heroes
    damage_by_hero(&parse(LOG)) == [("Ferris".into(), 17), ("Lumi".into(), 17), ("Corro".into(), 9)]

rounds
    damage_per_round(&parse(LOG)) == [(1, 20), (2, 22), (10, 1)]

crits
    crit_heroes(&parse(LOG)) == "Corro, Lumi"

no_crits
    crit_heroes(&[]) == ""

reporting
    report(LOG) == "rounds: 3\ntop: Ferris (17)\ncrits: Corro, Lumi"

nothing_to_report
    report("nothing here") == "rounds: 0\ntop: nobody\ncrits: none"
```

## Hints

- The pattern, with `^` and `$` for the whole line: `r"^\[r(?<round>\d+)\] (?<hero>\w+) hits (?<foe>\w+) for (?<dmg>\d+)(?<crit> \(crit\))?$"`. Then `crit: c.name("crit").is_some()`.
- `log.lines().filter_map(|line| { let c = HIT.captures(line)?; Some(Hit { ... }) }).collect()`
- `hits.iter().map(|hit| (hit.hero.clone(), hit.damage)).into_grouping_map().sum().into_iter().sorted_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))).collect()`
- Rounds: `hits.iter().chunk_by(|hit| hit.round).into_iter().map(|(round, run)| (round, run.map(|hit| hit.damage).sum())).collect()`. In `report`, use the other functions.

## Solution

```diff src/lib.rs
+static HIT: LazyLock<Regex> = LazyLock::new(|| {
+    let line = r"^\[r(?<round>\d+)\] (?<hero>\w+) hits (?<foe>\w+) for (?<dmg>\d+)(?<crit> \(crit\))?$";
+    Regex::new(line).unwrap()
+});
+
 pub fn parse(log: &str) -> Vec<Hit> {
-    todo!()
+    let hit = |line: &str| {
+        let c = HIT.captures(line)?;
+        Some(Hit {
+            round: c["round"].parse().ok()?,
+            hero: c["hero"].into(),
+            foe: c["foe"].into(),
+            damage: c["dmg"].parse().ok()?,
+            crit: c.name("crit").is_some(),
+        })
+    };
+    log.lines().filter_map(hit).collect()
@@
 pub fn damage_by_hero(hits: &[Hit]) -> Vec<(String, u32)> {
-    todo!()
+    let sums = hits.iter().map(|hit| (hit.hero.clone(), hit.damage)).into_grouping_map().sum();
+    sums.into_iter().sorted_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))).collect()
@@
 pub fn damage_per_round(hits: &[Hit]) -> Vec<(u32, u32)> {
-    todo!()
+    let rounds = hits.iter().chunk_by(|hit| hit.round);
+    rounds.into_iter().map(|(round, run)| (round, run.map(|hit| hit.damage).sum())).collect()
@@
 pub fn crit_heroes(hits: &[Hit]) -> String {
-    todo!()
+    hits.iter().filter(|hit| hit.crit).map(|hit| &hit.hero).sorted().dedup().join(", ")
@@
 pub fn report(log: &str) -> String {
-    todo!()
+    let hits = parse(log);
+    let rounds = damage_per_round(&hits).len();
+    let top = damage_by_hero(&hits).first().map_or("nobody".to_string(), |(hero, sum)| format!("{hero} ({sum})"));
+    let crits = Some(crit_heroes(&hits)).filter(|names| !names.is_empty()).unwrap_or("none".to_string());
+    format!("rounds: {rounds}\ntop: {top}\ncrits: {crits}")
```

## Quiz

Code without a single `mut` is often easier to read. Why?

- [ ] the compiler skips it
- [x] a name means the same thing from the first line to the last
- [ ] it always runs faster
- [ ] it has fewer types

You don't have to ask which value a variable has now. But a loop with `mut` is fine, too, if it is easier to read.
