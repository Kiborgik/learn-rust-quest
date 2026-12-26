---
skill: Safe big changes | Change the type first. The compiler finds every other place.
fight: errors heads
ban: _ =>
golden: with while let
---
# The Hydra of Variants

> The Hydra has many heads. Two of them are new, and your code doesn't know them yet.

```art
         __        __        __
        /oo\      /oo\      /oo\
        \vv/      \vv/      \vv/
         \ \       ||       / /
     __   \ \      ||      / /   __
    /oo\   \ \     ||     / /   /oo\
    \vv/    \ \____||____/ /    \vv/
      \ \____\            /____/ /
       \____                ____/
            \______________/
```

The code for three heads is ready. Now add two new variants. Then every `match` in the file gives an error, so the HP bar goes **up** first. Fix the errors one by one, and it goes down.

Big changes in Rust work like this: first you change the type. Then the compiler shows you every place that has to change, too.

`_ =>` is not allowed here, because it hides missing heads.

## Task

Add two heads and one weapon:

| | `Twin { left, right }`, both `u32` | `Crowned(String)` |
|---|---|---|
| `damage` | left + right | 50 |
| `weakness` | `Weapon::Sword` | `Weapon::Mirror`, which is new |
| `warning` | "It whispers to itself." | "Morgo demands silence." |
| `after_a_cut` | a `Biter` with the bigger number as `teeth` | a `Twin` with 30 and 12 |

Then write `cuts_needed(head: Head) -> u32`: how many cuts until nothing grows back?

## Checks

```checks
the_old_heads_still_work
    damage(&Head::Biter { teeth: 40 }) == 10
    damage(&Head::Spitter(6)) == 12
    weakness(&Head::Sleeper) == Weapon::Bell
    after_a_cut(Head::Biter { teeth: 40 }) == Some(Head::Biter { teeth: 20 })
    after_a_cut(Head::Spitter(1)) == Some(Head::Sleeper)
    after_a_cut(Head::Sleeper) == None

the_twin
    let twin = Head::Twin { left: 7, right: 5 };
    damage(&twin) == 12
    weakness(&twin) == Weapon::Sword
    warning(&twin) == "It whispers to itself."
    after_a_cut(twin) == Some(Head::Biter { teeth: 7 })
    after_a_cut(Head::Twin { left: 2, right: 9 }) == Some(Head::Biter { teeth: 9 })

the_crowned_one
    let king = Head::Crowned(String::from("Morgo"));
    damage(&king) == 50
    weakness(&king) == Weapon::Mirror
    warning(&king) == "Morgo demands silence."
    after_a_cut(king) == Some(Head::Twin { left: 30, right: 12 })

counting_cuts
    cuts_needed(Head::Sleeper) == 1
    cuts_needed(Head::Spitter(3)) == 2
    cuts_needed(Head::Crowned(String::from("Morgo"))) == 4
```

## Hints

- First the types: `Twin { left: u32, right: u32 },` and `Crowned(String),` in `Head`, and `Mirror,` in `Weapon`. Then read the errors.
- `Head::Twin { left, right } => left + right,`
- `Head::Twin { left, right } => Some(Head::Biter { teeth: left.max(right) }),`
- `let mut current = Some(head); while let Some(head) = current { cuts += 1; current = after_a_cut(head); }`

## Solution

```diff
 enum Head {
     Biter { teeth: u32 },
     Spitter(u32),
     Sleeper,
+    Twin { left: u32, right: u32 },
+    Crowned(String),
@@
 enum Weapon {
     Sword,
     Torch,
     Bell,
+    Mirror,
@@
 fn damage(head: &Head) -> u32 {
     match head {
         Head::Biter { teeth } => teeth / 4,
         Head::Spitter(poison) => poison * 2,
         Head::Sleeper => 0,
+        Head::Twin { left, right } => left + right,
+        Head::Crowned(_) => 50,
@@
 fn weakness(head: &Head) -> Weapon {
     match head {
         Head::Biter { .. } => Weapon::Sword,
         Head::Spitter(_) => Weapon::Torch,
         Head::Sleeper => Weapon::Bell,
+        Head::Twin { .. } => Weapon::Sword,
+        Head::Crowned(_) => Weapon::Mirror,
@@
 fn warning(head: &Head) -> String {
     match head {
         Head::Biter { teeth } => format!("It shows {teeth} teeth."),
         Head::Spitter(_) => String::from("Something drips."),
         Head::Sleeper => String::from("It snores."),
+        Head::Twin { .. } => String::from("It whispers to itself."),
+        Head::Crowned(name) => format!("{name} demands silence."),
@@
 fn after_a_cut(head: Head) -> Option<Head> {
     match head {
         Head::Biter { teeth } if teeth > 20 => Some(Head::Biter { teeth: teeth / 2 }),
         Head::Biter { .. } => None,
         Head::Spitter(_) => Some(Head::Sleeper),
         Head::Sleeper => None,
+        Head::Twin { left, right } => Some(Head::Biter { teeth: left.max(right) }),
+        Head::Crowned(_) => Some(Head::Twin { left: 30, right: 12 }),
@@ fn after_a_cut
     }
 }

+fn cuts_needed(head: Head) -> u32 {
+    let mut cuts = 0;
+    let mut current = Some(head);
+    while let Some(head) = current {
+        cuts += 1;
+        current = after_a_cut(head);
+    }
+    cuts
+}
+
 fn main() {
```

## Quiz

Your enum has 5 variants and is matched in 30 places. Why is it good news that a new variant breaks all 30?

- [ ] errors make the program smaller
- [x] you get a complete list of the places that need a decision
- [ ] the old variants run faster
- [ ] it is bad news, a `_` in each of them would be better

In other languages you have to search for these places yourself. In Rust the compiler shows you all 30.
