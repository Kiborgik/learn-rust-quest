use super::lines::several;
use crate::history::{Race, Step};
use crate::ui::*;
use crate::world::Quest;

const LABEL: usize = 7;
const FLAG: &str = "⚑";
const GHOST: &str = "◌";

fn share((stage, left): Step, all: &[Step]) -> f32 {
    let worst = all.iter().filter(|(other, _)| *other == stage).map(|(_, left)| *left).max().unwrap_or(1).max(1);
    let (from, room) = match stage {
        0 => return 1.0,
        1 => (0.5, 0.4),
        2 => (0.42, 0.06),
        _ => (0.0, 0.36),
    };
    from + room * (1.0 - left as f32 / (worst + 1) as f32)
}

fn lane(name: &str, steps: &[Step], tries: usize, all: &[Step], sign: &str, style: Style) {
    let room = cols().saturating_sub(LABEL + 6);
    let place = |step: Step| (share(step, all) * (room - 1) as f32) as usize;
    let passed: Vec<usize> = steps.iter().take(tries).map(|step| place(*step)).collect();
    let here = passed.last().copied().unwrap_or(0);
    let track: String = (0..room)
        .map(|at| {
            if at == here {
                sign
            } else if passed.contains(&at) {
                "•"
            } else if at < here {
                "━"
            } else {
                "─"
            }
        })
        .collect();
    out!("  {} {}{}", soft(fit(name, LABEL)), style(track), if here + 1 >= room { gold(FLAG) } else { soft(FLAG) });
}

pub fn race(race: &Race) {
    let all: Vec<Step> = race.theirs.iter().chain(&race.own).copied().collect();
    let rival = if race.rival.is_empty() { "ghost" } else { &race.rival };
    out!();
    lane("you", &race.own, race.own.len(), &all, "◉", you);
    lane(rival, &race.theirs, race.own.len(), &all, GHOST, soft);
}

pub fn challenge(quest: &Quest, tries: usize, code: &str) {
    out!();
    heading("A CHALLENGE FOR A FRIEND");
    say(
        2,
        &format!("**{} {}** in {}. Send them this line:", quest.code, quest.brief.title, several(tries, "try")),
        as_is,
    );
    out!("\n  {}\n", bold(gold(format!("go {code}"))));
    say(2, "They type it in Rust Quest and race against you, try by try.", soft);
}

pub fn result_of(race: &Race) -> String {
    let (own, theirs) = (race.own.len(), race.theirs.len());
    let rival = if race.rival.is_empty() { "Your ghost" } else { &race.rival };
    let needed = format!("{}, {} needed {theirs}.", several(own, "try"), rival.replace("Your", "your"));
    match own.cmp(&theirs) {
        std::cmp::Ordering::Less => format!("You win the race! {needed}"),
        std::cmp::Ordering::Equal => format!("A tie. Both of you needed {}.", several(own, "try")),
        std::cmp::Ordering::Greater => format!("{rival} was faster this time. {needed}"),
    }
}
