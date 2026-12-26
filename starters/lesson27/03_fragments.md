---
skill: Fragments | `expr` takes a value, `ident` a name, `ty` a type.
---
# Names, Types and Values

> A macro can write a whole struct. But it has to know what is a name, what is a type, and what is a value.

What comes after the colon says which kind of code fits:

| You write | It takes | For example |
|---|---|---|
| `$x:expr` | something with a value | `2 + 3`, `foo()` |
| `$n:ident` | a name | `Hero`, `level` |
| `$t:ty` | a type | `u32`, `Vec<String>` |
| `$l:literal` | a fixed value | `42`, `"text"` |
| `$x:tt` | any single token | everything |

With names and types, a macro can write whole structs and functions:

```rust
macro_rules! counter {
    ($name:ident, $kind:ty) => {
        #[derive(Default)]
        struct $name {
            value: $kind,
        }

        impl $name {
            const TITLE: &'static str = stringify!($name);
        }
    };
}

counter!(Kills, u64);

println!("{}: {}", Kills::TITLE, Kills::default().value);
```

`stringify!` turns code into text while you build: `"Kills"`.

## Task

1. `record!` uses the wrong kinds, so it can't write a struct.
2. Every record gets `field_names()`, a list of its fields in order. It returns `&'static [&'static str]`.

## Checks

```checks
heroes
    let h = Hero::new("Ferris".into(), 12);
    h.name == "Ferris"
    h.level == 12
    Hero::field_names() == ["name", "level"]

items
    let i = Item::new("wand", 90, true);
    i.magic
    Item::field_names() == ["title", "price", "magic"]
```

## Hints

- The names are `ident`, the types are `ty`: `($name:ident { $($field:ident : $kind:ty),* $(,)? })`
- Then use `$kind` in the struct and in `new` as well, or keep the name `$ty`.
- `pub fn field_names() -> &'static [&'static str] { &[$( stringify!($field) ),*] }`

## Solution

```diff
 macro_rules! record {
-    ($name:expr { $($field:expr : $ty:expr),* $(,)? }) => {
+    ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
@@
             pub fn new($( $field: $ty ),*) -> Self {
                 Self { $( $field ),* }
             }
+
+            pub fn field_names() -> &'static [&'static str] {
+                &[$( stringify!($field) ),*]
+            }
```

## Quiz

Which one takes the **name** of a struct?

- [ ] `expr`
- [ ] `ty`
- [x] `ident`
- [ ] `literal`

`ident` is short for "identifier", and that is a name. A `ty` also accepts `Vec<String>`, but a struct can't have such a name.
