fn main() {
    let level = " 7 ";

    let level = level.trim().parse().expect("the scroll is unreadable");

    let level = level + 1;

    println!("Level up! You are now level {level}");
}
