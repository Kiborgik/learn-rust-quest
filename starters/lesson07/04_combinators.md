---
skill: Combinators | `map`, `and_then` and `ok_or` replace most `match`es.
ban: match, if let
golden: with .ok_or
---
# Shifting Shapes

> A `match` needs many lines. The wizard of the fortress needs only one.

Small methods can replace most `match`es. Many of them take a **closure**. That is a small function without a name: `|x| x * 2`.

| Method | With a value | Without |
|---|---|---|
| `map(f)` | changes the value | changes nothing |
| `map_err(f)` | changes nothing | changes the error |
| `and_then(f)` | runs the next step, which can fail | changes nothing |
| `unwrap_or(x)` | the value | `x` |
| `ok_or(e)` | `Some(v)` becomes `Ok(v)` | `None` becomes `Err(e)` |
| `ok()` | `Ok(v)` becomes `Some(v)` | `Err` becomes `None` |

```rust
let n = Some(3);
println!("{:?} {:?}", n.map(|x| x + 1), n.ok_or("missing"));
let price = "x".parse::<u32>().map_err(|_| "not a price");
println!("{price:?} {:?}", "7".parse::<u32>().ok());
```

A `bool` has `ok_or`, too: `(hp > 0).ok_or("you are dead")` is `Ok(())` if the condition is true, and the error if not.

## Task

Write **one** line for each function. No `match`, no `if`.

1. `doubled`: twice the amount of an item, `None` if you don't have it.
2. `require`: the same, but a missing item is the error "no bombs".
3. `parse_arrows`: the number, or the error "bad arrow count".
4. `quiver_size`: the number, but only if `checked` accepts it. It accepts 10, 20 and 30.
5. `count_or_zero`: the amount, or 0.
6. `enter`: "welcome" from level 5 on. For lower levels, the error "come back at level 5".

## Checks

```checks
doubling
    doubled("arrows") == Some(40)
    doubled("bombs") == None

requiring
    require("potions") == Ok(6)
    require("bombs") == Err(String::from("no bombs"))

parsing
    parse_arrows("12") == Ok(12)
    parse_arrows("x") == Err(String::from("bad arrow count"))

quivers
    quiver_size("20") == Some(20)
    quiver_size("25") == None
    quiver_size("abc") == None
    quiver_size("40") == None

counting
    count_or_zero("potions") == 3
    count_or_zero("bombs") == 0

at_the_door
    enter(5) == Ok("welcome")
    enter(4) == Err("come back at level 5")
```

## Hints

- `inventory().get(item).copied().map(|n| n * 2)`
- `doubled(item).ok_or(format!("no {item}"))`
- `text.parse::<u32>().map_err(|_| "bad arrow count".to_string())`
- `text.parse::<u32>().ok().and_then(checked)` and `inventory().get(item).copied().unwrap_or(0)`
- `(level >= 5).ok_or("come back at level 5").map(|()| "welcome")`

## Solution

```diff
 fn doubled(item: &str) -> Option<u32> {
-    inventory().get(item).copied() * 2
+    inventory().get(item).copied().map(|n| n * 2)
@@
 fn require(item: &str) -> Result<u32, String> {
-    todo!()
+    doubled(item).ok_or(format!("no {item}"))
@@
 fn parse_arrows(text: &str) -> Result<u32, String> {
-    todo!()
+    text.parse::<u32>().map_err(|_| "bad arrow count".to_string())
@@
 fn quiver_size(text: &str) -> Option<u32> {
     let checked = |n: u32| if n % 10 == 0 && n <= 30 && n > 0 { Some(n) } else { None };
-    todo!()
+    text.parse::<u32>().ok().and_then(checked)
@@
 fn count_or_zero(item: &str) -> u32 {
-    todo!()
+    inventory().get(item).copied().unwrap_or(0)
@@
 fn enter(level: u32) -> Result<&'static str, &'static str> {
-    todo!()
+    (level >= 5).ok_or("come back at level 5").map(|()| "welcome")
```

## Quiz

What is `Some(4).and_then(|x| if x > 5 { Some(x) } else { None })`?

- [ ] `Some(4)`
- [x] `None`
- [ ] `Some(None)`
- [ ] `false`

4 is not above 5, so the closure returns `None`, and that is the result. With `map` you would get `Some(None)`.
