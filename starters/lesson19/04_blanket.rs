mod gold;

use gold::Gold;
use std::fmt;

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for i32 {
    fn describe(&self) -> String {
        format!("<<{self}>>")
    }
}

fn main() {
    println!("{} {}", 7.describe(), Gold(3).describe());
}
