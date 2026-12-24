# Guests

These are your friends. All of their code has to work.

## The builder

```rust
use l30_07_boss::Castle;

let castle = Castle::plan().name("Crab Rock").tower("north").tower("west").build();
assert_eq!(castle.name(), "Crab Rock");
assert_eq!(castle.towers(), ["north", "west"]);
```

## The poet

```rust
use l30_07_boss::Castle;

let castle = Castle::plan().tower("moon").name(String::from("Owl Hall")).build();
assert_eq!(castle.feast(), "music in Owl Hall");
```

## The rich friend

```rust
use l30_07_boss::{Castle, Gold};

let mut castle = Castle::plan().name("Crab Rock").build();
castle.donate(Gold(50));
assert_eq!(castle.donate(Gold(20)).0, 70);
```

## The captain

```rust
use l30_07_boss::Castle;

let castle = Castle::plan().name("Crab Rock").tower("north").build();
let castle = castle.start_war();
assert_eq!(castle.towers().len(), 1);
let castle = castle.make_peace();
assert_eq!(castle.feast(), "music in Crab Rock");
```

# Burglars

They must not get in. None of their code should compile.

## The dreamer forgets the name

```rust,compile_fail
use l30_07_boss::Castle;

let castle = Castle::plan().tower("north").build();
```

## The cheater pays with a plain number

```rust,compile_fail
use l30_07_boss::Castle;

let mut castle = Castle::plan().name("Crab Rock").build();
castle.donate(50_u32);
```

## The thief takes the gold

```rust,compile_fail
use l30_07_boss::Castle;

let mut castle = Castle::plan().name("Crab Rock").build();
castle.gold = 0;
```

## The dancer wants a feast in a war

```rust,compile_fail
use l30_07_boss::Castle;

let castle = Castle::plan().name("Crab Rock").build();
castle.start_war().feast();
```

## The general wants two wars

```rust,compile_fail
use l30_07_boss::Castle;

let castle = Castle::plan().name("Crab Rock").build();
castle.start_war().start_war();
```

## The ghost uses the old castle

```rust,compile_fail
use l30_07_boss::Castle;

let castle = Castle::plan().name("Crab Rock").build();
let at_war = castle.start_war();
castle.feast();
```
