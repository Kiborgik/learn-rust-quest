use super::plain;
use crate::ansi;
use crate::world::{Block, blocks, hex};
use std::env;
use std::fmt::Display;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

const TABLE: &str = include_str!("../../starters/skins.md");
pub const RESET: &str = "\x1b[0m";
const FILL: &str = "\x1b[K";
const ROLES: usize = 9;
const STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const DOTS: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
const SIXTEEN: [(Rgb, &str); 16] = [
    ([12, 12, 12], "30"),
    ([197, 15, 31], "31"),
    ([19, 161, 14], "32"),
    ([193, 156, 0], "33"),
    ([0, 55, 218], "34"),
    ([136, 23, 152], "35"),
    ([58, 150, 221], "36"),
    ([204, 204, 204], "37"),
    ([118, 118, 118], "90"),
    ([231, 72, 86], "91"),
    ([22, 198, 12], "92"),
    ([249, 241, 165], "93"),
    ([59, 120, 255], "94"),
    ([180, 0, 158], "95"),
    ([97, 214, 214], "96"),
    ([242, 242, 242], "97"),
];

pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Text,
    Soft,
    Line,
    You,
    Foe,
    Gold,
    Good,
    Bad,
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ink {
    Role(Role),
    Rgb(Rgb),
}

impl From<Role> for Ink {
    fn from(role: Role) -> Ink {
        Ink::Role(role)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Depth {
    Full,
    Table,
    Inks,
    Shades,
    Terminal,
}

const TOOL_COLORS: [Role; 16] = [
    Role::Text,
    Role::Bad,
    Role::Good,
    Role::Gold,
    Role::Link,
    Role::Foe,
    Role::Link,
    Role::Text,
    Role::Soft,
    Role::Bad,
    Role::Good,
    Role::Gold,
    Role::Link,
    Role::Foe,
    Role::Link,
    Role::Text,
];

const DEPTHS: &[(&str, Depth)] = &[
    ("full", Depth::Full),
    ("table", Depth::Table),
    ("inks", Depth::Inks),
    ("shades", Depth::Shades),
    ("terminal", Depth::Terminal),
];

#[derive(Clone, Debug, PartialEq)]
enum Paint {
    Rgb(Rgb),
    Code(String),
}

#[derive(Debug)]
pub struct Skin {
    pub name: String,
    pub about: String,
    depth: Depth,
    ground: Option<Rgb>,
    paints: Vec<Paint>,
}

static SKINS: OnceLock<Vec<Skin>> = OnceLock::new();
static WORN: AtomicUsize = AtomicUsize::new(0);

pub fn skins() -> &'static [Skin] {
    SKINS.get_or_init(|| {
        let is_table = |block| if let Block::Table(rows) = block { Some(rows) } else { None };
        let table = blocks(TABLE).into_iter().filter_map(is_table).next_back().unwrap_or_default();
        table.iter().skip(1).filter_map(|row| Skin::read(row)).collect()
    })
}

pub fn wear(name: &str) -> bool {
    let place = skins().iter().position(|skin| skin.name == name);
    if let Some(place) = place {
        WORN.store(place, Ordering::Relaxed);
    }
    place.is_some()
}

pub fn has_colors() -> bool {
    has_smooth_light() && !worn().is_grey()
}

pub fn has_smooth_light() -> bool {
    matches!(worn().depth, Depth::Full | Depth::Table)
}

pub fn worn() -> &'static Skin {
    let wanted = &skins()[WORN.load(Ordering::Relaxed)];
    let fallback = || skins().iter().find(|skin| skin.depth == Depth::Terminal).unwrap_or(wanted);
    if colors() < 256 { fallback() } else { wanted }
}

fn colors() -> u32 {
    static COLORS: OnceLock<u32> = OnceLock::new();
    *COLORS.get_or_init(|| {
        let is = |name: &str, known: &[&str]| env::var(name).is_ok_and(|v| known.iter().any(|k| v.contains(k)));
        let full = is("COLORTERM", &["truecolor", "24bit"])
            || is("TERM_PROGRAM", &["iTerm", "WezTerm", "vscode", "ghostty", "Hyper", "Tabby", "zed"])
            || is("TERM", &["direct", "kitty", "alacritty", "ghostty", "foot"])
            || cfg!(windows);
        match full {
            true => 1 << 24,
            false if is("TERM", &["256"]) => 256,
            false => 16,
        }
    })
}

impl Skin {
    fn read(row: &[String]) -> Option<Skin> {
        let [name, depth, ground, paints @ .., about] = row else { return None };
        let (_, depth) = DEPTHS.iter().find(|(name, _)| name == depth)?;
        let paint = |cell: &String| hex(cell).map_or(Paint::Code(cell.clone()), Paint::Rgb);
        let paints: Vec<Paint> = paints.iter().map(paint).collect();
        (paints.len() == ROLES).then(|| Skin {
            name: name.clone(),
            about: about.clone(),
            depth: *depth,
            ground: hex(ground),
            paints,
        })
    }

    fn code(&self, ink: Ink, place: (usize, usize), layer: Layer) -> String {
        match (ink, self.depth) {
            (Ink::Role(role), _) => match &self.paints[role as usize] {
                Paint::Code(code) => code.clone(),
                Paint::Rgb(color) => self.exact(*color, layer),
            },
            (Ink::Rgb(color), Depth::Full | Depth::Table) if self.is_grey() => {
                self.exact([(light(color) / 1000) as u8; 3], layer)
            }
            (Ink::Rgb(color), Depth::Full | Depth::Table) => self.exact(color, layer),
            (Ink::Rgb(color), Depth::Inks) => self.exact(nearest(color, self.own_colors()), layer),
            (Ink::Rgb(color), Depth::Shades) => self.exact(self.shade(color, place), layer),
            (Ink::Rgb(color), Depth::Terminal) => {
                layer.basic(SIXTEEN.iter().min_by_key(|(known, _)| distance(*known, color)).unwrap().1)
            }
        }
    }

    fn exact(&self, color: Rgb, layer: Layer) -> String {
        if self.depth == Depth::Table || colors() == 256 {
            format!("{};5;{}", layer.number(), in_table(color))
        } else {
            format!("{};2;{};{};{}", layer.number(), color[0], color[1], color[2])
        }
    }

    fn is_grey(&self) -> bool {
        self.paints.iter().all(|paint| matches!(paint, Paint::Rgb([r, g, b]) if r == g && g == b))
    }

    fn own_colors(&self) -> impl Iterator<Item = Rgb> {
        let paints =
            self.paints.iter().filter_map(|paint| if let Paint::Rgb(color) = paint { Some(*color) } else { None });
        self.ground.into_iter().chain(paints)
    }

    fn shade(&self, color: Rgb, (x, y): (usize, usize)) -> Rgb {
        let mut shades: Vec<Rgb> = self.own_colors().collect();
        shades.sort_by_key(|shade| light(*shade));
        shades.dedup();
        let steps = shades.len() as u32 - 1;
        let height = light(color) * steps * 16 / 255_000;
        let up = u32::from(height % 16 > DOTS[y % 4][x % 4]);
        shades[(height / 16 + up).min(steps) as usize]
    }

    fn base(&self) -> String {
        let front = self.code(Role::Text.into(), (0, 0), Layer::Front);
        match self.ground {
            Some(ground) => format!("\x1b[{};{front}m", self.exact(ground, Layer::Back)),
            None => String::new(),
        }
    }
}

#[derive(Clone, Copy)]
enum Layer {
    Front = 38,
    Back = 48,
}

impl Layer {
    fn number(self) -> u32 {
        self as u32
    }

    fn basic(self, code: &str) -> String {
        (code.parse::<u32>().unwrap_or_default() + self.number() - Layer::Front.number()).to_string()
    }
}

fn light([r, g, b]: Rgb) -> u32 {
    u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114
}

fn distance(a: Rgb, b: Rgb) -> u32 {
    a.iter().zip(b).map(|(a, b)| u32::from(a.abs_diff(b)).pow(2)).sum()
}

fn nearest(color: Rgb, all: impl Iterator<Item = Rgb>) -> Rgb {
    all.min_by_key(|other| distance(*other, color)).unwrap_or(color)
}

fn from_table(place: usize) -> Rgb {
    match place {
        232.. => [8 + 10 * (place - 232) as u8; 3],
        _ => [(place - 16) / 36, (place - 16) / 6 % 6, (place - 16) % 6].map(|step| STEPS[step]),
    }
}

fn in_table(color: Rgb) -> usize {
    (16..256).min_by_key(|place| distance(from_table(*place), color)).unwrap_or(16)
}

pub fn paint(code: &str, text: impl Display) -> String {
    if plain() || code.is_empty() { text.to_string() } else { format!("\x1b[{code}m{text}{RESET}") }
}

pub fn colored(role: Role, text: impl Display) -> String {
    if plain() { text.to_string() } else { paint(&worn().code(role.into(), (0, 0), Layer::Front), text) }
}

pub fn hex_of(role: Role) -> String {
    let with_colors =
        |skin: &&&'static Skin| matches!(skin.paints[role as usize], Paint::Rgb(_)) && skin.ground.is_some();
    let skin = [worn()].iter().find(with_colors).copied().unwrap_or(&skins()[0]);
    let Paint::Rgb([r, g, b]) = skin.paints[role as usize] else { return "#888888".into() };
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn ground() -> String {
    let [r, g, b] = worn().ground.or(skins()[0].ground).unwrap_or_default();
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn mix(from: Role, to: Role, part: f32) -> Ink {
    let paints = &worn().paints;
    let (Paint::Rgb(a), Paint::Rgb(b)) = (&paints[from as usize], &paints[to as usize]) else { return from.into() };
    let blend = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * part.clamp(0.0, 1.0)).round() as u8;
    Ink::Rgb([blend(a[0], b[0]), blend(a[1], b[1]), blend(a[2], b[2])])
}

pub fn cell(front: Ink, back: Option<Ink>, bold: bool, place: (usize, usize)) -> String {
    let skin = worn();
    let mut codes = vec![skin.code(front, place, Layer::Front)];
    codes.extend(back.map(|ink| skin.code(ink, place, Layer::Back)));
    codes.extend(bold.then(|| "1".to_string()));
    codes.retain(|code| !code.is_empty());
    codes.join(";")
}

pub fn on_ground(text: &str, to_the_edge: bool) -> String {
    let base = if plain() { String::new() } else { worn().base() };
    if base.is_empty() {
        return text.to_string();
    }
    let fill = if to_the_edge { FILL } else { "" };
    let text = text.replace(RESET, &format!("{RESET}{base}")).replace('\n', &format!("{fill}\n"));
    format!("{base}{text}{fill}")
}

pub fn undress() -> &'static str {
    if plain() { "" } else { "\x1b[0m\x1b[J" }
}

pub fn dress(text: &str) -> String {
    let skin = worn();
    if skin.depth == Depth::Terminal {
        return text.to_string();
    }
    let color = |code: &str| {
        let number: usize = match code.strip_prefix("38;5;").unwrap_or(code).parse().ok()? {
            number if code.starts_with("38;5;") && number < TOOL_COLORS.len() => number,
            number @ 30..=37 => number - 30,
            number @ 90..=97 => number - 82,
            _ => return None,
        };
        Some(format!("\x1b[{}m", skin.code(TOOL_COLORS[number].into(), (0, 0), Layer::Front)))
    };
    let piece = |(is_code, piece): (bool, &str)| {
        let code = piece.strip_prefix("\x1b[").and_then(|rest| rest.strip_suffix('m')).filter(|_| is_code);
        code.and_then(color).unwrap_or_else(|| piece.to_string())
    };
    ansi::parts(text).into_iter().map(piece).collect()
}

impl Skin {
    pub fn sample(&self) -> String {
        let base = format!("{RESET}{}", self.base());
        let front =
            |role: Role, text: &str| format!("{base}\x1b[{}m{text}", self.code(role.into(), (0, 0), Layer::Front));
        let words = [
            (Role::Text, "Rust"),
            (Role::Soft, "Quest"),
            (Role::You, "you"),
            (Role::Foe, "monster"),
            (Role::Gold, "gold"),
            (Role::Good, "✔"),
            (Role::Bad, "✘"),
        ];
        let words: Vec<String> = words.iter().map(|(role, text)| front(*role, text)).collect();
        format!("{base} {} {RESET}", words.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINES: usize = Role::Line as usize;

    fn contrast(a: Rgb, b: Rgb) -> f64 {
        let part = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        let bright = |[r, g, b]: Rgb| 0.05 + 0.2126 * part(r) + 0.7152 * part(g) + 0.0722 * part(b);
        bright(a).max(bright(b)) / bright(a).min(bright(b))
    }

    #[test]
    fn every_skin_is_good_to_read() {
        assert!(skins().len() > 5);
        for skin in skins().iter().filter(|skin| skin.depth != Depth::Terminal) {
            let ground = skin.ground.expect("a painted skin has a ground");
            for (role, paint) in skin.paints.iter().enumerate() {
                let Paint::Rgb(color) = paint else { panic!("{}: a color is missing", skin.name) };
                let wanted = [7.0, 4.5, 3.0][usize::from(role > 0) + usize::from(role == LINES)];
                let found = contrast(*color, ground);
                assert!(found >= wanted, "{}: color {role} has {found:.1}, not {wanted}", skin.name);
            }
        }
    }

    #[test]
    fn a_skin_keeps_to_its_depth() {
        for skin in skins() {
            let mut colors: Vec<Rgb> = skin.own_colors().collect();
            let in_the_table = colors.iter().all(|color| from_table(in_table(*color)) == *color);
            assert!(skin.depth != Depth::Table || in_the_table, "{}", skin.name);
            colors.sort_unstable();
            colors.dedup();
            assert!(skin.depth != Depth::Shades || colors.len() <= 4, "{}: {}", skin.name, colors.len());
        }
    }

    #[test]
    fn a_tool_speaks_in_the_colors_of_the_skin() {
        let keeps_its_own = worn().depth == Depth::Terminal;
        for code in ["31", "91", "38;5;9"] {
            let said = format!("\x1b[{code}mx\x1b[0m");
            assert_eq!(dress(&said), if keeps_its_own { said } else { colored(Role::Bad, "x") });
        }
        assert_eq!(dress("\x1b[1mbold\x1b[0m"), "\x1b[1mbold\x1b[0m");
    }

    #[test]
    fn shades_follow_the_light() {
        for skin in skins().iter().filter(|skin| skin.depth == Depth::Shades) {
            let mean =
                |level: u8| -> u32 { (0..16).map(|i| light(skin.shade([level; 3], (i % 4, i / 4)))).sum::<u32>() / 16 };
            let steps = [0, 60, 120, 180, 240].map(mean);
            assert!(steps.is_sorted() && steps[0] < steps[4], "{}: {steps:?}", skin.name);
        }
    }
}
