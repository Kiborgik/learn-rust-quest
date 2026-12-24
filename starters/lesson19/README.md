# 19 · The Mirror Palace

Cheat sheet for the types that you see in the docs of libraries.

| You see | It means |
|---|---|
| `trait Shop { type Item; }` | each shop decides what it sells |
| `Shop<Item = Rope>` | only shops that sell rope |
| `const DANGER: u32;` in a trait | a fixed value per type, read as `M::DANGER` |
| `trait Hero: Named` | a hero has to be `Named` as well |
| `impl<T: Display> Shout for T` | every type with `Display` also has `Shout` |
| `impl Add<u32> for Gold` | `gold + 5` |
| `struct Meters(f64);` | a new type around an old one |
| `PhantomData<C>` | a mark for the compiler, 0 bytes |
| `[T; N]` with `const N: usize` | an array of any length |
| `let a: [u8; _] = [1, 2];` | Rust counts the items |
| `let n: &dyn Named = hero;` | a `&dyn Hero` becomes a `&dyn Named` |
| `trait Guest: Any` | you can check which type it really is |
| `impl Iterator<Item = u32> + use<'a>` | borrows from `'a`, and from nothing else |
| `-> !` | never returns |
| `NonZero<u32>` | a number that is never 0. An `Option` of it takes no extra space |

```rust
use std::fmt::Display;

trait Monster: Display {
    type Loot;
    const DANGER: u32;

    fn drop_loot(&self) -> Self::Loot;
}

fn total<M: Monster<Loot = u32>>(monsters: &[M]) -> u32 {
    monsters.iter().map(|m| m.drop_loot()).sum::<u32>() + M::DANGER
}
# struct Slime;
# impl std::fmt::Display for Slime { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "slime") } }
# impl Monster for Slime { type Loot = u32; const DANGER: u32 = 1; fn drop_loot(&self) -> u32 { 5 } }
# fn main() { assert_eq!(total(&[Slime, Slime]), 11); println!("{Slime}"); }
```

## Rules that surprise people

- You can write `impl Trait for Type` only if one of the two is yours. If not, wrap the type.
- You can't have a general `impl<T: ...>` and another one for a special type.
- If two traits have the same method, write which one you want: `Named::name(&x)`.

## If you know another language

| There | In Rust |
|---|---|
| an interface extends another one | `trait Hero: Named` |
| extension methods in C# or Kotlin | your own trait for their type |
| templates with numbers in C++ | `const N: usize` |
| operator overloading | the traits in `std::ops` |
