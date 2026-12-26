use super::verdict::verdict;
use crate::files;
use crate::maker::{Made, place};
use crate::ui::*;
use crate::world::{Quest, World};
use std::io;

pub fn own_quests(own: &World) {
    let quests: Vec<&Quest> = own.quests().collect();
    page(&[Shot::BIG], &|_| {
        rule_with(&bold(gold("YOUR OWN QUESTS")), "");
        for quest in &quests {
            out!("  {} {}  {}", gold("▸"), bold(&quest.code), soft(&quest.brief.title));
        }
        if quests.is_empty() {
            say(2, "You have not made a quest yet.", as_is);
        }
        out!();
        for (key, what) in
            [("make bakery", "makes a new quest called bakery, or checks it if it exists"), ("play bakery", "plays it")]
        {
            out!("  {}  {what}", bold(format!("{key:<11}")));
        }
        out!();
        say(
            2,
            "A quest is one file. Send it to a friend. They put it into their `my-quests` folder and type `play` and its name.",
            soft,
        );
        rule();
    });
}

pub fn made(name: &str, made: io::Result<Made>) {
    let place = place(name);
    let shown = file_link(&place, link(files::short(&place)));
    out!();
    match made {
        Ok(Made::New) => {
            out!("  {} {shown}", gold("★ A new quest:"));
            say(2, &format!("Change everything in it. Then type `make {name}` again, and I check it."), as_is);
        }
        Ok(Made::Broken(problem)) => {
            out!("  {} {shown}", bad("✘ Not yet:"));
            say(2, &problem, as_is);
        }
        Ok(Made::TooEasy) => {
            out!("  {} {shown}", bad("✘ Too easy:"));
            say(
                2,
                "The code in the Code section already wins. Break something in it, or add a check that it fails.",
                as_is,
            );
        }
        Ok(Made::Unsolved(report)) => {
            out!("  {} {shown}", bad("✘ Nobody can win it:"));
            say(2, "Your own solution doesn't pass. This is what comes out:", as_is);
            out!();
            verdict(crate::world::open().expect("the world is open"), &report, 0);
        }
        Ok(Made::Ready) => {
            out!("  {} {shown}", bold(gold("★ It works:")));
            say(
                2,
                &format!("The code fails, and your solution wins. Type `play {name}`, or send the file to a friend."),
                as_is,
            );
        }
        Err(problem) => out!("  {} {problem}", bad("✘")),
    }
}
