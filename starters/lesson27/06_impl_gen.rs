trait Zero {
    fn zero() -> Self;
    fn is_zero(&self) -> bool;
}

trait Kind {
    fn kind() -> &'static str;
}

macro_rules! impl_zero {
    ($t:ty) => {
        impl Zero for $t {
            fn zero() -> Self {
                0 as $t
            }
            fn is_zero(&self) -> bool {
                *self == Self::zero()
            }
        }
    };
}

impl_zero!(i32);

fn main() {
    println!("{}", i32::zero());
}
