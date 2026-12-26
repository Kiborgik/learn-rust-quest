---
skill: Methods | `&self` reads, `&mut self` changes, `self` uses the value up.
---
# Skills and Abilities

> You buy a potion. You only check if it is empty, and then the potion is gone. Something is wrong here.

A **method** is a function in an `impl` block. Its first parameter, `self`, says what the method does with the value:

```rust
struct Torch {
    fuel: u32,
}

impl Torch {
    fn is_lit(&self) -> bool {
        self.fuel > 0
    }

    fn burn(&mut self) {
        self.fuel -= 1;
    }

    fn into_ash(self) -> String {
        String::from("ash")
    }
}

let mut torch = Torch { fuel: 2 };
torch.burn();
println!("{} {}", torch.is_lit(), torch.into_ash());
```

| Parameter | The method... |
|---|---|
| `&self` | reads |
| `&mut self` | changes |
| `self` | takes the value. Afterwards it is gone |

You know these three ways from normal parameters. You write `torch.burn()`, and Rust adds the `&mut` for you.

## Task

1. `is_empty` and `drink` have the wrong `self`. `drink` takes one dose and returns `false` if there was none.
2. Add a method `label` that returns "Healing Potion [2]": the name and the doses.

## Checks

```checks
potion_lifecycle
    let mut p = Potion { name: String::from("Healing Potion"), doses: 2 };
    !p.is_empty()
    p.label() == "Healing Potion [2]"
    p.drink()
    p.label() == "Healing Potion [1]"
    p.drink()
    p.is_empty()
    !p.drink()
    p.pour_out() == "Healing Potion"
```

## Hints

- `is_empty(self)` takes the potion away from you. It only reads, so `&self` is enough.
- `drink` changes `self.doses`, so it needs `&mut self`.
- `fn label(&self) -> String { format!("{} [{}]", self.name, self.doses) }`

## Solution

```diff
 impl Potion {
-    fn is_empty(self) -> bool {
+    fn is_empty(&self) -> bool {
@@
-    fn drink(&self) -> bool {
+    fn drink(&mut self) -> bool {
@@ fn drink
         true
     }

+    fn label(&self) -> String {
+        format!("{} [{}]", self.name, self.doses)
+    }
+
```

## Quiz

A method is declared as `fn into_ash(self)`. What is left after `torch.into_ash()`?

- [ ] an empty `torch`
- [ ] a copy of `torch`
- [x] nothing, `torch` moved into the method
- [ ] a `torch` you can only read

With `self`, the method becomes the owner. This is useful for things that you can do only once.
