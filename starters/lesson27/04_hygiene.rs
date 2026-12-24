macro_rules! swap {
    ($a:ident, $b:ident) => {
        let tmp = $a;
        $a = $b;
        $b = tmp;
    };
}

macro_rules! bind {
    ($name:ident = $value:expr) => {
        let power = $value;
    };
}

mod spells {
    macro_rules! bolt {
        ($target:expr) => {
            format!("⚡ {} takes {} damage", $target, 10)
        };
    }
}

fn main() {
    let (mut a, mut b) = (1, 2);
    swap!(a, b);
    println!("{a} {b}");
}
