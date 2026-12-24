fn buy_potion(gold: u32, price: u32) -> Result<u32, String> {
    if gold < price {
        Err(format!("need {} more gold", price - gold))
    }
    gold - price
}

fn parse_level(text: &str) -> Result<u32, String> {
    todo!()
}

fn main() {
    match buy_potion(10, 25) {
        Ok(left) => println!("Bought! {left} gold left"),
        Err(e) => println!("Can't buy: {e}"),
    }
}
