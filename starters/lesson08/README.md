# 8 · The Academy of Forms

Cheat sheet for traits (what a type can do) and generics (code for many types).

```rust
trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        format!("This is {}", self.name())
    }
}

struct Crab;

impl Describe for Crab {
    fn name(&self) -> String {
        String::from("Ferris")
    }
}

fn introduce(who: &impl Describe) {
    println!("{}", who.describe());
}
# fn main() { introduce(&Crab); }
```

`name` is required. `describe` has a body, so every type gets it for free and may replace it.

## Three ways to ask for a trait

| You write | Good for |
|---|---|
| `fn f(x: impl Display)` | one simple parameter |
| `fn f<T: Display + Clone>(x: T)` | using the type more than once |
| `fn f<T>(x: T) where T: Display` | long lists |

## One type or many?

| | `impl Trait`, `<T: Trait>` | `dyn Trait` |
|---|---|---|
| Decided | when you compile | while it runs |
| Different types in one `Vec` | no | yes, `Vec<Box<dyn Trait>>` |
| Speed | the best | a bit slower |

## Useful traits

| Trait | Gives you |
|---|---|
| `Display` | `{}` and `.to_string()` |
| `Debug` | `{:?}`, usually derived |
| `Default` | `T::default()` |
| `From<T>` | `X::from(t)` and `t.into()` |
| `PartialEq`, `Eq` | `==` |
| `PartialOrd`, `Ord` | `<`, `sort()`, `max()` |
| `Add`, `Sub`, `Mul` | `+`, `-`, `*` |

## If you know another language

- Traits are like interfaces, but you can add them to types you didn't write.
- There is no inheritance. Default methods do most of that job.
- You can write `impl Trait for Type` only if the trait **or** the type is yours.
- Generics are checked when you write them, not when somebody uses them, and they cost nothing at run time.
