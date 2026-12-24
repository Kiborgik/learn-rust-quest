# 27 · The Spellwright

Cheat sheet for `macro_rules!`: code that writes code.

```rust
macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {
        std::collections::HashMap::from([$( ($key, $value) ),*])
    };
}

let prices = hashmap! { "rope" => 3, "map" => 9 };
println!("{}", prices["map"]);
```

| In the pattern | Takes |
|---|---|
| `$x:expr` | an expression, so something with a value |
| `$n:ident` | a name |
| `$t:ty` | a type |
| `$l:literal` | a number, a text, `true` |
| `$p:pat`, `$b:block` | a pattern, a block |
| `$x:tt` | any single token, or a whole pair of brackets |
| `$( ... ),*` | any number, with commas |
| `$( ... ),+` | at least one |
| `$( ... )?` | maybe one |

## Be careful

- A macro exists only **below** its definition.
- If you use an argument twice, it **runs** twice. Store it in a variable first.
- Rust uses the first rule that fits. So write the special rules first.
- You can't see a variable of the macro from outside. If the caller needs it, take its name as an argument.
- For other modules: `pub(crate) use name;` after the macro. For other crates: `#[macro_export]`, and paths with `$crate::`.

## Do you need one?

Try a function first, then generics. A macro is right for

- any number of arguments,
- a small language of your own,
- the same `impl` for many types,
- a `return` out of the function that calls it.

`#[derive(...)]` uses another kind of macro, a **procedural** macro. This is a crate that reads and writes Rust code. Most of them use `syn` and `quote`.
