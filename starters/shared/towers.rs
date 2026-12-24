use crate::mock::MockServer;
use serde_json::json;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

pub const SEAL: &str = "black-feather-7";
const TOWERS: u32 = 40;
const TIRED: u32 = 1000;
const LOOKS: [&str; 5] = ["Old", "Crooked", "White", "Burnt", "Silent"];
const PLACES: [&str; 8] = ["Harbor", "Mill", "Crow", "Bell", "River", "Moon", "Salt", "Thorn"];

#[derive(Default)]
struct Day {
    letters: u32,
    ruins: u32,
    asleep: u32,
    no_seal: u32,
    knocks: HashMap<u32, u32>,
}

pub struct Realm {
    pub url: String,
    day: Arc<Mutex<Day>>,
}

fn name(number: u32) -> String {
    let (look, place) = (LOOKS[number as usize % 5], PLACES[number as usize % 8]);
    format!("{look} {place} Tower")
}

impl Day {
    fn answer(&mut self, path: &str, sealed: bool) -> (u16, String) {
        self.letters += 1;
        let number: u32 = path.strip_prefix("/towers/").and_then(|n| n.parse().ok()).unwrap_or(0);
        let knocks = self.knocks.entry(number).or_insert(0);
        *knocks += 1;
        if self.letters > TIRED {
            (429, "too many requests".into())
        } else if !(1..=TOWERS).contains(&number) {
            self.ruins += 1;
            (404, "no such tower".into())
        } else if number % 10 == 7 && !sealed {
            self.no_seal += 1;
            (401, "the seal is missing".into())
        } else if number % 9 == 4 && *knocks < 3 {
            self.asleep += 1;
            (503, "busy, ask again".into())
        } else {
            let roads = [number * 2, number * 2 + 1, number * 7 % (TOWERS + 1)];
            (200, json!({ "name": name(number), "roads": roads }).to_string())
        }
    }
}

pub async fn realm() -> Realm {
    let day = Arc::new(Mutex::new(Day::default()));
    let book = day.clone();
    let server = MockServer::start(move |request| {
        let sealed = request.headers.get("x-guild-seal").is_some_and(|seal| seal == SEAL);
        book.lock().unwrap().answer(&request.path, sealed)
    })
    .await;
    Realm { url: server.url, day }
}

impl Realm {
    pub fn diary(&self) -> String {
        let Day { letters, ruins, asleep, no_seal, .. } = &*self.day.lock().unwrap();
        format!("{letters} requests. 404: {ruins} times, 503: {asleep} times, 401: {no_seal} times.")
    }
}

pub fn open_eyes(found: &[String]) -> u32 {
    let towers: BTreeSet<String> = (1..=TOWERS).map(name).collect();
    let right = found.iter().filter(|name| towers.contains(*name)).collect::<BTreeSet<_>>().len();
    let wrong = found.len() - right;
    (towers.len() - right + wrong).min(towers.len()) as u32
}
