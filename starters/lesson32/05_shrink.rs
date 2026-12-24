fn shrink(input: &str, breaks: fn(&str) -> bool) -> String {
    todo!()
}

fn main() {
    let breaks = |text: &str| text.contains('<') && text.contains('>');
    println!("{:?}", shrink("the price is <b>7 gold</b>, sir", breaks));
}
