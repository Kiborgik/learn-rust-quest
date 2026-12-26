---
skill: Any and upcasting | With `Any`, you can ask a `dyn` value for its real type.
---
# Behind the Mask

> There is a party, and all guests wear masks. One of them is a dragon. You want to find out who it is.

With a `&dyn Guest` you can only call the methods of `Guest`. But if `Guest` has a supertrait, you can also use the value as that trait. This is called **upcasting**:

```rust
use std::any::Any;

trait Named {
    fn name(&self) -> String;
}

trait Pet: Named + Any {}

struct Cat;

impl Named for Cat {
    fn name(&self) -> String {
        "Tom".to_string()
    }
}

impl Pet for Cat {}

fn sign(who: &dyn Named) -> String {
    format!("Beware of {}", who.name())
}

let pet: Box<dyn Pet> = Box::new(Cat);
println!("{}", sign(pet.as_ref()));

let any: &dyn Any = pet.as_ref();
println!("{}", any.downcast_ref::<Cat>().is_some());
```

`as_ref` gives you a reference to the pet inside of the box.

`Any` knows the real type of a value. So you can ask for it:

| You ask | You get |
|---|---|
| `any.is::<Cat>()` | `true` or `false` |
| `any.downcast_ref::<Cat>()` | an `Option<&Cat>` |

Don't use `Any` too often. Most of the time, an `enum` or one more method in the trait is better. But it is useful for errors: `downcast_ref` of `anyhow` works in the same way.

## Task

1. `listen` gives every guest to `record`. But `record` needs a `Voice`. Make sure that every `Guest` has one.
2. `find_dragon` returns the first guest that is a `Dragon`.

## Checks

```checks
fn ball() -> Vec<Box<dyn Guest>> {
    vec![Box::new(Knight), Box::new(Dragon { gold: 900 }), Box::new(Knight)]
}

everybody_speaks
    let answers = listen(&ball());
    answers.len() == 3
    answers[0] == answers[2]
    answers[1].contains("900")

finds_the_dragon
    find_dragon(&ball()).map(|dragon| dragon.gold) == Some(900)

no_dragon_there
    let knights: Vec<Box<dyn Guest>> = vec![Box::new(Knight)];
    find_dragon(&knights).is_none()
```

## Hints

- `trait Guest: Voice + Any {`. Now every guest has a voice, and you can ask for its real type.
- `record` wants the guest, not the box around it: `record(guest.as_ref())`
- `guests.iter().find_map(|guest| { let any: &dyn Any = guest.as_ref(); any.downcast_ref() })`

## Solution

```diff
     fn speak(&self) -> String;
 }

-trait Guest {
+trait Guest: Voice + Any {
@@
 fn listen(guests: &[Box<dyn Guest>]) -> Vec<String> {
-    guests.iter().map(|guest| record(guest)).collect()
+    guests.iter().map(|guest| record(guest.as_ref())).collect()
@@
 fn find_dragon(guests: &[Box<dyn Guest>]) -> Option<&Dragon> {
-    todo!()
+    guests.iter().find_map(|guest| {
+        let any: &dyn Any = guest.as_ref();
+        any.downcast_ref()
+    })
```

## Quiz

What happens with `let any: &dyn Any = &boxed;`, if `boxed` is a `Box<dyn Guest>`?

- [ ] it doesn't compile
- [x] it compiles, but `any` is the box, not the guest inside
- [ ] the guest is copied
- [ ] it panics

A `Box` is also a type, so it can be an `Any`, too. Then `downcast_ref::<Dragon>()` gives `None`. With `boxed.as_ref()` you get the guest inside.
