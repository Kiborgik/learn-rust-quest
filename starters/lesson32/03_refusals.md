---
skill: Testing for errors | Check which error comes, not only that one comes.
uses: mimics.rs
---
# It Should Say No

> You have 20 gold in your account. "Fifty gold, please," you say. The chest smiles and gives you fifty. This can't be right.

Most people only test what should work. Also test what should **fail**. Errors are normal values, so you can compare them:

```rust
fn room(number: u32) -> Result<&'static str, String> {
    match number {
        1..=9 => Ok("welcome"),
        _ => Err(format!("no room {number}")),
    }
}

assert_eq!(room(3), Ok("welcome"));
assert_eq!(room(12), Err("no room 12".to_string()));
assert!(room(0).is_err());
```

Sometimes you can't compare the error, or you don't need the exact value. Then use `assert_matches!` with a pattern. If it fails, it shows you the value:

```rust
use std::assert_matches;

assert_matches!("many".parse::<u32>(), Err(_));
assert_matches!("12".parse::<u32>(), Ok(n) if n > 9);
```

If a function should panic, write `#[should_panic]` above the test:

```rust
#[cfg(test)]
mod tests {
    #[test]
    #[should_panic(expected = "divide by zero")]
    fn nobody_divides_by_zero() {
        let zero = std::hint::black_box(0);
        let _ = 7 / zero;
    }
}
# fn main() {}
```

## Task

`withdraw` takes gold from an account and returns the rest. If there isn't enough gold, the error is "30 gold short". If the amount is 0, the error is "nothing to take". You can also take all the gold.

There are five mimics. Some of them return a wrong message, so test the messages, too.

## Checks

```checks
use mimics::is_caught;

type Answer = Result<u32, String>;

fn never_all(balance: u32, amount: u32) -> Answer {
    if amount == balance { Err("no".into()) } else { withdraw(balance, amount) }
}

fn nothing_is_fine(balance: u32, amount: u32) -> Answer {
    if amount == 0 { Ok(balance) } else { withdraw(balance, amount) }
}

fn always_says(balance: u32, amount: u32, words: &str) -> Answer {
    withdraw(balance, amount).map_err(|_| words.to_string())
}

the_real_one_passes
    !is_caught(|| examine(withdraw))

catches_the_one_that_never_returns_an_error
    is_caught(|| examine(|balance, amount| Ok(balance.saturating_sub(amount))))

catches_the_one_that_does_not_let_you_take_all
    is_caught(|| examine(never_all))

catches_the_one_that_allows_zero
    is_caught(|| examine(nothing_is_fine))

catches_the_one_with_a_bad_message
    is_caught(|| examine(|balance, amount| always_says(balance, amount, "no")))

catches_the_one_with_a_wrong_number
    is_caught(|| examine(|balance, amount| always_says(balance, amount, "1 gold short")))
```

## Hints

- Test three cases: more gold than there is, 0 gold, and all the gold.
- `assert_eq!(withdraw(50, 50), Ok(0));`
- `assert_eq!(withdraw(20, 50), Err("30 gold short".to_string()));` checks the error **and** its text.

## Solution

```diff
 fn examine(withdraw: fn(u32, u32) -> Result<u32, String>) {
     assert_eq!(withdraw(50, 20), Ok(30));
+    assert_eq!(withdraw(50, 50), Ok(0));
+    assert_eq!(withdraw(50, 0), Err("nothing to take".to_string()));
+    assert_eq!(withdraw(20, 50), Err("30 gold short".to_string()));
```

## Quiz

Why check the text of the error, and not just `is_err()`?

- [ ] `is_err()` is slower
- [x] it could be another error, with a different reason
- [ ] an `Err` always needs a text
- [ ] you shouldn't, because texts change

A function that always fails would pass a test with `is_err()`. If your error is an `enum`, compare the variant.
