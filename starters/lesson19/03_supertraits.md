---
skill: Supertraits | `trait Pet: Named` says that a pet has to be `Named`, too.
---
# One Trait Needs Another

> A champion needs a name **and** a title. Without both, nobody can be a champion.

A trait can need other traits. They are called **supertraits**:

```rust
use std::fmt::Display;

trait Named {
    fn name(&self) -> String;
}

trait Pet: Named + Display {
    fn call(&self) -> String {
        format!("{}! Here, {self}!", self.name())
    }
}
# struct Cat;
# impl Named for Cat { fn name(&self) -> String { "Tom".into() } }
# impl Display for Cat { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "kitty") } }
# impl Pet for Cat {}
# fn main() { println!("{}", Cat.call()); }
```

Every `Pet` has to be `Named` and `Display`, too. So `call` can use `self.name()` and `{self}`.

This is not inheritance. It is only a rule: a type can't be a `Pet` without `Named` and `Display`.

If two traits have a method with the same name, write which one you mean: `Named::name(&cat)`.

## Task

1. The default method `boast` uses `name()` and `{self}`. Add the two supertraits to `Champion`.
2. Now a `Knight` needs one more trait. It should print "Sir Ferris".

## Checks

```checks
boasting
    let k = Knight { name: "Ferris".into(), wins: 12 };
    k.to_string() == "Sir Ferris"
    k.boast() == "I am Ferris, Sir Ferris, with 12 victories!"
```

## Hints

- `trait Champion: Named + fmt::Display {`
- `impl fmt::Display for Knight { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "Sir {}", self.name) } }`

## Solution

```diff
     fn name(&self) -> String;
 }

-trait Champion {
+trait Champion: Named + fmt::Display {
@@
     fn name(&self) -> String {
         self.name.clone()
     }
 }

+impl fmt::Display for Knight {
+    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
+        write!(f, "Sir {}", self.name)
+    }
+}
+
```

## Quiz

Two traits both have a method `name`. How do you call the one from `Named`?

- [ ] `x.name()`, the first one wins
- [x] `Named::name(&x)`
- [ ] `x.Named::name()`
- [ ] you can't have both

A method is a normal function with `self` as its first argument. So you can always call it by its full name.
