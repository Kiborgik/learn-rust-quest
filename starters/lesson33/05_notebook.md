---
skill: Dynamic programming | Solve the small problems once and keep the answers.
---
# Write Down the Answers

> On a staircase, you can take one or two steps at a time. How many ways are there to go up? For 5 steps you can count them. For 90 steps, even a computer needs far too long. But there is a trick.

You can solve a big problem with smaller ones. The last move was one step or two steps. So add the ways for both:

```rust
fn ways(steps: u64) -> u64 {
    if steps < 2 { 1 } else { ways(steps - 1) + ways(steps - 2) }
}

println!("{}", ways(5));
```

This is right, but slow. `ways(90)` calls `ways(50)` more than 160 million times, and calculates it again each time.

So write every answer into a list, a kind of notebook. Start with the smallest problem:

```rust
fn ways(steps: usize) -> u64 {
    let mut notebook = vec![1, 1];
    for n in 2..=steps {
        notebook.push(notebook[n - 1] + notebook[n - 2]);
    }
    notebook[steps]
}

println!("{}", ways(90));
```

Now `ways(90)` needs only 90 steps. This is called **dynamic programming**. It is a big name for a simple idea: start with the small problems, and calculate each of them only once.

## Task

`fewest_coins` returns the smallest number of coins that make exactly this amount. You can use each kind of coin as often as you want. If it isn't possible, return `None`. Every coin is at least 1.

Don't always take the biggest coin first. With the coins [1, 3, 4], 6 gold is 3 + 3, and not 4 + 1 + 1.

## Checks

```checks
small_change
    fewest_coins(0, &[5]) == Some(0)
    fewest_coins(5, &[5]) == Some(1)
    fewest_coins(11, &[1, 5, 6]) == Some(2)
    fewest_coins(10, &[1, 5, 6]) == Some(2)
    fewest_coins(12, &[1, 5, 9]) == Some(4)

the_biggest_coin_is_not_always_right
    fewest_coins(6, &[1, 3, 4]) == Some(2)

not_possible
    fewest_coins(7, &[2, 4]) == None
    fewest_coins(3, &[]) == None

a_big_bill
    fewest_coins(2000, &[1, 7, 50, 99]) == Some(28)
    fewest_coins(1999, &[2, 4, 10]) == None
```

## Hints

- The notebook has one entry for each amount: `let mut fewest: Vec<Option<u32>> = vec![Some(0)];`
- For the amount `n`, try each coin as the **last** one. The rest is `n - coin`, and its answer is already in the notebook.
- `let best = coins.iter().filter(|coin| **coin <= n).filter_map(|coin| fewest[(n - coin) as usize]).min();`
- `fewest.push(best.map(|count| count + 1));`

## Solution

```diff
 fn fewest_coins(amount: u32, coins: &[u32]) -> Option<u32> {
-    todo!()
+    let mut fewest: Vec<Option<u32>> = vec![Some(0)];
+    for n in 1..=amount {
+        let best = coins.iter().filter(|coin| **coin <= n).filter_map(|coin| fewest[(n - coin) as usize]).min();
+        fewest.push(best.map(|count| count + 1));
+    }
+    fewest[amount as usize]
```

## Quiz

When does a notebook help?

- [ ] always
- [x] when you need the same small answer many times
- [ ] only with numbers
- [ ] when you need less memory

If you need each answer only once, a notebook only costs memory.
