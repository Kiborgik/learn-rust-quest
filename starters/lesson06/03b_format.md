---
skill: Formatting | After the `:` in `{}` you choose width, side and digits.
---
# The Price Board

> Every shop needs a price list. The columns have to be straight, so that people can read it.

After a `:` in the `{}` you write how the value should look:

| You write | You get |
|---|---|
| `{:<8}` | on the left, 8 wide |
| `{:>8}` | on the right |
| `{:^8}` | in the middle |
| `{:.2}` | two digits after the dot |
| `{:>8.2}` | on the right **and** two digits |
| `{:04}` | filled up with zeros |
| `{:#x}` `{:#010b}` | hexadecimal, binary |

The `#` adds `0x` or `0b` in front of the number.

It works with names too:

```rust
let (name, price) = ("rope", 3.5);
println!("[{name:<6}][{price:>7.2}]");
println!("room {:04}, code {:#x}", 42, 255);
```

```output
[rope  ][   3.50]
room 0042, code 0xff
```

## Task

Make the columns straight. Every column is 8 characters wide. The title "ITEM" is in the middle.

```output
|  ITEM  |   PRICE|
|apple   |    0.50|
|sword   |   49.99|
|dragon  | 1200.00|
Stall 007 is open.
Secret door: 0x2a = 00101010
```

## Hints

- The title row: `"|{:^8}|{:>8}|"`
- The rows: `"|{item:<8}|{price:>8.2}|"`
- `{:03}` turns 7 into 007.
- `{:#x}` for 0x2a, and `{:08b}` for eight binary digits.

## Solution

```diff
 fn main() {
-    println!("|{}|{}|", "ITEM", "PRICE");
+    println!("|{:^8}|{:>8}|", "ITEM", "PRICE");
     for (item, price) in [("apple", 0.5), ("sword", 49.99), ("dragon", 1200.0)] {
-        println!("|{item}|{price}|");
+        println!("|{item:<8}|{price:>8.2}|");
     }
-    println!("Stall {} is open.", 7);
-    println!("Secret door: {} = {}", 42, 42);
+    println!("Stall {:03} is open.", 7);
+    println!("Secret door: {:#x} = {:08b}", 42, 42);
```

## Quiz

What does `println!("[{:>5.1}]", 3.14159);` print?

- [ ] `[3.14159]`
- [ ] `[3.1  ]`
- [x] `[  3.1]`
- [ ] `[    3]`

`.1` means one digit after the dot, so you get `3.1`. `>5` makes it 5 characters wide and puts the text on the right side.
