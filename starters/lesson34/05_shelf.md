---
skill: Cache lines | Read memory in order: neighbors come from the cache.
uses: shelf.rs
golden: with .max_by_key
---
# Read in the Right Order

> The archive is in the cellar. You ask for one book, and the porter brings a whole box with sixteen books. "Maybe you need the next ones, too," he says.

Memory is much slower than your processor. So the processor never loads only one number. It loads a whole **line** of 64 bytes and keeps it in the **cache**. If your next number is in the same line, it is there at once. If not, the processor has to wait.

So the **order** in which you read can be more important than what you calculate:

```rust
let width = 4;
let tiles: Vec<u32> = (0..12).collect();
for row in tiles.chunks(width) {
    println!("{row:?}");
}
```

A grid in one `Vec` is in memory row after row. In a row, all numbers are next to each other. In a column, they are far away from each other.

For the same reason, a `Vec` is nearly always faster than a linked list. In a linked list, every item is at a different place.

In this quest, `Shelf` works like the memory. It counts the trips to the cellar.

## Task

1. `sum` adds all books, but it needs 64,000 trips. 4,000 are enough.
2. `brightest_row` returns the number of the row with the biggest sum. If two rows have the same sum, it returns the first one. If the shelf is empty, it returns `None`.

## Checks

```checks
the_whole_shelf
    let shelf = Shelf::new(640, 100);
    sum(&shelf) == 288_000
    println!("{} trips to the cellar. 4000 are enough.", shelf.trips());
    shelf.trips() <= 4000

the_brightest_row
    let shelf = Shelf::new(7, 5);
    brightest_row(&shelf) == Some(2)
    println!("{} trips to the cellar. 7 are enough.", shelf.trips());
    shelf.trips() <= 7

the_first_of_equals
    brightest_row(&Shelf::new(10, 3)) == Some(0)

an_empty_shelf
    let shelf = Shelf::new(0, 0);
    (sum(&shelf), brightest_row(&shelf)) == (0, None)
```

## Hints

- In `sum`, swap the two loops.
- `let light = |row: usize| (0..shelf.width).map(|column| shelf.book(row, column)).sum::<u32>();`
- If two are equal, `max_by_key` returns the **last** one. So go backwards: `(0..shelf.height).rev().max_by_key(|row| light(*row))`

## Solution

```diff
 fn sum(shelf: &Shelf) -> u32 {
     let mut total = 0;
-    for column in 0..shelf.width {
-        for row in 0..shelf.height {
+    for row in 0..shelf.height {
+        for column in 0..shelf.width {
@@
 fn brightest_row(shelf: &Shelf) -> Option<usize> {
-    todo!()
+    let light = |row: usize| (0..shelf.width).map(|column| shelf.book(row, column)).sum::<u32>();
+    (0..shelf.height).rev().max_by_key(|row| light(*row))
```

## Quiz

Two functions add the same numbers of a very big grid. Only the order of the loops is different. How much can this change the time?

- [ ] nothing, the work is the same
- [ ] about 1 percent
- [x] it can be several times slower
- [ ] the compiler always fixes it

Try it with 5,000 × 5,000 numbers in a release build. You only have to swap two lines.
