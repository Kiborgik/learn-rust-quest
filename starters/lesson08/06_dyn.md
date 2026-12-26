---
skill: Trait objects | A `Box<dyn Trait>` lets one list hold different types.
uses: creatures.rs
---
# All Kinds of Guests

> Cats and frogs come to a party. They are different types. But they can do the same things, and you want them in one list.

A `Vec<T>` holds **one** type. If you want to mix types with the same trait, use `Box<dyn Trait>`. This is called a **trait object**:

```rust
trait Dancer {
    fn dance(&self) -> String;
}

struct Crab;

struct Robot {
    id: u32,
}

impl Dancer for Crab {
    fn dance(&self) -> String {
        String::from("sideways")
    }
}

impl Dancer for Robot {
    fn dance(&self) -> String {
        format!("robot number {}", self.id)
    }
}

let party: Vec<Box<dyn Dancer>> = vec![Box::new(Crab), Box::new(Robot { id: 7 })];
for guest in &party {
    println!("{}", guest.dance());
}
```

Why a `Box`? A crab and a robot have different sizes, but a `Vec` needs items of the same size. Every `Box` has the same size, because it is only a pointer.

It is the same with return values. `-> impl Dancer` means **one** type, and you don't write its name. If a function can return two types, use `Box<dyn Dancer>`.

## Task

You know the trait `Creature` and its two animals from `creatures.rs`.

1. `guests` returns cats and frogs. Give it a type that can hold both.
2. `total_volume` adds up how loud all guests are.
3. `random_guest` can return two different types.

## Checks

```checks
the_party
    let g = guests();
    g.len() == 3
    g[1].name() == "10 frogs"
    total_volume(&g) == 90

at_the_door
    random_guest(2).name() == "a cat"
    random_guest(9).name() == "9 frogs"
```

## Hints

- `fn guests() -> Vec<Box<dyn Creature>>`
- `let mut total = 0; for guest in guests { total += guest.volume(); } total`
- `fn random_guest(roll: u32) -> Box<dyn Creature>`, with `Box::new(...)` around both results.

## Solution

```diff
 mod creatures;

 use creatures::{Cat, Creature, Frogs};

-fn guests() -> Vec<Box<Cat>> {
+fn guests() -> Vec<Box<dyn Creature>> {
@@
 fn total_volume(guests: &[Box<dyn Creature>]) -> u32 {
-    todo!()
+    let mut total = 0;
+    for guest in guests {
+        total += guest.volume();
+    }
+    total
 }

-fn random_guest(roll: u32) -> impl Creature {
-    if roll % 2 == 0 { Cat } else { Frogs { count: roll } }
+fn random_guest(roll: u32) -> Box<dyn Creature> {
+    if roll % 2 == 0 { Box::new(Cat) } else { Box::new(Frogs { count: roll }) }
```

## Quiz

`Vec<dyn Creature>` doesn't compile, but `Vec<Box<dyn Creature>>` does. Why?

- [ ] a `dyn` type can't be stored anywhere
- [x] a `dyn Creature` can have any size, but every `Box` has the same size
- [ ] a `Vec` only takes `Copy` types
- [ ] the `Box` makes the trait public

The items of a `Vec` are next to each other in memory. So all of them need the same size.
