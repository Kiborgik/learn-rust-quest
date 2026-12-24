#[derive(Debug, PartialEq)]
pub struct Book {
    pub title: &'static str,
    pub pages: u32,
}

pub const BOOKS: &[Book] = &[
    Book { title: "The Crab Codex", pages: 120 },
    Book { title: "Borrowing for Beginners", pages: 88 },
    Book { title: "The Lifetime Lexicon", pages: 300 },
];

pub fn find(prefix: &str) -> Option<&'static Book> {
    todo!()
}
