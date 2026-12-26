---
skill: Traits | A trait is a list of methods that a type promises to have.
---
# Learning a Job

> In the Academy, every student learns a job. A job is a promise: "I can do these things."

A **trait** is a list of methods. If a type has the trait, it has these methods. Other languages call this an interface.

```rust
trait Speak {
    fn speak(&self) -> String;
}

struct Cat;

struct Robot {
    id: u32,
}

impl Speak for Cat {
    fn speak(&self) -> String {
        String::from("meow")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        format!("BEEP {}", self.id)
    }
}

println!("{} {}", Cat.speak(), Robot { id: 7 }.speak());
```

In an `impl Trait for Type` you have to write all methods, or it doesn't compile. You can add your trait to types that you didn't write, even to `i32`.

## Task

1. `Blacksmith`: the product is "Sword", the cost is 10 × skill.
2. `Alchemist`: the product is "Potion", the cost is 5 plus the potions brewed.
3. `u32` gets the trait, too. Its product is "Coin", and the cost is the number itself.

## Checks

```checks
blacksmith
    let b = Blacksmith { skill: 3 };
    b.product() == "Sword"
    b.cost() == 30

alchemist
    let a = Alchemist { potions_brewed: 7 };
    a.product() == "Potion"
    a.cost() == 12

coins
    5u32.product() == "Coin"
    5u32.cost() == 5
```

## Hints

- The error names the missing method: `cost`.
- `impl Craft for Alchemist { fn product(&self) -> String { ... } fn cost(&self) -> u32 { ... } }`
- In `impl Craft for u32` the number is `*self`.

## Solution

```diff
     fn product(&self) -> String {
         String::from("Sword")
     }
+
+    fn cost(&self) -> u32 {
+        10 * self.skill
+    }
 }

+impl Craft for Alchemist {
+    fn product(&self) -> String {
+        String::from("Potion")
+    }
+
+    fn cost(&self) -> u32 {
+        5 + self.potions_brewed
+    }
+}
+
+impl Craft for u32 {
+    fn product(&self) -> String {
+        String::from("Coin")
+    }
+
+    fn cost(&self) -> u32 {
+        *self
+    }
+}
+
```

## Quiz

`Craft` is your own trait. Can you write `impl Craft for Vec<u32>`?

- [x] yes, because the trait is yours
- [ ] no, only for your own types
- [ ] no, a `Vec` can't have more methods
- [ ] only if `Vec` was made in the same file

The trait or the type has to be yours. Otherwise two libraries could write the same `impl` in different ways.
