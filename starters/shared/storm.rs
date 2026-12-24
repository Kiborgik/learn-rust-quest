use std::collections::{BTreeMap, BTreeSet};
use std::future::pending;
use std::sync::Mutex;
use std::time::Duration;
use tokio::time::sleep;

pub const HOUR: Duration = Duration::from_secs(3600);
pub const HORSES: usize = 4;

#[derive(Debug)]
pub enum Trouble {
    EmptyStable,
    Lightning,
}

#[derive(Default)]
struct Day {
    riding: usize,
    empty_stable: u32,
    lightning: u32,
    fog: u32,
    tries: BTreeMap<u32, u32>,
    delivered: BTreeSet<u32>,
}

#[derive(Default)]
pub struct Storm {
    day: Mutex<Day>,
}

struct Horse<'a>(&'a Storm);

impl Drop for Horse<'_> {
    fn drop(&mut self) {
        self.0.day.lock().unwrap().riding -= 1;
    }
}

impl Storm {
    pub async fn ride(&self, parcel: u32) -> Result<(), Trouble> {
        let Some((_horse, nth)) = self.saddle(parcel) else {
            sleep(HOUR / 4).await;
            return Err(Trouble::EmptyStable);
        };
        match (parcel % 5, nth) {
            (0, 1) => {
                self.day.lock().unwrap().fog += 1;
                pending().await
            }
            (3, 1 | 2) => {
                sleep(HOUR).await;
                self.day.lock().unwrap().lightning += 1;
                Err(Trouble::Lightning)
            }
            _ => {
                sleep((1 + parcel % 3) * HOUR).await;
                self.day.lock().unwrap().delivered.insert(parcel);
                Ok(())
            }
        }
    }

    fn saddle(&self, parcel: u32) -> Option<(Horse<'_>, u32)> {
        let mut day = self.day.lock().unwrap();
        if day.riding == HORSES {
            day.empty_stable += 1;
            return None;
        }
        day.riding += 1;
        let nth = day.tries.entry(parcel).or_insert(0);
        *nth += 1;
        Some((Horse(self), *nth))
    }

    pub fn strength(&self, parcels: u32) -> u32 {
        let day = self.day.lock().unwrap();
        (parcels - day.delivered.len() as u32 + day.empty_stable).min(parcels)
    }

    pub fn diary(&self) -> String {
        let day = self.day.lock().unwrap();
        let Day { empty_stable, lightning, fog, delivered, .. } = &*day;
        format!(
            "Midnight. {} parcels delivered.\nLightning: {lightning}. Lost in the fog: {fog}. No free horse: {empty_stable}.",
            delivered.len()
        )
    }
}
