---
skill: Typestate | Put the state into the type, and wrong steps don't compile.
---
# The Locked Door

> In this house, you can't open a locked door, not even by mistake. The compiler stops you.

With a field `locked: bool` you need a check in every method. If you forget one, you have a bug. So put the state into the **type**:

```rust
use std::marker::PhantomData;

struct Cold;
struct Lit;

struct Oven<State> {
    bread: u32,
    state: PhantomData<State>,
}

impl Oven<Cold> {
    fn light(self) -> Oven<Lit> {
        Oven { bread: self.bread, state: PhantomData }
    }
}

impl Oven<Lit> {
    fn bake(&mut self) -> u32 {
        self.bread += 1;
        self.bread
    }
}

let oven = Oven::<Cold> { bread: 0, state: PhantomData };
let mut oven = oven.light();
println!("{}", oven.bake());
```

A cold oven **has no** method `bake`. You know `PhantomData` from region 19: with it, a struct can have a type that none of its fields use.

`light` takes `self`. So you can't use the cold oven anymore.

If a step can fail, return the old value in the error: `Err(self)`. Without this, the caller loses it.

## Task

1. After a wrong code, `unlock` returns a new door with another code. Return the same door, still locked.
2. Write the missing methods. An `Unlocked` door has `open` and `lock`. An `Open` door has `close`, and then it is `Unlocked` again. It also has `enter`: `enter("Ferris")` returns "Ferris walks in".

## Checks

```checks
walking_through
    let door = Door::new(1234).unlock(1234).ok().unwrap();
    let open = door.open();
    open.enter("Ferris") == "Ferris walks in"
    open.enter("Lumi") == "Lumi walks in"
    let locked: Door<Locked> = open.close().lock();
    locked.unlock(1234).is_ok()

wrong_code_keeps_the_door
    let door = Door::new(1234);
    let door = match door.unlock(1111) {
        Ok(_) => panic!("wrong code opened the door"),
        Err(still_locked) => still_locked,
    };
    assert!(door.unlock(1234).is_ok(), "the right code must still work");
```

## Hints

- `Err(self)`
- `impl Door<Unlocked> { pub fn open(self) -> Door<Open> { self.into_state() } ... }`
- `enter` takes `&self`, because the door stays open.

## Solution

```diff
     pub fn unlock(self, code: u32) -> Result<Door<Unlocked>, Door<Locked>> {
-        if code == self.code { Ok(self.into_state()) } else { Err(Door::new(0)) }
+        if code == self.code { Ok(self.into_state()) } else { Err(self) }
@@
-impl Door<Unlocked> {}
+impl Door<Unlocked> {
+    pub fn open(self) -> Door<Open> {
+        self.into_state()
+    }

-impl Door<Open> {}
+    pub fn lock(self) -> Door<Locked> {
+        self.into_state()
+    }
+}

+impl Door<Open> {
+    pub fn close(self) -> Door<Unlocked> {
+        self.into_state()
+    }
+
+    pub fn enter(&self, name: &str) -> String {
+        format!("{name} walks in")
+    }
+}
+
```

## Quiz

Why is this better than a field `locked: bool`?

- [ ] the code runs faster
- [x] a wrong step doesn't compile, so nobody can forget the check
- [ ] it needs less memory
- [ ] nothing

If the wrong code doesn't compile, this bug can't happen. You don't need a check for it, and no test.
