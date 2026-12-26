---
skill: Order of rules | Special rules come first, the general one comes last.
fight: errors spells
---
# The Grimoire

> You find a magic book. Its spells are in a language that doesn't exist yet. You have to teach this language to the compiler.

```art
            __________________   __________________
        .-/|                  \ /                  |\-.
        ||||     .-''''-.      |    . .. .... . ..  ||||
        ||||    /  .--.  \     |    ... . .. .....  ||||
        ||||   |  ( () )  |    |    . .... ... . .  ||||
        ||||    \  '--'  /     |    .. . .. ... ..  ||||
        ||||     '-....-'      |    ..... . ... .   ||||
        ||||  /\/\/\/\/\/\/\   |   /\/\/\/\/\/\/\   ||||
        ||||                   |                    ||||
        ||||  \/\/\/\/\/\/\/   |   \/\/\/\/\/\/\/   ||||
        ||||__________________ | __________________ ||||
        ||/===================\|/===================\||
        '--------------------'___'--------------------'
```

Look at the function `pages`. There are nine spells in it, and the compiler can't read most of them.

Every spell that doesn't compile is one HP. Add rules to `spell!`, one after the other.

## Task

| Spell | Becomes |
|---|---|
| `fire 12`, `ice 5 + 2`, any other element | `Damage` with the element as text |
| `heal Ferris by 20` | `Heal` |
| `shield Ferris, Lumi` | `Shield` with all names. A comma at the end is fine |
| `3 times { fire 4 }` | `Many`, with the spell inside three times |
| `all [fire 1] [heal Lumi by 3]` | `Many`, with each of them |
| `fire 10, if level > 5` | the damage, or `Nothing` |

Inside of `times` and `all` there can be **any** spell.

## Checks

```checks
fn hit(kind: &'static str, power: u32) -> Effect {
    Effect::Damage { kind, power }
}

fn cure(who: &'static str, power: u32) -> Effect {
    Effect::Heal { who, power }
}

elements
    pages(7)[..2] == [hit("fire", 12), hit("ice", 7)]

healing
    pages(7)[2..4] == [cure("Ferris", 20), cure("Lumi", 14)]

shields
    pages(7)[4..6] == [Effect::Shield(vec!["Ferris"]), Effect::Shield(vec!["Ferris", "Lumi", "Corro"])]

repeated_spells
    pages(7)[6] == Effect::Many(vec![hit("ice", 1); 3])

several_spells
    pages(7)[7] == Effect::Many(vec![hit("fire", 1), cure("Lumi", 3), Effect::Many(vec![hit("ice", 4); 2])])

spells_with_a_condition
    (pages(7)[8].clone(), pages(1)[8].clone()) == (hit("fire", 10), Effect::Nothing)
```

## Hints

- The first rule that fits is used. So write the rules for `heal`, `shield`, `times` and `all` first, and the general one last: `($kind:ident $power:expr)`.
- `(heal $who:ident by $power:expr) => { Effect::Heal { who: stringify!($who), power: $power } };`
- `(shield $($who:ident),+ $(,)?) => { Effect::Shield(vec![$( stringify!($who) ),+]) };`
- A spell in a spell calls the macro again: `($n:literal times { $($inner:tt)+ }) => { Effect::Many(vec![spell!($($inner)+); $n]) };` and `(all $([$($one:tt)+])+) => { Effect::Many(vec![$( spell!($($one)+) ),+]) };`

## Solution

```diff
 macro_rules! spell {
-    (fire $power:literal) => {
-        Effect::Damage { kind: "fire", power: $power }
+    (heal $who:ident by $power:expr) => {
+        Effect::Heal { who: stringify!($who), power: $power }
     };
+    (shield $($who:ident),+ $(,)?) => {
+        Effect::Shield(vec![$( stringify!($who) ),+])
+    };
+    ($n:literal times { $($inner:tt)+ }) => {
+        Effect::Many(vec![spell!($($inner)+); $n])
+    };
+    (all $([$($one:tt)+])+) => {
+        Effect::Many(vec![$( spell!($($one)+) ),+])
+    };
+    ($kind:ident $power:expr, if $condition:expr) => {
+        if $condition { spell!($kind $power) } else { Effect::Nothing }
+    };
+    ($kind:ident $power:expr) => {
+        Effect::Damage { kind: stringify!($kind), power: $power }
+    };
```

## Quiz

The rule `($kind:ident $power:expr)` is the first one in your macro. What goes wrong?

- [ ] nothing, the order doesn't matter
- [x] it also matches a spell like `shield Ferris`, so the rule for shields is never used
- [ ] the macro gets slower
- [ ] a general rule isn't allowed

Write the special rules first and the general rule last. It is the same with the `_` in a `match`.
