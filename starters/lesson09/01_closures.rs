fn apply(f, x: u32) -> u32 {
    f(x)
}

fn power_up(base: u32, multiplier: u32) -> u32 {
    let boost = |x| x * 1;
    apply(boost, base)
}

fn apply_n(f: impl Fn(u32) -> u32, x: u32, n: u32) -> u32 {
    todo!()
}

fn triple(x: u32) -> u32 {
    x * 3
}

fn main() {
    println!("{}", apply(|x| x + 1, 41));
    println!("{}", power_up(5, 4));
    println!("{}", apply_n(triple, 1, 3));
}
