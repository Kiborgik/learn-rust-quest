use crate::testkit::{Reply, get, post_json, send};
use axum::Router;
use serde_json::{Value, json};
use std::collections::BTreeMap;

const VISITORS: u32 = 100;
const DOCKS: usize = 5;
const NAMES: [&str; 5] = ["Nautilus", "Argo", "Beagle", " Pequod ", "  "];

#[derive(Default)]
struct Night {
    ships: BTreeMap<u64, Value>,
    last_id: u64,
}

type Mood = Result<(), String>;

fn page(reply: &Reply) -> Value {
    serde_json::from_str(&reply.body).unwrap_or(Value::Null)
}

fn want(good: bool, otherwise: &str) -> Mood {
    if good { Ok(()) } else { Err(otherwise.to_string()) }
}

fn judge(reply: &Reply, expected: u16) -> Mood {
    let status = reply.status.as_u16();
    want(status == expected, &format!("the status is {status}, but it should be {expected}"))?;
    want(status < 400 || page(reply)["error"].is_string(), "an error needs a reason: {\"error\": \"...\"}")
}

impl Night {
    async fn arrive(&mut self, app: &Router, name: &str) -> Mood {
        let reply = post_json(app, "/ships", &json!({ "name": name }).to_string()).await;
        if name.trim().is_empty() {
            return judge(&reply, 400);
        }
        if self.ships.len() == DOCKS {
            return judge(&reply, 503);
        }
        judge(&reply, 201)?;
        let ship = page(&reply);
        let (id, dock) = (ship["id"].as_u64().unwrap_or(0), ship["dock"].as_u64().unwrap_or(0));
        want(id > self.last_id, "a new ship needs a higher id than all ships before")?;
        want((1..=DOCKS as u64).contains(&dock), "a dock has a number from 1 to 5")?;
        want(self.ships.values().all(|other| other["dock"] != ship["dock"]), "this dock is taken already")?;
        want(ship["name"] == name.trim(), "the answer needs the name, without spaces around it")?;
        self.last_id = id;
        self.ships.insert(id, ship);
        Ok(())
    }

    async fn ask(&self, app: &Router, id: u64) -> Mood {
        let reply = get(app, &format!("/ships/{id}")).await;
        let Some(ship) = self.ships.get(&id) else { return judge(&reply, 404) };
        judge(&reply, 200)?;
        want(page(&reply) == *ship, "this isn't the ship that arrived")
    }

    async fn leave(&mut self, app: &Router, id: u64) -> Mood {
        let reply = send(app, "DELETE", &format!("/ships/{id}"), &[], "").await;
        judge(&reply, if self.ships.remove(&id).is_some() { 204 } else { 404 })
    }

    async fn list(&self, app: &Router) -> Mood {
        let reply = get(app, "/ships").await;
        judge(&reply, 200)?;
        let ships: Vec<&Value> = self.ships.values().collect();
        want(page(&reply) == json!(ships), "the list needs all ships in the harbor, the oldest first")
    }
}

pub async fn unhappy_visitors(app: &Router) -> Vec<String> {
    let mut night = Night::default();
    let mut unhappy = Vec::new();
    let mut dice: u32 = 7;
    for visitor in 1..=VISITORS {
        dice = dice.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let (kind, pick) = (dice >> 16 & 15, dice >> 20 & 1023);
        let name = NAMES[pick as usize % NAMES.len()];
        let id = 1 + u64::from(pick) % (night.last_id + 2);
        let (wish, mood) = match kind {
            0..=6 => (format!("POST /ships with {name:?}"), night.arrive(app, name).await),
            7..=10 => (format!("DELETE /ships/{id}"), night.leave(app, id).await),
            11..=13 => (format!("GET /ships/{id}"), night.ask(app, id).await),
            _ => ("GET /ships".to_string(), night.list(app).await),
        };
        if let Err(problem) = mood {
            unhappy.push(format!("Visitor {visitor}, {wish}: {problem}"));
        }
    }
    unhappy
}
