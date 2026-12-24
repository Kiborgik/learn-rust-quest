pub mod capture;

pub fn open_chest(gold: u32) -> u32 {
    if gold == 0 {
        println!("the chest was empty");
        0
    } else if gold > 1000 {
        println!("it was a mimic!");
        0
    } else {
        println!("chest opened");
        gold
    }
}
