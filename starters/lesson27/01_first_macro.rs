fn tiles(side: u32) -> u32 {
    square!(side)
}

fn main() {
    println!("A room of 7 by 7 has {} tiles.", tiles(7));
}

macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}
