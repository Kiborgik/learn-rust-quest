use super::hud;
use super::lines::several;
use super::moments::Show;
use super::win::share_of_rank;
use crate::chronicle;
use crate::date::Date;
use crate::player::{RANKS, STATS, Save, rank_index, today};
use crate::scene::Portrait;
use crate::ui::*;
use crate::world::World;
use std::fs;

const ROOM: usize = 48;
const WEEKS: u32 = 12;
const DAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
const FLAMES: [u32; 6] = [1, 3, 7, 14, 30, 100];
const SHADES: [(u32, &str); 5] = [(6, "██"), (4, "▓▓"), (2, "▒▒"), (1, "░░"), (0, "··")];
const BAR: usize = 16;
const NEWBORN: &str = "Nobody knows yet what this crab can do.";

fn weekday(day: u32) -> u32 {
    (day + 3) % 7
}

pub fn me(world: &World, save: &Save) -> Show {
    let art = &world.art;
    let look = art.look(save.xp, &save.hat);
    let size = FLAMES.iter().filter(|days| save.streak >= **days).count();
    let film = |room: usize| Portrait {
        awake: art.crab(&look, "calm", 0),
        blinking: art.crab(&look, "asleep", 0),
        friend: save.friend().map(|code| world.monster(code).face.tame().mini()).unwrap_or_default(),
        flames: [0, 1]
            .iter()
            .filter(|_| size > 0)
            .map(|pose| art.prop(&format!("flame {size}"), *pose).to_vec())
            .collect(),
        room: room.min(ROOM),
    };
    let stage = page(&[Shot::BIG, Shot::SMALL], &|shot| {
        let rank = RANKS[rank_index(save.xp)].name;
        rule_with(
            &bold(gold(save.crab_name().to_uppercase())),
            &soft(format!("{rank} · {}/{}", hud::done(world, save), world.quests().count())),
        );
        let left = || {
            if shot.size == Size::Big && !plain() {
                stage(&film(cols()), shot);
            }
            character(world, save);
        };
        pair(left, || {
            streak(save);
            wardrobe(world, save);
            story();
        });
    });
    let room = stage.map_or(ROOM, |stage| stage.room);
    Show { stage, film: Box::new(film(room)), tune: "" }
}

fn character(world: &World, save: &Save) {
    let class = save.class(world);
    out!("  {}", bold(you(class.map_or("Newborn", |class| &class.name))));
    say(2, class.map_or(NEWBORN, |class| &class.about), soft);
    out!();
    let most = save.stats().into_iter().max().unwrap_or(0).max(1);
    for (name, value) in STATS.iter().zip(save.stats()) {
        out!("  {} {} {value}", fit(name, 9), bar_with(value, most, BAR, you));
    }
    out!();
    let part = (share_of_rank(save.xp) * 100.0) as u32;
    out!("  {} {} {} XP", fit("XP", 9), bar_with(part, 100, BAR, gold), save.xp);
    if let Some(next) = RANKS.get(rank_index(save.xp) + 1) {
        out!("  {}", soft(format!("{} XP to {}", next.xp - save.xp, next.name)));
    }
}

fn streak(save: &Save) {
    heading("YOUR FLAME");
    match save.streak {
        0 => say(2, "A new flame starts with your next win.", as_is),
        days => say(2, &format!("**{}** in a row. Your longest: {}.", several(days, "day"), save.best_streak), as_is),
    }
    if save.torches > 0 {
        say(2, &format!("You carry {}. Each one saves a day that you miss.", several(save.torches, "torch")), soft);
    }
    out!();
    let now = today();
    let first = now - weekday(now) - 7 * (WEEKS - 1);
    for (row, name) in DAYS.iter().enumerate() {
        let cell = |week: u32| {
            let day = first + 7 * week + row as u32;
            let wins = save.days.get(&day.to_string()).copied().unwrap_or(0);
            let (_, shade) = SHADES.iter().find(|(least, _)| wins >= *least).unwrap_or(&SHADES[4]);
            match (day > now, wins) {
                (true, _) => "  ".to_string(),
                (_, 0) => soft(shade),
                _ => good(shade),
            }
        };
        out!("  {} {}", soft(name), (0..WEEKS).map(cell).collect::<Vec<_>>().join(" "));
    }
    out!("  {}\n", soft(format!("since {}", Date::of(first))));
}

fn wardrobe(world: &World, save: &Save) {
    let art = &world.art;
    let owned: Vec<&str> = art.hats().filter(|hat| save.has_hat(art, hat)).collect();
    heading("HATS");
    let names: Vec<String> =
        owned.iter().map(|hat| if *hat == save.hat { bold(gold(hat)) } else { hat.to_string() }).collect();
    flow(2, &names, &soft(" · "));
    let left = art.hats().count() - owned.len();
    say(
        2,
        &format!(
            "Type `hat {}` to wear one, or `name Olaf` to give your crab a name. {left} more hats are out there.",
            owned.last().unwrap_or(&"egg")
        ),
        soft,
    );
    out!();
}

fn story() {
    let text = fs::read_to_string(chronicle::place()).unwrap_or_default();
    let last = text.lines().rfind(|line| !line.is_empty() && !line.starts_with('#'));
    if let Some(last) = last {
        heading("YOUR STORY");
        say(2, &format!("...{last}"), as_is);
        let place = chronicle::place();
        out!("  {} {}", soft("▸"), file_link(&place, soft(crate::files::short(&place))));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weeks_start_on_monday() {
        assert_eq!([0, 4, 20_813].map(|day| DAYS[weekday(day) as usize]), ["Th", "Mo", "Sa"]);
    }
}
