---
skill: Paths to files | `join` builds a path that works on every system.
---
# The Way to a File

> On Windows, a path has `\` between its parts. On Linux it has `/`. If you write paths by hand, your program only works on one of them.

Don't build a path with `format!`. Rust has a type for paths, and it works on every system:

```rust
use std::path::Path;

let map = Path::new("cellar").join("east").join("map.v2.txt");
println!("{:?}", map.file_name());
println!("{:?}", map.file_stem());
println!("{:?}", map.extension());
println!("{:?}", map.with_extension("old").file_name());
println!("{:?}", map.with_added_extension("old").file_name());
```

```output
Some("map.v2.txt")
Some("map.v2")
Some("txt")
Some("map.v2.old")
Some("map.v2.txt.old")
```

- `Path` and `PathBuf` are like `str` and `String`. A `&Path` is borrowed, and a `PathBuf` is owned.
- Each part is an `Option`, because a path like `..` has no file name.
- A file name isn't always valid text. So a part is an `OsStr`. `to_str()` returns a `&str`, or `None` if it isn't valid text.
- `path.display()` is for printing.

## Task

1. `save_path` returns the path for a hero, like `saves/Ferris.save`.
2. `backup_of` returns the same path with `.bak` at the end, like `hero.save.bak`. So `hero.save` and `hero.txt` have different backups.
3. `hero_of` returns the name of the hero. If the file doesn't end with `.save`, it returns `None`.

## Checks

```checks
making_a_path
    save_path(Path::new("saves"), "Ferris") == Path::new("saves").join("Ferris.save")
    save_path(Path::new("saves").join("old").as_path(), "Lumi").components().count() == 3

the_backup
    backup_of(Path::new("Ferris.save")) == Path::new("Ferris.save.bak")
    backup_of(&Path::new("my.saves").join("Lumi")) == Path::new("my.saves").join("Lumi.bak")

the_name_of_the_hero
    hero_of(&Path::new("saves").join("Ferris.save")) == Some("Ferris")
    hero_of(Path::new("Sir.Lancelot.save")) == Some("Sir.Lancelot")
    hero_of(Path::new("notes.txt")) == None
    hero_of(Path::new("Ferris")) == None
    hero_of(Path::new(".save")) == None
```

## Hints

- `folder.join(format!("{hero}.save"))`
- `path.with_added_extension("bak")`
- `if path.extension()? != "save" { return None; }` and then `path.file_stem()?.to_str()`

## Solution

```diff
 fn save_path(folder: &Path, hero: &str) -> PathBuf {
-    todo!()
+    folder.join(format!("{hero}.save"))
@@
 fn backup_of(path: &Path) -> PathBuf {
-    todo!()
+    path.with_added_extension("bak")
@@
 fn hero_of(path: &Path) -> Option<&str> {
-    todo!()
+    if path.extension()? != "save" {
+        return None;
+    }
+    path.file_stem()?.to_str()
```

## Quiz

Why `folder.join(name)`, and not `format!("{folder}/{name}")`?

- [ ] it's faster
- [x] it puts the right sign between the two on every system
- [ ] it checks if the file exists
- [ ] `format!` can't handle a path

`join` uses `\` on Windows and `/` on Linux. It doesn't check if the file exists. For this, use `path.exists()`.
