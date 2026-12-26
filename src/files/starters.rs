use super::checks::{test_file, test_module};
use super::workspace::{files_under, read};
use crate::world::{Quest, Settings, World, without_spoilers};
use std::collections::BTreeSet;
use std::io;

pub const EDITION: &str = "2024";
const SHARED: &str = "shared";
const MANIFEST: &str = "Cargo.toml";

type Wanted = fn(&Settings) -> &Vec<String>;

const CRATE_TABLES: [(&str, Wanted); 2] = [("dependencies", |s| &s.crates), ("dev-dependencies", |s| &s.test_crates)];

pub struct Piece {
    pub path: String,
    pub data: Vec<u8>,
}

pub fn pieces(world: &World, quest: &Quest) -> io::Result<Vec<Piece>> {
    let mut found = vec![brief(quest)?];
    let shelf = match &quest.package {
        Some(folder) => {
            for file in files_under(&super::starters().join(folder))? {
                let path = format!("{folder}/{file}");
                found.push(copy(&path, path.clone())?);
            }
            format!("{folder}/{}", if quest.is_staged() { "tests" } else { "src" })
        }
        None => {
            found.push(match &quest.brief.code {
                Some(code) => Piece { data: format!("{}\n", code.trim_end()).into_bytes(), path: quest.open.clone() },
                None => copy(&quest.open, quest.open.clone())?,
            });
            world.region_of(quest).folder.clone()
        }
    };
    for shared in &quest.brief.settings.uses {
        let name = shared.rsplit('/').next().unwrap_or(shared);
        found.push(copy(&format!("{SHARED}/{shared}"), format!("{shelf}/{name}"))?);
    }
    if let Some(checks) = &quest.brief.checks {
        add_tests(quest, checks, &mut found);
    }
    if let Some(folder) = &quest.package {
        let path = format!("{folder}/{MANIFEST}");
        if found.iter().all(|p| p.path != path) {
            found.push(Piece { data: manifest(world, quest, folder)?.into_bytes(), path });
        }
    }
    Ok(found)
}

fn add_tests(quest: &Quest, checks: &str, found: &mut Vec<Piece>) {
    let settings = &quest.brief.settings;
    let own_file = settings.tests.clone().or(quest.stage_names().next_back().map(|name| format!("tests/{name}.rs")));
    let path = match (&quest.package, own_file) {
        (Some(folder), Some(file)) => format!("{folder}/{file}"),
        _ => quest.open.clone(),
    };
    if let Some(code) = found.iter_mut().find(|piece| piece.path == path) {
        code.data.extend(format!("\n{}", test_module(checks)).into_bytes());
    } else {
        let imports = settings.package.as_ref().map(|name| format!("use {name}::*;\n\n")).unwrap_or_default();
        found.push(Piece { path, data: (imports + &test_file(checks)).into_bytes() });
    }
}

fn copy(from: &str, path: String) -> io::Result<Piece> {
    Ok(Piece { data: read(&super::starters().join(from))?, path })
}

fn brief(quest: &Quest) -> io::Result<Piece> {
    let path = format!("{}.md", quest.stem);
    let source = read(&super::source_of(quest).join(&path))?;
    Ok(Piece { data: without_spoilers(&String::from_utf8_lossy(&source)).into_bytes(), path })
}

fn manifest(world: &World, quest: &Quest, folder: &str) -> io::Result<String> {
    let name = quest.crate_name();
    let mut text = format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"{EDITION}\"\n");
    for (table, wanted) in CRATE_TABLES {
        let sharing = world.quests().filter(|q| q.package.as_deref() == Some(folder));
        let names: BTreeSet<&String> = sharing.flat_map(|q| wanted(&q.brief.settings)).collect();
        if !names.is_empty() {
            text += &format!("\n[{table}]\n");
        }
        for name in names {
            let line = world.crates.get(name);
            text += line.ok_or_else(|| io::Error::other(format!("{}: unknown crate {name}", quest.id)))?;
            text += "\n";
        }
    }
    Ok(text)
}
