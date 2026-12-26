---
skill: Newtypes | A number in its own type can't be mixed up with others.
---
# Coins of the Realm

> Gold and silver are both numbers. Last year a tired clerk paid 50 gold instead of 50 silver.

A **tuple struct** has fields without names. You read them with `.0`, `.1` and so on.

```rust
struct Rgb(u8, u8, u8);
let red = Rgb(255, 0, 0);
println!("{}", red.0);
```

You can put a single number into a tuple struct. Then it has its own type, and you can't mix it up with other numbers:

```rust,compile_fail
struct Meters(f64);
struct Feet(f64);

fn climb(height: Meters) {}

climb(Feet(30.0));
```

This is called the **newtype** pattern. It doesn't make the program slower: in the finished program, a `Meters` is only an `f64`.

## Task

1. `gold_to_silver`: 1 gold is 100 silver. You can't multiply a `Gold` directly.
2. `treasure` passes the coins in the wrong order. The compiler sees it, because the types are different.
3. `manhattan` adds the distances of a point on all three axes: |x| + |y| + |z|. `(-3_i32).abs()` is 3.

## Checks

```checks
exchange
    gold_to_silver(Gold(3)).0 == 300

treasure_value
    treasure() == 250

distances
    manhattan(&Point3(1, -2, 3)) == 6
    manhattan(&Point3(0, 0, 0)) == 0
    manhattan(&Point3(-5, -5, -5)) == 15
```

## Hints

- The number inside `g` is `g.0`.
- `total_value(Gold(2), Silver(50))`
- `p.0.abs() + p.1.abs() + p.2.abs()`

## Solution

```diff
 fn gold_to_silver(g: Gold) -> Silver {
-    Silver(g * 100)
+    Silver(g.0 * 100)
@@
 fn treasure() -> u32 {
-    total_value(Silver(50), Gold(2))
+    total_value(Gold(2), Silver(50))
@@
 fn manhattan(p: &Point3) -> i32 {
-    todo!()
+    p.0.abs() + p.1.abs() + p.2.abs()
```

## Quiz

Why wrap two `u32`s as `Gold` and `Silver`?

- [x] mixing them up becomes a compile error
- [ ] it saves memory
- [ ] a `u32` can't be a parameter
- [ ] it makes the math faster

NASA once lost a space probe, because two teams used different units. With two types, the compiler finds such a mistake.
