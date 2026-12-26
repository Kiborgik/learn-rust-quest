---
skill: Snapshot tests | A snapshot shows what changed. Read it before you accept it.
test crates: insta
---
# A Picture of the Output

> The third judge paints a picture of your output, and next time she compares. One picture is different today. Another one is still empty.

Some output is long, for example a report or a table. You could write twenty `assert`s for it. Or you store the whole output in the test. This is called a **snapshot**:

```rust,ignore
insta::assert_snapshot!(render(&board), @r"
[ ] #1 Slay the slime
[x] #2 Find the cat
");
```

You work with it like this:

1. Write an empty snapshot: `@""`
2. Run the test and **read** the output.
3. If it is right, paste it into the test.

If the output changes one day, the test fails and shows you the lines with `-` and `+`. Then you decide: is it a mistake, or is the new output right?

## Task

1. The snapshot of the `board` is right, but the code is wrong. Read the difference and fix the code.
2. The snapshot of the `receipt` is empty. Run the test, read the output, and paste it into the test. You find the test at the end of the file.

## Checks

```checks
board
    let board = [(1, "Slay the slime", 50, false), (2, "Find the cat", 5, true), (3, "Guard the gate", 120, false)];
    insta::assert_snapshot!(render_board(&board), @r"
    [ ] #1 Slay the slime     50g
    [x] #2 Find the cat        5g
    [ ] #3 Guard the gate    120g
    ");

receipt
    let r = render_receipt("Ferris", &[("sword", 50), ("tiny hat", 7), ("potion", 12)]);
    insta::assert_snapshot!(r, @"");
```

## Hints

- The `x` is at the wrong quests.
- The lines with a `+` are the new output. Copy them **without** the `+`.
- Write `@r"`, then the lines, then `");`. Spaces on the left are fine if all lines have the same number of them.

## Solution

```diff src/lib.rs
 pub fn render_board(quests: &[Quest]) -> String {
     quests
         .iter()
         .map(|(id, title, gold, done)| {
-            let mark = if *done { ' ' } else { 'x' };
+            let mark = if *done { 'x' } else { ' ' };
@@ fn receipt
-        insta::assert_snapshot!(r, @"");
+        insta::assert_snapshot!(r, @r"
+        Receipt for Ferris
+          sword          50
+          tiny hat        7
+          potion         12
+          TOTAL          69
+        ");
```

## Quiz

You changed how the board looks, and you wanted this. Now the snapshot test fails. What do you do?

- [ ] delete the test
- [x] read the difference, and if it is right, store the new output
- [ ] undo your change
- [ ] ignore the test from now on

The test only shows you that something changed. If you always accept it without reading, the test doesn't help you.
