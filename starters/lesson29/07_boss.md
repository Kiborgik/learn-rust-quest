---
skill: MaybeUninit | Rust doesn't drop an empty cell. You have to know which are full.
fight: score 40 souls
---
# The Chained Demon

> A demon sits in the deepest room, in chains. "I count," it says. "If you forget to free a soul, it is mine. If you free one twice, I take yours."

```art
               /\                       /\
              /  \      _________      /  \
             /    \  .-'         '-.  /    \
             \     \/   \       /   \/     /
              \    |    (o)   (o)    |    /
               '.  |        ^        |  .'
                 '-|    \VVVVVVV/    |-'
          O=O=O=O==|     \AAAAA/     |==O=O=O=O
                   |                 |
                  /|   _         _   |\
          O=O=O==/ |  ( )_______( )  | \==O=O=O
                /  |___)         (___|  \
               /_________________________\
```

You build a cage with `N` cells. It doesn't use the heap. At the start, the cells are **empty**: there is no value in them. Such a cell is a `MaybeUninit<T>`:

```rust
use std::mem::MaybeUninit;

let mut cell = MaybeUninit::<String>::uninit();
cell.write("shadow".to_string());
// SAFETY: written one line above, and never read again.
let soul = unsafe { cell.assume_init_read() };
println!("{soul}");
```

Rust doesn't know if there is a value in a cell. So it doesn't read it, and it doesn't drop it. But **you** know it: the first `len` cells are full.

`assume_init_read` moves the value out of a cell. If you have a slice of full cells, `assume_init_ref` turns it into a normal `&[T]`. But if you read an empty cell, or take the same value out twice, it is undefined behavior.

## Task

1. `pop` takes the last value out and returns it.
2. `as_slice` returns all full cells as a slice.
3. If Rust drops the cage, all values that are still in it have to be dropped, too. Each one exactly once.

Every soul that you forget, free twice or mix up is one HP. Write a `// SAFETY:` line above each `unsafe`.

## Checks

```checks
use std::cell::RefCell;

thread_local! {
    static FREED: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

struct Soul(usize);

impl Soul {
    fn new() -> Soul {
        FREED.with_borrow_mut(|freed| {
            freed.push(0);
            Soul(freed.len() - 1)
        })
    }
}

impl Drop for Soul {
    fn drop(&mut self) {
        FREED.with_borrow_mut(|freed| freed[self.0] += 1);
    }
}

the_fight
    let mut wrong = 0;
    {
        let mut cage: Cage<Soul, 8> = Cage::new();
        let mut shadow = Vec::new();
        let mut dice: u32 = 3;
        for _ in 0..90 {
            dice = dice.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            if dice >> 16 & 7 < 5 {
                let soul = Soul::new();
                let number = soul.0;
                if cage.push(soul).is_ok() {
                    shadow.push(number);
                }
            } else if cage.pop().map(|soul| soul.0) != shadow.pop() {
                wrong += 1;
            }
        }
    }
    let freed = FREED.take();
    let kept = freed.iter().filter(|times| **times == 0).count();
    let twice = freed.iter().filter(|times| **times > 1).count();
    println!("{kept} souls were never set free. {twice} were freed more than once.");
    println!("{wrong} times, pop returned the wrong soul.");
    HP: kept + twice + wrong

push_and_pop
    let mut cage: Cage<String, 2> = Cage::new();
    cage.pop() == None
    cage.push("a".into()).unwrap();
    cage.push("b".into()).unwrap();
    cage.push("c".into()) == Err("c".to_string())
    (cage.pop().as_deref(), cage.pop().as_deref(), cage.len()) == (Some("b"), Some("a"), 0)

the_slice_has_only_real_items
    let mut cage: Cage<u32, 8> = Cage::new();
    cage.as_slice().is_empty()
    for number in [3, 1, 4, 1, 5] {
        cage.push(number).unwrap();
    }
    cage.as_slice() == [3, 1, 4, 1, 5]
    cage.pop();
    cage.as_slice() == [3, 1, 4, 1]
```

## Hints

- In `pop`, check for 0 first. Then make `len` smaller, and **then** read the cell. Now this cell counts as empty.
- `Some(unsafe { self.cells[self.len].assume_init_read() })`
- `unsafe { self.cells[..self.len].assume_init_ref() }`
- `impl<T, const N: usize> Drop for Cage<T, N> { fn drop(&mut self) { while self.pop().is_some() {} } }`

## Solution

```diff
     pub fn pop(&mut self) -> Option<T> {
-        None
+        if self.len == 0 {
+            return None;
+        }
+        self.len -= 1;
+        // SAFETY: this cell was full, and from now on it counts as empty.
+        Some(unsafe { self.cells[self.len].assume_init_read() })
@@
     pub fn as_slice(&self) -> &[T] {
-        &[]
+        // SAFETY: the first len cells are full.
+        unsafe { self.cells[..self.len].assume_init_ref() }
@@
+impl<T, const N: usize> Drop for Cage<T, N> {
+    fn drop(&mut self) {
+        while self.pop().is_some() {}
+    }
+}
+
 fn main() {
```

## Quiz

Why doesn't Rust drop the value in a `MaybeUninit<T>` by itself?

- [ ] it's a bug that nobody has fixed
- [x] it doesn't know if there is a value in it
- [ ] it is always empty
- [ ] arrays can't be dropped

If Rust dropped an empty cell, it would free memory that isn't yours. Only you know which cells are full, so you have to do it.
