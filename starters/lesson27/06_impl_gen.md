---
skill: Impls by macro | One macro can write the same `impl` for many types.
---
# The Copying Spell

> You need the same `impl` for `i32`, for `i64`, for `u8` and so on. A macro can write all of them for you.

How does the standard library write `+` for all number types? With a macro:

```rust
trait Half {
    fn half(self) -> Self;
}

macro_rules! impl_half {
    ($($t:ty),* $(,)?) => {
        $(
            impl Half for $t {
                fn half(self) -> Self {
                    self / 2 as $t
                }
            }
        )*
    };
}

impl_half!(u8, i64, f64);

println!("{} {} {}", 9_u8.half(), 9_i64.half(), 9.0_f64.half());
```

The `$( ... )*` is around the **whole** `impl`, so you get one for each type. You can also use pairs: `$($t:ty => $label:literal),*`

First ask if a generic `impl<T: ...> Half for T` is enough. Use a macro if the code is a bit different for each type, like `2 as $t`.

## Task

1. `impl_zero!` takes one type. Change it, so that it takes a list. Then call it for `i32`, `i64`, `u8` and `f64`.
2. Write `impl_kind!` with pairs. An `i32` is an "integer", a `u8` a "byte", an `f64` a "float" and a `String` a "text".

## Checks

```checks
zeros
    i32::zero() == 0
    i64::zero() == 0
    u8::zero() == 0
    f64::zero() == 0.0
    0.0f64.is_zero()
    !7u8.is_zero()

kinds
    i32::kind() == "integer"
    u8::kind() == "byte"
    f64::kind() == "float"
    String::kind() == "text"
```

## Hints

- `($($t:ty),* $(,)?) => { $( impl Zero for $t { ... } )* };`
- `impl_kind!(i32 => "integer", u8 => "byte", f64 => "float", String => "text");`
- `($($t:ty => $label:literal),* $(,)?) => { $( impl Kind for $t { fn kind() -> &'static str { $label } } )* };`

## Solution

```diff
     fn kind() -> &'static str;
 }

 macro_rules! impl_zero {
-    ($t:ty) => {
-        impl Zero for $t {
-            fn zero() -> Self {
-                0 as $t
+    ($($t:ty),* $(,)?) => {
+        $(
+            impl Zero for $t {
+                fn zero() -> Self {
+                    0 as $t
+                }
+                fn is_zero(&self) -> bool {
+                    *self == Self::zero()
+                }
             }
-            fn is_zero(&self) -> bool {
-                *self == Self::zero()
+        )*
+    };
+}
+
+macro_rules! impl_kind {
+    ($($t:ty => $label:literal),* $(,)?) => {
+        $(
+            impl Kind for $t {
+                fn kind() -> &'static str {
+                    $label
+                }
             }
-        }
+        )*
@@
-impl_zero!(i32);
+impl_zero!(i32, i64, u8, f64);
+impl_kind!(i32 => "integer", u8 => "byte", f64 => "float", String => "text");
```

## Quiz

When is a macro better than `impl<T: Number> Zero for T`?

- [ ] always, macros are faster
- [x] when every type needs slightly different code
- [ ] never
- [ ] when the trait has no methods

A generic is one piece of code for all types. Use it if you can. A macro copies the code for each type.
