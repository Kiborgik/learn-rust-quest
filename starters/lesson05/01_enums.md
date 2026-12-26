---
skill: Enums | An enum value is always exactly one of its variants.
---
# Many Forms

> You travel through a swamp and a forest, over a mountain and over a river. But your travel plan doesn't know rivers.

An `enum` is a type with a fixed list of options. The options are called **variants**. A value is always exactly **one** of them.

```rust
enum Weather {
    Sunny,
    Rainy,
    Foggy,
}

let today = Weather::Rainy;
let mood = match today {
    Weather::Sunny => "happy",
    Weather::Rainy => "soggy",
    Weather::Foggy => "lost",
};
println!("{mood}");
```

`match` has to cover every variant. Here you need no `_`, because all three are in the list.

To compare with `==`, an enum needs `#[derive(PartialEq)]`, just like a struct.

## Task

A swamp costs 3, a forest 2, a mountain 5 and a river 1. Make it print:

```output
Total travel cost: 11
Squelch!
```

## Hints

- The error names the missing variant: `Terrain::River`.
- `Terrain::River => 1,`
- `here == Terrain::Swamp` needs `#[derive(PartialEq)]` above `enum Terrain`.

## Solution

```diff
+#[derive(PartialEq)]
 enum Terrain {
@@
 fn travel_cost(t: Terrain) -> u32 {
     match t {
         Terrain::Swamp => 3,
         Terrain::Forest => 2,
         Terrain::Mountain => 5,
+        Terrain::River => 1,
```

## Quiz

`travel_cost` ends with `_ => 1` instead of listing the river. Next week somebody adds `Terrain::Volcano`. What happens?

- [ ] it doesn't compile
- [ ] it panics on a volcano
- [x] it compiles, and a volcano costs 1
- [ ] volcanoes are skipped

The `_` arm also takes every new variant. If you list all variants, the compiler tells you when one is missing.
