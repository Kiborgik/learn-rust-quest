---
uses: gold.rs
---
# New Methods for Old Types

> You want to write `price.gold()`. But a number has no method `gold`, and you can't change the standard library.

You can't add a method to `u32` directly. But you can write **your own trait** with this method, and implement it for `u32`:

```rust
trait ShoutExt {
    fn shout(&self) -> String;
}

impl ShoutExt for str {
    fn shout(&self) -> String {
        self.to_uppercase() + "!"
    }
}

trait SumSquares: Iterator<Item = u32> + Sized {
    fn sum_squares(self) -> u32 {
        self.map(|n| n * n).sum()
    }
}

impl<I: Iterator<Item = u32>> SumSquares for I {}

println!("{} {}", "hey".shout(), [1, 2, 3].into_iter().sum_squares());
```

This is called an **extension trait**. Its name often ends with `Ext`. If you want to call its methods in another module, you have to `use` the trait there.

The second trait works for **every** iterator over `u32`. The crate `itertools` does it in the same way.

Write `5_u32.gold()`. With `5.gold()`, Rust doesn't know the type of the 5.

## Task

1. `5_u32.gold()` returns `Gold(5)`.
2. Every iterator over `Gold` has a method `total_gold()`. It returns the sum.

`Gold` is in `gold.rs`, next to your file.

## Checks

```checks
numbers_become_gold
    5u32.gold() == Gold(5)
    let price: u32 = 120;
    price.gold().to_string() == "120g"

iterators_add_up
    [1u32.gold(), 2u32.gold(), 3u32.gold()].into_iter().total_gold() == Gold(6)
    std::iter::empty().total_gold() == Gold(0)
    let monsters = [Monster { name: "slime", loot: Gold(3) }, Monster { name: "dragon", loot: Gold(500) }];
    monsters.iter().map(|m| m.loot).total_gold() == Gold(503)
    let big: Vec<&str> = monsters.iter().filter(|m| m.loot > 100u32.gold()).map(|m| m.name).collect();
    big == ["dragon"]
```

## Hints

- `impl GoldExt for u32 { fn gold(self) -> Gold { Gold(self) } }`
- In the trait: `fn total_gold(self) -> Gold { Gold(self.map(|gold| gold.0).sum()) }`
- `impl<I: Iterator<Item = Gold>> TotalGold for I {}`

## Solution

```diff
     fn gold(self) -> Gold;
 }

-pub trait TotalGold: Iterator<Item = Gold> + Sized {}
+impl GoldExt for u32 {
+    fn gold(self) -> Gold {
+        Gold(self)
+    }
+}

+pub trait TotalGold: Iterator<Item = Gold> + Sized {
+    fn total_gold(self) -> Gold {
+        Gold(self.map(|gold| gold.0).sum())
+    }
+}
+
+impl<I: Iterator<Item = Gold>> TotalGold for I {}
+
```

## Quiz

You can write `impl GoldExt for u32`, but you can't write `impl Display for Vec<T>`. Why?

- [ ] `u32` is a special case
- [x] either the trait or the type has to be yours
- [ ] `Display` is locked
- [ ] you can write both

`GoldExt` is your trait, so you can implement it for every type. This is the orphan rule from region 19.
