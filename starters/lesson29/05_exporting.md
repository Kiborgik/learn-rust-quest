---
skill: Exporting to C | `#[repr(C)]` keeps the fields in the order you wrote.
---
# Functions for Other Languages

> Now it is the other way round. Programs in other languages want to call your Rust code.

C, Python, C# and nearly every other language can call a function like this:

```rust
#[repr(C)]
pub struct Point {
    x: i32,
    y: i32,
}

/// # Safety
/// `point` must be null or point to a valid `Point`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn point_flip(point: *mut Point) -> bool {
    // SAFETY: the caller promised that the pointer is null or valid.
    let Some(point) = (unsafe { point.as_mut() }) else {
        return false;
    };
    std::mem::swap(&mut point.x, &mut point.y);
    true
}
# fn main() { let mut p = Point { x: 1, y: 2 }; assert!(unsafe { point_flip(&mut p) } && p.x == 2); }
```

- `no_mangle` keeps the name of the function, so that other programs can find it. It is `unsafe`, because two functions must not have the same name, and Rust can't check this.
- With `#[repr(C)]`, the fields are in memory like in C. Without it, Rust can change their order to save space.
- The function uses a pointer from outside, so it is an `unsafe fn` with a contract. A pointer can be **null**, and `as_mut` turns this into a `None`.
- `c"text"` is a text that already has the 0 byte at the end. It lives until the program ends.

## Task

1. The attributes use the old style. Fix them.
2. The fields of `Hero` should be in memory like in C.
3. `hero_heal` adds `amount` to the hp, but never goes above `MAX_HP`. Then it returns `true`. If the pointer is null, it returns `false`.
4. `hero_title` returns "novice" below level 10, "veteran" below level 50, and "legend" for all higher levels.

## Checks

```checks
use std::ffi::CStr;
use std::mem::offset_of;

c_layout
    offset_of!(Hero, id) == 0
    offset_of!(Hero, level) == 4
    offset_of!(Hero, hp) == 8
    size_of::<Hero>() == 12

healing
    let heal = |hero: *mut Hero, amount| unsafe { hero_heal(hero, amount) };
    let mut h = Hero { id: 1, level: 12, hp: 40 };
    heal(&mut h, 30)
    h.hp == 70
    heal(&mut h, 500)
    h.hp == MAX_HP
    !heal(std::ptr::null_mut(), 10)

titles
    let title = |level| unsafe { CStr::from_ptr(hero_title(level)) }.to_str().unwrap();
    title(1) == "novice"
    title(10) == "veteran"
    title(49) == "veteran"
    title(50) == "legend"
```

## Hints

- `#[unsafe(no_mangle)]`, twice, and `#[repr(C)]` above `Hero`.
- `hero.hp = hero.hp.saturating_add(amount).min(MAX_HP);`
- `match level { 0..10 => c"novice", 10..50 => c"veteran", _ => c"legend" }.as_ptr()`

## Solution

```diff
+#[repr(C)]
 #[derive(Debug, Clone, Copy, PartialEq)]
@@
 pub struct Hero {
     pub id: u32,
     pub level: u8,
     pub hp: u32,
 }

-#[no_mangle]
+/// # Safety
+/// `hero` must be null or point to a valid `Hero`.
+#[unsafe(no_mangle)]
 pub unsafe extern "C" fn hero_heal(hero: *mut Hero, amount: u32) -> bool {
-    todo!()
+    // SAFETY: the caller promised that the pointer is null or valid.
+    let Some(hero) = (unsafe { hero.as_mut() }) else {
+        return false;
+    };
+    hero.hp = hero.hp.saturating_add(amount).min(MAX_HP);
+    true
 }

-#[no_mangle]
+#[unsafe(no_mangle)]
 pub extern "C" fn hero_title(level: u8) -> *const c_char {
-    todo!()
+    let title = match level {
+        0..10 => c"novice",
+        10..50 => c"veteran",
+        _ => c"legend",
+    };
+    title.as_ptr()
```

## Quiz

C reads your struct, too. Why does it need `#[repr(C)]`?

- [ ] so that it is `Copy`
- [x] Rust may change the order of the fields, and C expects them as written
- [ ] C can't read numbers from Rust
- [ ] it's faster

Rust can change the order to save space. Then C looks for the hp at the wrong place and gets a wrong number.
