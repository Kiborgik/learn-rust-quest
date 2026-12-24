# 31 · The Flooded Cellars

Cheat sheet for files, folders and streams.

```rust
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};

fn count_lines(path: &str) -> io::Result<usize> {
    let file = BufReader::new(File::open(path)?);
    let mut count = 0;
    for line in file.lines() {
        line?;
        count += 1;
    }
    Ok(count)
}
# fn main() -> io::Result<()> {
let path = std::env::temp_dir().join("rust-quest-cheat-sheet.txt");
let mut out = BufWriter::new(File::create(&path)?);
for n in 1..=3 {
    writeln!(out, "line {n}")?;
}
out.flush()?;
println!("{}", count_lines(path.to_str().unwrap())?);
fs::remove_file(path)?;
# Ok(()) }
```

| You want | Use |
|---|---|
| a small file, all at once | `fs::read_to_string`, `fs::write` |
| raw bytes | `fs::read` |
| a big file, line by line | `BufReader::new(File::open(path)?).lines()` |
| many small writes | `BufWriter`, and `flush()?` at the end |
| to add to the end | `OpenOptions::new().append(true).create(true).open(path)?` |
| a new folder | `fs::create_dir_all` |
| what is in a folder | `fs::read_dir` |
| to move or rename | `fs::rename` |
| to keep other programs out | `file.lock()?` |

| Path | Gives you |
|---|---|
| `folder.join("a.txt")` | `folder/a.txt`, right on every system |
| `path.file_name()` | `a.txt` |
| `path.file_stem()` | `a` |
| `path.extension()` | `txt` |
| `path.with_extension("bak")` | `folder/a.bak` |
| `path.with_added_extension("bak")` | `folder/a.txt.bak`, good for backups |

## Good to know

- Write functions for `impl BufRead` and `impl Write`, not for files. Then a test can use text.
- `error.kind()` tells you what went wrong: `NotFound`, `PermissionDenied`, `InvalidData`...
- Write a new file next to the old one, then `rename` it. So a crash never leaves half a file.
- Not every file is valid text. `String::from_utf8_lossy` replaces the broken bytes.
- You can also work with bytes: `line.trim_ascii()` and `line.split_once(|b| *b == b' ')` work on a `&[u8]`.
