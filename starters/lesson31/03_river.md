---
skill: Reading line by line | A `BufReader` keeps only one line in memory.
uses: cellar.rs
golden: with .enumerate
---
# Line by Line

> You want to know if there is a dragon in the river. So you drink the whole river. This is not a good plan.

`read_to_string` reads everything at once. This is a bad idea for a log with 50 GB, or for data that never ends. Read it **line by line**:

```rust
use std::io::{BufRead, BufReader};

let river = "fish\nfrog\nfish".as_bytes();
let mut fish = 0;
for line in BufReader::new(river).lines() {
    if line.unwrap() == "fish" {
        fish += 1;
    }
}
println!("{fish}");
```

- A `BufReader` reads a few kilobytes at a time and gives you one line after the other. Only one line has to fit into the memory.
- Each line is a `Result`, because reading can fail at any time.
- If you have found what you want, you can stop. Then Rust doesn't read the rest.

`impl Read` accepts a file, a network connection, or a text as bytes. So your function is easy to test.

## Task

1. `first_dragon` returns the number of the first line with "dragon" in it, counted from 1. The river in the test never ends, so stop at the first dragon.
2. `count_dragons` returns how many lines have "dragon" in them. If reading fails, return the error.

## Checks

```checks
use cellar::River;

fn ducks(before: usize) -> impl Iterator<Item = io::Result<String>> {
    let dragons = std::iter::repeat_with(|| Ok("a dragon!".to_string()));
    (1..=before).map(|n| Ok(format!("duck number {n}"))).chain(dragons)
}

short_rivers
    first_dragon("a duck\na dragon\na dog".as_bytes()).unwrap() == Some(2)
    first_dragon("only ducks".as_bytes()).unwrap() == None
    first_dragon("".as_bytes()).unwrap() == None

a_river_without_an_end
    first_dragon(River::new(ducks(3))).unwrap() == Some(4)
    first_dragon(River::new(ducks(2000))).unwrap() == Some(2001)

counting
    count_dragons("dragon\nduck\ntwo dragons".as_bytes()).unwrap() == 2
    count_dragons(River::new(ducks(10).take(25))).unwrap() == 15

reading_can_fail
    let broken = || River::new([Ok("dragon".to_string()), Err(io::Error::other("the dam broke"))]);
    count_dragons(broken()).is_err()
    first_dragon(broken()).unwrap() == Some(1)
```

## Hints

- `for (n, line) in BufReader::new(river).lines().enumerate() { ... }`
- In the loop: `if line?.contains("dragon") { return Ok(Some(n + 1)); }`
- In `count_dragons`, `line?` returns the error for you.

## Solution

```diff
 mod cellar;

-use std::io::{self, Read};
+use std::io::{self, BufRead, BufReader, Read};

-fn first_dragon(mut river: impl Read) -> io::Result<Option<usize>> {
-    let mut all = String::new();
-    river.read_to_string(&mut all)?;
-    Ok(all.lines().position(|line| line.contains("dragon")).map(|n| n + 1))
+fn first_dragon(river: impl Read) -> io::Result<Option<usize>> {
+    for (n, line) in BufReader::new(river).lines().enumerate() {
+        if line?.contains("dragon") {
+            return Ok(Some(n + 1));
+        }
+    }
+    Ok(None)
@@
 fn count_dragons(river: impl Read) -> io::Result<usize> {
-    todo!()
+    let mut count = 0;
+    for line in BufReader::new(river).lines() {
+        if line?.contains("dragon") {
+            count += 1;
+        }
+    }
+    Ok(count)
```

## Quiz

A log file has 50 GB, your PC has 16 GB of memory. How do you count the errors in it?

- [ ] buy more memory
- [ ] `fs::read_to_string`, because it is fast
- [x] line by line with a `BufReader`
- [ ] split the file first

It only keeps one line and a few kilobytes in memory. So the size of the file isn't important.
