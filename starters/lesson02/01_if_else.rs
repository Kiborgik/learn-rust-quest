fn main() {
    let torches = 3;
    let gold = 120;
    let danger = 7;

    if torches {
        println!("The tunnel is lit.");
    }

    let path = if gold > 100 { "the golden tunnel" } else { 0 };
    println!("You take {path}.");

    let mood = if danger > 8 {
        "terrified"
    } else if danger > 5 {
        "nervous"
    } else {
        "calm"
    };
    println!("Ferris feels {mood}.");
}
