---
skill: Old save files | `default` and `alias` let new code read old files.
crates: serde serde_json toml
fight: phases 3 ages
---
# The Archivist

> "People play your game now," says the Archivist. "And you want to change the save file? Then be careful."

```art
            _________________________
           |  _   _   _   _   _   _  |
           | | | | | | | | | | | | | |
           |_|_|_|_|_|_|_|_|_|_|_|_|_|
           |        .-----.          |
           |  _    /  o o  \    _    |
           | | |  |    ^    |  | |   |
           |_|_|__|  \___/  |__|_|___|
           |       \_______/         |
           |  _   __/|===|\__   _    |
           | | | |   |===|   | | |   |
           |_|_|_|___|===|___|_|_|___|
```

Players keep their save files for years. So your game has to read old files. And sometimes it gets a file from a newer version.

The types are there, without any `serde`. Add derives and attributes, then write the functions.

One attribute is new. With `#[serde(alias = "health")]`, reading also accepts a second name. Writing still uses the name of the field.

## Task

**The present.** `save` writes pretty JSON. Items have a field `kind`: `{"kind": "potion", "heals": 20}`. `load_json` reads it back. Turn errors into text with `to_string()`.

**The past.** Version 1 had no `achievements`, and it wrote `hitpoints` where you write `hp`. Those saves have to load, with an empty list.

**The future.** `load_any` takes JSON or TOML. Text that starts with `{` is JSON. And both loaders refuse saves above `CURRENT_VERSION`: "save version 3 is newer than this game (2)".

## Checks

```checks
fn game() -> Save {
    Save {
        version: 2,
        hero: Hero { name: "Ferris".into(), level: 12, hp: 80 },
        inventory: vec![
            Item::Weapon { name: "Rusty Blade".into(), damage: 7 },
            Item::Potion { heals: 20 },
            Item::Gold { amount: 300 },
        ],
        achievements: vec!["first_blood".into()],
    }
}

phase_1_writing
    let text = save(&game());
    text.contains("\n  \"hero\": {")
    text.contains("\"kind\": \"potion\"")
    text.contains("\"kind\": \"gold\"")

phase_1_round_trip
    load_json(&save(&game())).unwrap() == game()
    load_json("{ not json").is_err()

phase_2_version_one
    let old = r#"{"version":1,"hero":{"name":"Old","level":1,"hitpoints":10},"inventory":[]}"#;
    let save = load_json(old).unwrap();
    (save.hero.name.as_str(), save.hero.hp) == ("Old", 10)
    save.achievements.is_empty()

phase_3_toml
    let hero = "version = 2\n[hero]\nname = \"Corro\"\nlevel = 7\nhp = 50\n";
    let spear = "[[inventory]]\nkind = \"weapon\"\nname = \"Spear\"\ndamage = 4\n";
    let save = load_any(&format!("{hero}{spear}")).unwrap();
    save.hero.name == "Corro"
    save.inventory == [Item::Weapon { name: "Spear".into(), damage: 4 }]

phase_3_a_newer_version
    let json = save(&Save { version: 3, ..game() });
    load_json(&json).unwrap_err() == "save version 3 is newer than this game (2)"
    load_any(&json).unwrap_err() == "save version 3 is newer than this game (2)"
    load_any(&save(&game())).unwrap() == game()
```

## Hints

- `#[derive(Serialize, Deserialize)]` on all three types, and on `Item`: `#[serde(tag = "kind", rename_all = "snake_case")]`
- `#[serde(default)]` above `achievements`, `#[serde(alias = "hitpoints")]` above `hp`.
- One helper for both loaders: `fn check_version(save: Save) -> Result<Save, String>`
- `if text.trim_start().starts_with('{') { load_json(text) } else { toml::from_str(text).map_err(|e| e.to_string()).and_then(check_version) }`

## Solution

```diff src/lib.rs
+use serde::{Deserialize, Serialize};
+
 pub const CURRENT_VERSION: u32 = 2;

-#[derive(Debug, Clone, PartialEq)]
+#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
@@
 pub struct Hero {
     pub name: String,
     pub level: u32,
+    #[serde(alias = "hitpoints")]
@@
     pub hp: u32,
 }

-#[derive(Debug, Clone, PartialEq)]
+#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
+#[serde(tag = "kind", rename_all = "snake_case")]
@@
 pub enum Item {
     Weapon { name: String, damage: u32 },
     Potion { heals: u32 },
     Gold { amount: u32 },
 }

-#[derive(Debug, Clone, PartialEq)]
+#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
@@
 pub struct Save {
     pub version: u32,
     pub hero: Hero,
     pub inventory: Vec<Item>,
+    #[serde(default)]
@@
+fn check_version(save: Save) -> Result<Save, String> {
+    if save.version > CURRENT_VERSION {
+        return Err(format!("save version {} is newer than this game ({CURRENT_VERSION})", save.version));
+    }
+    Ok(save)
+}
+
 pub fn save(s: &Save) -> String {
-    todo!()
+    serde_json::to_string_pretty(s).unwrap()
@@
 pub fn load_json(text: &str) -> Result<Save, String> {
-    todo!()
+    serde_json::from_str(text).map_err(|e| e.to_string()).and_then(check_version)
@@
 pub fn load_any(text: &str) -> Result<Save, String> {
-    todo!()
+    if text.trim_start().starts_with('{') {
+        load_json(text)
+    } else {
+        toml::from_str(text).map_err(|e| e.to_string()).and_then(check_version)
+    }
```

## Quiz

You add a field to your save type. How do old saves keep working?

- [ ] they can't, it's a new format
- [x] mark the new field with `#[serde(default)]`
- [ ] mark the old fields with `#[serde(skip)]`
- [ ] switch to TOML

With `default`, a missing field is not an error anymore.
