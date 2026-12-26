---
skill: Shared and changeable | `Rc` gives many owners, `RefCell` lets them change the value.
---
# The Shared Workshop

> The whole tower uses one shelf. Everybody can put things on it and take things from it.

`Rc` gives you many owners. `RefCell` lets them change the value. Put one into the other:

```rust
use std::cell::RefCell;
use std::rc::Rc;

let chest = Rc::new(RefCell::new(Vec::new()));
let ferris = Rc::clone(&chest);
let corro = Rc::clone(&chest);
ferris.borrow_mut().push("sword");
corro.borrow_mut().push("shield");
println!("{:?}", chest.borrow());
```

There is only one chest, and it has three owners.

In Java or Python, every object works like this. In Rust, use it only if you need it. A normal `&mut` is simpler, and the compiler checks it.

## Task

1. The stash is the list of things on the shelf. Give `Hero` a stash that is shared **and** can change.
2. `deposit` puts an item on the shelf. `take` takes the last one off, if there is one.
3. `total_items` counts them.

## Checks

```checks
workshop
    let shared = Rc::new(RefCell::new(Vec::new()));
    let ferris = Hero::new("Ferris", &shared);
    let corro = Hero::new("Corro", &shared);
    ferris.deposit("gear");
    corro.deposit("spring");
    ferris.deposit("cog");
    total_items(&shared) == 3
    corro.take() == Some(String::from("cog"))
    ferris.take() == Some(String::from("spring"))
    total_items(&shared) == 1
    Rc::strong_count(&shared) == 3
    *shared.borrow() == vec![String::from("gear")]

empty_take
    let shared = Rc::new(RefCell::new(Vec::new()));
    let h = Hero::new("Lonely", &shared);
    h.take() == None
```

## Hints

- `stash: Rc<RefCell<Stash>>`
- `self.stash.borrow_mut().push(item.to_string());` and `self.stash.borrow_mut().pop()`
- `stash.borrow().len()`

## Solution

```diff
 struct Hero {
     name: String,
-    stash: Stash,
+    stash: Rc<RefCell<Stash>>,
@@
     fn deposit(&self, item: &str) {
-        todo!()
+        self.stash.borrow_mut().push(item.to_string());
@@
     fn take(&self) -> Option<String> {
-        todo!()
+        self.stash.borrow_mut().pop()
@@
 fn total_items(stash: &Rc<RefCell<Stash>>) -> usize {
-    todo!()
+    stash.borrow().len()
```

## Quiz

Several parts of your program own a list, and all of them add to it. One thread. What do you use?

- [ ] `Box<Cell<T>>`
- [ ] `Rc<T>`
- [x] `Rc<RefCell<T>>`
- [ ] `&mut Rc<T>`

`Rc` allows many owners. `RefCell` allows changes. Here you need both.
