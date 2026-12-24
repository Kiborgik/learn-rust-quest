fn main() {
    let backpack = Vec::new();
    backpack.push("rope");
    backpack.push("torch");
    backpack.push("map");
    println!("Backpack: {:?}", backpack);

    let dropped = backpack.pop();
    println!("Dropped: {dropped}");

    let slot5 = match backpack[5] {
        Some(item) => item,
        None => "empty",
    };
    println!("Slot 5: {slot5}");

    println!("Items left: {}", backpack.len());
}
