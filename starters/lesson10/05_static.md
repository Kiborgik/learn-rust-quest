---
skill: Static | `'static` values live until the program ends.
---
# Written in Stone

> Some texts are cut into stone. They are always there. All other texts are on paper.

`'static` is the longest lifetime: until the program ends. Text in quotes has it, because the text is a part of the program:

```rust
static GREETING: &str = "Welcome!";
const MOST_BOOKS: u32 = 3;

fn mood(books: u32) -> &'static str {
    if books > MOST_BOOKS { "greedy" } else { "modest" }
}

println!("{GREETING} You are {}.", mood(5));
```

A `static` has one place in memory. A `const` has no place of its own: Rust puts its value wherever you use it.

You will also see `T: 'static`. It means: this type has no reference that can go away. A `String` has no reference in it, so it is fine. Threads need this, in region 12.

Sometimes the compiler tells you to add `'static`. Most of the time it is better to **own** the value.

## Task

1. `rank_name` returns text in quotes. Write the right lifetime.
2. Create the `static` list `RANKS` with "Squire", "Knight" and "Paladin".
3. `remember` stores a reference in the vault, but the vault needs `'static`. Let it take the `String` itself.

## Checks

```checks
ranks
    rank_name(0) == "Squire"
    rank_name(2) == "Paladin"
    rank_name(9) == "Legend"
    RANKS.len() == 3

vault
    let mut vault = Vault::new();
    let memory = String::from("first quest");
    remember(&mut vault, memory);
    remember(&mut vault, String::from("first boss"));
    vault.items == vec!["first quest", "first boss"]
```

## Hints

- `fn rank_name(level: usize) -> &'static str`
- `static RANKS: [&str; 3] = ["Squire", "Knight", "Paladin"];`
- `fn remember(vault: &mut Vault<String>, memory: String)`

## Solution

```diff
-fn rank_name(level: usize) -> &str {
+static RANKS: [&str; 3] = ["Squire", "Knight", "Paladin"];
+
+fn rank_name(level: usize) -> &'static str {
@@
     fn store(&mut self, item: T) {
         self.items.push(item);
     }
 }

-fn remember(vault: &mut Vault<&String>, memory: &String) {
+fn remember(vault: &mut Vault<String>, memory: String) {
```

## Quiz

Does a `String` pass the test `T: 'static`?

- [ ] no, it is deleted at some point
- [x] yes, it borrows nothing
- [ ] only text in quotes passes
- [ ] only inside a `static`

A `String` owns its text. It has no reference to something that can go away.
