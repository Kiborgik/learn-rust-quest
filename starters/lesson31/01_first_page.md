---
skill: Files | `fs::read_to_string` can fail, and `kind()` tells you why.
uses: cellar.rs
---
# Save the Score

> The cellars under the Workshop are full of water. "If you want to keep your score, write it into a file," says the caretaker. "And check that it is really there."

For small files, two functions are enough:

```rust
use std::{fs, io};

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rust-quest-note.txt");
    fs::write(&path, "the key is under the mat")?;
    println!("{}", fs::read_to_string(&path)?);
    fs::remove_file(&path)
}
```

`fs::write` makes a new file. If the file exists already, it replaces the whole content.

With files, many things can go wrong: the file doesn't exist, you have no rights, or the disk is full. So each call returns an `io::Result`. With `kind()` you see **what** went wrong:

```rust
use std::fs;
use std::io::ErrorKind;

match fs::read_to_string("no-such-file.txt") {
    Ok(text) => println!("{text}"),
    Err(error) if error.kind() == ErrorKind::NotFound => println!("nothing here yet"),
    Err(error) => println!("trouble: {error}"),
}
```

## Task

1. `save_score` writes the score into the file.
2. `load_score` reads it again. If there is no file, this is the first game, so return 0. But if there is no number in the file, return an **error** of the kind `InvalidData`. Now a broken file gives you 0, and the player loses all points.

Ignore spaces and empty lines around the number.

## Checks

```checks
use cellar::Room;
use std::io::ErrorKind;

write_and_read_again
    let room = Room::new("score");
    let path = room.join("score.txt");
    save_score(&path, 1200).unwrap();
    load_score(&path).unwrap() == 1200
    save_score(&path, 7).unwrap();
    load_score(&path).unwrap() == 7

the_first_game
    let room = Room::new("first");
    load_score(&room.join("score.txt")).unwrap() == 0

edited_by_hand
    let room = Room::new("edited").with(&[("score.txt", "  42\n")]);
    load_score(&room.join("score.txt")).unwrap() == 42

a_broken_file_is_an_error
    let room = Room::new("broken").with(&[("score.txt", "forty-two")]);
    load_score(&room.join("score.txt")).unwrap_err().kind() == ErrorKind::InvalidData

no_folder_is_an_error
    let room = Room::new("nowhere");
    save_score(&room.join("no/such/folder/score.txt"), 1).is_err()
```

## Hints

- `fs::write(path, score.to_string())`
- `match fs::read_to_string(path) { Err(error) if error.kind() == ErrorKind::NotFound => Ok(0), ... }`
- `text.trim().parse().map_err(|error| io::Error::new(ErrorKind::InvalidData, error))`

## Solution

```diff
 mod cellar;

+use std::io::ErrorKind;
@@
 fn save_score(path: &Path, score: u32) -> io::Result<()> {
-    todo!()
+    fs::write(path, score.to_string())
@@
 fn load_score(path: &Path) -> io::Result<u32> {
-    let text = fs::read_to_string(path)?;
-    Ok(text.parse().unwrap_or(0))
+    match fs::read_to_string(path) {
+        Ok(text) => text.trim().parse().map_err(|error| io::Error::new(ErrorKind::InvalidData, error)),
+        Err(error) if error.kind() == ErrorKind::NotFound => Ok(0),
+        Err(error) => Err(error),
+    }
```

## Quiz

The save file is damaged. What should a good program do?

- [ ] start again at 0 and save
- [x] show an error, and don't change the file
- [ ] delete the file
- [ ] panic without a message

If the program starts at 0 and saves, the old file is gone. Then nobody can repair it.
