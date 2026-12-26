---
skill: Default methods | A trait can bring finished methods for every type.
---
# Methods for Free

> All teachers teach the same way. Only the old Sage does it in his own way.

A trait can have methods with a body. They are called **default methods**. Every type gets them for free, and can replace them:

```rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Knight;
struct Pirate;

impl Greet for Knight {
    fn name(&self) -> String {
        String::from("Sir Crab")
    }
}

impl Greet for Pirate {
    fn name(&self) -> String {
        String::from("Redclaw")
    }

    fn greet(&self) -> String {
        String::from("Arr!")
    }
}

println!("{} {}", Knight.greet(), Pirate.greet());
```

Rust has no inheritance between types. It uses traits for this. In region 9 you write **one** method, `next`, and get more than 70 for free.

## Task

1. Write the default method `teach` in `Mentor`. It uses the name and the subject: "Elder Oak teaches patience".
2. Write the default method `wisdom`: 10 for every year.
3. The `Sage` always has a wisdom of 1000.

Don't write `teach` for `Elder` or `Sage`.

## Checks

```checks
elder_uses_defaults
    let e = Elder { years: 70 };
    e.teach() == "Elder Oak teaches patience"
    e.wisdom() == 700

sage_overrides
    Sage.teach() == "The Sage teaches everything"
    Sage.wisdom() == 1000

struct Crab;

impl Mentor for Crab {
    fn name(&self) -> String {
        "Ferris".into()
    }
    fn subject(&self) -> String {
        "claws".into()
    }
    fn years(&self) -> u32 {
        2
    }
}

a_new_mentor_gets_both
    Crab.teach() == "Ferris teaches claws"
    Crab.wisdom() == 20
```

## Hints

- The body goes **inside** the trait.
- `fn teach(&self) -> String { format!("{} teaches {}", self.name(), self.subject()) }`
- In `impl Mentor for Sage`: `fn wisdom(&self) -> u32 { 1000 }`

## Solution

```diff
     fn years(&self) -> u32;
+
+    fn teach(&self) -> String {
+        format!("{} teaches {}", self.name(), self.subject())
+    }
+
+    fn wisdom(&self) -> u32 {
+        10 * self.years()
+    }
@@
     fn years(&self) -> u32 {
         3
     }
+    fn wisdom(&self) -> u32 {
+        1000
+    }
```

## Quiz

A trait has 1 method without a body and 3 with a body. How many **must** you write?

- [ ] 0
- [x] 1
- [ ] 3
- [ ] 4

You only have to write the one without a body. You get the other three for free.
