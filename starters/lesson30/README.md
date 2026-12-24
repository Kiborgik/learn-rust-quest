# 30 · The Architects' Court

Cheat sheet for code that other people like to use.

| Pattern | When | It looks like |
|---|---|---|
| builder | many settings, few of them needed | `X::builder().a(1).b(2).build()` |
| typestate | some methods are only allowed in some states | `Door<Locked>` has no `open` |
| `impl Into<String>` | you **keep** the text | `fn new(name: impl Into<String>)` |
| `impl AsRef<str>` | you only **read** it | `fn has(&self, name: impl AsRef<str>)` |
| `impl IntoIterator<Item = T>` | you go through it once | arrays, lists and iterators all fit |
| `Cow<'_, str>` | mostly unchanged, sometimes new | `Cow::Borrowed` or `Cow::Owned` |
| `IntoIterator`, `FromIterator`, `Extend` | your own collection | `for x in &c`, `.collect()`, `.extend()` |
| extension trait | methods for types that aren't yours | `trait GoldExt` and `impl GoldExt for u32` |
| `Display` and `FromStr` | out as text and back in | `x.to_string()` and `text.parse()?` |
| `fmt::from_fn` | you return something printable, without a type for it | `fn price(n: u32) -> impl Display` |
| `#[diagnostic::on_unimplemented]` | the compiler error should help your users | `message = "{Self} can't fight"` |

```rust
use std::fmt::{self, Display};

fn price(copper: u32) -> impl Display {
    fmt::from_fn(move |f| write!(f, "{}.{:02} gold", copper / 100, copper % 100))
}

#[diagnostic::on_unimplemented(message = "{Self} can't fight", note = "write `impl Fighter for {Self}`")]
trait Fighter {}

println!("{}", price(1205));
```

## Before you publish

- Wrong code shouldn't compile. If this isn't possible, return a `Result`. Only panic for bugs.
- Keep fields private. If you change a public field, you break the code of other people.
- Give your types `Debug`, and `Clone`, `PartialEq` and `Default` where they make sense.
- Errors are `std::error::Error`. Their messages are lowercase and have no full stop.
- Put an example into the docs. It's tested on every `cargo test`.
- Read the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

## If you know another language

| There | In Rust |
|---|---|
| arguments with names and defaults | a builder, or `..Default::default()` |
| a check at the start of every method | typestate |
| overloading for `String` and `&str` | `impl Into<String>` |
| extension methods | extension traits |
