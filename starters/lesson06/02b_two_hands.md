---
skill: Two items at once | `swap` borrows a list only once and changes two items.
golden: with .swap
---
# Two Changes at Once

> Lumi is hurt, and Ferris has a potion. Now you have to change two heroes at the same time.

You know the rule: many readers or **one** writer. For Rust, a list is one single thing. So you can't have two `&mut` into the same list, even for two different positions:

```rust,compile_fail
let mut hp = [90, 5, 40];
let a = &mut hp[0];
let b = &mut hp[1];
*a -= 10;
*b += 10;
```

Rust doesn't look at the numbers 0 and 1. It only sees that you borrow the same list twice. There are three ways to solve this:

| You want to | Write |
|---|---|
| change one after the other | `hp[0] -= 10; hp[1] += 10;` |
| swap two items | `hp.swap(0, 1)` |
| change both at the same time | `hp.get_disjoint_mut([0, 1])` |

```rust
let mut hp = [90, 5, 40];
if let Ok([a, b]) = hp.get_disjoint_mut([0, 1]) {
    *a -= 10;
    *b += 10;
}
println!("{hp:?}");
```

"Disjoint" means that the two positions are different. If they are the same, or if one doesn't exist, you get an `Err`.

## Task

1. `trade_places` tries to move heroes out of the list. Use a method of the list instead.
2. `help` needs two heroes at once: one gives a potion, the other one drinks it. If it's the same hero twice, or one of them doesn't exist, nothing happens and the answer is `false`.

## Checks

```checks
fn camp() -> [Hero; 3] {
    [
        Hero { name: "Ferris", hp: 90, potions: 2 },
        Hero { name: "Lumi", hp: 5, potions: 0 },
        Hero { name: "Corro", hp: 40, potions: 1 },
    ]
}

trading
    let mut party = camp();
    trade_places(&mut party, 0, 2);
    (party[0].name, party[1].name, party[2].name) == ("Corro", "Lumi", "Ferris")

helping
    let mut party = camp();
    help(&mut party, 0, 1)
    (party[0].potions, party[1].hp) == (1, 25)

no_potion_left
    let mut party = camp();
    !help(&mut party, 1, 0)
    party == camp()

nobody_there
    let mut party = camp();
    !help(&mut party, 0, 0)
    !help(&mut party, 0, 9)
    party == camp()
```

## Hints

- `trade_places` is one line. The list has a method for it.
- `help` needs both at the same time: `party.get_disjoint_mut([helper, friend])`
- `if let Ok([helper, friend]) = party.get_disjoint_mut([helper, friend]) { give_potion(helper, friend) } else { false }`

## Solution

```diff
 fn trade_places(party: &mut [Hero], a: usize, b: usize) {
-    let first = party[a];
-    party[a] = party[b];
-    party[b] = first;
+    party.swap(a, b);
@@
 fn help(party: &mut [Hero], helper: usize, friend: usize) -> bool {
-    give_potion(&mut party[helper], &mut party[friend])
+    if let Ok([helper, friend]) = party.get_disjoint_mut([helper, friend]) {
+        give_potion(helper, friend)
+    } else {
+        false
+    }
```

## Quiz

Why may `hp.swap(0, 1)` do what two `&mut` can't?

- [ ] it makes a copy of the list first
- [x] it borrows the list only once and changes both items
- [ ] it turns the borrow checker off
- [ ] numbers don't have to be borrowed

There is only one call, so there is only one `&mut`. The standard library changes both positions for you.
