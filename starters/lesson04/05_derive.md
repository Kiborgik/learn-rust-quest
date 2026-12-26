---
skill: Derive | With `#[derive(...)]` the compiler writes code for your type.
---
# Debug Sight

> The guild can't print, compare or copy your items. One line above each struct changes that.

You can't print or compare a new type at first. With `#[derive(...)]`, the compiler writes the code for that:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Rune {
    name: String,
    power: u32,
}

let a = Rune { name: String::from("Ur"), power: 3 };
let b = a.clone();
println!("{a:?} {}", a == b);
```

```output
Rune { name: "Ur", power: 3 } true
```

| Derive | Gives you |
|---|---|
| `Debug` | printing with `{:?}`, or `{:#?}` over many lines |
| `Clone` | `.clone()` |
| `Copy` | copies without `.clone()`, like a number. Needs `Clone`, and every field has to be `Copy` |
| `PartialEq` | `==` and `!=` |

`assert_eq!` needs two of them: `PartialEq` to compare, and `Debug` to show you the difference.

## Task

Put the right `#[derive(...)]` above both structs. Change nothing else.

## Checks

```checks
equality
    Item::new("Rope", 2) == Item::new("Rope", 2)
    Item::new("Rope", 2) != Item::new("Rope", 3)

cloning
    let a = Item::new("Lamp", 3);
    let mut b = a.clone();
    b.weight = 4;
    a.weight == 3
    b.weight == 4

debug_sight
    format!("{:?}", Item::new("Rope", 2)) == "Item { name: \"Rope\", weight: 2 }"

pretty_sight
    let s = format!("{:#?}", Item::new("Rope", 2));
    s == "Item {\n    name: \"Rope\",\n    weight: 2,\n}"

copying_coords
    let a = Coord(1, 2);
    let b = a;
    a == b
    format!("{:?}", b) == "Coord(1, 2)"
```

## Hints

- The line goes directly above `struct`.
- `Item` needs `Debug, Clone, PartialEq`.
- `Coord` is copied without asking: `#[derive(Debug, Clone, Copy, PartialEq)]`

## Solution

```diff
+#[derive(Debug, Clone, PartialEq)]
 struct Item {
@@
     fn new(name: &str, weight: u32) -> Self {
         Self { name: name.to_string(), weight }
     }
 }

+#[derive(Debug, Clone, Copy, PartialEq)]
```

## Quiz

Why can't `Item { name: String, weight: u32 }` be `Copy`?

- [ ] structs can never be `Copy`
- [ ] a `u32` is not `Copy`
- [x] a `String` is not `Copy`
- [ ] it needs `Debug` first

A `String` owns memory. A copy would give this memory two owners. So a struct with a `String` can't be `Copy`.
