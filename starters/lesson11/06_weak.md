---
skill: Weak | A `Weak` points at a value and doesn't keep it alive.
---
# Weak Links

> Every room owns the tower, and the tower owns every room. So Rust can never delete them.

If two values own **each other** with `Rc`, both counters stay above 0. Rust never frees the memory. This is called a **memory leak**.

`Weak` points at a value without owning it:

```rust
use std::rc::Rc;

let strong = Rc::new(5);
let weak = Rc::downgrade(&strong);
println!("{:?}", weak.upgrade());
drop(strong);
println!("{:?}", weak.upgrade());
```

```output
Some(5)
None
```

`upgrade` checks if the value still exists. You get an `Rc`, or `None`.

A good rule for trees: the parent **owns** its children with `Rc`. A child only **knows** its parent, with `Weak`.

## Task

1. A room owns its parent. Change that to a `Weak`.
2. Fix `attach` to match.
3. `parent_name` returns the name of the parent, if there is one.

## Checks

```checks
parents
    let tower = Room::new("Tower");
    let attic = Room::new("Attic");
    attach(&tower, &attic);
    parent_name(&attic) == Some(String::from("Tower"))
    parent_name(&tower) == None

no_cycles
    let tower = Room::new("Tower");
    let attic = Room::new("Attic");
    attach(&tower, &attic);
    Rc::strong_count(&tower) == 1
    Rc::weak_count(&tower) == 1
    Rc::strong_count(&attic) == 2

orphaned
    let attic = Room::new("Attic");
    {
        let tower = Room::new("Tower");
        attach(&tower, &attic);
    }
    parent_name(&attic) == None
```

## Hints

- `parent: RefCell<Weak<Room>>`, and in `new`: `RefCell::new(Weak::new())`. An empty `Weak` never upgrades.
- `*child.parent.borrow_mut() = Rc::downgrade(parent);`
- `room.parent.borrow().upgrade().map(|parent| parent.name.clone())`

## Solution

```diff
 struct Room {
     name: String,
-    parent: RefCell<Option<Rc<Room>>>,
+    parent: RefCell<Weak<Room>>,
@@
     fn new(name: &str) -> Rc<Room> {
-        Rc::new(Room { name: name.to_string(), parent: RefCell::new(None), children: RefCell::new(Vec::new()) })
+        Rc::new(Room { name: name.to_string(), parent: RefCell::new(Weak::new()), children: RefCell::new(Vec::new()) })
@@
 fn attach(parent: &Rc<Room>, child: &Rc<Room>) {
-    *child.parent.borrow_mut() = Some(Rc::clone(parent));
+    *child.parent.borrow_mut() = Rc::downgrade(parent);
@@
 fn parent_name(room: &Rc<Room>) -> Option<String> {
-    todo!()
+    room.parent.borrow().upgrade().map(|parent| parent.name.clone())
```

## Quiz

All `Rc`s to a value are gone. What does `weak.upgrade()` give you?

- [ ] a pointer into freed memory
- [x] `None`
- [ ] nothing, it panics
- [ ] the last value

A `Weak` is no owner, so the value is deleted. `upgrade` sees this and gives you `None`.
