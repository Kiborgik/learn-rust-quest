mod forge;

fn main() {
    let mut s = forge::Sword::new("Edge");
    s.sharpen();
    println!("{} has sharpness {}", s.name, s.sharpness());
}
