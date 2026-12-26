---
skill: serde attributes | `rename_all` and `default` fit your type to the file.
crates: serde serde_json
---
# Other Names, Missing Values

> You get a settings file from a JavaScript program. All names are in camelCase, and half of the values are missing.

You don't have to change your types for this. A few attributes are enough:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Window {
    full_screen: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    window_title: Option<String>,
}

let window: Window = serde_json::from_str("{}").unwrap();
println!("{}", serde_json::to_string(&window).unwrap());
```

```output
{"fullScreen":false}
```

| Attribute | Does |
|---|---|
| `rename_all = "camelCase"` | `full_screen` is `fullScreen` in the file |
| `default` | missing fields come from `Default` |
| `skip_serializing_if = "Option::is_none"` | leaves the field out when it is `None` |

## Task

The file has camelCase names. Values that the player never changed are missing. Use only attributes. Don't change the functions or `impl Default`.

## Checks

```checks
missing_fields_use_defaults
    load("{}") == Settings::default()
    load(r#"{"musicVolume": 2}"#) == Settings { music_volume: 2, show_hints: true, nickname: None }

camel_case_and_skip_none
    let s = Settings { music_volume: 5, show_hints: false, nickname: None };
    save(&s) == r#"{"musicVolume":5,"showHints":false}"#
    let s = Settings { nickname: Some("Crabby".into()), ..Settings::default() };
    save(&s) == r#"{"musicVolume":7,"showHints":true,"nickname":"Crabby"}"#
```

## Hints

- Above the struct: `#[serde(rename_all = "camelCase")]`
- Missing fields: `#[serde(default)]`, also above the struct.
- Above `nickname`: `#[serde(skip_serializing_if = "Option::is_none")]`

## Solution

```diff src/lib.rs
 #[derive(Debug, Serialize, Deserialize, PartialEq)]
+#[serde(rename_all = "camelCase", default)]
@@
 pub struct Settings {
     pub music_volume: u8,
     pub show_hints: bool,
+    #[serde(skip_serializing_if = "Option::is_none")]
```

## Quiz

`#[serde(default)]` stands above the whole struct. Where does a missing value come from?

- [ ] it is always 0 or empty
- [x] from the `Default` of the struct
- [ ] from the last file that was read
- [ ] from an environment variable

So a missing `musicVolume` is 7 here, and not 0. If you write the attribute above one field, it uses the default of the type of that field.
