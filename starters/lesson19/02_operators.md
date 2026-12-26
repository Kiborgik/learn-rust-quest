---
skill: Mixed operators | `impl Add<u32> for Gold` lets you add another type.
---
# Math with Gold

> You want to add 5 to your gold, or multiply it by 3. But 5 is a number and not `Gold`, so Rust doesn't know what to do.

Operators are traits. The value on the right side can have another type:

```rust
use std::ops::{Add, AddAssign};

#[derive(Debug, Clone, Copy)]
struct Meters(u32);

impl Add for Meters {
    type Output = Meters;

    fn add(self, other: Meters) -> Meters {
        Meters(self.0 + other.0)
    }
}

impl AddAssign<u32> for Meters {
    fn add_assign(&mut self, more: u32) {
        self.0 += more;
    }
}

let mut way = Meters(3) + Meters(4);
way += 10;
println!("{way:?}");
```

`impl Add for Meters` is short for `impl Add<Meters> for Meters`. You can write several: one for `Meters + Meters`, one for `Meters + u32`.

`+=` has its own trait. It changes the value and returns nothing.

## Task

`Gold + Gold` works. Add `Gold + u32`, `Gold * u32` and `gold += u32`.

## Checks

```checks
arithmetic
    Gold(10) + Gold(5) == Gold(15)
    Gold(10) + 5 == Gold(15)
    Gold(7) * 3 == Gold(21)
    let mut g = Gold(1);
    g += 9;
    g == Gold(10)
```

## Hints

- `impl Add<u32> for Gold { type Output = Gold; fn add(self, more: u32) -> Gold { Gold(self.0 + more) } }`
- `Mul<u32>` looks the same, with `mul`.
- `impl AddAssign<u32> for Gold { fn add_assign(&mut self, more: u32) { self.0 += more; } }`

## Solution

```diff
     fn add(self, rhs: Gold) -> Gold {
         Gold(self.0 + rhs.0)
     }
 }

+impl Add<u32> for Gold {
+    type Output = Gold;
+    fn add(self, more: u32) -> Gold {
+        Gold(self.0 + more)
+    }
+}
+
+impl Mul<u32> for Gold {
+    type Output = Gold;
+    fn mul(self, times: u32) -> Gold {
+        Gold(self.0 * times)
+    }
+}
+
+impl AddAssign<u32> for Gold {
+    fn add_assign(&mut self, more: u32) {
+        self.0 += more;
+    }
+}
+
```

## Quiz

The trait is declared as `trait Add<Rhs = Self>`. What does `= Self` mean?

- [ ] the right side must be the same type
- [x] it is the same type, unless you say something else
- [ ] the result has the same type
- [ ] it is 0 when nothing is given

This is a default type. Without it, you would have to write `Add<Gold>` every time.
