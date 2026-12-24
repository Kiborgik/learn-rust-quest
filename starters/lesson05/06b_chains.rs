fn describe(path: &[&str]) -> String {
    match path {
        [] => String::from("nowhere"),
        [only] => format!("straight to the {only}"),
    }
}

fn may_pass(name: Option<&str>, gold: Option<u32>) -> bool {
    todo!()
}

fn toll(text: Option<&str>) -> u32 {
    todo!()
}

fn main() {
    println!("You walk {}.", describe(&["swamp", "bridge", "gate"]));
    println!("May Ferris pass? {}", may_pass(Some("Ferris"), Some(12)));
    println!("The toll is {}.", toll(Some("3")));
}
