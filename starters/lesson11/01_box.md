---
skill: Box | A `Box` keeps its value on the heap, so types can contain themselves.
---
# The Box of Holding

> In the Clockwork Tower there is a box. In the box is another box, and in that one is one more.

`Box<T>` stores a value in a part of the memory that is called the **heap**. The box owns the value. The box itself is only a pointer, so it always has the same size.

You need it when a type contains **itself**:

```rust,compile_fail
enum List {
    Item(i32, List),
    End,
}
```

How big is a `List`? There is another `List` in it, and in that one there is another one. The size has no end, so the compiler says "infinite size". With a `Box` it works, because a pointer has a fixed size:

```rust
enum List {
    Item(i32, Box<List>),
    End,
}

fn sum(list: &List) -> i32 {
    match list {
        List::Item(n, rest) => n + sum(rest),
        List::End => 0,
    }
}

let list = List::Item(1, Box::new(List::Item(2, Box::new(List::End))));
println!("{}", sum(&list));
```

`rest` is a `&Box<List>`, but you can use it like a `&List`.

## Task

An `Expr` is a small formula, like (2 + 3) × 4.

1. Put the inner formulas into boxes.
2. `eval` works out the result.
3. `count_numbers` counts the `Num`s in a formula.

## Checks

```checks
evaluating
    eval(&example()) == 20
    eval(&Neg(Box::new(Num(7)))) == -7
    eval(&Num(42)) == 42

counting
    count_numbers(&example()) == 3
    count_numbers(&Neg(Box::new(Num(1)))) == 1
```

## Hints

- `Add(Box<Expr>, Box<Expr>)`, the same for `Mul`, and `Neg(Box<Expr>)`.
- `match e { Num(n) => *n, Add(a, b) => eval(a) + eval(b), ... }`
- `Num(_) => 1, Add(a, b) | Mul(a, b) => count_numbers(a) + count_numbers(b), Neg(x) => count_numbers(x)`

## Solution

```diff
 enum Expr {
     Num(i64),
-    Add(Expr, Expr),
-    Mul(Expr, Expr),
-    Neg(Expr),
+    Add(Box<Expr>, Box<Expr>),
+    Mul(Box<Expr>, Box<Expr>),
+    Neg(Box<Expr>),
@@
 fn eval(e: &Expr) -> i64 {
-    todo!()
+    match e {
+        Num(n) => *n,
+        Add(a, b) => eval(a) + eval(b),
+        Mul(a, b) => eval(a) * eval(b),
+        Neg(x) => -eval(x),
+    }
@@
 fn count_numbers(e: &Expr) -> usize {
-    todo!()
+    match e {
+        Num(_) => 1,
+        Add(a, b) | Mul(a, b) => count_numbers(a) + count_numbers(b),
+        Neg(x) => count_numbers(x),
+    }
```

## Quiz

How many bytes does a `Box<[u8; 1000]>` take in a variable, on a 64-bit PC?

- [ ] 1000
- [x] 8
- [ ] 1008
- [ ] 0

The variable is only a pointer, and that is 8 bytes. The 1000 bytes are on the heap.
