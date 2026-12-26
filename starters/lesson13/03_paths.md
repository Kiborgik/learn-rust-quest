---
skill: Paths | `crate::` starts at the top, `super::` goes one module up.
open: src/main.rs
---
# Rooms and Paths

> A workshop has many rooms. You have to know the way from one room to the other.

A module can have other modules in it. A **path** says where something is:

| Path | Starts |
|---|---|
| `crate::workshop::forge::heat()` | at the top of the project. This works everywhere |
| `super::forge::heat()` | one module higher |
| `forge::heat()` | in this module |

`use` makes a short name for this module. `pub use` makes a short name for other modules, too:

```rust
mod kitchen {
    pub mod oven {
        pub fn bake() -> &'static str {
            "bread"
        }
    }

    pub mod shelf {
        pub fn label() -> String {
            format!("fresh {}", super::oven::bake())
        }
    }

    pub use oven::bake;
}

println!("{} {}", kitchen::bake(), kitchen::shelf::label());
```

## Task

1. `heat_report` can't find the module `forge`.
2. The tests want to call `workshop::heat()`, without `forge` in the path.

## Checks

```checks
report
    workshop::storage::heat_report() == "forge at 1000"

re_export
    workshop::heat() == 1000
```

## Hints

- `forge` is not inside of `storage`. Go one module higher first: `super::forge::heat()`
- In `mod workshop`, write `pub use forge::heat;`

## Solution

```diff src/main.rs
 mod workshop {
+    pub use forge::heat;
+
@@
         pub fn heat_report() -> String {
-            format!("forge at {}", forge::heat())
+            format!("forge at {}", super::forge::heat())
```

## Quiz

You are in `mod a { mod b { ... } }`, inside of `b`. What is `super::x`?

- [ ] `b::x`
- [x] `a::x`
- [ ] always `crate::x`
- [ ] `std::x`

`super` is one module higher, like `..` in a folder path.
