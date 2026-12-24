# 9 · The River of Iterators

Cheat sheet for closures and iterator chains.

```rust
let bonus = 5;
let boosted = |x| x + bonus;
println!("{}", boosted(1));

let words = ["go", "far", "west"];
let long: Vec<String> = words
    .iter()
    .filter(|word| word.len() > 2)
    .map(|word| word.to_uppercase())
    .collect();
println!("{long:?}");
```

An iterator does nothing before you ask for a result at the end, for example with `collect` or `sum`.

## Closures

| Trait | The closure | Take it as |
|---|---|---|
| `Fn` | only reads what it captured | `f: impl Fn(u32) -> u32` |
| `FnMut` | changes it | `mut f: impl FnMut()` |
| `FnOnce` | uses it up, works once | `f: impl FnOnce()` |

`move` lets a closure own what it captured. You need it to return one from a function.

## Start

| You write | You get |
|---|---|
| `v.iter()` | `&T` |
| `v.iter_mut()` | `&mut T` |
| `v.into_iter()` | `T`, and `v` is used up |
| `v.array_windows()` | neighbors: `[a, b]`, then `[b, c]` |
| `v.chunks(3)` | pieces of up to three |
| `text.chars()`, `text.into_chars()` | characters, borrowed or yours |
| `std::iter::successors(Some(1), f)` | each item made from the one before |
| `std::iter::repeat_n(x, 3)` | the same item three times |

`Vec::from_fn(5, |i| i * i)` makes a list without an iterator.

## In between

| Step | Does |
|---|---|
| `map(f)` | changes every item |
| `filter(f)` | keeps some |
| `filter_map(f)` | both, with an `Option` |
| `flat_map(f)` | many small iterators become one |
| `enumerate()` | adds the position |
| `zip(other)` | makes pairs |
| `chain(other)` | one after the other |
| `take(n)`, `skip(n)`, `take_while(f)` | a part |
| `rev()` | backwards |
| `copied()` | `&T` to `T` |

## End

| End | Gives |
|---|---|
| `collect()` | a `Vec`, `String`, `HashMap`... Say which |
| `sum()`, `product()`, `count()` | a number |
| `min()`, `max()`, `max_by_key(f)` | an `Option` |
| `find(f)`, `position(f)` | an `Option` |
| `any(f)`, `all(f)` | a `bool` |
| `fold(start, f)` | anything you want |

## Change the list you have

```rust
let mut levels = vec![7, 1, 7, 30, 2];
levels.retain(|level| *level > 1);
let strong: Vec<i32> = levels.extract_if(.., |level| *level > 9).collect();
levels.sort_by_key(|level| 100 - level);
levels.dedup();
println!("{levels:?} {strong:?}");
```

| Method | Does |
|---|---|
| `retain(f)` | removes all items that don't match |
| `extract_if(.., f)` | removes all items that match, and returns them |
| `sort_by_key(f)` | sorts by whatever `f` returns |
| `dedup()` | removes an item if it is equal to the one before |
| `pop_if(f)` | removes the last item, if it matches |

Maps have `retain` and `extract_if`, too.

## If you know another language

- JavaScript makes a new array in every step. Rust runs all steps in one pass.
- It works like LINQ and Java streams, and it is as fast as a loop.
- `filter` after `iter()` gets a `&&T`. Write `copied()` before it, and it gets easier.
