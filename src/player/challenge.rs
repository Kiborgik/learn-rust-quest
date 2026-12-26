use crate::dice;
use crate::history::Step;
use crate::world::{Quest, World, without_number};

const SIGNS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub const START: &str = "RQ";
const GROUP: usize = 5;
const MOST_STEPS: usize = 31;
const MOST_LEFT: u32 = 63;
const NAME: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Challenge {
    pub quest: [u8; 3],
    pub steps: Vec<Step>,
    pub name: String,
}

fn key(quest: &Quest) -> [u8; 3] {
    let name = without_number(&quest.id).map_or(quest.id.as_str(), |(_, name)| name);
    let [_, .., high, low] = dice::hash(name.as_bytes()).to_be_bytes();
    [quest.region as u8, high, low]
}

fn sum(bytes: &[u8]) -> u8 {
    (dice::hash(bytes) >> 11) as u8
}

fn written(bytes: &[u8]) -> String {
    let bits: Vec<bool> = bytes.iter().flat_map(|byte| (0..8).rev().map(move |bit| byte >> bit & 1 == 1)).collect();
    let sign = |bits: &[bool]| {
        SIGNS[(0..GROUP).fold(0, |sum, bit| 2 * sum + usize::from(bits.get(bit) == Some(&true)))] as char
    };
    bits.chunks(GROUP).map(sign).collect()
}

fn read(signs: &str) -> Option<Vec<u8>> {
    let value = |sign: char| {
        let sign = match sign.to_ascii_uppercase() {
            'I' | 'L' => '1',
            'O' => '0',
            other => other,
        };
        SIGNS.iter().position(|known| *known as char == sign)
    };
    let values: Vec<usize> = signs.chars().filter(|sign| *sign != '-').map(value).collect::<Option<_>>()?;
    let bits: Vec<bool> =
        values.iter().flat_map(|value| (0..GROUP).rev().map(move |bit| value >> bit & 1 == 1)).collect();
    Some(
        bits.as_chunks::<8>()
            .0
            .iter()
            .map(|bits| bits.iter().fold(0, |byte, bit| byte << 1 | u8::from(*bit)))
            .collect(),
    )
}

impl Challenge {
    pub fn new(quest: &Quest, steps: &[Step], name: &str) -> Challenge {
        let short = |(stage, left): &Step| ((*stage).min(3), (*left).min(MOST_LEFT));
        let steps = steps[steps.len().saturating_sub(MOST_STEPS)..].iter().map(short).collect();
        let mut end = name.len().min(NAME);
        while !name.is_char_boundary(end) {
            end -= 1;
        }
        Challenge { quest: key(quest), steps, name: name[..end].to_string() }
    }

    pub fn code(&self) -> String {
        let mut bytes = self.quest.to_vec();
        bytes.push(self.steps.len() as u8);
        bytes.extend(self.steps.iter().map(|(stage, left)| (stage << 6 | left) as u8));
        bytes.extend(self.name.as_bytes());
        bytes.push(sum(&bytes));
        let signs = written(&bytes);
        let groups: Vec<&str> =
            (0..signs.len()).step_by(GROUP).map(|at| &signs[at..(at + GROUP).min(signs.len())]).collect();
        format!("{START}-{}", groups.join("-"))
    }

    pub fn read(code: &str) -> Option<Challenge> {
        let code = code.trim();
        let signs =
            code.get(..START.len()).filter(|start| start.eq_ignore_ascii_case(START)).map(|_| &code[START.len()..])?;
        let bytes = read(signs)?;
        let (check, bytes) = bytes.split_last()?;
        let [region, high, low, count, rest @ ..] = bytes else { return None };
        let (steps, name) = rest.split_at_checked(*count as usize)?;
        let steps: Vec<Step> = steps.iter().map(|step| (u32::from(step >> 6), u32::from(step & 63))).collect();
        let name = String::from_utf8(name.to_vec()).ok()?;
        let is_whole = sum(bytes) == *check && !steps.is_empty();
        is_whole.then_some(Challenge { quest: [*region, *high, *low], steps, name })
    }

    pub fn quest_in<'w>(&self, world: &'w World) -> Option<&'w Quest> {
        world.quests().find(|quest| key(quest) == self.quest)
    }

    pub fn text(&self, quest: &Quest) -> String {
        let steps: Vec<String> = self.steps.iter().map(|(stage, left)| format!("{stage}.{left}")).collect();
        format!("{} {} {}", quest.id, steps.join(","), self.name)
    }
}

impl super::Save {
    pub fn rival_for(&self, quest: &Quest) -> Option<(String, Vec<Step>)> {
        let mut words = self.rival.splitn(3, ' ');
        let (id, steps, name) = (words.next()?, words.next()?, words.next().unwrap_or("friend"));
        let step =
            |text: &str| text.split_once('.').and_then(|(stage, left)| Some((stage.parse().ok()?, left.parse().ok()?)));
        let steps: Option<Vec<Step>> = steps.split(',').map(step).collect();
        let steps = steps?;
        (id == quest.id).then(|| (name.to_string(), steps))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Save;
    use crate::world;
    use std::collections::BTreeSet;

    #[test]
    fn a_code_survives_the_way_to_a_friend() {
        let world = world::open().unwrap();
        let quest = world.quests().nth(9).unwrap();
        let sent = Challenge::new(quest, &[(3, 4), (3, 200), (1, 2), (0, 0)], "Olaf the Great");
        let code = sent.code();
        for typed in
            [code.clone(), code.to_lowercase(), code.replace('0', "O"), format!(" {} ", code.replace("RQ-", "rq"))]
        {
            let read = Challenge::read(&typed).unwrap_or_else(|| panic!("{typed}"));
            assert_eq!((read.quest_in(world).map(|quest| &quest.id), &read), (Some(&quest.id), &sent));
        }
        let save = Save { rival: sent.text(quest), ..Save::default() };
        assert_eq!(save.rival_for(quest), Some(("Olaf the Gre".into(), vec![(3, 4), (3, 63), (1, 2), (0, 0)])));
        assert!(save.rival_for(world.quests().next().unwrap()).is_none());
    }

    #[test]
    fn a_wrong_code_is_noticed() {
        let world = world::open().unwrap();
        let code = Challenge::new(world.quests().next().unwrap(), &[(0, 0)], "Al").code();
        let changed = code.replacen(|sign: char| sign.is_ascii_digit(), "Z", 1);
        assert!(
            [changed.as_str(), "RQ", "RQ-", "3-2", "hello", "RQ-ZZZZZ-ZZZZZ"]
                .iter()
                .all(|code| Challenge::read(code).is_none())
        );
        assert_eq!(world.quests().map(key).collect::<BTreeSet<_>>().len(), world.quests().count());
    }
}
