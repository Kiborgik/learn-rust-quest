---
skill: Buffered writing | A `BufWriter` writes big pieces. `flush` shows you the errors.
uses: cellar.rs
---
# Fewer Trips to the Disk

> The clerk writes one letter and carries the page to the shelf. Then he takes it back and writes the next letter. This is very slow.

Each `write` to a file is a call to the operating system, and this is slow. A `BufWriter` collects your text and writes it in big pieces:

```rust
use std::io::{BufWriter, Write};

let mut page = Vec::new();
{
    let mut quill = BufWriter::new(&mut page);
    for n in 1..=3 {
        write!(quill, "{n} ").unwrap();
    }
    quill.flush().unwrap();
}
println!("{}", String::from_utf8(page).unwrap());
```

At the end, `flush` writes the rest. Rust also does this when it drops the writer. But if it fails **then**, you don't see the error.

If you want to add text at the **end** of a file, open it with options:

```rust,no_run
use std::fs::OpenOptions;

let diary = OpenOptions::new().append(true).create(true).open("diary.txt");
```

## Task

1. `write_labels` writes 30,000 times for 10,000 barrels. Change it to 50 times or less. If the paper is full, return the error.
2. `add_line` replaces the whole file. It should add one line at the end. If there is no file, it should make one.

## Checks

```checks
use cellar::{Paper, Room};
use std::fs;

the_labels_are_right
    let mut paper = Paper::with_room_for(1000);
    write_labels(&mut paper, 3).unwrap();
    paper.text == b"barrel 1\nbarrel 2\nbarrel 3\n"

fifty_writes_or_less
    let mut paper = Paper::with_room_for(1_000_000);
    write_labels(&mut paper, 10_000).unwrap();
    println!("{} trips. 50 are allowed.", paper.trips);
    paper.text.ends_with(b"barrel 10000\n")
    paper.trips <= 50

a_full_paper_is_an_error
    let mut paper = Paper::with_room_for(20);
    write_labels(&mut paper, 5).is_err()

line_after_line
    let room = Room::new("quill");
    let path = room.join("diary.txt");
    for line in ["rain", "more rain", "sun"] {
        add_line(&path, line).unwrap();
    }
    fs::read_to_string(&path).unwrap() == "rain\nmore rain\nsun\n"
```

## Hints

- `let mut out = BufWriter::new(out);` and the loop can stay.
- Write `out.flush()` as the last line. It returns the result.
- `let mut file = OpenOptions::new().append(true).create(true).open(path)?;` and `writeln!(file, "{line}")`

## Solution

```diff
 mod cellar;

-use std::io::{self, Write};
+use std::fs::OpenOptions;
+use std::io::{self, BufWriter, Write};
 use std::path::Path;

-fn write_labels(mut out: impl Write, barrels: u32) -> io::Result<()> {
+fn write_labels(out: impl Write, barrels: u32) -> io::Result<()> {
+    let mut out = BufWriter::new(out);
@@ fn write_labels
     }
-    Ok(())
+    out.flush()
@@
 fn add_line(path: &Path, line: &str) -> io::Result<()> {
-    std::fs::write(path, line)
+    let mut file = OpenOptions::new().append(true).create(true).open(path)?;
+    writeln!(file, "{line}")
```

## Quiz

You forget `flush()` on a `BufWriter`, and the disk is full. What happens?

- [ ] it panics
- [ ] you get an `Err`
- [x] the end of your file is missing, and you see no error
- [ ] the compiler warns you

`drop` can't return an error. With `flush()?` at the end, you see it.
