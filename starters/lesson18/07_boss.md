---
skill: Right tool, right work | Cores help with math. For waiting there is `async`.
crates: rayon
fight: score 220 darkness
uses: sky.rs
---
# The Swarm of Stars

> You have to look at all stars before the morning comes. You have eight telescopes.

```art
        .      *         .     *    .
    *      .       *  .     .          *
      .  *    .  .    *  .     *   .
    .     . * .-```-. .  *  .     .
      *   .  /  o o  \   .    *      .
   .    *   |    ~    |  *  .     .
      .    . \_______/ .     .  *    .
    *   .  *   . * .   *  .     .   *
      .      .     *   .     *    .
         *      .     .    *    .
```

The code is correct, but it is too slow. It looks at one star after the other. Each look, a `gaze`, takes a moment. The code needs the time for 320 looks. You only have the time for 100.

Use all eight telescopes at the same time. The HP bar shows how much too late you are.

## Task

Make all five functions work on all cores. The results and their order have to stay the same.

## Checks

```checks
use sky::{gazes_long, sky};

the_results_stay_right
    let stars = sky(12);
    total_light(&stars) == 523
    brightest(&stars).map(|star| star.name.as_str()) == Some("star 8")
    brightest(&[]).is_none()
    visible(&stars, 70) == ["star 2", "star 5", "star 8"]
    light_by_color(&stars) == HashMap::from([('r', 60), ('g', 208), ('b', 255)])
    patches(&stars, 5) == [168, 285, 70]

the_fight
    let stars = sky(64);
    let night = gazes_long(|| {
        total_light(&stars);
        brightest(&stars);
        visible(&stars, 50);
        light_by_color(&stars);
        patches(&stars, 8);
    });
    println!("It took the time of {night} gazes. You have time for 100.");
    HP: night.saturating_sub(100).min(220)
```

## Hints

- `total_light` is `stars.par_iter().map(gaze).sum()`. Change only this one first, and look at the HP bar.
- `brightest` needs one word. `visible` is `par_iter`, `filter`, `map` and `collect`.
- `light_by_color` works like the census: `fold` into a map for each thread, then `reduce`.
- `patches`: `stars.par_chunks(size).map(...)`. The part in the closure can stay as it is.

## Solution

```diff src/lib.rs
 pub fn total_light(stars: &[Star]) -> u32 {
-    let mut total = 0;
-    for star in stars {
-        total += gaze(star);
-    }
-    total
+    stars.par_iter().map(gaze).sum()
@@
 pub fn brightest(stars: &[Star]) -> Option<&Star> {
-    stars.iter().max_by_key(|star| gaze(star))
+    stars.par_iter().max_by_key(|star| gaze(star))
@@
 pub fn visible(stars: &[Star], light: u32) -> Vec<&str> {
-    let mut names = Vec::new();
-    for star in stars {
-        if gaze(star) >= light {
-            names.push(star.name.as_str());
-        }
-    }
-    names
+    stars.par_iter().filter(|star| gaze(star) >= light).map(|star| star.name.as_str()).collect()
@@
 pub fn light_by_color(stars: &[Star]) -> HashMap<char, u32> {
-    let mut light = HashMap::new();
-    for star in stars {
-        *light.entry(star.color).or_insert(0) += gaze(star);
-    }
-    light
+    stars
+        .par_iter()
+        .fold(HashMap::new, |mut light, star| {
+            *light.entry(star.color).or_insert(0) += gaze(star);
+            light
+        })
+        .reduce(HashMap::new, |mut a, b| {
+            for (color, sum) in b {
+                *a.entry(color).or_insert(0) += sum;
+            }
+            a
+        })
@@
 pub fn patches(stars: &[Star], size: usize) -> Vec<u32> {
-    stars.chunks(size).map(|patch| patch.iter().map(gaze).sum()).collect()
+    stars.par_chunks(size).map(|patch| patch.iter().map(gaze).sum()).collect()
```

## Quiz

When does `rayon` usually **not** help?

- [ ] heavy math on big data
- [x] short lists, or work that mostly waits for the network
- [ ] sorting a million items
- [ ] the same calculation for every pixel

If your program only waits, more cores don't help. For this there is `async`. You learn it in region 20.
