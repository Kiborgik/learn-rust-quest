---
skill: Mocks | A mock checks how often a call happens, and with which values.
test crates: mockall
---
# Count the Calls

> The fourth judge writes down every question that you ask the bank. "You ask far too often," she says.

A fake gives answers. A **mock** also checks how you call it: how often, and with which values. `mockall` writes it for you:

```rust,ignore
#[cfg_attr(test, mockall::automock)]
pub trait Post {
    fn send(&mut self, letter: &str) -> bool;
}

let mut post = MockPost::new();
post.expect_send().withf(|letter| letter.contains("gold")).times(1).return_const(true);
```

`cfg_attr(test, ...)` means "only in tests". So `MockPost` isn't in the real program.

If your code makes a call that the test doesn't expect, or one call too many, the test fails with a clear message.

Use a mock only if the call **itself** is important, for example if you take money or send a mail. If you check every small call, you have to change your tests all the time.

## Task

`pay_party` calls the bank again for every hero. Change it:

- If there are no heroes, return `Ok(0)` and don't call the bank.
- Ask for the balance **once**.
- If there isn't enough gold, return an `Err` with "not enough gold: need 60, have 50" and take nothing.
- Otherwise take the whole sum with **one** call, and return it. If the bank returns an error, return this error.

## Checks

```checks
use mockall::predicate::eq;

pays_in_one_go
    let mut bank = MockBank::new();
    bank.expect_balance().with(eq(7)).times(1).return_const(100u32);
    bank.expect_withdraw().with(eq(7), eq(60)).times(1).returning(|_, _| Ok(()));
    pay_party(&mut bank, 7, &[10, 20, 30]) == Ok(60)

refuses_when_poor
    let mut bank = MockBank::new();
    bank.expect_balance().times(1).return_const(50u32);
    bank.expect_withdraw().never();
    pay_party(&mut bank, 7, &[40, 20]) == Err("not enough gold: need 60, have 50".to_string())

nobody_to_pay
    let mut bank = MockBank::new();
    pay_party(&mut bank, 7, &[]) == Ok(0)

bank_errors_pass_through
    let mut bank = MockBank::new();
    bank.expect_balance().return_const(100u32);
    bank.expect_withdraw().returning(|_, _| Err("the vault is jammed".to_string()));
    pay_party(&mut bank, 7, &[5]) == Err("the vault is jammed".to_string())
```

## Hints

- `if wages.is_empty() { return Ok(0); }` and `let total: u32 = wages.iter().sum();`
- `let have = bank.balance(account);`
- `bank.withdraw(account, total)?;` and `Ok(total)`

## Solution

```diff src/lib.rs
 pub fn pay_party(bank: &mut impl Bank, account: u32, wages: &[u32]) -> Result<u32, String> {
-    let mut total = 0;
-    for &wage in wages {
-        let have = bank.balance(account);
-        if have < wage {
-            return Err(format!("not enough gold: need {wage}, have {have}"));
-        }
-        bank.withdraw(account, wage)?;
-        total += wage;
+    if wages.is_empty() {
+        return Ok(0);
     }
+    let total: u32 = wages.iter().sum();
+    let have = bank.balance(account);
+    if have < total {
+        return Err(format!("not enough gold: need {total}, have {have}"));
+    }
+    bank.withdraw(account, total)?;
```

## Quiz

When is a mock better than a simple fake?

- [ ] always
- [x] when you have to check that a call happened, how often, and with which values
- [ ] when the trait has only one method
- [ ] never

"We took the money exactly once" is a good reason for a mock. For a clock that always says "3 o'clock", a small fake is easier to read.
