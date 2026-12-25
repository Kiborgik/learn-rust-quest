# 32 · The Mimic Vault

Cheat sheet for good tests, and for finding bugs.

```rust
fn double(n: i32) -> i32 {
    n * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_positive_and_negative() {
        for (n, expected) in [(4, 8), (0, 0), (-3, -6)] {
            assert_eq!(double(n), expected, "double({n})");
        }
    }

    #[test]
    #[should_panic]
    fn too_big() {
        double(i32::MAX);
    }
}
# fn main() {}
```

| Check | It passes if |
|---|---|
| `assert!(x)` | `x` is true |
| `assert_eq!(a, b)`, `assert_ne!(a, b)` | they are equal, or not |
| `std::assert_matches!(x, Err(_))` | `x` matches this pattern |
| `#[should_panic(expected = "...")]` | it panics with this text |

| Command | Does |
|---|---|
| `cargo test` | runs all tests |
| `cargo test double` | only those with "double" in the name |
| `cargo test -- --no-capture` | shows what they print |
| `RUST_BACKTRACE=1 cargo test` | shows which functions were called before a panic. In PowerShell: `$env:RUST_BACKTRACE=1; cargo test` |

## Where many bugs are

- at 0, at 1, at the maximum
- on both sides of every limit
- in empty lists and empty text
- with the same value twice
- where two lists have different lengths
- where something should **fail**

## How to find a bug

1. Find a way to see the bug every time.
2. Make the input **smaller**, until you can't remove anything.
3. Think about what you expect. Then look at the value: `dbg!(value)`
4. Check a value in the middle of the program. If it is right, the bug comes after it.
5. Fix the bug, and keep the small example as a test.

Be careful with default values: `unwrap_or(0)` turns an error into a 0, and you don't see it.
