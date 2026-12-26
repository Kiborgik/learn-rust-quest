---
skill: Panic | `panic!` is for bugs in your code, not for bad input.
---
# When All Is Lost

> You walk over an old bridge. If it breaks, you can't save it. But you can shout what happened, so that others know.

Sometimes an error means that the program has a **bug**. Then it should stop. For this, Rust has `panic!`. The program ends and prints your message.

```rust,should_panic
fn open_vault(code: u32) -> u32 {
    if code > 9999 {
        panic!("vault code {code} has too many digits");
    }
    code
}
# fn main() {
open_vault(12345);
# }
```

`unwrap()` on a `None` panics, too. `expect("...")` does the same, but with your own message.

Some functions never return. Their result type is `!`. People call it "never":

```rust,should_panic
fn give_up(why: &str) -> ! {
    panic!("I give up: {why}");
}

let gold: u32 = match "many".parse() {
    Ok(n) => n,
    Err(_) => give_up("that's no number"),
};
println!("{gold}");
```

`!` fits everywhere, also where Rust expects a number. So you can write `panic!` or `return` in such a place.

Don't use `panic!` for normal problems, for example if the user types a wrong letter. The next quest shows a better way.

`#[should_panic(expected = "...")]` above a test means: the test only passes if the code panics with this text.

## Task

1. `cross_bridge` lets everybody pass. Above 100 it should panic with a message that contains "bridge collapsed".
2. `secret_door` should say "no secret door" when it panics.
3. `alarm` only prints something. It should panic with "intruder at gate 7" and never return.

## Checks

```checks
light_heroes_cross
    cross_bridge(80) == "crossed"
    cross_bridge(100) == "crossed"

#[should_panic(expected = "bridge collapsed")]
heavy_heroes_fall
    cross_bridge(101);

door_found
    secret_door(3) == 42

#[should_panic(expected = "no secret door")]
no_door
    secret_door(1);

change
    toll(7, 5) == 3

#[should_panic(expected = "intruder at gate 7")]
intruders
    toll(7, 1);
```

## Hints

- `if weight > 100 { panic!("the bridge collapsed under {weight} kg"); }`
- `find_door(room).expect("no secret door here")`
- `fn alarm(gate: u32) -> ! { panic!("intruder at gate {gate}"); }`

## Solution

```diff
 fn cross_bridge(weight: u32) -> &'static str {
+    if weight > 100 {
+        panic!("the bridge collapsed under {weight} kg");
+    }
@@
 fn secret_door(room: u32) -> u32 {
-    find_door(room).unwrap()
+    find_door(room).expect("no secret door here")
 }

-fn alarm(gate: u32) {
-    println!("intruder at gate {gate}");
+fn alarm(gate: u32) -> ! {
+    panic!("intruder at gate {gate}");
```

## Quiz

Where does `panic!` fit best?

- [ ] the user typed letters into a number field
- [ ] a settings file is missing
- [x] a list that your own code just filled is empty
- [ ] the network is slow

Bad input, missing files and slow networks are normal, so your program has to handle them. But if your code just filled a list and the list is empty, that is a bug.
