---
skill: Generics | `<T>` stands for a type that the caller chooses.
---
# One Spell, Many Targets

> You don't want to learn a new spell for every monster. With generics, one spell works for many types.

`<T>` stands for a type that you choose later. This is called a **generic** type:

```rust
struct Pair<T> {
    a: T,
    b: T,
}

impl<T> Pair<T> {
    fn swap(self) -> Pair<T> {
        Pair { a: self.b, b: self.a }
    }
}

impl Pair<f64> {
    fn sum(&self) -> f64 {
        self.a + self.b
    }
}

let words = Pair { a: "left", b: "right" }.swap();
println!("{} {} {}", words.a, words.b, Pair { a: 1.5, b: 2.0 }.sum());
```

`swap` works for every `T`. `sum` exists only for `Pair<f64>`.

At first, you can't do anything with a `T`. You have to say what the type can do:

```rust
fn bigger<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

println!("{} {}", bigger(3, 7), bigger('x', 'b'));
```

`PartialOrd` means "can be compared with `<` and `>`".

## Task

1. `largest` compares items and copies them. So `T` needs `PartialOrd` and `Copy`.
2. Change `Chest` to `Chest<T>`, so that it can hold any type.
3. Add `is_heavy`, only for `Chest<u32>`: true above 100.

## Checks

```checks
largest_of_all
    largest(&[3, 9, 2]) == 9
    largest(&[1.5, -2.0]) == 1.5
    largest(&['x', 'b', 'z']) == 'z'

chests_hold_anything
    Chest::new(String::from("gem")).open() == "gem"
    Chest::new(42u32).open() == 42
    Chest::new((1, 'a')).open() == (1, 'a')

heavy_chests
    Chest::new(500u32).is_heavy()
    !Chest::new(5u32).is_heavy()
```

## Hints

- `fn largest<T: PartialOrd + Copy>(items: &[T]) -> T`
- `struct Chest<T> { item: T }` and `impl<T> Chest<T> { ... }`
- `impl Chest<u32> { fn is_heavy(&self) -> bool { self.item > 100 } }`

## Solution

```diff
-fn largest<T>(items: &[T]) -> T {
+fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
@@
-struct Chest {
-    item: String,
+struct Chest<T> {
+    item: T,
 }

-impl Chest {
-    fn new(item: String) -> Self {
+impl<T> Chest<T> {
+    fn new(item: T) -> Self {
         Chest { item }
     }
-    fn open(self) -> String {
+    fn open(self) -> T {
@@
     }
 }

+impl Chest<u32> {
+    fn is_heavy(&self) -> bool {
+        self.item > 100
+    }
+}
+
```

## Quiz

`largest` is called with numbers and with characters. What does the compiler do?

- [ ] it checks the type on every call, while the program runs
- [x] it makes two copies of the function, one for each type
- [ ] it turns both into text first
- [ ] it puts every value into a box

So generic code is as fast as code for one type. But the program gets bigger, and the build takes longer.
