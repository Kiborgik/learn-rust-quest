---
skill: Private and public | Everything is private until you write `pub`.
open: src/forge.rs
tests: src/main.rs
ban: pub sharpness
---
# Private Parts

> Everybody can hold the sword. But only the smith can make it sharp.

Everything in a module is **private**, until you write `pub`:

```rust
mod gems {
    pub struct Gem {
        pub name: String,
        value: u32,
    }

    impl Gem {
        pub fn new(name: &str) -> Gem {
            Gem { name: name.to_string(), value: 1 }
        }

        pub fn value(&self) -> u32 {
            self.value
        }
    }
}

let gem = gems::Gem::new("Ruby");
println!("{} is worth {}", gem.name, gem.value());
```

From outside you can use `name`, but not `value`. You also can't write `Gem { ... }`, because you can't set the private field. So you have to call `new`.

So a type can protect its values. No other code can write a wrong number into `value`.

## Task

Open `src/forge.rs`. The tests are outside of the module and can't use some things. Make these things public, and nothing else. The field `sharpness` stays private.

## Checks

```checks
use forge::{MAX_SHARPNESS, Sword};

forging
    let mut s = Sword::new("Edge");
    s.name == "Edge"
    s.sharpness() == 1
    s.sharpen();
    s.sharpness() == 2

capped
    let mut s = Sword::new("Edge");
    for _ in 0..100 {
        s.sharpen();
    }
    s.sharpness() == MAX_SHARPNESS
```

## Hints

- The errors name what is private: `new`, `sharpen` and `MAX_SHARPNESS`.
- Write `pub` in front of those three. Reading works through `pub fn sharpness(&self)`, which is already there.

## Solution

```diff src/forge.rs
-const MAX_SHARPNESS: u32 = 10;
+pub const MAX_SHARPNESS: u32 = 10;
@@
 impl Sword {
-    fn new(name: &str) -> Sword {
+    pub fn new(name: &str) -> Sword {
@@
     pub fn sharpness(&self) -> u32 {
         self.sharpness
     }

-    fn sharpen(&mut self) {
+    pub fn sharpen(&mut self) {
```

## Quiz

A `pub struct` has one private field. Can code from outside build it with `Gem { ... }`?

- [ ] yes, `pub` on the struct is enough
- [ ] only if it derives `Default`
- [x] no, it has to use a function like `new`
- [ ] only with `unsafe`

Code from outside can't set a private field. So it has to call `new`, and `new` can check the values.
