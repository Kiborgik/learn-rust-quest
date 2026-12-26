---
skill: Memory leaks | Values that own each other are never freed.
fight: score 10 gears
---
# The Clockwork Titan

> You turn the machine off. But its ten gears don't stop.

```art
              .-----.
             /  o o  \
          ___\  ===  /___
         /    '--+--'    \
        /  (O)   |   (O)  \
       /    |   _|_   |    \
      (O)___|__( * )__|___(O)
       |       /   \       |
       |     (O)   (O)     |
      _|_     |     |     _|_
             _|_   _|_
```

The machine works. But when you drop it, Rust frees **nothing**. This is a memory leak. A program that runs for many days then needs more and more memory, until it crashes.

The test drops the Titan and counts the gears that still exist. This number is the HP bar.

There are three mistakes with `Rc` in this file. For every `Rc`, ask: does this gear really **own** the other one, or does it only know it?

## Task

All ten gears have to go away. But the Titan still has to work: the paths, the twins and the heart.

## Checks

```checks
the_machine_still_works
    let core = titan();
    let limbs = core.children.borrow();
    let pin = Rc::clone(&limbs[0].children.borrow()[0]);
    path_to_core(&pin) == ["pin", "left arm", "core"]
    twin_name(&limbs[0]) == Some("right arm")
    twin_name(&limbs[3]) == Some("left leg")
    twin_name(&core) == None
    tick(&limbs[4]) == 60
    tick(&core) == 0

the_fight
    let before = ALIVE.get();
    let core = titan();
    ALIVE.get() - before == 10
    drop(core);
    HP: ALIVE.get() - before
```

## Hints

- Start with `parent`. It is the same fix as in the last quest: `RefCell<Weak<Gear>>`, `Rc::downgrade` and `upgrade`.
- The twins own each other. They don't have to, because the core owns both. So `twin` can be a `Weak`, too.
- The heart owns a closure, and the closure owns the heart. Give the closure a `Weak`: `let me = Rc::downgrade(gear);`
- `Box::new(move || me.upgrade().map_or(0, |gear| gear.teeth * 2))`

## Solution

```diff
 use std::cell::{Cell, RefCell};
-use std::rc::Rc;
+use std::rc::{Rc, Weak};
@@
 struct Gear {
     name: &'static str,
     teeth: u32,
-    parent: RefCell<Option<Rc<Gear>>>,
-    twin: RefCell<Option<Rc<Gear>>>,
+    parent: RefCell<Weak<Gear>>,
+    twin: RefCell<Weak<Gear>>,
@@
     fn new(name: &'static str, teeth: u32) -> Rc<Gear> {
         ALIVE.set(ALIVE.get() + 1);
         Rc::new(Gear {
             name,
             teeth,
-            parent: RefCell::new(None),
-            twin: RefCell::new(None),
+            parent: RefCell::new(Weak::new()),
+            twin: RefCell::new(Weak::new()),
@@
 fn attach(parent: &Rc<Gear>, child: &Rc<Gear>) {
-    *child.parent.borrow_mut() = Some(Rc::clone(parent));
+    *child.parent.borrow_mut() = Rc::downgrade(parent);
@@
 fn pair(left: &Rc<Gear>, right: &Rc<Gear>) {
-    *left.twin.borrow_mut() = Some(Rc::clone(right));
-    *right.twin.borrow_mut() = Some(Rc::clone(left));
+    *left.twin.borrow_mut() = Rc::downgrade(right);
+    *right.twin.borrow_mut() = Rc::downgrade(left);
@@
 fn wind_up(gear: &Rc<Gear>) {
-    let me = Rc::clone(gear);
-    *gear.on_tick.borrow_mut() = Some(Box::new(move || me.teeth * 2));
+    let me = Rc::downgrade(gear);
+    *gear.on_tick.borrow_mut() = Some(Box::new(move || me.upgrade().map_or(0, |gear| gear.teeth * 2)));
@@
 fn path_to_core(gear: &Rc<Gear>) -> Vec<&'static str> {
     let mut names = vec![gear.name];
-    let mut next = gear.parent.borrow().clone();
+    let mut next = gear.parent.borrow().upgrade();
     while let Some(gear) = next {
         names.push(gear.name);
-        next = gear.parent.borrow().clone();
+        next = gear.parent.borrow().upgrade();
@@
 fn twin_name(gear: &Rc<Gear>) -> Option<&'static str> {
-    gear.twin.borrow().as_ref().map(|twin| twin.name)
+    gear.twin.borrow().upgrade().map(|twin| twin.name)
```

## Quiz

A program uses `Rc` everywhere, has no `unsafe`, and still eats more and more memory. How can that be?

- [ ] Rust never frees an `Rc`
- [x] some values own each other, so no counter ever reaches 0
- [ ] only `unsafe` code can leak
- [ ] the garbage collector is too slow

A memory leak is not unsafe, so Rust doesn't stop you. You have to avoid such circles yourself.

## Victory

You find this memory leak in many real programs: an object owns a function, and the function owns the object. Now you know what to look for.
