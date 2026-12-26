fn main() {
    let level = " 7 ";

    level = level.trim().parse::<u32>().expect("the scroll is unreadable");

    level = level + 1;

    println!("Level up! You are now level {level}");
}
