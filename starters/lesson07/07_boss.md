---
skill: Never panic on input | Bad input becomes an `Err`. The caller decides what to do.
fight: tests cracks
ban: .unwrap(), .expect(, panic!
---
# The Fortress Gatekeeper

> The gatekeeper wants to see your pass. One typing mistake in it, and the program crashes.

```art
        _|_|_|_|_|_|_|_|_|_|_|_
       |  ___________________  |
       | |   _           _   | |
       | |  (O)         (O)  | |
       | |        ||         | |
       | |   _____||_____    | |
       | |  |_|_|_|_|_|_|    | |
       | |   | | | | | |     | |
       | |___|_|_|_|_|_|_____| |
       |_______________________|
```

The code works if the pass is correct. A pass looks like `name=Ferris;level=12;guild=Crabs`. If one `=` is missing, the program panics.

Return an error everywhere, and never panic. The HP bar counts every `unwrap`, `expect` and `panic!` that is left.

## Task

- `fields`, `parse_pass` and `enter` return a `Result` with a `PassError`.
- A field without `=` is `Malformed` and carries that field.
- If a field is missing, return `MissingField`. Check name, level and guild in this order.
- If the level isn't a number, return `BadLevel`. With a `From`, the `?` does this for you.
- Below level 10 it is `TooLowLevel`, with 10 as `required`.
- Write `Display`: "malformed field: oops", "missing field: name", "bad level: ..." and "level 2 is below 10".

## Checks

```checks
valid_pass
    let p = parse_pass("name=Ferris;level=12;guild=Crabs").unwrap();
    p == Pass { name: "Ferris".into(), level: 12, guild: "Crabs".into() }
    let q = parse_pass("guild=Owls;color=blue;level=3;name=Hoot").unwrap();
    q.name == "Hoot"
    q.level == 3

shape_errors
    parse_pass("name=Ferris;oops;guild=Crabs") == Err(PassError::Malformed("oops".into()))
    parse_pass("level=12;guild=Crabs") == Err(PassError::MissingField("name"))
    parse_pass("name=Ferris;level=12") == Err(PassError::MissingField("guild"))

bad_level
    let err = parse_pass("name=Ferris;level=twelve;guild=Crabs").unwrap_err();
    matches!(err, PassError::BadLevel(_))

entering
    enter("name=Ferris;level=12;guild=Crabs") == Ok(String::from("Welcome, Ferris of Crabs!"))
    enter("name=Tiny;level=2;guild=Crabs") == Err(PassError::TooLowLevel { level: 2, required: 10 })

messages
    PassError::Malformed("x".into()).to_string() == "malformed field: x"
    PassError::MissingField("name").to_string() == "missing field: name"
    PassError::TooLowLevel { level: 2, required: 10 }.to_string() == "level 2 is below 10"
    let err = parse_pass("name=F;level=;guild=C").unwrap_err();
    err.to_string() == "bad level: cannot parse integer from empty string"
```

## Hints

- Begin at the bottom: `fn fields(text: &str) -> Result<HashMap<&str, &str>, PassError>`
- An `Option` becomes a `Result` with `ok_or`: `field.split_once('=').ok_or(PassError::Malformed(field.to_string()))?`
- `fields.get("level").ok_or(PassError::MissingField("level"))?.parse()?` handles both level errors.
- `impl From<ParseIntError> for PassError { fn from(e: ParseIntError) -> Self { PassError::BadLevel(e) } }`

## Solution

```diff
-fn fields(text: &str) -> HashMap<&str, &str> {
+impl From<ParseIntError> for PassError {
+    fn from(e: ParseIntError) -> Self {
+        PassError::BadLevel(e)
+    }
+}
+
+impl fmt::Display for PassError {
+    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
+        match self {
+            PassError::Malformed(field) => write!(f, "malformed field: {field}"),
+            PassError::MissingField(name) => write!(f, "missing field: {name}"),
+            PassError::BadLevel(e) => write!(f, "bad level: {e}"),
+            PassError::TooLowLevel { level, required } => write!(f, "level {level} is below {required}"),
+        }
+    }
+}
+
+fn fields(text: &str) -> Result<HashMap<&str, &str>, PassError> {
     let mut fields = HashMap::new();
     for field in text.split(';') {
-        let (key, value) = field.split_once('=').unwrap();
+        let (key, value) = field.split_once('=').ok_or(PassError::Malformed(field.to_string()))?;
         fields.insert(key, value);
     }
-    fields
+    Ok(fields)
 }

-fn parse_pass(text: &str) -> Pass {
-    let fields = fields(text);
-    Pass {
-        name: fields.get("name").unwrap().to_string(),
-        level: fields.get("level").unwrap().parse().unwrap(),
-        guild: fields.get("guild").unwrap().to_string(),
-    }
+fn parse_pass(text: &str) -> Result<Pass, PassError> {
+    let fields = fields(text)?;
+    let get = |name| fields.get(name).ok_or(PassError::MissingField(name));
+    Ok(Pass { name: get("name")?.to_string(), level: get("level")?.parse()?, guild: get("guild")?.to_string() })
 }

-fn enter(text: &str) -> String {
-    let pass = parse_pass(text);
+fn enter(text: &str) -> Result<String, PassError> {
+    let pass = parse_pass(text)?;
     if pass.level < 10 {
-        panic!("level {} is too low", pass.level);
+        return Err(PassError::TooLowLevel { level: pass.level, required: 10 });
     }
-    format!("Welcome, {} of {}!", pass.name, pass.guild)
+    Ok(format!("Welcome, {} of {}!", pass.name, pass.guild))
```

## Quiz

What does this print?

```rust
fn f() -> Option<u32> {
    let a = Some(2)?;
    let b: Option<u32> = None;
    Some(a + b?)
}

println!("{:?}", f());
```

- [ ] `Some(2)`
- [x] `None`
- [ ] nothing, it panics
- [ ] `Some(0)`

`b` is `None`, so `b?` returns `None` from the function.

## Victory

This is a very common job in real projects: you take the first version of a program and give it real errors.
