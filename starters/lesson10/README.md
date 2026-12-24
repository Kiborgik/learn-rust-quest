# 10 · The Timeless Library

Cheat sheet for lifetimes: how Rust knows that a reference doesn't live longer than its value.

**A lifetime never changes how long something lives.** It only describes it, and the compiler checks the description.

```rust,compile_fail
let r;
{
    let x = 5;
    r = &x;
}
println!("{r}");
```

`x` is gone at the `}`, but `r` is still used after it.

## Say where the result comes from

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn first<'a>(a: &'a str, _b: &str) -> &'a str {
    a
}
# fn main() { assert_eq!(longer("ab", "c"), first("ab", "x")); }
```

`longer` may return either one, so the result needs both to be alive. `first` only ever needs `a`.

## When you can leave it out

1. There is only one reference in the arguments. Then the result borrows from it.
2. There is a `&self`. Then the result borrows from `self`.

In all other cases, you have to write it.

## A struct that borrows

```rust
struct Quote<'a> {
    text: &'a str,
}

impl<'a> Quote<'a> {
    fn text(&self) -> &'a str {
        self.text
    }
}

fn first_ten(book: &str) -> Quote<'_> {
    Quote { text: &book[..10] }
}
# fn main() { assert_eq!(first_ten("0123456789abc").text(), "0123456789"); }
```

## When you return `impl Trait`

The result borrows from **every** reference in the arguments. If this is too much, write which ones it needs:

```rust
fn longer<'t>(text: &'t str, min: &usize) -> impl Iterator<Item = &'t str> + use<'t> {
    let min = *min;
    text.split(' ').filter(move |word| word.len() > min)
}
# fn main() { let text = String::from("be brave"); let hits = { let min = 3; longer(&text, &min) }; assert_eq!(hits.count(), 1); }
```

`use<>` means that it borrows from none of them.

## 'static

| You see | It means |
|---|---|
| `&'static str` | a reference that is good until the program ends, like text in quotes |
| `T: 'static` | `T` borrows nothing that could go away. A `String` is fine |

## If you know another language

- In C you have to remember this yourself. In Rust the compiler checks it.
- A garbage collector keeps a value alive while there is a reference to it. Rust gives you an error if the reference lives longer than the value.
- If you have a problem, ask: "What does my result borrow from?" Or return a `String`. One copy is cheaper than an hour of your time.
