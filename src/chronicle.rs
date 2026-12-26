use crate::date::Date;
use crate::files;
use crate::player::today;
use std::path::PathBuf;
use std::{fs, io};

const TITLE: &str = "# The Chronicle\n";

pub fn place() -> PathBuf {
    files::save_folder().join("chronicle.md")
}

pub fn write(sentence: &str) -> io::Result<()> {
    let mut text = fs::read_to_string(place()).unwrap_or_else(|_| TITLE.to_string());
    let heading = format!("\n## {}\n\n", Date::of(today()));
    if !text.contains(&heading) {
        text += &heading;
    }
    fs::create_dir_all(files::save_folder())?;
    fs::write(place(), format!("{text}{sentence}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_has_one_heading_and_many_sentences() {
        files::empty_home();
        ["One.", "Two."].iter().for_each(|sentence| write(sentence).unwrap());
        let text = fs::read_to_string(place()).unwrap();
        assert!(text.starts_with(TITLE) && text.ends_with("\n\nOne.\nTwo.\n"), "{text}");
        assert_eq!(text.matches("\n## ").count(), 1);
    }
}
