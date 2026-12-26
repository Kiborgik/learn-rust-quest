---
skill: Const generics | `[T; N]` works for every size, and Rust finds the `N`.
---
# Rooms of Every Size

> In this part of the palace, every room has another size. The size is a part of the type.

`[u32; 3]` and `[u32; 4]` are two different types. How do you write one function for both? With a **number** as a type parameter. This is called a **const generic**:

```rust
fn longest<const N: usize>(words: [&str; N]) -> usize {
    words.iter().map(|word| word.len()).max().unwrap_or(0)
}

println!("{} {}", longest(["ox", "tiger"]), longest(["a", "b", "c"]));
```

Rust finds `N` by itself. Structs can have such numbers too:

```rust
struct Shelf<const N: usize> {
    slots: [Option<String>; N],
}

impl<const N: usize> Shelf<N> {
    fn new() -> Self {
        Shelf { slots: [const { None }; N] }
    }
}

let shelf = Shelf::<4>::new();
println!("{}", shelf.slots.len());
```

You don't need a `Vec` for this. And if a size is wrong, the program doesn't compile.

## Task

1. `total` should take any number of dice.
2. In the `impl` for `Board`, `W` and `H` are missing.
3. `turned` turns the board: rows become columns. A 3 × 2 board becomes a 2 × 3 board, so the **type** changes as well.

## Checks

```checks
any_number_of_dice
    total([1, 2, 3]) == 6
    total([5; 10]) == 50
    total([]) == 0

boards
    Board::<3, 2>::new('.').tiles == [['.', '.', '.'], ['.', '.', '.']]
    Board::<3, 2>::AREA == 6

turning
    let board = Board { tiles: [['a', 'b', 'c'], ['d', 'e', 'f']] };
    board.turned().tiles == [['a', 'd'], ['b', 'e'], ['c', 'f']]
```

## Hints

- `fn total<const N: usize>(rolls: [u32; N]) -> u32`
- `impl<const W: usize, const H: usize> Board<W, H> {`
- The result of `turned` is a `Board<H, W>`. Start with a new one and copy the tiles in two loops: `turned.tiles[x][y] = self.tiles[y][x];`

## Solution

```diff
-fn total(rolls: [u32; 3]) -> u32 {
+fn total<const N: usize>(rolls: [u32; N]) -> u32 {
@@
 struct Board<const W: usize, const H: usize> {
     tiles: [[char; W]; H],
 }

-impl Board {
+impl<const W: usize, const H: usize> Board<W, H> {
@@
     fn new(fill: char) -> Self {
         Board { tiles: [[fill; W]; H] }
     }

-    fn turned(&self) -> Self {
-        todo!()
+    fn turned(&self) -> Board<H, W> {
+        let mut turned = Board::new(' ');
+        for y in 0..H {
+            for x in 0..W {
+                turned.tiles[x][y] = self.tiles[y][x];
+            }
+        }
+        turned
```

## Quiz

You pass a `Board<3, 2>` where a `Board<2, 3>` is wanted. When do you find out?

- [ ] when the program reads a tile that isn't there
- [x] when you build the program
- [ ] never, both have six tiles
- [ ] only in debug builds

The size is a part of the type. Libraries for math and graphics use this. So you can't multiply two matrices that don't fit.
