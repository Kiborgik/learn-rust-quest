use std::borrow::Cow;

pub fn clean_name(name: &str) -> Cow<'_, str> {
    Cow::Owned(name.trim().to_lowercase())
}

pub fn escape(text: &str) -> Cow<'_, str> {
    todo!()
}

fn main() {
    println!("{} {}", clean_name("  Ferris "), escape("<b>hi</b>"));
}
