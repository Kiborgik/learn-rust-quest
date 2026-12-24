macro_rules! count {
    () => {
        1usize
    };
    ($head:tt $($tail:tt)*) => {
        1usize + count!($($tail)*)
    };
}

macro_rules! sum {
    ($($t:tt)*) => {
        0
    };
}

const PARTY_SIZE: usize = count!(Ferris Lumi Corro);

fn main() {
    println!("party of {PARTY_SIZE}, loot {}", sum!(1, 2, 3));
}
