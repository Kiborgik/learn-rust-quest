use std::marker::PhantomData;
use std::ops::Add;

struct Gold;
struct Silver;

#[derive(Debug, PartialEq)]
struct Money<C> {
    amount: u32,
}

impl<C> Money<C> {
    fn new(amount: u32) -> Self {
        Money { amount }
    }
}

impl<C> Add for Money<C> {
    type Output = Money<C>;
    fn add(self, rhs: Money<C>) -> Money<C> {
        Money::new(self.amount + rhs.amount)
    }
}

fn main() {
    let purse: Money<Gold> = Money::new(3) + Money::new(2);
    println!("{} silver", purse.into_silver().amount);
}
