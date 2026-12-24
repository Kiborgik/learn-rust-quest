# 11 · The Clockwork Tower

Cheat sheet for `Box`, `Rc`, `RefCell` and `Weak`.

| You need | Use |
|---|---|
| a value on the heap, a type that contains itself, a `dyn Trait` | `Box<T>` |
| several owners | `Rc<T>` |
| several owners in several threads | `Arc<T>`, next region |
| to change a small value through `&self` | `Cell<T>` |
| to change anything through `&self` | `RefCell<T>` |
| several owners who all change it | `Rc<RefCell<T>>` |
| to point at something without owning it | `Weak<T>` |
| a value that is set only once | `OnceCell<T>` |
| a value that is made when you first need it | `LazyCell<T>`, or `LazyLock<T>` in a `static` |

```rust
use std::cell::RefCell;
use std::rc::Rc;

let chest = Rc::new(RefCell::new(vec!["sword"]));
let friend = Rc::clone(&chest);
friend.borrow_mut().push("shield");
println!("{} items, {} owners", chest.borrow().len(), Rc::strong_count(&chest));

let link = Rc::downgrade(&chest);
drop(chest);
drop(friend);
println!("{}", link.upgrade().is_none());
```

- `Rc::clone` doesn't copy the value. It only counts one more owner.
- A `RefCell` checks the borrow rules **while the program runs**. If you break them, it panics.
- Two `Rc`s that own each other are never freed. Make one direction `Weak`.

## Deref and Drop

- With `Deref`, a wrapper works like the value inside: `wrapper.len()`.
- `Drop` runs when a value goes away. Local variables go in **reverse** order. With `drop(x)` you drop a value earlier.
- `let _ = make();` is dropped at once. `let _guard = make();` lives until the `}`.
- A `DropGuard` runs a closure at the end, also if there is a panic:

```rust
use std::mem::DropGuard;

let _lamp = DropGuard::new("lamp", |name| println!("{name} off"));
println!("reading");
```

## If you know another language

| C++ | Rust |
|---|---|
| `unique_ptr` | `Box` |
| `shared_ptr` | `Rc`, `Arc` |
| `weak_ptr` | `Weak` |
| destructor | `Drop` |

In Java or Python, nearly every value works like an `Rc<RefCell<T>>`. In Rust you only use it where you need it. If you need it everywhere, try to keep the data in one `Vec` and use indexes.
