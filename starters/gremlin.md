# Gremlin

The gremlin changes one sign in code that worked. The game tries it out first and only takes a
change that really breaks the program.

| Before | After | What it did |
|---|---|---|
| ` + ` | ` - ` | It turned a plus into a minus. |
| ` - ` | ` + ` | It turned a minus into a plus. |
| ` * ` | ` + ` | It turned a times into a plus. |
| ` / ` | ` * ` | It turned a division into a multiplication. |
| ` % ` | ` / ` | It turned the rest of a division into the division. |
| ` += ` | ` -= ` | Now it takes away instead of adding. |
| ` -= ` | ` += ` | Now it adds instead of taking away. |
| ` < ` | ` > ` | It turned the comparison around. |
| ` > ` | ` < ` | It turned the comparison around. |
| ` <= ` | ` < ` | Now the last value doesn't count any more. |
| ` >= ` | ` > ` | Now the first value doesn't count any more. |
| ` == ` | ` != ` | It turned "equal" into "not equal". |
| ` != ` | ` == ` | It turned "not equal" into "equal". |
| ` && ` | ` \|\| ` | It turned "and" into "or". |
| ` \|\| ` | ` && ` | It turned "or" into "and". |
| `..=` | `..` | Now the range ends one step too early. |
| `(0..` | `(1..` | Now the range starts one step too late. |
| ` 0..` | ` 1..` | Now the range starts one step too late. |
| `true` | `false` | It turned true into false. |
| `false` | `true` | It turned false into true. |
| `let mut ` | `let ` | It stole a `mut`. |
| `&mut ` | `&` | It stole a `mut` from a borrow. |
| `(&` | `(` | It stole a `&`. Now the value moves. |
| `.clone()` | `` | It stole a `.clone()`. Now the value moves. |
| `?;` | `;` | It stole a `?`. Now nobody looks at the error. |
| `Some(` | `Ok(` | It mixed up `Option` and `Result`. |
| ` => ` | ` -> ` | It turned the arrow of a `match` arm into the arrow of a function. |
| `"{}` | `"{:?}` | It changed how a value is printed. |
| `.max(` | `.min(` | It turned the biggest into the smallest. |
| `.min(` | `.max(` | It turned the smallest into the biggest. |
| `.push(` | `.insert(0, ` | Now new things come first instead of last. |
| `return ` | `` | It stole a `return`. |
