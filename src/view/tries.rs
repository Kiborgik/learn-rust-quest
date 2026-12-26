use super::lines::several;
use super::moments::Show;
use crate::files;
use crate::history::{self, now};
use crate::scene::{Replay, Take};
use crate::ui::*;
use crate::world::{Quest, World};

const LISTED: usize = 12;
const ROOM: usize = 72;
const ROWS: usize = 13;
const UNITS: &[(u64, &str)] = &[(86_400, "day"), (3_600, "hour"), (60, "minute")];

pub fn ago(time: u64) -> String {
    let passed = now().saturating_sub(time);
    let unit = UNITS.iter().find(|(seconds, _)| passed >= *seconds);
    unit.map_or("just now".into(), |(seconds, unit)| format!("{} ago", several(passed / seconds, unit)))
}

fn state(shot: &history::Shot) -> (String, Role) {
    match shot.distance {
        (0, _) => ("won".into(), Role::Good),
        (3, errors) => (several(errors, "error"), Role::Bad),
        (_, left) => (format!("it builds, {left} left"), Role::Gold),
    }
}

pub fn tries(world: &World, quest: &Quest, shots: &[history::Shot]) -> Show {
    let code = |shot: &history::Shot| {
        let open = shot.files.iter().find(|(path, _)| *path == quest.open).or(shot.files.first());
        open.map_or(String::new(), |(_, text)| files::own_code(text).to_string())
    };
    let take = |(place, shot): (usize, &history::Shot)| {
        let (state, role) = state(shot);
        Take { title: format!("Try {}: {state}", place + 1), code: code(shot), role }
    };
    let film = Replay { takes: shots.iter().enumerate().map(take).collect(), room: ROOM.min(cols()), rows: ROWS };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule_with(&bold(gold("YOUR TRIES")), &soft(format!("{} {}", quest.code, quest.brief.title)));
        if shot.size == Size::Big && !plain() {
            stage(&film, shot);
            out!();
        }
        for (place, shot) in shots.iter().enumerate().skip(shots.len().saturating_sub(LISTED)) {
            let (state, role) = state(shot);
            let names: Vec<&str> = shot.codes.iter().map(|code| world.monster(code).name.as_str()).collect();
            let (number, state) = (bold(format!("{:>2}", place + 1)), fit(&colored(role, state), 20));
            let line = format!("  {number} {state} {} {}", soft(fit(&ago(shot.time), 15)), names.join(", "));
            out!("{}", cut(&line, cols()));
        }
        out!();
        say(2, "Type `back 2` to get the files of try 2 again. Your newest try stays in the list.", soft);
    });
    Show { stage, film: Box::new(film), tune: "" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_told_in_the_biggest_unit() {
        assert_eq!(
            [0, 70, 7_300, 200_000].map(|passed| ago(now() - passed)),
            ["just now", "1 minute ago", "2 hours ago", "2 days ago"]
        );
    }
}
