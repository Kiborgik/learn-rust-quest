---
skill: Operator traits | `+`, `==` and `{}` are traits, so your type can have them.
---
# Print, Add and Sort

> You have types of your own now. With a few traits, you can print, add and sort them like numbers.

Operators like `+` and the `{}` in `println!` use traits. If your type has the trait, they work for your type, too:

```rust
use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Meters(u32);

impl fmt::Display for Meters {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}m", self.0)
    }
}

impl From<u32> for Meters {
    fn from(n: u32) -> Self {
        Meters(n)
    }
}

impl Add for Meters {
    type Output = Meters;

    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

let far: Meters = 7.into();
println!("{}", far + Meters::from(3));
```

- `Default` gives you `Settings::default()`.
- With `#[derive(PartialEq, Eq, PartialOrd, Ord)]` you can sort a type. For an `enum`, the first variant is the smallest.

## Task

1. `Gold(15)` prints as "15g".
2. `Gold::from(7)` and `7u32.into()` work.
3. `Gold + Gold` works.
4. `Settings::default()` has the difficulty "normal" and volume 5.
5. You can sort a list of `Rank`: bronze, silver, gold.

## Checks

```checks
display
    Gold(15).to_string() == "15g"
    format!("[{}]", Gold(0)) == "[0g]"

conversions
    Gold::from(7) == Gold(7)
    let g: Gold = 9u32.into();
    g == Gold(9)

adding
    Gold(10) + Gold(5) == Gold(15)

defaults
    let s = Settings::default();
    s == Settings { difficulty: "normal".into(), volume: 5 }

ranks
    let mut ranks = vec![Rank::Gold, Rank::Bronze, Rank::Silver, Rank::Bronze];
    ranks.sort();
    ranks == vec![Rank::Bronze, Rank::Bronze, Rank::Silver, Rank::Gold]
    Rank::Silver > Rank::Bronze
```

## Hints

- Copy the three `impl`s from above and change the names.
- `impl Default for Settings { fn default() -> Self { Settings { difficulty: "normal".into(), volume: 5 } } }`
- `#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]` above `enum Rank`.

## Solution

```diff
 struct Settings {
     difficulty: String,
     volume: u8,
 }

-#[derive(Debug)]
+#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
@@
 enum Rank {
     Bronze,
     Silver,
     Gold,
 }

+impl fmt::Display for Gold {
+    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
+        write!(f, "{}g", self.0)
+    }
+}
+
+impl From<u32> for Gold {
+    fn from(n: u32) -> Self {
+        Gold(n)
+    }
+}
+
+impl Add for Gold {
+    type Output = Gold;
+
+    fn add(self, other: Gold) -> Gold {
+        Gold(self.0 + other.0)
+    }
+}
+
+impl Default for Settings {
+    fn default() -> Self {
+        Settings { difficulty: "normal".into(), volume: 5 }
+    }
+}
+
```

## Quiz

You wrote `impl From<u32> for Gold`. What do you get for free?

- [ ] `{}` for `Gold`
- [x] `.into()` on every `u32`
- [ ] the way back, from `Gold` to `u32`
- [ ] `+` for `Gold`

If you write `From`, Rust gives you `into`. So you never write an `impl Into`.
