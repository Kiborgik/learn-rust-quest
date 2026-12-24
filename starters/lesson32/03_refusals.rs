#[cfg(test)]
mod mimics;

fn withdraw(balance: u32, amount: u32) -> Result<u32, String> {
    if amount == 0 {
        return Err("nothing to take".to_string());
    }
    balance.checked_sub(amount).ok_or_else(|| format!("{} gold short", amount - balance))
}

fn examine(withdraw: fn(u32, u32) -> Result<u32, String>) {
    assert_eq!(withdraw(50, 20), Ok(30));
}

fn main() {
    examine(withdraw);
    println!("The real one passes.");
}
