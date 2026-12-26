---
skill: Fields | Write data as fields, so that a tool can count it.
crates: tracing tracing-subscriber
uses: capture.rs
---
# Log with Fields

> The captain wants to know who had less than 10 HP last night. In a log full of sentences, this is hard to find.

Don't write your data into the text. Write it as **fields**. Then a tool can search and count it:

```rust
use tracing::info;

tracing_subscriber::fmt().without_time().init();
let (name, hp, items) = ("Lumi", 40, ["rope", "map"]);
info!("{name} entered the cave with {hp} hp");
info!(hero = %name, hp, ?items, "entered the cave");
```

The second entry ends with `entered the cave hero=Lumi hp=40 items=["rope", "map"]`.

| You write | It uses |
|---|---|
| `hp` | the value as it is |
| `%name` | what `{}` would print |
| `?items` | what `{:?}` would print |

With `hero = %name` the field gets another name. The text comes last.

## Task

`take_damage` logs a sentence. Use fields instead, in this order: `hero=Ferris damage=12 hp=40`. The text is "took damage".

## Checks

```checks
use crate::capture::capture;

structured
    let mut h = Hero { name: "Ferris".into(), hp: 52 };
    let log = capture(|| take_damage(&mut h, 12));
    h.hp == 40
    assert!(log.contains("took damage"), "{log}");
    assert!(log.contains("hero=Ferris damage=12 hp=40"), "{log}");
```

## Hints

- Fields first, text last: `info!(field = value, "text")`
- `info!(hero = %hero.name, damage, hp = hero.hp, "took damage");`

## Solution

```diff src/lib.rs
 pub fn take_damage(hero: &mut Hero, damage: u32) {
     hero.hp = hero.hp.saturating_sub(damage);
-    info!("{} took {} damage, hp now {}", hero.name, damage, hero.hp);
+    info!(hero = %hero.name, damage, hp = hero.hp, "took damage");
```

## Quiz

What does the `%` do in `info!(user = %name)`?

- [ ] it calculates a remainder
- [x] it writes the value like `{}` does
- [ ] it writes the value like `{:?}` does
- [ ] it hides the value

The `?` is for `{:?}`, so it uses `Debug`.
