fn main() {
    let mut echo = 1;
    let mut shouts = 0;

    let loudest = loop {
        echo *= 2;
        shouts += 1;
        if echo > 100 {
            break;
        }
    };

    println!("After {shouts} shouts the echo reached {loudest}.");
}
