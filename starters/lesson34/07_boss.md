---
skill: Copies in loops | A `clone` in a loop costs more than all other lines.
uses: scales.rs tally.rs
fight: score 100 bites
---
# The Allocation Ogre

> The Ogre sits next to your program. Every time it asks for memory, he takes a bite. "More!" he says. "Your code is **delicious**."

```art
                   ______________
               _.-'              '-._
             .'    __          __    '.
            /     (  )        (  )     \
           |       ''   ____   ''       |
           |     .-----'    '-----.     |
           |    (  /\  /\  /\  /\  )    |
            \    '-._ om nom nom _.-'   /
          .--\       '''-----'''      /--.
         /    '-._                _.-'    \
        /  /|     '---.______.---'     |\  \
       |  | |   _________________      | |  |
        \  \|  |  \  .-----.  /  |     |/  /
         \__)  |   \_|_____|_/   |     (__/
               |_________________|
```

`report` reads a battle log and returns the damage of each hero, the best one first. The result is right. But it copies everything again and again. For 300 lines it needs thousands of allocations.

20 allocations are free. For every 50 more, the Ogre has one HP.

## Task

Change `report`, so that it needs 20 allocations or less. The text has to stay the same.

## Checks

```checks
use tally::count;

const HEROES: [&str; 6] = ["Ferris", "Lumi", "Corro", "Ada", "Bo", "Zed"];
const FREE: u64 = 20;

fn battle(rounds: usize) -> String {
    (0..rounds).map(|n| format!("{} hits Ogre for {}\n", HEROES[(n * 5 + n / 7) % 6], n % 17)).collect()
}

the_fight
    let log = battle(300);
    let (_, bites) = count(|| report(&log));
    println!("300 lines cost {bites} allocations. {FREE} are free.");
    HP: bites.saturating_sub(FREE).div_ceil(50).min(100)

the_report_stays_the_same
    let log = "Ferris hits Slime for 12\nLumi hits Bat for 30\nFerris hits Bat for 5\nBo hits Bat for 17";
    report(log) == "Lumi: 30\nBo: 17\nFerris: 17\n"
    report("") == ""
    report(&battle(300)).lines().next() == Some("Ferris: 666")
```

## Hints

- Look at each `clone()` and each `to_string()`. Does this value have to live **longer** than the log? If not, use a reference.
- `HashMap<&str, u32>`, and `*damage.entry(hero).or_insert(0) += hit;`
- You don't need a `Vec` for the words: `let mut words = line.split(' ');`. The hero is `words.next()`, and the damage is `words.next_back()`.
- Write directly into the text: `use std::fmt::Write;` and `writeln!(text, "{hero}: {total}").unwrap();`

## Solution

```diff
 mod tally;

 use std::collections::HashMap;
+use std::fmt::Write;

 pub fn report(log: &str) -> String {
-    let lines: Vec<String> = log.lines().map(|line| line.to_string()).collect();
-    let mut damage: HashMap<String, u32> = HashMap::new();
-    for line in lines.clone() {
-        let words: Vec<String> = line.split(' ').map(|word| word.to_string()).collect();
-        let hero = words[0].clone();
-        let hit: u32 = words[4].to_string().parse().unwrap();
-        let before = damage.clone().get(&hero).cloned().unwrap_or(0);
-        damage.insert(hero.clone(), before + hit);
+    let mut damage: HashMap<&str, u32> = HashMap::new();
+    for line in log.lines() {
+        let mut words = line.split(' ');
+        let hero = words.next().unwrap();
+        let hit: u32 = words.next_back().unwrap().parse().unwrap();
+        *damage.entry(hero).or_insert(0) += hit;
     }
-    let mut ranking: Vec<(String, u32)> = damage.clone().into_iter().collect();
+    let mut ranking: Vec<(&str, u32)> = damage.into_iter().collect();
-    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
+    ranking.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
@@ fn report
     for (hero, total) in ranking {
-        text = text + &format!("{hero}: {total}\n");
+        writeln!(text, "{hero}: {total}").unwrap();
```

## Quiz

Your program is too slow. What do you do **first**?

- [ ] remove every `clone()`
- [ ] rewrite it with threads
- [x] measure where the time goes
- [ ] buy a faster PC

Most programs spend their time in only a few lines, and often not where you think. A `clone()` that runs once isn't a problem. A `clone()` in a loop can be one.
