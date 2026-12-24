struct Bookmark {
    page: u32,
    passage: &str,
}

impl Bookmark {
    fn passage(&self) -> &str {
        self.passage
    }

    fn word_count(&self) -> usize {
        self.passage.split_whitespace().count()
    }
}

fn first_sentence(text: &str) -> Bookmark<'_> {
    todo!()
}

fn main() {
    let book = String::from("It was a dark night. The crab walked on.");
    let mark = first_sentence(&book);
    println!("p.{}: {}", mark.page, mark.passage());
}
