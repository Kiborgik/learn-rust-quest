---
skill: Deref and Drop | `Deref` acts like the inner value, `Drop` cleans up at the end.
---
# Gears That Turn

> Every gear in the tower says hello when it starts. It should also say goodbye when it stops.

Two traits are important for pointer types like `Box`.

With **Deref**, your type works like the value inside of it. With **Drop**, your type runs code when it goes away.

```rust
use std::ops::Deref;

struct Label(String);

impl Deref for Label {
    type Target = String;

    fn deref(&self) -> &String {
        &self.0
    }
}

impl Drop for Label {
    fn drop(&mut self) {
        println!("{} falls off", self.0);
    }
}

let label = Label(String::from("Danger"));
println!("{}", label.len());
```

`len` is a method of `String`. With `Deref` you can call it on a `Label`. You can also use a `&Label` where a function wants a `&str`.

Rust drops variables at the end of their block, in **reverse** order. With `drop(x)` you do it earlier. You can't call `x.drop()`.

If you need this only once, use `DropGuard::new(value, |value| ...)` from `std::mem`. Then you don't need a type of your own.

## Task

Give `Gear` both traits, and stop the bronze gear early.

```output
Gear Alpha starts turning
Gear Bronze starts turning
Gear Copper starts turning
Gear Bronze is 6 letters long
Gear Bronze stops
Main loop done
Gear Copper stops
Gear Alpha stops
```

Don't change the names `_a` and `_c`. With only `_`, Rust would drop the value at once.

## Hints

- `impl Deref for Gear { type Target = String; fn deref(&self) -> &String { &self.name } }`
- `impl Drop for Gear { fn drop(&mut self) { println!("Gear {} stops", self.name); } }`
- Write `drop(b);` right after `print_len`.

## Solution

```diff
     fn new(name: &str) -> Gear {
         println!("Gear {name} starts turning");
         Gear { name: name.to_string() }
     }
 }

+impl Deref for Gear {
+    type Target = String;
+
+    fn deref(&self) -> &String {
+        &self.name
+    }
+}
+
+impl Drop for Gear {
+    fn drop(&mut self) {
+        println!("Gear {} stops", self.name);
+    }
+}
+
@@
 fn main() {
     let _a = Gear::new("Alpha");
     let b = Gear::new("Bronze");
     let _c = Gear::new("Copper");
     print_len("Bronze", &b);
+    drop(b);
```

## Quiz

`x`, `y` and `z` are made in this order in `main`. In which order are they dropped?

- [ ] x, y, z
- [x] z, y, x
- [ ] y, x, z
- [ ] in a random order

The last one goes first. A later variable can use an earlier one, so it has to go before it.
