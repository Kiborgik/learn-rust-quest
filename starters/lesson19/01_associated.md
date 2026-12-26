---
skill: Associated types | With `type Item`, every type has exactly one answer.
---
# The Bag of Holding

> There are many kinds of bags. Each kind of bag holds one type of thing.

A trait can have an open **type** in it. Each `impl` then says which type it is. This is called an **associated type**. You know one already: `type Item` in `Iterator`.

```rust
trait Shop {
    type Good;

    fn best(&self) -> Option<&Self::Good>;
}

struct Stall {
    ropes: Vec<String>,
}

impl Shop for Stall {
    type Good = String;

    fn best(&self) -> Option<&String> {
        self.ropes.first()
    }
}

fn advert(shop: &impl Shop<Good = String>) -> String {
    format!("Today: {}", shop.best().map_or("nothing", |s| s.as_str()))
}

println!("{}", advert(&Stall { ropes: vec!["silk rope".into()] }));
```

Why not `trait Shop<Good>`? Then one stall could be a shop for ropes **and** a shop for bread, and you always have to write which one you mean. With `type Good`, each type has exactly one answer.

## Task

1. `Backpack` doesn't say which type it holds.
2. `Wallet` holds `u32` coins. Make it a `Container`.
3. Write a default method `count`: call `get` with 0, 1, 2 and so on, until you get `None`.

## Checks

```checks
backpack
    let bag = Backpack { items: vec!["rope".into(), "torch".into()] };
    describe_first(&bag) == "first: rope"
    bag.count() == 2
    describe_first(&Backpack { items: vec![] }) == "empty"

wallet
    let w = Wallet { coins: [5, 10, 1] };
    w.first() == Some(&5)
    w.get(2) == Some(&1)
    w.count() == 3
```

## Hints

- `type Item = String;` in the `impl` for `Backpack`.
- `impl Container for Wallet { type Item = u32; fn get(&self, i: usize) -> Option<&u32> { self.coins.get(i) } }`
- `fn count(&self) -> usize { (0..).take_while(|&i| self.get(i).is_some()).count() }` goes into the trait.

## Solution

```diff
     fn first(&self) -> Option<&Self::Item> {
         self.get(0)
     }
+
+    fn count(&self) -> usize {
+        (0..).take_while(|&i| self.get(i).is_some()).count()
+    }
@@
 struct Wallet {
     coins: [u32; 3],
 }

+impl Container for Wallet {
+    type Item = u32;
+
+    fn get(&self, i: usize) -> Option<&u32> {
+        self.coins.get(i)
+    }
+}
+
 impl Container for Backpack {
+    type Item = String;
+
```

## Quiz

When is `type Item` in the trait better than `trait Container<Item>`?

- [ ] when a type can have the trait in many ways
- [x] when each type has exactly one answer
- [ ] always
- [ ] only for iterators

`From<T>` has a parameter, because you can make a `String` from many types. But an iterator has only one type of item.
