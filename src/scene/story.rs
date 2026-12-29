use super::{between, ease};
use crate::ui::{Canvas, Film, Role, reading, visible};

const MOST_BOXES: usize = 3;
const NAMES: i32 = 2;
const TOP: i32 = 3;
const ROWS: usize = 9;
const MOST_GAP: usize = 12;
const BLINKS: usize = 4;

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Box { name: String, content: String },
    Move { from: usize, to: usize, comes_back: bool },
    Change { place: usize, content: String },
    Arrow { from: usize, to: usize, sign: String },
    Cut { from: usize, to: usize },
    Lock(usize),
    Gone(usize),
    Mark { place: usize, words: String },
}

#[derive(Clone, Default)]
struct Chest {
    name: String,
    content: String,
    is_locked: bool,
    is_gone: bool,
    mark: String,
}

#[derive(Clone, Default)]
struct Picture {
    boxes: Vec<Chest>,
    arrows: Vec<(usize, usize, String, bool)>,
}

pub struct Story {
    steps: Vec<Step>,
    room: usize,
}

fn filled(line: &str, words: &[String]) -> String {
    let mut text = String::new();
    let mut rest = line;
    while let Some((before, after)) = rest.split_once('{') {
        let (gap, after) = after.split_once('}').unwrap_or((after, ""));
        let (number, usual) = gap.split_once('|').unwrap_or((gap, ""));
        let word = number.parse::<usize>().ok().and_then(|number| words.get(number.checked_sub(1)?));
        text += before;
        text += word.map_or(usual, String::as_str);
        rest = after;
    }
    text + rest
}

fn step(line: &str) -> Option<Step> {
    let (kind, rest) = line.split_once(' ')?;
    let number = |text: &str| text.trim().parse::<usize>().ok()?.checked_sub(1).filter(|place| *place < MOST_BOXES);
    let way = |text: &str| {
        let (from, to) = text.split_once('>')?;
        Some((number(from)?, number(to)?))
    };
    Some(match kind {
        "box" => {
            let (name, content) = rest.split_once(" = ").unwrap_or((rest, ""));
            Step::Box { name: name.trim().into(), content: content.trim().into() }
        }
        "move" | "bounce" => way(rest).map(|(from, to)| Step::Move { from, to, comes_back: kind == "bounce" })?,
        "change" => {
            let (place, content) = rest.split_once(" = ")?;
            Step::Change { place: number(place)?, content: content.trim().into() }
        }
        "arrow" => {
            let (path, sign) = rest.rsplit_once(' ')?;
            way(path).map(|(from, to)| Step::Arrow { from, to, sign: sign.into() })?
        }
        "cut" => way(rest).map(|(from, to)| Step::Cut { from, to })?,
        "lock" => Step::Lock(number(rest)?),
        "gone" => Step::Gone(number(rest)?),
        "mark" => {
            let (place, words) = rest.split_once(' ')?;
            Step::Mark { place: number(place)?, words: words.into() }
        }
        _ => return None,
    })
}

impl Step {
    fn frames(&self) -> usize {
        match self {
            Step::Box { .. } | Step::Lock(_) => 12,
            Step::Move { .. } | Step::Change { .. } => 24,
            Step::Arrow { .. } | Step::Cut { .. } => 14,
            Step::Gone(_) => 4 * BLINKS,
            Step::Mark { words, .. } => words.len() / 2 + reading(words),
        }
    }

    fn apply(&self, picture: &mut Picture) {
        match self {
            Step::Box { name, content } => {
                picture.boxes.push(Chest { name: name.clone(), content: content.clone(), ..Chest::default() });
            }
            Step::Move { from, to, comes_back: false } => {
                let content = std::mem::take(&mut picture.boxes[*from].content);
                picture.boxes[*to].content = content;
            }
            Step::Change { place, content } if !picture.boxes[*place].is_locked => {
                picture.boxes[*place].content = content.clone();
            }
            Step::Move { .. } | Step::Change { .. } => {}
            Step::Arrow { from, to, sign } => picture.arrows.push((*from, *to, sign.clone(), false)),
            Step::Cut { from, to } => {
                for arrow in picture.arrows.iter_mut().filter(|arrow| (arrow.0, arrow.1) == (*from, *to)) {
                    arrow.3 = true;
                }
            }
            Step::Lock(place) => picture.boxes[*place].is_locked = true,
            Step::Gone(place) => picture.boxes[*place].is_gone = true,
            Step::Mark { place, words } => picture.boxes[*place].mark = words.clone(),
        }
    }
}

impl Story {
    pub fn read(lines: &[String], words: &[String], room: usize) -> Option<Story> {
        let steps: Vec<Step> = lines.iter().map(|line| step(&filled(line, words))).collect::<Option<_>>()?;
        Some(Story { steps, room }).filter(|story| story.fits())
    }

    fn boxes(&self) -> Vec<usize> {
        let widest = |place: usize, name: &str, content: &str| {
            let later = self.steps.iter().filter_map(|step| match step {
                Step::Change { place: other, content } if *other == place => Some(visible(content)),
                Step::Move { to, from, comes_back: false } if *to == place => Some(self.content_of(*from)),
                _ => None,
            });
            later.chain([visible(content), visible(name).saturating_sub(4), 6]).max().unwrap_or(6) + 4
        };
        let boxes = self.steps.iter().filter_map(|step| match step {
            Step::Box { name, content } => Some((name, content)),
            _ => None,
        });
        boxes.enumerate().map(|(place, (name, content))| widest(place, name, content)).collect()
    }

    fn content_of(&self, place: usize) -> usize {
        let boxes = self.steps.iter().filter_map(|step| match step {
            Step::Box { content, .. } => Some(visible(content)),
            _ => None,
        });
        boxes.into_iter().nth(place).unwrap_or(0)
    }

    fn fits(&self) -> bool {
        let widths = self.boxes();
        let count = widths.len();
        let is_known = |place: &usize| *place < count;
        let places = self.steps.iter().flat_map(|step| match step {
            Step::Move { from, to, .. } | Step::Arrow { from, to, .. } | Step::Cut { from, to } => vec![*from, *to],
            Step::Change { place, .. } | Step::Mark { place, .. } | Step::Lock(place) | Step::Gone(place) => {
                vec![*place]
            }
            Step::Box { .. } => vec![],
        });
        (1..=MOST_BOXES).contains(&count)
            && widths.iter().sum::<usize>() + 6 * (count - 1) < self.room
            && places.into_iter().all(|place| is_known(&place))
    }

    fn places(&self) -> Vec<(i32, i32)> {
        let widths = self.boxes();
        let free = self.room - widths.iter().sum::<usize>() - 2;
        let gap = (free / widths.len().saturating_sub(1).max(1)).min(MOST_GAP);
        let mut x = 1;
        let mut places = Vec::new();
        for width in widths {
            places.push((x, width as i32));
            x += width as i32 + gap as i32;
        }
        places
    }

    fn draw_box(canvas: &mut Canvas, chest: &Chest, (x, width): (i32, i32)) {
        let role = if chest.is_gone { Role::Line } else { Role::Text };
        let line = if chest.is_locked { "=" } else { "-" }.repeat(width as usize - 2);
        canvas.shout(x, NAMES, &chest.name, if chest.is_gone { Role::Line } else { Role::You });
        if !chest.is_gone {
            canvas.write(x, TOP, &format!(".{line}."), role);
            canvas.write(x, TOP + 1, "|", role);
            canvas.write(x + width - 1, TOP + 1, "|", role);
            canvas.write(x, TOP + 2, &format!("'{line}'"), role);
            canvas.shout(x + 2, TOP + 1, &chest.content, Role::Gold);
        }
        if !chest.mark.is_empty() {
            canvas.write(x + 1, TOP + 3, "^", Role::Bad);
            canvas.shout(x, TOP + 4, &chest.mark, Role::Bad);
        }
    }

    fn draw_arrow(canvas: &mut Canvas, places: &[(i32, i32)], arrow: &(usize, usize, String, bool), part: f32) {
        let (from, to, sign, is_cut) = arrow;
        let (a, b) = (places[*from.min(to)], places[*from.max(to)]);
        let (left, right) = (a.0 + a.1, b.0 - 1);
        let length = ((right - left + 1) as f32 * part).round() as i32;
        let role = if *is_cut { Role::Bad } else { Role::Link };
        for step in 0..length {
            let x = if from < to { left + step } else { right - step };
            canvas.write(x, TOP + 1, "-", role);
        }
        if part >= 1.0 {
            let (end, head) = if from < to { (right, ">") } else { (left, "<") };
            canvas.shout(end, TOP + 1, head, role);
            let middle = (left + right) / 2;
            match is_cut {
                true => canvas.shout(middle - 1, TOP + 1, " x ", Role::Bad),
                false => canvas.write(middle - visible(sign) as i32 / 2, TOP, sign, Role::Link),
            }
        }
    }
}

impl Film for Story {
    fn size(&self) -> (usize, usize) {
        (self.room, ROWS)
    }

    fn frames(&self) -> usize {
        self.steps.iter().map(Step::frames).sum()
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        let places = self.places();
        let mut picture = Picture::default();
        let mut left = frame;
        let mut now = None;
        for step in &self.steps {
            if left < step.frames() {
                now = Some((step, ease(left, step.frames() - 2)));
                break;
            }
            left -= step.frames();
            step.apply(&mut picture);
        }
        let mut flying = None;
        match now {
            Some((Step::Move { from, to, comes_back }, part)) => {
                let content = std::mem::take(&mut picture.boxes[*from].content);
                let part = if *comes_back { 0.72 * (1.0 - (2.0 * part - 1.0).abs()) } else { part };
                let x = between(places[*from].0 as f32 + 2.0, places[*to].0 as f32 + 2.0, part);
                let height = (part * std::f32::consts::PI).sin() * 3.0;
                flying = Some((x.round() as i32, TOP + 1 - height.round() as i32, content, Role::Gold));
            }
            Some((Step::Change { place, content }, part)) if part < 0.8 => {
                let (x, y) = (places[*place].0 + 2, between(0.0, (TOP + 1) as f32, part) as i32);
                flying = Some((x, y, content.clone(), Role::Bad));
            }
            Some((Step::Mark { place, words }, _)) => {
                picture.boxes[*place].mark = words.chars().take(2 * left).collect();
            }
            Some((Step::Gone(place), _)) if left / BLINKS % 2 == 1 => {
                picture.boxes[*place].is_gone = true;
            }
            Some((Step::Arrow { from, to, sign }, part)) => {
                Story::draw_arrow(canvas, &places, &(*from, *to, sign.clone(), false), part);
            }
            Some((step @ (Step::Box { .. } | Step::Change { .. } | Step::Lock(_) | Step::Cut { .. }), _)) => {
                step.apply(&mut picture);
            }
            _ => {}
        }
        picture.arrows.iter().for_each(|arrow| Story::draw_arrow(canvas, &places, arrow, 1.0));
        picture.boxes.iter().zip(&places).for_each(|(chest, place)| Story::draw_box(canvas, chest, *place));
        if let Some((x, y, content, role)) = flying {
            canvas.shout(x, y, &content, role);
        }
    }
}

pub fn words_in_ticks(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for word in text.split('`').skip(1).step_by(2).map(String::from) {
        if !found.contains(&word) {
            found.push(word);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, stays, still};
    use std::time::Duration;

    fn seen(lines: Vec<String>) -> String {
        lines.iter().map(|line| strip(line) + "\n").collect()
    }

    #[test]
    fn every_film_can_be_played() {
        let world = crate::world::open().unwrap();
        assert!(world.films.len() > 15);
        for (code, lines) in &world.films {
            assert!(world.beast(code).is_some(), "{code} has no card");
            for words in [vec![], vec!["a_long_name".to_string(), "Vec<String>".to_string()]] {
                assert!(Story::read(lines, &words, 48).is_some(), "{code} doesn't fit or has a wrong line");
            }
        }
    }

    #[test]
    fn a_moved_value_leaves_an_empty_box() {
        let lines = ["box {1|value} = data", "box new owner", "move 1 > 2", "mark 1 empty"].map(String::from);
        let film = Story::read(&lines, &["hero".to_string()], 48).unwrap();
        let last = seen(still(&film));
        assert!(last.contains("hero") && last.contains("empty"), "{last}");
        let row = last.lines().find(|line| line.contains("data")).unwrap();
        assert!(row.find("data").unwrap() > 20, "{last}");
        assert!((0..film.frames()).all(|frame| seen(picture(&film, frame)).matches("data").count() <= 1));
    }

    #[test]
    fn the_last_words_of_a_film_can_be_read() {
        for (code, lines) in &crate::world::open().unwrap().films {
            let time = stays(&Story::read(lines, &[], 48).unwrap());
            assert!(time >= Duration::from_secs(1), "{code} stays {time:?}");
        }
    }

    #[test]
    fn a_new_content_stays_when_it_has_landed() {
        let lines = ["box value = old", "change 1 = new"].map(String::from);
        let film = Story::read(&lines, &[], 48).unwrap();
        let shown: Vec<bool> = (0..film.frames()).map(|frame| seen(picture(&film, frame)).contains("new")).collect();
        let first = shown.iter().position(|is_shown| *is_shown).unwrap();
        assert!(shown[first..].iter().all(|is_shown| *is_shown), "{shown:?}");
    }

    #[test]
    fn a_wrong_line_makes_no_film() {
        for line in ["dance 1", "move 1 > 9", "mark one x", "box"] {
            assert!(Story::read(&["box a".to_string(), line.to_string()], &[], 48).is_none(), "{line}");
        }
        assert_eq!(words_in_ticks("value: `a`, `b` and `a`"), ["a", "b"]);
        assert_eq!(filled("{1|x} and {2|y}", &["a".to_string()]), "a and y");
    }
}
