---
skill: Safe saving | Write a new file first, then rename it over the old one.
uses: cellar.rs
must: sync_all or sync_data, rename
---
# Safe from the Flood

> The clerk removes all pages of the old book and writes new ones. Then the water comes in. Now the old book is gone, and the new one isn't ready.

`File::create` deletes the old content **at once**. If your program stops while it writes, the old save is gone, and the new one is only half there.

Good programs do it like this:

1. Write into a **new** file next to the old one.
2. If everything went well, give it the name of the old file. This replaces the old one.

```rust
use std::{fs, io};

fn main() -> io::Result<()> {
    let folder = std::env::temp_dir();
    let (book, draft) = (folder.join("rust-quest-book"), folder.join("rust-quest-draft"));
    fs::write(&book, "old")?;
    fs::write(&draft, "new and complete")?;
    fs::rename(&draft, &book)?;
    println!("{}", fs::read_to_string(&book)?);
    fs::remove_file(&book)
}
```

The rename is **one** step. So there is always a complete file, the old one or the new one.

Call `file.sync_all()?` before the rename. It waits until everything is really on the disk.

If two programs use the same file, `file.lock()?` helps: the second one waits for the first.

## Task

Make `save` safe. If `write` fails, the old file doesn't change, you delete the new file, and you return the error.

## Checks

```checks
use cellar::Room;
use std::fs;
use std::io::Write;

fn files(room: &Room) -> Vec<String> {
    fs::read_dir(&**room).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect()
}

a_normal_save
    let room = Room::new("dry").with(&[("hero.save", "level 7")]);
    let path = room.join("hero.save");
    save(&path, |file| file.write_all(b"level 8")).unwrap();
    fs::read_to_string(&path).unwrap() == "level 8"
    files(&room) == ["hero.save"]

the_first_save
    let room = Room::new("new");
    save(&room.join("hero.save"), |file| file.write_all(b"level 1")).unwrap();
    files(&room) == ["hero.save"]

an_error_in_the_middle
    let room = Room::new("flood").with(&[("hero.save", "level 7")]);
    let path = room.join("hero.save");
    let result = save(&path, |file| {
        file.write_all(b"lev")?;
        Err(io::Error::other("the flood"))
    });
    result.is_err()
    fs::read_to_string(&path).unwrap() == "level 7"
    files(&room) == ["hero.save"]
```

## Hints

- `let draft = path.with_added_extension("draft");` and `let mut file = File::create(&draft)?;`
- `write(&mut file).and_then(|()| file.sync_all()).and_then(|()| fs::rename(&draft, path))`
- If this is an error, call `let _ = fs::remove_file(&draft);` and return the error.

## Solution

```diff
 fn save(path: &Path, write: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
-    let mut file = File::create(path)?;
-    write(&mut file)
+    let draft = path.with_added_extension("draft");
+    let mut file = File::create(&draft)?;
+    let result = write(&mut file).and_then(|()| file.sync_all()).and_then(|()| std::fs::rename(&draft, path));
+    if result.is_err() {
+        let _ = std::fs::remove_file(&draft);
+    }
+    result
```

## Quiz

The power goes out while your program writes the draft. What is on the disk?

- [ ] half of a save
- [x] the complete old save, and maybe half a draft next to it
- [ ] nothing
- [ ] the new save

Your program hasn't changed the old file yet. It only does this in the last step, with the rename.
