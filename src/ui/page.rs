use super::motion::{Film, picture, still};
use super::skin::{self, Role, colored};
use super::text::{cut, fit, visible};
use super::{flush, has_fever, plain, term};
use crate::ansi;
use std::cell::{Cell, RefCell};
use std::mem::take;

pub const NARROWEST: usize = 40;
const WIDEST: usize = 72;
const LEFT: usize = 48;
const GAP: &str = " │ ";
const USUAL_WINDOW: (usize, usize) = (80, 30);
const PROMPT_ROWS: usize = 4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Size {
    Big,
    Small,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot {
    pub size: Size,
    pub is_short: bool,
    plays: bool,
}

impl Shot {
    pub const BIG: Shot = Shot { size: Size::Big, is_short: false, plays: true };
    pub const SHORT: Shot = Shot { is_short: true, ..Shot::BIG };
    pub const SMALL: Shot = Shot { size: Size::Small, ..Shot::BIG };
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stage {
    pub room: usize,
    pub rows: usize,
    pub size: Size,
    pub left: usize,
    row: usize,
}

#[derive(Default)]
pub struct Page {
    pub lines: Vec<String>,
    stage: Option<Stage>,
    breaks: Vec<usize>,
}

struct Sheet {
    width: usize,
    page: Page,
    open: String,
}

thread_local! {
    static SHEETS: RefCell<Vec<Sheet>> = const { RefCell::new(Vec::new()) };
    static PRINTED: Cell<usize> = const { Cell::new(0) };
    static LAST: RefCell<Option<(Stage, Vec<String>)>> = const { RefCell::new(None) };
}

macro_rules! put {
    ($($text:tt)*) => {
        $crate::ui::put(&format!($($text)*))
    };
}

macro_rules! out {
    () => {
        $crate::ui::put("\n")
    };
    ($($text:tt)*) => {
        $crate::ui::put(&format!("{}\n", format_args!($($text)*)))
    };
}
pub fn put(text: &str) {
    let on_sheet = SHEETS.with_borrow_mut(|sheets| {
        let Some(sheet) = sheets.last_mut() else { return false };
        for (i, piece) in text.split('\n').enumerate() {
            if i > 0 {
                sheet.page.lines.push(take(&mut sheet.open));
            }
            sheet.open += piece;
        }
        true
    });
    if !on_sheet {
        lines_passed(text.matches('\n').count());
        print!("{}", skin::on_ground(text, true));
    }
}

pub fn lines_passed(count: usize) {
    PRINTED.set(PRINTED.get() + count);
}

pub fn capture(width: usize, draw: impl FnOnce()) -> Page {
    SHEETS.with_borrow_mut(|sheets| sheets.push(Sheet { width, page: Page::default(), open: String::new() }));
    draw();
    let mut sheet = SHEETS.with_borrow_mut(Vec::pop).expect("the sheet from above");
    if !sheet.open.is_empty() {
        sheet.page.lines.push(sheet.open);
    }
    sheet.page
}

fn row() -> usize {
    SHEETS.with_borrow(|sheets| sheets.last().map(|sheet| sheet.page.lines.len())).unwrap_or(PRINTED.get())
}

fn mark(stage: Option<Stage>) {
    SHEETS.with_borrow_mut(|sheets| {
        if let Some(sheet) = sheets.last_mut().filter(|_| stage.is_some()) {
            sheet.page.stage = stage;
        }
    });
}

pub fn stage(film: &dyn Film, shot: Shot) {
    if plain() {
        out!("  {}", film.in_words());
        return;
    }
    mark(Some(Stage { room: cols().max(film.size().0), rows: film.size().1, size: shot.size, left: 0, row: row() }));
    let picture = if shot.plays { picture(film, 0) } else { still(film) };
    picture.iter().for_each(|line| out!("{line}"));
}

impl Stage {
    fn moved(self, down: usize, right: usize) -> Stage {
        Stage { row: self.row + down, left: self.left + right, ..self }
    }

    pub fn up(self) -> Option<usize> {
        Some(PRINTED.get() - self.row).filter(|up| *up < window().1 && !plain())
    }
}

pub fn page(shots: &[Shot], draw: &dyn Fn(Shot)) -> Option<Stage> {
    let (width, height) = window();
    let take = |shot| capture(width - 1, || draw(shot));
    let is_narrow = |page: &Page| page.lines.iter().all(|line| visible(line) < width);
    let fits = |page: &Page| page.lines.len() + PROMPT_ROWS <= height && is_narrow(page);
    let mut pages: Vec<Page> = Vec::new();
    for shot in shots.iter().filter(|_| !plain()) {
        pages.push(take(*shot));
        if pages.last().is_some_and(fits) {
            break;
        }
    }
    if !pages.last().is_some_and(fits) {
        pages.push(Page { stage: None, ..take(Shot { plays: false, ..Shot::SMALL }) });
    }
    let page = pages.into_iter().min_by_key(|page| (!is_narrow(page), page.lines.len())).unwrap_or_default();
    clear();
    let top = PRINTED.get();
    page.lines.iter().for_each(|line| out!("{line}"));
    let whole = Stage { room: width - 1, rows: page.lines.len(), size: Size::Big, left: 0, row: top };
    LAST.set(Some((whole, page.lines.iter().map(|line| ansi::strip(line)).collect())));
    page.stage.map(|stage| stage.moved(top, 0))
}

pub fn last_page() -> Option<(Stage, Vec<String>)> {
    LAST.with_borrow(Clone::clone).filter(|(whole, _)| whole.up().is_some())
}

#[cfg(test)]
thread_local! {
    static WINDOW: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
}

#[cfg(test)]
pub fn in_window(size: (usize, usize), draw: &dyn Fn()) -> Vec<String> {
    LAST.set(None);
    WINDOW.set(Some(size));
    draw();
    WINDOW.set(None);
    LAST.take().map(|(_, lines)| lines).unwrap_or_default()
}

#[cfg(test)]
fn wanted_window() -> Option<(usize, usize)> {
    WINDOW.get()
}

#[cfg(not(test))]
fn wanted_window() -> Option<(usize, usize)> {
    None
}

pub fn window() -> (usize, usize) {
    let from = |name: &str| std::env::var(name).ok()?.parse().ok();
    wanted_window().or_else(term::size).or_else(|| Some((from("COLUMNS")?, from("LINES")?))).unwrap_or(USUAL_WINDOW)
}

fn room() -> usize {
    SHEETS.with_borrow(|sheets| sheets.last().map(|sheet| sheet.width)).unwrap_or_else(|| window().0 - 1)
}

pub fn cols() -> usize {
    room().clamp(NARROWEST, WIDEST)
}

fn columns_at(left: usize) -> Option<(usize, usize)> {
    let gap = visible(GAP);
    let whole = room().min(LEFT + gap + WIDEST);
    let right = whole.checked_sub(left + gap).filter(|right| *right >= NARROWEST)?;
    (whole >= LEFT + gap + LEFT && !plain()).then_some((left, right))
}

pub fn columns() -> Option<(usize, usize)> {
    columns_at(LEFT)
}

pub fn pair(left: impl FnOnce(), right: impl FnOnce()) {
    pair_at(LEFT, left, right);
}

pub fn pair_at(width: usize, left: impl FnOnce(), right: impl FnOnce()) {
    let Some((a, b)) = columns_at(width.max(LEFT)) else {
        left();
        rule();
        right();
        return;
    };
    let (left, right) = (capture(a, left), capture(b, right));
    let beyond = right.stage.map(|stage| stage.moved(0, a + visible(GAP)));
    mark(left.stage.or(beyond).map(|stage| stage.moved(row(), 0)));
    beside(&left.lines, &right.lines, a).iter().for_each(|line| out!("{line}"));
}

pub fn halves(left: impl FnOnce(), right: impl FnOnce()) {
    let whole = columns().map_or(0, |(a, b)| a + b);
    pair_at(whole / 2, left, right);
}

pub fn may_break() {
    SHEETS.with_borrow_mut(|sheets| {
        if let Some(sheet) = sheets.last_mut() {
            sheet.page.breaks.push(sheet.page.lines.len());
        }
    });
}

pub fn together(draw: impl FnOnce()) {
    may_break();
    capture(cols(), draw).lines.iter().for_each(|line| out!("{line}"));
}

pub fn spread(draw: impl FnOnce()) {
    if columns().is_none() {
        return draw();
    }
    let width = ((room() - visible(GAP)) / 2).min(WIDEST);
    let page = capture(width, draw);
    let higher = |at: usize| at.max(page.lines.len() - at);
    let middle = page.breaks.iter().copied().min_by_key(|at| higher(*at)).unwrap_or(page.lines.len());
    let (left, right) = page.lines.split_at(middle);
    beside(left, right, width).iter().for_each(|line| out!("{line}"));
}

pub fn beside(left: &[String], right: &[String], width: usize) -> Vec<String> {
    let line = |i: usize| {
        let side = |lines: &[String]| lines.get(i).cloned().unwrap_or_default();
        format!("{}{}{}", fit(&side(left), width), colored(Role::Line, GAP), side(right))
    };
    (0..left.len().max(right.len())).map(line).collect()
}

pub fn page_width() -> usize {
    columns().map_or(cols(), |(a, b)| a + visible(GAP) + b)
}

pub fn rule() {
    rule_with("", "");
}

pub fn rule_with(left: &str, right: &str) {
    if plain() {
        out!("{left}  {right}");
        return;
    }
    let width = page_width();
    let line = |length: usize| if has_fever() { flames(length) } else { colored(Role::Line, "─".repeat(length)) };
    let sign = |text: &str| if text.is_empty() { String::new() } else { format!(" {text} ") };
    let left = cut(&sign(left), width - 4);
    let right = Some(sign(right)).filter(|right| visible(&left) + visible(right) + 4 <= width).unwrap_or_default();
    let rest = width.saturating_sub(4 + visible(&left) + visible(&right));
    let corner = colored(if has_fever() { Role::Gold } else { Role::Line }, "◆");
    out!("{corner}{}{left}{}{right}{}{corner}", line(1), line(rest), line(1));
}

fn flames(length: usize) -> String {
    let flame = |place: usize| {
        let heat = (place as f32 * 0.7).sin() * 0.5 + 0.5;
        skin::paint(&skin::cell(skin::mix(Role::You, Role::Gold, heat), None, true, (place, 0)), "~")
    };
    (0..length).map(flame).collect()
}

pub fn clear() {
    put(if plain() { "\n\n" } else { "\x1b[2J\x1b[3J\x1b[H" });
    flush();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Canvas;

    struct Dot;

    impl Film for Dot {
        fn size(&self) -> (usize, usize) {
            (3, 1)
        }

        fn frames(&self) -> usize {
            1
        }

        fn draw(&self, _: usize, canvas: &mut Canvas) {
            canvas.write(0, 0, "o", Role::You);
        }
    }

    #[test]
    fn a_capture_keeps_lines_and_width() {
        let page = capture(50, || {
            assert_eq!(cols(), 50);
            put("one");
            out!(" and {}", 2);
            assert_eq!(capture(9, || out!("inside")).lines, ["inside"]);
            put("last");
        });
        assert_eq!((page.lines, page.stage), (vec!["one and 2".to_string(), "last".to_string()], None));
    }

    #[test]
    fn a_page_knows_where_its_stage_is() {
        let shot = Shot::BIG;
        let place = |page: &Page| page.stage.map(|stage| (stage.row, stage.left));
        let wide = capture(120, || {
            out!("top");
            pair(|| stage(&Dot, shot), || out!("text"));
        });
        assert_eq!((place(&wide), wide.lines.len()), (Some((1, 0)), 2));
        let on_the_right = capture(120, || pair(|| out!("text\nmore"), || (0..2).for_each(|_| stage(&Dot, shot))));
        assert_eq!(place(&on_the_right), Some((1, LEFT + 3)));
        let narrow = capture(60, || pair(|| out!("text"), || stage(&Dot, shot)));
        assert_eq!((place(&narrow), narrow.lines.len()), (Some((2, 0)), 3));
    }

    #[test]
    fn a_book_breaks_only_where_it_may() {
        let text = || {
            out!("title");
            for words in ["one\ntwo", "three"] {
                may_break();
                out!("{words}");
            }
            together(|| {
                out!("four");
                may_break();
                out!("five");
            });
        };
        let seen = |width: usize| -> Vec<String> {
            let page = capture(width, || spread(text));
            page.lines.iter().map(|line| ansi::strip(line).split_whitespace().collect::<Vec<_>>().join(" ")).collect()
        };
        assert_eq!(seen(120), ["title │ three", "one │ four", "two │ five"]);
        assert_eq!(seen(60), ["title", "one", "two", "three", "four", "five"]);
    }

    #[test]
    fn two_sides_stand_next_to_each_other() {
        let lines = beside(&["a".into()], &["b".into(), "c".into()], 3);
        let plain: Vec<String> = lines.iter().map(|line| ansi::strip(line)).collect();
        assert_eq!(plain, ["a   │ b", "    │ c"]);
    }
}
