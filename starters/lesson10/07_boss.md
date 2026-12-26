---
skill: Zero-copy reading | A parser can point into the text and copy nothing.
fight: errors curses
ban: String, .to_string(), .to_owned(), .clone(), format!
---
# The Librarian Lich

> The Lich is a very old librarian. "I never copy a text," he says. "I only point to it. Can you do that, too?"

```art
                .-""""""-.
              .'          '.
             /   O      O   \
            :           `    :
            |                |
            :    .------.    :
             \  '        '  /
              '. \||||||/ .'
        _______ '-......-' _______
       /      /|          |\      \
      /______/ |  =     = | \______\
      |  ~ ~ | |  =     = | | ~ ~  |
      |______|/____________\|______|
```

Write a reader for old texts. It never copies text. Everything that it returns points into the original text. `String`, `.clone()` and `format!` are not allowed.

The first line of a scroll is its title. All others are its lines.

The types and functions are in the file. First add the lifetimes, because without them nothing compiles. Then write the functions. The HP bar counts both.

## Task

- `parse(text)` makes a `Scroll`. Empty text gives an empty title and no lines.
- `longest_line()` returns the longest line, the first one on a tie.
- `find(word)` returns the first line with that word. You can still use the result when the scroll **and** the word are gone.
- `tokens(text)` is an iterator over the words, without empty ones.
- `title_or(scroll, fallback)` returns the title, or the fallback if the title is empty.

## Checks

```checks
const CODEX: &str = "The Crab Codex\nFirst, be kind.\nSecond, be brave and bold.\nThird, rest.";

parsing
    let s = parse(CODEX);
    s.title == "The Crab Codex"
    s.lines == vec!["First, be kind.", "Second, be brave and bold.", "Third, rest."]
    let empty = parse("");
    empty.title == ""
    empty.lines.is_empty()

longest
    parse(CODEX).longest_line() == Some("Second, be brave and bold.")
    parse("Only a title").longest_line() == None

the_scroll_can_end_earlier
    let text = String::from(CODEX);
    let found;
    {
        let scroll = parse(&text);
        let word = String::from("rest");
        found = scroll.find(&word);
    }
    found == Some("Third, rest.")

the_words
    let words: Vec<&str> = tokens("  be   kind to  crabs ").collect();
    words == vec!["be", "kind", "to", "crabs"]
    tokens("be kind\nto crabs").count() == 4
    tokens("").count() == 0
    tokens("one").collect::<Vec<_>>() == vec!["one"]

a_title_or_the_fallback
    let s = parse("\nno title here");
    title_or(&s, "Untitled") == "Untitled"
    title_or(&parse(CODEX), "Untitled") == "The Crab Codex"
```

## Hints

- `struct Scroll<'a> { title: &'a str, lines: Vec<&'a str> }`, `impl<'a> Scroll<'a>`, and the methods return `Option<&'a str>`. In `title_or`, write `'a` at `&Scroll<'a>`, at the fallback and at the result.
- `let mut lines = text.lines(); let title = lines.next().unwrap_or(""); Scroll { title, lines: lines.collect() }`
- If two lines are equal, `max_by_key` takes the last one. So go backwards: `self.lines.iter().rev().copied().max_by_key(|line| line.len())`
- In `next`: `let word = self.rest.split_whitespace().next()?; let end = self.rest.find(word)? + word.len(); self.rest = &self.rest[end..]; Some(word)`

## Solution

```diff
-struct Scroll {
-    title: &str,
-    lines: Vec<&str>,
+struct Scroll<'a> {
+    title: &'a str,
+    lines: Vec<&'a str>,
 }

-struct Tokens {
-    rest: &str,
+struct Tokens<'a> {
+    rest: &'a str,
 }

-fn parse(text: &str) -> Scroll {
-    todo!()
+fn parse(text: &str) -> Scroll<'_> {
+    let mut lines = text.lines();
+    let title = lines.next().unwrap_or("");
+    Scroll { title, lines: lines.collect() }
 }

-impl Scroll {
-    fn longest_line(&self) -> Option<&str> {
-        todo!()
+impl<'a> Scroll<'a> {
+    fn longest_line(&self) -> Option<&'a str> {
+        self.lines.iter().rev().copied().max_by_key(|line| line.len())
     }

-    fn find(&self, word: &str) -> Option<&str> {
-        todo!()
+    fn find(&self, word: &str) -> Option<&'a str> {
+        self.lines.iter().copied().find(|line| line.contains(word))
@@
-impl Iterator for Tokens {
-    type Item = &str;
+impl<'a> Iterator for Tokens<'a> {
+    type Item = &'a str;

-    fn next(&mut self) -> Option<&str> {
-        todo!()
+    fn next(&mut self) -> Option<&'a str> {
+        let word = self.rest.split_whitespace().next()?;
+        let end = self.rest.find(word)? + word.len();
+        self.rest = &self.rest[end..];
+        Some(word)
@@
-fn tokens(text: &str) -> Tokens {
-    todo!()
+fn tokens(text: &str) -> Tokens<'_> {
+    Tokens { rest: text }
 }

-fn title_or(scroll: &Scroll, fallback: &str) -> &str {
-    todo!()
+fn title_or<'a>(scroll: &Scroll<'a>, fallback: &'a str) -> &'a str {
+    if scroll.title.is_empty() { fallback } else { scroll.title }
```

## Quiz

Which sentence about lifetimes is true?

- [ ] `'a` makes a value live longer
- [ ] they are counted while the program runs
- [x] they describe what is already there, and only the compiler reads them
- [ ] every reference needs one in the code

The compiler uses lifetimes to check your code. In the finished program there are none, so they cost nothing.
