# 28 · The Tribunal

Cheat sheet for four testing tools.

```toml
[dev-dependencies]
rstest = "0.29"
proptest = "1"
insta = "1"
mockall = "0.15"
```

They are only for tests, and not part of your finished program.

| You want | Use | It looks like |
|---|---|---|
| to check one thing | `#[test]` | `assert_eq!(f(2), 4)` |
| the same test with many values | `rstest` | `#[case(99, Rank::Bronze)]` |
| a rule for **all** values | `proptest` | `fn p(x in 0..100_u32) { prop_assert!(...) }` |
| to check a long text | `insta` | `assert_snapshot!(text, @"...")` |
| to control the time, random numbers or the network | a trait and a fake | `Inn::new(FakeClock::default())` |
| to check which calls happened, and how often | `mockall` | `bank.expect_pay().times(1)` |

## Good habits

- Test the **limits**: 0, 1, empty, the maximum, and both sides of every limit.
- Good rules for `proptest`: if you do something and undo it, you get the old value. The sum stays the same. The result is in a range. Nothing panics.
- If you can't control something, take it as an argument.
- Only mock important calls. If you check every call, every small change breaks ten tests.
- Read a snapshot before you accept it.

## Useful commands

| Command | Does |
|---|---|
| `cargo test vault` | only tests with "vault" in their name |
| `cargo test -- --no-capture` | shows what they print |
| `cargo insta review` | shows you all changed snapshots (`cargo install cargo-insta`) |

## If you know another language

`rstest` is `parametrize` in pytest or `@ParameterizedTest` in JUnit. `proptest` is Hypothesis. `insta` is a Jest snapshot, and `mockall` is Mockito.
