---
skill: Lifetime elision | With one reference going in, Rust writes the lifetime for you.
---
# When Rust Does It for You

> Most of the time, Rust writes the lifetimes for you. It uses two simple rules.

Why did you never write `'a` before? Because Rust adds it for you, with two rules. This is called **lifetime elision**:

1. If there is only **one** reference in the parameters, the result comes from it.
2. If there is a `&self`, the result comes from `self`.

```rust
struct Book {
    title: String,
}

impl Book {
    fn title(&self) -> &str {
        &self.title
    }
}

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

let book = Book { title: String::from("The Crab Codex") };
println!("{} {}", book.title(), first_word("be kind"));
```

In all other cases you have to write the lifetime. Rule 2 can also be **wrong** for your method. If a method returns its parameter, write it down:

```rust
struct Clerk;

impl Clerk {
    fn repeat<'w>(&self, word: &'w str) -> &'w str {
        word
    }
}

println!("{}", Clerk.repeat("shh"));
```

`self` can have a lifetime, too: `&'a self`.

## Task

Here are four functions. For which ones are the two rules right? Fix only the others.

- `motto` returns the motto.
- `echo` returns the request if the motto contains it, else the motto.
- `last_word` returns the last word.
- `which_has` returns the text that has the keyword in it. The keyword can go away earlier.

## Checks

```checks
library
    let lib = Library { motto: String::from("knowledge is power") };
    lib.motto() == "knowledge is power"
    lib.echo("power") == "power"
    lib.echo("gold") == "knowledge is power"

words
    last_word("the final page") == "page"
    which_has("cats", "dogs", "og") == "dogs"
    which_has("cats", "dogs", "zz") == ""

the_keyword_can_end_earlier
    let a = String::from("red dragon");
    let found;
    {
        let key = String::from("drag");
        found = which_has(&a, "blue", &key);
    }
    found == "red dragon"
```

## Hints

- `motto` and `last_word` are fine.
- `echo` can return both: `fn echo<'a>(&'a self, request: &'a str) -> &'a str`
- `fn which_has<'a>(a: &'a str, b: &'a str, keyword: &str) -> &'a str`

## Solution

```diff
     fn motto(&self) -> &str {
         &self.motto
     }

-    fn echo(&self, request: &str) -> &str {
+    fn echo<'a>(&'a self, request: &'a str) -> &'a str {
@@
 fn last_word(text: &str) -> &str {
     text.split_whitespace().last().unwrap_or("")
 }

-fn which_has(a: &str, b: &str, keyword: &str) -> &str {
+fn which_has<'a>(a: &'a str, b: &'a str, keyword: &str) -> &'a str {
```

## Quiz

Which one compiles without any `'a`?

- [ ] `fn f(a: &str, b: &str) -> &str`
- [ ] `fn f() -> &str`
- [x] `fn f(a: &str, n: u32) -> &str`
- [ ] `fn f(a: &str, b: &str, c: &str) -> &str`

There is only one reference, so the result can only come from `a`. The `u32` is not a reference.
