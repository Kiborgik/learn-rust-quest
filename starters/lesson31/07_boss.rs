#[cfg(test)]
mod leviathan;

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Read};

#[derive(Debug, Default, PartialEq)]
pub struct Study {
    pub levels: BTreeMap<String, u64>,
    pub slowest: Option<(u64, String)>,
}

pub fn study(log: impl Read) -> io::Result<Study> {
    let mut study = Study::default();
    for line in BufReader::new(log).lines() {
        let line = line?;
        let mut parts = line.splitn(3, ' ');
        let level = parts.next().unwrap_or_default();
        let millis = parts.next().unwrap_or_default().parse().unwrap_or(0);
        let message = parts.next().unwrap_or_default();
        *study.levels.entry(level.to_string()).or_insert(0) += 1;
        if study.slowest.as_ref().is_none_or(|(slowest, _)| millis > *slowest) {
            study.slowest = Some((millis, message.to_string()));
        }
    }
    Ok(study)
}

fn main() {
    let log = "INFO 12 ship arrived\nWARN 340 rope is thin\nINFO 8 ship left";
    println!("{:?}", study(log.as_bytes()));
}
