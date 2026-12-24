use std::ops::{Add, AddAssign, Mul};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Gold(u32);

impl Add for Gold {
    type Output = Gold;
    fn add(self, rhs: Gold) -> Gold {
        Gold(self.0 + rhs.0)
    }
}

fn main() {
    let mut purse = Gold(10) + Gold(5);
    purse += 3;
    println!("{:?}", purse * 2);
}
