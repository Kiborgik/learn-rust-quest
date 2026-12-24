trait Mentor {
    fn name(&self) -> String;
    fn subject(&self) -> String;
    fn years(&self) -> u32;
}

struct Elder {
    years: u32,
}

struct Sage;

impl Mentor for Elder {
    fn name(&self) -> String {
        String::from("Elder Oak")
    }
    fn subject(&self) -> String {
        String::from("patience")
    }
    fn years(&self) -> u32 {
        self.years
    }
}

impl Mentor for Sage {
    fn name(&self) -> String {
        String::from("The Sage")
    }
    fn subject(&self) -> String {
        String::from("everything")
    }
    fn years(&self) -> u32 {
        3
    }
}

fn main() {
    let e = Elder { years: 70 };
    println!("{} (wisdom {})", e.teach(), e.wisdom());
}
