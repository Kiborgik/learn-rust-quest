fn shout(name: &String) -> String {
    name.to_uppercase() + "!"
}

fn make_title(name: &str) -> String {
    "Sir " + name
}

fn new_scroll() -> String {
    "Blank scroll"
}

fn main() {
    println!("{}", shout("ferris"));
    println!("{}", make_title("Ferris"));
    println!("{}", new_scroll());
}
