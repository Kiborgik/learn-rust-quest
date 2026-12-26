---
skill: Recursion | A function can call itself for every folder in a folder.
uses: cellar.rs
---
# Folders in Folders

> Behind every door there is a room with more doors. You want to find all the gold in all the rooms.

`read_dir` shows what is in **one** folder:

```rust
use std::{fs, io};

fn main() -> io::Result<()> {
    for entry in fs::read_dir(".")? {
        let entry = entry?;
        let kind = if entry.path().is_dir() { "folder" } else { "file" };
        println!("{kind} {} {} bytes", entry.path().display(), entry.metadata()?.len());
    }
    Ok(())
}
```

There are **three** `?` here. The folder can be missing. And reading an entry or its size can fail, too.

If an entry is a folder, your function can call itself for this folder. This is called **recursion**.

The entries can come in any order. If you need an order, sort them.

## Task

1. `treasures` returns all `.gold` files in this folder and in all folders below it. The list is sorted.
2. `weight` returns the size of **all** files together, in bytes.

## Checks

```checks
use cellar::Room;

const CELLAR: &[(&str, &str)] = &[
    ("chest.gold", "12345"),
    ("east/ring.gold", "123"),
    ("east/deep/down/crown.gold", "1234567890"),
    ("east/fish.txt", "12"),
    ("west/a.gold", "1"),
    ("west/notes", ""),
];

gold_in_all_folders
    let room = Room::new("tunnels").with(CELLAR);
    let found = treasures(&room).unwrap();
    let names: Vec<_> = found.iter().map(|path| path.strip_prefix(&*room).unwrap().to_path_buf()).collect();
    names == ["chest.gold", "east/deep/down/crown.gold", "east/ring.gold", "west/a.gold"].map(PathBuf::from)

everything_counts
    let room = Room::new("weight").with(CELLAR);
    weight(&room).unwrap() == 21
    weight(&room.join("west")).unwrap() == 1

an_empty_room
    let room = Room::new("empty");
    treasures(&room).unwrap().is_empty()
    weight(&room).unwrap() == 0

no_such_folder
    treasures(Path::new("no-such-cellar")).is_err()
    weight(Path::new("no-such-cellar")).is_err()
```

## Hints

- `if path.is_dir() { found.extend(treasures(&path)?); } else if ... { found.push(path); }`
- `found.sort();` before you return it.
- `total += if path.is_dir() { weight(&path)? } else { fs::metadata(&path)?.len() };`

## Solution

```diff
 fn treasures(folder: &Path) -> io::Result<Vec<PathBuf>> {
     let mut found = Vec::new();
     for entry in fs::read_dir(folder)? {
         let path = entry?.path();
-        if path.extension().is_some_and(|ending| ending == "gold") {
+        if path.is_dir() {
+            found.extend(treasures(&path)?);
+        } else if path.extension().is_some_and(|ending| ending == "gold") {
@@ fn treasures
     }
+    found.sort();
     Ok(found)
@@
 fn weight(folder: &Path) -> io::Result<u64> {
-    todo!()
+    let mut total = 0;
+    for entry in fs::read_dir(folder)? {
+        let path = entry?.path();
+        total += if path.is_dir() { weight(&path)? } else { fs::metadata(&path)?.len() };
+    }
+    Ok(total)
```

## Quiz

Why does `read_dir` need a second `?`, for each entry?

- [ ] it doesn't need it
- [x] the next entry is read from the disk when you ask for it, and this can fail
- [ ] the first `?` only checks the name
- [ ] because folders are entries too

`read_dir` doesn't read all entries at the start. If somebody removes the USB stick in the middle, you get an error.
