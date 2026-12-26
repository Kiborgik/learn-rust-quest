use crate::check::{self, Report};
use crate::files;
use crate::world::{OWN_FOLDER, Quest, World, own_world};
use std::path::PathBuf;
use std::{fs, io};

const TEMPLATE: &str = "template.md";

pub enum Made {
    New,
    Broken(String),
    TooEasy,
    Unsolved(Report),
    Ready,
}

pub fn place(name: &str) -> PathBuf {
    files::home().join(OWN_FOLDER).join(format!("{name}.md"))
}

pub fn file_name(name: &str) -> String {
    let sign = |sign: char| if sign.is_ascii_alphanumeric() { sign.to_ascii_lowercase() } else { '_' };
    name.trim().trim_end_matches(".md").chars().map(sign).collect()
}

pub fn find<'w>(world: &'w World, name: &str) -> Option<&'w Quest> {
    world.quests().find(|quest| quest.code == name)
}

pub fn make(name: &str) -> io::Result<Made> {
    let place = place(name);
    if !place.exists() {
        fs::create_dir_all(files::home().join(OWN_FOLDER))?;
        fs::copy(files::starters().join(TEMPLATE), place)?;
        return Ok(Made::New);
    }
    Ok(own_world(&files::home()).map_or_else(Made::Broken, |world| judge(&world, name)))
}

fn judge(world: &World, name: &str) -> Made {
    let Some(quest) = find(world, name) else { return Made::Broken(format!("I can't find {name}.")) };
    let settings = &quest.brief.settings;
    if !settings.crates.is_empty() || !settings.uses.is_empty() || quest.brief.code.is_none() {
        return Made::Broken("Your own quest needs a Code section, and it can't use crates or shared files.".into());
    }
    let solved = match files::solution(world, quest) {
        Ok(files) => files.into_iter().find(|file| file.path == quest.open),
        Err(problem) => return Made::Broken(format!("The solution doesn't fit the code. {problem}")),
    };
    let Some(solved) = solved else { return Made::Broken("The Solution section needs a diff block.".into()) };
    if check::trial(quest, &solved.shipped).passed() {
        return Made::TooEasy;
    }
    let report = check::trial(quest, &solved.solved);
    if report.passed() { Made::Ready } else { Made::Unsolved(report) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_template_is_a_good_quest() {
        files::empty_home();
        assert!(matches!(make("first").unwrap(), Made::New));
        assert!(matches!(make("first").unwrap(), Made::Ready));
        let text = fs::read_to_string(place("first")).unwrap();
        let change = |from: &str, to: &str| {
            fs::write(place("first"), text.replace(from, to)).unwrap();
            make("first").unwrap()
        };
        assert!(matches!(change("\n    a - b\n}", "\n    a + b\n}"), Made::Broken(_)));
        assert!(matches!(change("+    a + b", "+    a * b"), Made::Unsolved(_)));
        assert!(matches!(change("## Task", "## Tusk"), Made::Broken(problem) if problem.contains("Task")));
        assert!(matches!(change("add(2, 3) == 5\n    ", ""), Made::TooEasy));
    }

    #[test]
    fn a_name_becomes_a_file() {
        assert_eq!([" My Bakery.md", "a/../b"].map(file_name), ["my_bakery", "a____b"]);
    }
}
