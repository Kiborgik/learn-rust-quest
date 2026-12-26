---
skill: Your own collection | `FromIterator` lets `collect` build your type.
---
# Your Own Collection

> You wrote your own list type, `Party`. Now people want to use it like a `Vec`: with `for`, `collect` and `extend`.

With four small `impl`s, your own type works like a collection from the standard library:

| You write | So this works |
|---|---|
| `IntoIterator for &Party` | `for hero in &party` |
| `IntoIterator for Party` | `for hero in party`, and you own the heroes |
| `FromIterator<Hero>` | `heroes.collect::<Party>()` |
| `Extend<Hero>` | `party.extend(more)` |

If your type has a `Vec` in it, the `Vec` does the work:

```rust
struct Bag(Vec<u32>);

impl<'a> IntoIterator for &'a Bag {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl FromIterator<u32> for Bag {
    fn from_iter<I: IntoIterator<Item = u32>>(items: I) -> Self {
        Bag(items.into_iter().collect())
    }
}

let bag: Bag = (1..=3).collect();
for coin in &bag {
    println!("{coin}");
}
```

Also write a method `iter()`, because people expect it.

## Task

Write the method `iter` and all four `impl`s for `Party`.

## Checks

```checks
fn crew() -> Party {
    vec![hero("Ferris", 12), hero("Lumi", 30), hero("Corro", 3)].into_iter().collect()
}

collecting_and_extending
    let mut party = crew();
    party.len() == 3
    party.extend([hero("Ada", 9)]);
    party.extend(crew().into_iter().filter(|h| h.level > 20));
    party.len() == 5

looping
    let party = crew();
    let mut total = 0;
    for h in &party {
        total += h.level;
    }
    total == 45
    let strong: Vec<&str> = party.iter().filter(|h| h.level >= 10).map(|h| h.name.as_str()).collect();
    strong == ["Ferris", "Lumi"]
    let names: Vec<String> = party.into_iter().map(|h| h.name).collect();
    names == ["Ferris", "Lumi", "Corro"]
```

## Hints

- `pub fn iter(&self) -> std::slice::Iter<'_, Hero> { self.heroes.iter() }`
- `impl IntoIterator for Party { type Item = Hero; type IntoIter = std::vec::IntoIter<Hero>; fn into_iter(self) -> Self::IntoIter { self.heroes.into_iter() } }`
- `impl Extend<Hero> for Party { fn extend<I: IntoIterator<Item = Hero>>(&mut self, more: I) { self.heroes.extend(more); } }`

## Solution

```diff
     pub fn len(&self) -> usize {
         self.heroes.len()
     }
+
+    pub fn iter(&self) -> std::slice::Iter<'_, Hero> {
+        self.heroes.iter()
+    }
 }

+impl<'a> IntoIterator for &'a Party {
+    type Item = &'a Hero;
+    type IntoIter = std::slice::Iter<'a, Hero>;
+
+    fn into_iter(self) -> Self::IntoIter {
+        self.iter()
+    }
+}
+
+impl IntoIterator for Party {
+    type Item = Hero;
+    type IntoIter = std::vec::IntoIter<Hero>;
+
+    fn into_iter(self) -> Self::IntoIter {
+        self.heroes.into_iter()
+    }
+}
+
+impl FromIterator<Hero> for Party {
+    fn from_iter<I: IntoIterator<Item = Hero>>(heroes: I) -> Self {
+        Party { heroes: heroes.into_iter().collect() }
+    }
+}
+
+impl Extend<Hero> for Party {
+    fn extend<I: IntoIterator<Item = Hero>>(&mut self, more: I) {
+        self.heroes.extend(more);
+    }
+}
+
```

## Quiz

Which trait do you need for `let party: Party = heroes.collect();`?

- [ ] `IntoIterator`
- [ ] `Extend`
- [x] `FromIterator`
- [ ] `From<Vec<Hero>>`

`collect` calls `FromIterator`. `Vec`, `String` and `HashMap` have this trait, so `collect` can make all of them.
