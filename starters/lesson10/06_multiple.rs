struct Finder<'a> {
    text: &'a str,
    query: &'a str,
}

impl<'a> Finder<'a> {
    fn find(&self) -> Option<&'a str> {
        self.text.split_whitespace().find(|w| w.contains(self.query))
    }

    fn highlight(&self) -> String {
        todo!()
    }
}

fn main() {
    let text = String::from("the bold crab sails the cold sea");
    let f = Finder { text: &text, query: "old" };
    println!("{:?}", f.find());
}
