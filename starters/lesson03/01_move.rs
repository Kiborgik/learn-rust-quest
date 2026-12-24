fn inspect(sword: String) -> String {
    println!("The smith inspects {sword}.");
    sword
}

fn main() {
    let sword = String::from("Rusty Blade");
    let heirloom = sword;

    println!("Father's sword: {sword}");

    inspect(heirloom);

    println!("Ferris now wields {heirloom}.");
}
