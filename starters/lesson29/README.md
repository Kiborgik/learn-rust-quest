# 29 · The Abyss

Cheat sheet for `unsafe` and C. Most people write very little `unsafe`. But many libraries use it, so you should be able to read it.

## What `unsafe` allows

1. read through a raw pointer, `*const T` or `*mut T`
2. call an `unsafe fn`
3. use a `static mut`
4. write an `unsafe impl`
5. read a field of a `union`

Nothing else changes. The borrow checker and the types still work.

## Rules for good code

- Keep the block small, and put it into a **safe** function that nobody can use in a wrong way.
- An `unsafe fn` says under `# Safety` what the caller has to promise.
- Above every block, write `// SAFETY:` and why it is correct.
- `cargo +nightly miri test` runs your tests and finds many mistakes.

## Talking to C

| You want | Write |
|---|---|
| to call a C function | `unsafe extern "C" { fn abs(x: c_int) -> c_int; }` |
| to pass a text to C | `let c = CString::new(text)?; f(c.as_ptr())`, and keep `c` alive |
| to read a text from C | `unsafe { CStr::from_ptr(p) }.to_str()?` |
| to print a text from C | `unsafe { CStr::from_ptr(p) }.display()` |
| a pointer to a value | `&raw const x`, `&raw mut x` |
| a fixed text | `c"text".as_ptr()` |
| to be called by C | `extern "C" fn`. It must not panic |
| to be found by C | `#[unsafe(no_mangle)] pub extern "C" fn` |
| to take a pointer from C | `pub unsafe extern "C" fn`, with a `# Safety` section |
| to share a struct | `#[repr(C)]` |
| to check for null | `unsafe { p.as_mut() }` gives an `Option<&mut T>` |

If you have your own C code, look at the crates `cc` and `bindgen`. With `cbindgen` you make a C header for your Rust code.

## Instead of `static mut`

Use `AtomicU32` for numbers, `Mutex` for other types, and `LazyLock` for a value that a function has to make.
