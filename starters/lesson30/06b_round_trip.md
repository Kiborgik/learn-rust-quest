---
skill: FromStr | With `FromStr`, `parse` works for your type, too.
---
# There and Back

> A messenger writes down a roster, the list of names in a guild. Three days later, another guild reads it. It should still be the same list.

`"42".parse::<u32>()` works, because `u32` has the trait `FromStr`. If your own type has this trait, `parse` works for it, too:

```rust
use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Place {
    x: i32,
    y: i32,
}

impl FromStr for Place {
    type Err = String;

    fn from_str(text: &str) -> Result<Place, String> {
        let bad = || format!("no place: {text}");
        let (x, y) = text.split_once('/').ok_or_else(bad)?;
        Ok(Place { x: x.parse().map_err(|_| bad())?, y: y.parse().map_err(|_| bad())? })
    }
}

println!("{:?} {:?}", "3/-4".parse::<Place>(), "here".parse::<Place>());
```

`Display` writes a text, and `FromStr` reads it. This is called a **round trip**. At the end you should get the same value again.

In a real library, write your own error type with `Display` and `std::error::Error`. Then people can use `?`, also in a function that returns `Box<dyn Error>`.

## Task

1. A `Roster` is printed as "Iron Crabs: Ferris, Lumi". Without members it is "Iron Crabs:".
2. `parse` reads this text again and removes the spaces around the names. If there is no colon or no guild, it returns `BadRoster` with the whole text.
3. `BadRoster` is a real error type. Its message is `can't read a roster from "nope"`.

## Checks

```checks
use std::error::Error;

to_text
    Roster::new("Iron Crabs", ["Ferris", "Lumi"]).to_string() == "Iron Crabs: Ferris, Lumi"
    Roster::new("Moon Owls", [""; 0]).to_string() == "Moon Owls:"

from_text
    "Iron Crabs: Ferris, Lumi".parse() == Ok(Roster::new("Iron Crabs", ["Ferris", "Lumi"]))
    " Moon Owls :".parse() == Ok(Roster::new("Moon Owls", [""; 0]))
    for roster in [Roster::new("A", ["b"]), Roster::new("Long Name", ["x", "y", "z"])] {
        assert_eq!(roster.to_string().parse(), Ok(roster));
    }

bad_texts
    "no colon here".parse::<Roster>() == Err(BadRoster("no colon here".into()))
    " : Ferris".parse::<Roster>() == Err(BadRoster(" : Ferris".into()))

#[test]
fn works_with_the_question_mark() -> Result<(), Box<dyn Error>> {
    let roster: Roster = "Iron Crabs: Ferris".parse()?;
    assert_eq!(roster.members, ["Ferris"]);
    let error: Box<dyn Error> = "nope".parse::<Roster>().unwrap_err().into();
    assert_eq!(error.to_string(), "can't read a roster from \"nope\"");
    Ok(())
}
```

## Hints

- `write!(f, "{}:", self.guild)?;` and then, if there are members, `write!(f, " {}", self.members.join(", "))?;`
- `let (guild, members) = text.split_once(':').ok_or_else(|| BadRoster(text.into()))?;`
- `members.split(',').map(str::trim).filter(|name| !name.is_empty())`
- `impl std::error::Error for BadRoster {}`. The quotes in the message come from `{:?}`.

## Solution

```diff
 pub struct BadRoster(String);

+impl std::fmt::Display for BadRoster {
+    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
+        write!(f, "can't read a roster from {:?}", self.0)
+    }
+}
+
+impl std::error::Error for BadRoster {}
+
+impl std::fmt::Display for Roster {
+    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
+        write!(f, "{}:", self.guild)?;
+        if !self.members.is_empty() {
+            write!(f, " {}", self.members.join(", "))?;
+        }
+        Ok(())
+    }
+}
+
+impl std::str::FromStr for Roster {
+    type Err = BadRoster;
+
+    fn from_str(text: &str) -> Result<Roster, BadRoster> {
+        let (guild, members) = text.split_once(':').ok_or_else(|| BadRoster(text.into()))?;
+        if guild.trim().is_empty() {
+            return Err(BadRoster(text.into()));
+        }
+        Ok(Roster::new(guild.trim(), members.split(',').map(str::trim).filter(|name| !name.is_empty())))
+    }
+}
+
```

## Quiz

What does `text.parse::<Roster>()` need?

- [ ] `From<&str>`
- [x] `FromStr`
- [ ] `Display`
- [ ] nothing, it works for every type

`From` is for conversions that always work. Reading a text can fail, so `FromStr` returns a `Result`.
