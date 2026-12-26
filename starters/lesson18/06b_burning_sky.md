---
skill: Heavy work | Hard math without neighbors is best for many cores.
open: src/main.rs
crates: rayon
---
# The Burning Sky

> Tonight you see a strange picture in the sky. You want to paint it before the sun comes up.

It is called the Mandelbrot set. For every point you repeat the same small calculation many times. No point needs the result of another one, so all cores can work at the same time.

For a point `cx`, `cy` you start with `x = 0` and `y = 0`. In each step:

```text
new x = x * x - y * y + cx
new y = 2 * x * y + cy
```

Count the steps until `x * x + y * y` is above 4. Some points never get there. Stop at `MOST_STEPS`.

## Task

1. Write `steps`.
2. All cores paint, but the rows come out in the wrong order. Fix the order, but still use all cores.

```output
............................................................
.................................,,,,,,,:,,,,,,,............
.............................,,,,,,,,,,,:;;:,,,,,,,.........
..........................,,,,,,,,,,,:++#@%;:,,,,,,,,.......
.......................,,,,,,,,,,,,,::;@@@@%::,,,,,,,,......
....................,,,,,,,,,,,;@@+@@@@@@@@@@@@;:*+*:,,.....
...............,,,,,,,,,,,,,,;@;@@@@@@@@@@@@@@@@@@+:,,,,....
.........,,,,,,,,:::,:+::,:::@@@@@@@@@@@@@@@@@@@@@@@#:,,,...
.....,,,,,,,,,,,,::%@@@@@%;;;@@@@@@@@@@@@@@@@@@@@@@@;,,,,,..
...,,,,,,,,,,,::@;@@@@@@@@@@$@@@@@@@@@@@@@@@@@@@@@@@:,,,,,..
...@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@@*::,,,,,,..
...,,,,,,,,,,,::@;@@@@@@@@@@$@@@@@@@@@@@@@@@@@@@@@@@:,,,,,..
.....,,,,,,,,,,,,::%@@@@@%;;;@@@@@@@@@@@@@@@@@@@@@@@;,,,,,..
.........,,,,,,,,:::,:+::,:::@@@@@@@@@@@@@@@@@@@@@@@#:,,,...
...............,,,,,,,,,,,,,,;@;@@@@@@@@@@@@@@@@@@+:,,,,....
....................,,,,,,,,,,,;@@+@@@@@@@@@@@@;:*+*:,,.....
.......................,,,,,,,,,,,,,::;@@@@%::,,,,,,,,......
..........................,,,,,,,,,,,:++#@%;:,,,,,,,,.......
.............................,,,,,,,,,,,:;;:,,,,,,,.........
.................................,,,,,,,:,,,,,,,............
............................................................
```

## Hints

- `let (mut x, mut y, mut n) = (0.0, 0.0, 0); while n < MOST_STEPS && x * x + y * y <= 4.0 { ... n += 1; } n`
- Both new values need the **old** `x` and `y`: `(x, y) = (x * x - y * y + cx, 2.0 * x * y + cy);`
- `for_each` prints whenever a thread is done. Let the threads return their row, `collect` them, then print.
- `let picture: Vec<String> = (0..HEIGHT).into_par_iter().map(row).collect();` and `println!("{}", picture.join("\n"));`

## Solution

```diff src/main.rs
 fn steps(cx: f64, cy: f64) -> usize {
-    todo!()
+    let (mut x, mut y, mut n) = (0.0, 0.0, 0);
+    while n < MOST_STEPS && x * x + y * y <= 4.0 {
+        (x, y) = (x * x - y * y + cx, 2.0 * x * y + cy);
+        n += 1;
+    }
+    n
@@
 fn main() {
-    (0..HEIGHT).into_par_iter().for_each(|line| println!("{}", row(line)));
+    let picture: Vec<String> = (0..HEIGHT).into_par_iter().map(row).collect();
+    println!("{}", picture.join("\n"));
```

## Quiz

Why is this picture perfect work for `rayon`?

- [ ] it needs a lot of memory
- [x] every point is a lot of math and needs nothing from its neighbors
- [ ] it has more rows than columns
- [ ] `f64` only works on several cores

The points don't wait for each other and don't share anything. With eight cores, such a job is nearly eight times faster.
