---
skill: Small enums | A `Box` keeps one big variant from making all others big.
---
# Small Boxes

> Every monster travels in a wagon for dragons, also the small slimes. So there are a thousand huge wagons, and nearly all of them are empty.

An `enum` is as big as its **biggest** variant. If a dragon has 1,000 scales, every slime needs 1,000 bytes, too:

```rust
enum Letter {
    Card,
    Parcel([u8; 500]),
}

enum Light {
    Card,
    Parcel(Box<[u8; 500]>),
}

println!("{} {}", size_of::<Letter>(), size_of::<Light>());
```

```output
501 8
```

A `Box` puts the big part on the heap and keeps only the address. You know it from region 11.

Also ask how big a number can be:

| Type | Up to | Bytes |
|---|---|---|
| `u8` | 255 | 1 |
| `u16` | 65,535 | 2 |
| `u32` | 4 billion | 4 |
| `u64` | a number with 20 digits | 8 |
| `bool` | true or false | 1 |

If values are small, more of them fit into one line of the cache. For one tile this isn't important. For ten million tiles it is.

## Task

1. A `Monster` needs 1,008 bytes. 16 are enough.
2. A `Tile` needs 32 bytes, but 6 are enough. `x` and `y` are always less than 10,000, and the height is never more than 250. A tile is wet or not.

## Checks

```checks
light_monsters
    println!("A monster needs {} bytes. 16 are enough.", size_of::<Monster>());
    size_of::<Monster>() <= 16

light_tiles
    println!("A tile needs {} bytes. 6 are enough.", size_of::<Tile>());
    size_of::<Tile>() <= 6

the_dragon_is_still_a_dragon
    let Monster::Dragon { hp, scales } = dragon(400) else { panic!("this is no dragon") };
    (hp, scales.len(), scales[999]) == (400, 1000, 7)

the_whole_map_still_fits
    let corner = Tile { x: 9999, y: 9999, height: 250, wet: true };
    (corner.x, corner.y, corner.height) == (9999, 9999, 250)
```

## Hints

- `scales: Box<[u8; 1000]>`, and `Box::new([7; 1000])` in `dragon`.
- 9,999 fits into a `u16`, 250 into a `u8`.
- `wet: bool`

## Solution

```diff
 pub enum Monster {
     Slime { hp: u32 },
     Bat { hp: u32 },
-    Dragon { hp: u32, scales: [u8; 1000] },
+    Dragon { hp: u32, scales: Box<[u8; 1000]> },
@@
 pub struct Tile {
-    pub x: u64,
-    pub y: u64,
-    pub height: u64,
-    pub wet: u64,
+    pub x: u16,
+    pub y: u16,
+    pub height: u8,
+    pub wet: bool,
@@
 pub fn dragon(hp: u32) -> Monster {
-    Monster::Dragon { hp, scales: [7; 1000] }
+    Monster::Dragon { hp, scales: Box::new([7; 1000]) }
```

## Quiz

A `Vec` holds a million `Monster`s, nearly all of them slimes. You put the scales into a `Box`. What happens to the memory?

- [ ] nothing, a box needs memory too
- [x] it goes from about 1 GB to about 16 MB
- [ ] it doubles
- [ ] only the dragons get smaller

Now only the few dragons need the memory for their scales. `cargo clippy` finds such an `enum` for you. The warning is called `large_enum_variant`.
