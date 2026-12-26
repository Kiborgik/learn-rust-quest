use super::hud;
use super::lines::several;
use super::win::share_of_rank;
use crate::player::{RANKS, STATS, Save, rank_index};
use crate::ui::{Role, ground, hex_of};
use crate::world::World;

const WIDE: usize = 520;
const HIGH: usize = 228;
const RIGHT: usize = 210;
const LINE: usize = 17;
const BAR: usize = 280;
const FONT: &str = "ui-monospace, 'Cascadia Mono', Consolas, Menlo, monospace";

fn safe(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn text((x, y): (usize, usize), size: usize, role: Role, is_bold: bool, words: &str) -> String {
    let weight = if is_bold { " font-weight=\"bold\"" } else { "" };
    let color = hex_of(role);
    format!(
        "<text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" fill=\"{color}\"{weight} xml:space=\"preserve\">{}</text>\n",
        safe(words)
    )
}

fn bar((x, y): (usize, usize), wide: usize, part: f32, role: Role) -> String {
    let filled = (part.clamp(0.0, 1.0) * wide as f32) as usize;
    let rect = |wide: usize, color: String, light: &str| {
        format!(
            "<rect x=\"{x}\" y=\"{y}\" width=\"{wide}\" height=\"8\" rx=\"4\" fill=\"{color}\" opacity=\"{light}\"/>\n"
        )
    };
    rect(wide, hex_of(Role::Line), "0.35") + &rect(filled.max(8), hex_of(role), "1")
}

pub fn card(world: &World, save: &Save) -> String {
    let art = &world.art;
    let crab = art.crab(&art.look(save.xp, &save.hat), "happy", 0);
    let title = format!("{} on the Rust Quest", save.crab_name());
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDE}\" height=\"{HIGH}\" viewBox=\"0 0 {WIDE} {HIGH}\" font-family=\"{FONT}\" role=\"img\" aria-label=\"{}\">\n<rect width=\"{WIDE}\" height=\"{HIGH}\" rx=\"14\" fill=\"{}\"/>\n<rect x=\"1\" y=\"1\" width=\"{}\" height=\"{}\" rx=\"13\" fill=\"none\" stroke=\"{}\"/>\n",
        safe(&title).replace('"', "&quot;"),
        ground(),
        WIDE - 2,
        HIGH - 2,
        hex_of(Role::Line),
    );
    let top = 34 + (7_usize.saturating_sub(crab.len())) * LINE;
    for (row, line) in crab.iter().enumerate() {
        svg += &text((24, top + row * LINE), 15, Role::You, true, line);
    }
    let index = rank_index(save.xp);
    svg += &text((RIGHT, 42), 24, Role::Text, true, save.crab_name());
    let class = save.class(world).map_or(String::new(), |class| format!(" · {}", class.name));
    svg += &text((RIGHT, 64), 14, Role::Gold, false, &format!("{}{class}", RANKS[index].name));
    svg += &bar((RIGHT, 76), BAR, share_of_rank(save.xp), Role::Gold);
    let done = hud::done(world, save);
    let bosses = world.regions().filter_map(|region| region.boss()).filter(|boss| save.done.contains(&boss.id)).count();
    let facts = [
        format!("{done}/{} quests", world.quests().count()),
        several(bosses, "boss"),
        several(save.awards.len(), "trophy"),
        several(save.golden.len(), "golden goal"),
        several(save.streak, "day") + " in a row",
        format!("{} XP", save.xp),
    ];
    for (place, fact) in facts.iter().enumerate() {
        svg += &text((RIGHT + place % 2 * 140, 108 + place / 2 * 20), 13, Role::Text, false, fact);
    }
    let most = save.stats().into_iter().max().unwrap_or(0).max(1) as f32;
    for (place, (name, value)) in STATS.iter().zip(save.stats()).enumerate() {
        let x = RIGHT + place * 72;
        svg += &text((x, 172), 10, Role::Soft, false, name);
        svg += &bar((x, 178), 62, value as f32 / most, Role::You);
    }
    for (place, region) in world.regions().enumerate() {
        let won = region.quests.iter().filter(|quest| save.done.contains(&quest.id)).count();
        let role = if won == region.quests.len() {
            Role::Good
        } else if won > 0 {
            Role::Gold
        } else {
            Role::Line
        };
        svg +=
            &format!("<circle cx=\"{}\" cy=\"{}\" r=\"4\" fill=\"{}\"/>\n", 28 + place * 13, HIGH - 20, hex_of(role));
    }
    svg + "</svg>\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world;

    #[test]
    fn a_card_is_whole_and_safe() {
        let world = world::open().unwrap();
        let save = Save { name: "<Olaf & \"Co\">".into(), xp: 5_000, ..Save::default() };
        let svg = card(world, &save);
        assert!(svg.contains("&lt;Olaf &amp; ") && !svg.contains("<Olaf"));
        assert_eq!(svg.matches("<text ").count(), svg.matches("</text>").count());
        assert_eq!(svg.matches("<circle ").count(), world.regions().count());
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
    }
}
