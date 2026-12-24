fn lines_with<'t>(book: &'t str, word: &str) -> impl Iterator<Item = &'t str> {
    let word = word.to_lowercase();
    book.lines().filter(move |line| line.to_lowercase().contains(&word))
}

fn page_numbers(last: &u32) -> impl Iterator<Item = u32> {
    1..=*last
}

fn letters(title: &str) -> impl Iterator<Item = char> {
    title.to_uppercase().chars().filter(|c| c.is_alphabetic())
}

fn main() {
    let book = String::from("Be kind.\nRest.\nBe brave.");
    let hits = {
        let word = String::from("be");
        lines_with(&book, &word)
    };
    println!("{:?}", hits.collect::<Vec<_>>());
    println!("{:?} {}", page_numbers(&3).collect::<Vec<_>>(), letters("Rust!").collect::<String>());
}
