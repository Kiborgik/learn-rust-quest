use super::{hud, lines};
use crate::player::{Award, Rule, Save, awards};
use crate::scene::{Lands, Place};
use crate::ui::*;
use crate::world::{Quest, Region, World};

const WIDEST: usize = 48;
const ROWS: usize = 13;
const BESIDE: usize = 9;

pub fn map(world: &World, save: &Save, here: &Region) -> Option<Stage> {
    page(&[Shot::BIG, Shot::SMALL], &|shot| {
        rule();
        pair(|| the_land(world, save, here, shot), || the_act(world, save, here));
    })
}

pub fn lands(world: &World, save: &Save, here: &Region, room: usize) -> Lands {
    let art = &world.art;
    let places = world.act_of(here).regions.iter().map(|region| {
        let done = cleared(save, region);
        let is_open = done > 0 || region.quests.iter().any(|quest| quest.id == save.at);
        let whole = region.quests.len();
        Place {
            number: region.number,
            land: art.land(&region.land),
            light: if is_open { 0.72 + 0.28 * done as f32 / whole as f32 } else { 0.0 },
            is_cleared: done == whole,
        }
    });
    let regions = &world.act_of(here).regions;
    let at = regions.iter().position(|region| region.quests.iter().any(|quest| quest.id == save.at));
    let part = |place: usize| cleared(save, &regions[place]) as f32 / regions[place].quests.len() as f32;
    let [sea, fog, haze] = ["sea", "fog", "haze"].map(|name| art.land(name));
    Lands {
        places: places.collect(),
        sea,
        fog,
        haze,
        here: at.map(|at| (at, part(at) / 2.0)),
        width: room.min(WIDEST),
        rows: ROWS,
    }
}

fn cleared(save: &Save, region: &Region) -> usize {
    region.quests.iter().filter(|quest| save.done.contains(&quest.id)).count()
}

fn the_land(world: &World, save: &Save, here: &Region, shot: Shot) {
    let (done, all) = (hud::done(world, save), world.quests().count() as u32);
    heading_with(&bold(gold("WORLD MAP")), &soft(format!("{done}/{all}")));
    out!("  {}\n", bar(done, all, cols().min(WIDEST) - 4));
    if shot.size == Size::Big && !plain() {
        stage(&lands(world, save, here, cols()), shot);
        out!();
    }
    for act in &world.acts {
        let won: usize = act.regions.iter().map(|region| cleared(save, region)).sum();
        let whole: usize = act.regions.iter().map(|region| region.quests.len()).sum();
        let is_here = act.regions.iter().any(|region| region.number == here.number);
        let mark = if won == whole {
            good("✔")
        } else if is_here {
            you("▶")
        } else {
            soft("·")
        };
        let title = if is_here { bold(&act.title) } else { soft(&act.title) };
        out!("  {mark} {} {}", fit(&title, 32), soft(format!("{won}/{whole}")));
    }
    say(2, lines::MAP_LEGEND, soft);
}

fn the_act(world: &World, save: &Save, here: &Region) {
    let act = world.act_of(here);
    let widest = |texts: &[String]| texts.iter().map(|text| visible(text)).max().unwrap_or(0);
    let names: Vec<String> = act.regions.iter().map(|region| region.name.clone()).collect();
    let mut paths: Vec<String> = act.regions.iter().map(|region| hud::path(region, save, &save.at)).collect();
    if widest(&paths) + widest(&names) + BESIDE > cols() {
        paths.iter_mut().for_each(|path| *path = path.replace(&soft("─"), ""));
    }
    let room = widest(&paths);
    heading(&act.title.to_uppercase());
    for (region, path) in act.regions.iter().zip(&paths) {
        let is_done = cleared(save, region) == region.quests.len();
        let style: Style = if region.number == here.number {
            |s| bold(s)
        } else if is_done {
            as_is
        } else {
            |s| soft(s)
        };
        let secret = if world.is_hidden(region) { gold(" ✦") } else { String::new() };
        let number = soft(format!("{:>2}", region.number));
        let line = format!("  {}  {number} {}{secret}", fit(path, room), style(region.name.clone()));
        out!("{}", cut(&line, cols()));
    }
    out!();
    details(save, here);
}

fn details(save: &Save, region: &Region) {
    heading_with(&bold(gold(region.name.to_uppercase())), "");
    say(2, &region.topic, soft);
    for quest in &region.quests {
        let is_done = save.done.contains(&quest.id);
        let mark = if is_done {
            good("✔")
        } else if save.at == quest.id {
            you("▶")
        } else {
            soft("·")
        };
        let title = if is_done { quest.brief.title.clone() } else { soft(&quest.brief.title) };
        let signs = [(&save.first_try, gold("★")), (&save.quiz_right, link("?")), (&save.hinted, soft("h"))];
        let earned = signs.iter().filter(|(set, _)| is_done && set.contains(&quest.id));
        let earned: String = earned.map(|(_, sign)| format!(" {sign}")).collect();
        out!("{}", cut(&format!("  {mark} {} {title}{earned}", soft(format!("{:<8}", quest.code))), cols()));
    }
    out!("  {} {}", soft("▸"), hud::notes_link(region));
    let can_repeat = |q: &&Quest| save.done.contains(&q.id) && save.hinted.contains(&q.id) && !q.is_staged();
    match region.quests.iter().find(can_repeat) {
        Some(quest) => {
            let how = format!("You won with a hint (h). To win without one, type `go {}`, then `restore`.", quest.code);
            say(2, &how, soft);
        }
        None => out!("  {} {}  {} {}", gold("★"), soft("first try"), link("?"), soft("quiz right")),
    }
}

pub fn trophies(world: &World, save: &Save) {
    let awards = awards(world);
    let star = |award: &Award| if save.awards.contains(&award.id) { gold("★") } else { soft("☆") };
    page(&[Shot::BIG], &|_| {
        let won = awards.iter().filter(|award| save.awards.contains(&award.id)).count();
        rule_with(&bold(gold("TROPHIES")), &soft(format!("{won}/{}", awards.len())));
        spread(|| {
            say(2, "★ Beat the boss, ★ clear the region without a hint, ★ answer every quiz right.", soft);
            out!();
            for region in world.regions() {
                may_break();
                let mine = awards.iter().filter(|award| award.region == Some(region.number));
                let stars: String = mine.map(star).collect();
                let name = if save.awards.contains(&region.trophy.id) {
                    bold(&region.trophy.name)
                } else {
                    soft(&region.trophy.name)
                };
                out!("{}", cut(&format!("  {stars} {} {name}", fit(&region.name, 28)), cols()));
            }
            out!();
            may_break();
            heading("MILESTONES");
            let is_secret = |award: &&Award| matches!(award.rule, Rule::Secret);
            for award in awards.iter().filter(|award| award.region.is_none() && !is_secret(award)) {
                may_break();
                say_after(
                    2,
                    &format!("{} ", star(award)),
                    as_is,
                    &format!("**{}** {}", award.name, award.about),
                    as_is,
                );
            }
            out!();
            may_break();
            heading("SECRETS");
            for award in awards.iter().filter(is_secret) {
                let is_found = save.awards.contains(&award.id);
                let text = if is_found { format!("**{}** {}", award.name, award.about) } else { "? ? ?".to_string() };
                say_after(2, &format!("{} ", star(award)), as_is, &text, if is_found { as_is } else { |s| soft(s) });
            }
            out!();
            say(2, &stats(world, save), soft);
        });
    });
}

fn stats(world: &World, save: &Save) -> String {
    let beasts = world.beasts.iter().filter(|b| save.beasts.contains_key(&b.code)).count();
    [
        format!("best streak {}", save.best_streak),
        format!("first tries {}", save.first_try.len()),
        format!("echoes {}", save.echoes_right),
        format!("beasts {beasts}/{}", world.beasts.len()),
    ]
    .join(" · ")
}
