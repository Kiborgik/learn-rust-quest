---
skill: Two lifetimes | Give the lifetime only to the input that the result comes from.
---
# Two Lifetimes

> You have a piece of paper with one word on it. With it you find a page in a book. Then you throw the paper away. The page is still there.

Two references can have two different lifetimes:

```rust
struct Search<'t, 'q> {
    text: &'t str,
    query: &'q str,
}

impl<'t, 'q> Search<'t, 'q> {
    fn first_line(&self) -> Option<&'t str> {
        self.text.lines().find(|line| line.contains(self.query))
    }
}

let text = String::from("be kind\nbe brave");
let hit = {
    let query = String::from("brave");
    Search { text: &text, query: &query }.first_line()
};
println!("{hit:?}");
```

`query` is gone, but you can still use the result. It comes only from `text`.

Always ask: **where does my result come from?** Write this lifetime at the result. If it gets too difficult, return a `String`.

## Task

1. Give `Finder` two lifetimes, so that you can use a result after the query is gone.
2. `highlight` returns a `String`. Every word that has the query in it gets brackets: "the [bold] crab".

## Checks

```checks
the_query_can_end_earlier
    let text = String::from("the bold crab sails the cold sea");
    let hit;
    {
        let query = String::from("old");
        let f = Finder { text: &text, query: &query };
        hit = f.find();
    }
    hit == Some("bold")

highlighting
    let text = String::from("the bold crab sails the cold sea");
    let f = Finder { text: &text, query: "old" };
    f.highlight() == "the [bold] crab sails the [cold] sea"
```

## Hints

- `struct Finder<'t, 'q> { text: &'t str, query: &'q str }`
- `impl<'t, 'q> Finder<'t, 'q> { fn find(&self) -> Option<&'t str> { ... } }`
- `self.text.split_whitespace().map(|w| if w.contains(self.query) { format!("[{w}]") } else { w.to_string() })`, then collect a `Vec` and `join(" ")`.

## Solution

```diff
-struct Finder<'a> {
-    text: &'a str,
-    query: &'a str,
+struct Finder<'t, 'q> {
+    text: &'t str,
+    query: &'q str,
 }

-impl<'a> Finder<'a> {
-    fn find(&self) -> Option<&'a str> {
+impl<'t, 'q> Finder<'t, 'q> {
+    fn find(&self) -> Option<&'t str> {
@@
     fn highlight(&self) -> String {
-        todo!()
+        let mark = |word: &str| if word.contains(self.query) { format!("[{word}]") } else { word.to_string() };
+        let words: Vec<String> = self.text.split_whitespace().map(mark).collect();
+        words.join(" ")
```

## Quiz

What may the body of `fn f<'a, 'b>(x: &'a str, y: &'b str) -> &'a str` return?

- [x] a part of `x`, or text in quotes
- [ ] a part of `y`
- [ ] whatever it likes, `x` or `y`
- [ ] nothing, this doesn't compile

The result has the lifetime `'a`, and only `x` has it, too. Text in quotes is `'static`, so it always fits.
