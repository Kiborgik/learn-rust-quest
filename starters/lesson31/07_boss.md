---
skill: Broken input | Real data has broken bytes. Decide what happens with them.
uses: leviathan.rs
ban: read_to_string, read_to_end
fight: score 100 fathoms
---
# The Leviathan of Logs

> The Leviathan is a log with sixty thousand lines. It is too big to read at once, and some of its lines are broken.

```art
                                             ___
              _.-''-._                     .'   '.
            .'  (o)   '.        _.--._    /  .-.  \
           /            \     .'      '. |  /   \  |
          |   _.---._    |   /   .--.   \| |     | |
           \ ( VVVVV )  /   |   /    \   | |     | |
      ~  ~  '. AAAAA .'  ~  |  |  ~   |  | | ~   | |  ~   ~
        ~     '-...-'   ~   |  |    ~ |  | |   ~ | |    ~
      ~    ~   ~     ~    ~  ~   ~  ~   ~    ~  ~   ~  ~   ~
         ~    ~   ~    ~   ~   ~   ~  ~    ~   ~  ~   ~   ~
```

A line looks like this: `WARN 340 rope is thin`. First comes the level, then the milliseconds, then the message. `study` counts the lines of each level and finds the slowest message.

This works with a clean log. But the log of the Leviathan has four problems:

- **Broken bytes.** Some lines have bytes that aren't valid text. `lines()` returns an error there. But the line still counts.
- **Empty lines.** They don't count.
- **Windows lines.** They end with `\r\n`.
- **The last line.** It has no `\n` at the end.

HP shows how much of the log is missing in your result, in percent.

## Task

Read the whole log, but not at once: `read_to_string` and `read_to_end` are forbidden.

In a message, replace broken bytes with the character `\u{FFFD}`. `String::from_utf8_lossy` does this for you. If reading itself fails, return the error.

## Checks

```checks
the_fight
    HP: leviathan::depth(study(leviathan::surface()))

a_clean_log
    let study = study("INFO 12 ship arrived\nWARN 340 rope is thin\nINFO 8 ship left".as_bytes()).unwrap();
    study.levels == BTreeMap::from([("INFO".into(), 2), ("WARN".into(), 1)])
    study.slowest == Some((340, "rope is thin".into()))

an_empty_log
    study("".as_bytes()).unwrap() == Study::default()

a_read_error_is_an_error
    struct Leak(u32);
    impl Read for Leak {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            self.0 = self.0.saturating_sub(1);
            if self.0 == 0 { Ok(0) } else { Err(io::Error::other("the pipe burst")) }
        }
    }

    study(Leak(4)).is_err()
```

## Hints

- First skip the lines with an error. Then most of the HP is gone, but not all.
- Read bytes instead of text: `for line in BufReader::new(log).split(b'\n') { ... }`. Now each line is a `Vec<u8>`.
- `let line = String::from_utf8_lossy(&line);` and then `let line = line.trim_end();`
- If the line is empty, go on with `continue`.

## Solution

```diff
 pub fn study(log: impl Read) -> io::Result<Study> {
     let mut study = Study::default();
-    for line in BufReader::new(log).lines() {
+    for line in BufReader::new(log).split(b'\n') {
         let line = line?;
+        let line = String::from_utf8_lossy(&line);
+        let line = line.trim_end();
+        if line.is_empty() {
+            continue;
+        }
```

## Quiz

Why does `lines()` stop at a broken byte?

- [ ] it's a bug in the standard library
- [x] it returns `String`s, and a `String` is always valid text
- [ ] it only works for files
- [ ] broken bytes end the file

So you have to decide what happens with broken bytes. You can return an error, or you can replace them.
