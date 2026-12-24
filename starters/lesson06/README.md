# 6 · The Merchant's Bazaar

Cheat sheet for lists, maps, sets and text.

```rust
let mut v = vec![1, 2, 3];
v.push(4);
let last = v.pop();
let first = v[0];
let far = v.get(10);
println!("{last:?} {first} {far:?}");
```

`v[10]` and `v.remove(10)` panic. `v.get(10)` and `v.try_remove(10)` give `None`.

| You write | It does |
|---|---|
| `v.insert(0, x)`, `v.extend([4, 5])` | adds at a place, adds many |
| `v.push_mut(x)` | adds, and lends you the new item |
| `v.sort()`, `v.reverse()`, `v.swap(0, 2)` | changes the order |
| `v.get_disjoint_mut([0, 2])` | lends you two items at once, to change both |
| `v.truncate(3)`, `v.clear()` | keeps the first three, keeps nothing |

| Loop | `n` is | Afterwards |
|---|---|---|
| `for n in &v` | `&i32`, read | `v` is unchanged |
| `for n in &mut v` | `&mut i32`, write with `*n += 1` | `v` is changed |
| `for n in v` | `i32`, yours | `v` is gone |

## Which collection?

| You need | Take |
|---|---|
| a list | `Vec<T>` |
| look up by key, fast | `HashMap<K, V>` |
| look up by key, sorted | `BTreeMap<K, V>` |
| no duplicates | `HashSet<T>` |
| no duplicates, sorted | `BTreeSet<T>` |
| add and remove at both ends | `VecDeque<T>` |

## Maps

```rust
use std::collections::HashMap;

let mut stock: HashMap<String, u32> = HashMap::new();
stock.insert(String::from("apple"), 1);
*stock.entry(String::from("bread")).or_insert(0) += 1;
if let Some(count) = stock.get_mut("apple") {
    *count += 1;
}
println!("{:?} {:?}", stock.get("apple"), stock.get("pear"));
```

The order of a `HashMap` is random and changes on every run.

## Text

| You write | You get |
|---|---|
| `s.push_str("ab")`, `s.push('c')` | longer text |
| `s.len()` | bytes |
| `s.chars().count()` | characters |
| `s.chars().next()` | the first one, as an `Option` |
| `s.split_whitespace()`, `s.split(',')` | the parts |
| `parts.join(", ")` | one text again |
| `s.trim()` | no spaces at the ends |
| `s.split_once('=')` | the two parts, as an `Option` |
| `s.strip_prefix("Sir ")` | the rest, or `None` |
| `s.strip_circumfix('[', ']')` | what is inside the brackets, or `None` |
| `s.trim_prefix('+')` | the rest, or all of it |

There is no `s[0]`: a character can be 1 to 4 bytes long.

## Formatting

| You write | You get |
|---|---|
| `{:<8}` `{:>8}` `{:^8}` | left, right or centered, 8 wide |
| `{:.2}` | two digits after the dot |
| `{price:>8.2}` | both, with a name |
| `{:03}` | zeros in front |
| `{:#x}` `{:08b}` | hexadecimal, binary |

## If you know another language

- A `Vec` holds **one** type. For a mix, use an `enum`.
- An index that is out of range panics. It never reads somebody else's memory.
- You can't change a list while you hold a reference into it. Java throws a `ConcurrentModificationException` for this, C++ corrupts memory.
