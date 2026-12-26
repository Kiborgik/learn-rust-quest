---
skill: PhantomData | A type can be only a label. It costs no memory.
---
# Ghost Types

> Gold and silver are both only numbers. You want two different types. But you don't want to write the same code twice.

A type parameter can be only a **label**. There is never a value of this type, but the compiler checks it:

```rust
use std::marker::PhantomData;

struct Meters;
struct Feet;

struct Length<Unit> {
    amount: f64,
    unit: PhantomData<Unit>,
}

impl Length<Feet> {
    fn to_meters(self) -> Length<Meters> {
        Length { amount: self.amount * 0.3048, unit: PhantomData }
    }
}

let wall = Length::<Feet> { amount: 10.0, unit: PhantomData };
println!("{:.2}", wall.to_meters().amount);
```

`Length<Feet>` and `Length<Meters>` are two different types. You can't mix them up, and only feet have `to_meters`.

Rust wants you to use every type parameter. For this there is `PhantomData`. It needs **0 bytes**.

In the same way you can make different types for a `UserId` and an `OrderId`.

## Task

1. `Money<C>` doesn't use its `C`.
2. Only gold gets a method `into_silver`. One gold is 100 silver.

## Checks

```checks
currencies
    let gold: Money<Gold> = Money::new(3) + Money::new(2);
    gold.amount == 5
    let silver: Money<Silver> = gold.into_silver() + Money::new(7);
    silver.amount == 507
    std::mem::size_of::<Money<Gold>>() == std::mem::size_of::<u32>()
```

## Hints

- Add the field `currency: PhantomData<C>`.
- In `new`: `Money { amount, currency: PhantomData }`
- `impl Money<Gold> { fn into_silver(self) -> Money<Silver> { Money::new(self.amount * 100) } }`

## Solution

```diff
 struct Money<C> {
     amount: u32,
+    currency: PhantomData<C>,
@@
     fn new(amount: u32) -> Self {
-        Money { amount }
+        Money { amount, currency: PhantomData }
@@
     }
 }

+impl Money<Gold> {
+    fn into_silver(self) -> Money<Silver> {
+        Money::new(self.amount * 100)
+    }
+}
+
 impl<C> Add for Money<C> {
```

## Quiz

How much memory does a `PhantomData<T>` field need?

- [ ] as much as a `T`
- [ ] 8 bytes
- [x] none
- [ ] 1 byte

Only the compiler uses it. In the finished program it doesn't exist.
