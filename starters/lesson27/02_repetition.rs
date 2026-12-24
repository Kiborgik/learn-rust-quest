use std::collections::HashMap;

macro_rules! hashmap {
    ($($key:expr => $value:expr),*) => {
        HashMap::from([$( ($key, $value) ),*])
    };
}

macro_rules! max_of {
    ($x:expr) => {
        $x
    };
}

fn main() {
    let prices = hashmap! { "sword" => 50, "shield" => 30 };
    println!("{prices:?}, best: {}", max_of!(3));
}
