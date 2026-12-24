#[cfg_attr(test, mockall::automock)]
pub trait Bank {
    fn balance(&self, account: u32) -> u32;
    fn withdraw(&mut self, account: u32, amount: u32) -> Result<(), String>;
}

pub fn pay_party(bank: &mut impl Bank, account: u32, wages: &[u32]) -> Result<u32, String> {
    let mut total = 0;
    for &wage in wages {
        let have = bank.balance(account);
        if have < wage {
            return Err(format!("not enough gold: need {wage}, have {have}"));
        }
        bank.withdraw(account, wage)?;
        total += wage;
    }
    Ok(total)
}
