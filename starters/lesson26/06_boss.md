---
skill: Strict settings | Refuse to start with a key you don't know.
package: guildboard
stage: 6
open: src/server.rs
crates: toml
fight: phases 5 acts
---
# Opening Night

> It is Friday evening. Forty guests wait outside. In five minutes you open the doors.

```art
                    .                .
                   /|\              /|\
          ________/_|_\____________/_|_\________
         /                                      \
        /     T H E    G U I L D    H A L L      \
       /__________________________________________\
        |   __     ____________________     __   |
        |  |[]|   |          |         |   |[]|  |
        |  |[]|   |       (| |  |)     |   |[]|  |
        |  |__|   |          |         |   |__|  |
        |         |          |         |         |
       _|_________|__________|_________|_________|_
      /    o     o     o   o    o     o    o   o   \
     /    /|\   /|\   /|\ /|\  /|\   /|\  /|\ /|\   \
    /     / \   / \   / \ / \  / \   / \  / \ / \    \
```

There is no monster in this fight. The evening has five parts. They test everything that you have built.

## Task

Write `src/server.rs`.

1. **The settings.** `Config` comes from TOML. The default values are "127.0.0.1:3000" and "sqlite::memory:". An unknown key is an error, so that you find a typing mistake.
2. **The doors open.** `start` opens the store, binds the address, and serves the api in its own task. `url` is the **real** address, because port 0 means any free port. Errors begin with "opening the database" or "binding nonsense".
3. **Many guests.** Forty guests come at the same time. And twenty heroes finish the same quest, but only one of them gets the gold. This part tests your store.
4. **The end.** `stop` tells the server to close, and waits until it has stopped.
5. **The next morning.** You open again, and the quests are still there.

## Checks

```checks
use clap::Parser;
use cli::{Cli, run};
use client::{ClientError, GuildClient};
use server::{Config, start};
use tokio::task::JoinSet;

fn tonight() -> Config {
    Config { addr: "127.0.0.1:0".into(), ..Config::default() }
}

phase_1_normal_settings
    let config = Config::default();
    (config.addr.as_str(), config.database.as_str()) == ("127.0.0.1:3000", "sqlite::memory:")
    Config::from_toml("").unwrap() == config

phase_1_own_settings
    let config = Config::from_toml("addr = \"0.0.0.0:8080\"").unwrap();
    (config.addr.as_str(), config.database.as_str()) == ("0.0.0.0:8080", "sqlite::memory:")

phase_1_typos_are_caught
    Config::from_toml("adress = \"0.0.0.0:8080\"").is_err()

#[tokio::test]
phase_2_the_doors_open
    let hall = start(&tonight()).await.unwrap();
    println!("the hall is at {}", hall.url);
    hall.url.starts_with("http://127.0.0.1:") && !hall.url.ends_with(":0")
    GuildClient::new(&hall.url).summary().await.is_ok()

#[tokio::test]
phase_2_clear_failures
    let no_vault = Config { database: "sqlite://no-such-folder/board.db".into(), ..tonight() };
    let error = start(&no_vault).await.err().expect("nobody can open that database");
    format!("{error:#}").starts_with("opening the database: ")
    let no_street = Config { addr: "nonsense".into(), ..tonight() };
    let error = start(&no_street).await.err().expect("nobody can find that address");
    format!("{error:#}").starts_with("binding nonsense: ")

#[tokio::test]
phase_3_forty_guests_at_once
    let hall = start(&tonight()).await.unwrap();
    let mut guests = JoinSet::new();
    for guest in 1..=40 {
        let desk = GuildClient::new(&hall.url);
        guests.spawn(async move {
            let quest = desk.add(&format!("wish of guest {guest}"), 10).await.unwrap();
            desk.finish(quest.id).await.unwrap();
        });
    }
    guests.join_all().await;
    let summary = GuildClient::new(&hall.url).summary().await.unwrap();
    (summary.open, summary.done, summary.gold_paid) == (0, 40, 400)

#[tokio::test]
phase_3_paid_only_once
    let hall = start(&tonight()).await.unwrap();
    let dragon = GuildClient::new(&hall.url).add("Slay the dragon", 1000).await.unwrap().id;
    let mut heroes = JoinSet::new();
    for _ in 0..20 {
        let desk = GuildClient::new(&hall.url);
        heroes.spawn(async move { desk.finish(dragon).await.is_ok() });
    }
    heroes.join_all().await.into_iter().filter(|paid| *paid).count() == 1

#[tokio::test]
phase_4_the_server_stops
    let hall = start(&tonight()).await.unwrap();
    let url = hall.url.clone();
    hall.stop().await.unwrap();
    matches!(GuildClient::new(&url).summary().await, Err(ClientError::Http(_)))

#[tokio::test]
phase_5_the_quests_are_still_there
    let file = format!("{}/opening_night.db", env!("CARGO_TARGET_TMPDIR").replace('\\', "/"));
    let _ = std::fs::remove_file(&file);
    let config = Config { database: format!("sqlite://{file}?mode=rwc"), ..tonight() };
    let slay = vec!["add", "Slay the slime", "-r", "50"];
    let find = vec!["add", "Find the cat", "-r", "20"];
    let evening = vec![slay, find, vec!["finish", "2"]];
    let morning = vec![vec!["list"], vec!["summary"]];
    let mut out = Vec::new();
    for commands in [evening, morning] {
        let hall = start(&config).await.unwrap();
        for command in commands {
            let words = ["guildboard", "--url", hall.url.as_str()].into_iter().chain(command);
            run(Cli::try_parse_from(words).unwrap(), &mut out).await.unwrap();
        }
        hall.stop().await.unwrap();
    }
    let said = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = said.lines().skip(3).collect();
    lines == [
        "#1 [ ] Slay the slime (50 gold)",
        "#2 [x] Find the cat (20 gold)",
        "open 1 (50 gold) | done 1 (20 gold paid)",
    ]
```

## Hints

- Above `Config`: `#[serde(default, deny_unknown_fields)]`. And `toml::from_str(text)`.
- `pub struct Running { pub url: String, stop: oneshot::Sender<()>, server: JoinHandle<std::io::Result<()>> }`
- `let listener = TcpListener::bind(&config.addr).await.with_context(|| format!("binding {}", config.addr))?;` and `format!("http://{}", listener.local_addr()?)`
- `tokio::spawn(async move { axum::serve(listener, router(store)).with_graceful_shutdown(async { bell.await.unwrap_or(()) }).await })`
- `stop`: `let _ = self.stop.send(()); self.server.await??; Ok(())`. The first `?` is for a panic in the task, the second for the server.

## Solution

```diff src/server.rs
 #[derive(Debug, PartialEq, Deserialize)]
+#[serde(default, deny_unknown_fields)]
@@
     fn default() -> Config {
-        todo!()
+        Config { addr: "127.0.0.1:3000".into(), database: "sqlite::memory:".into() }
@@
     pub fn from_toml(text: &str) -> Result<Config, toml::de::Error> {
-        todo!()
+        toml::from_str(text)
@@
 pub struct Running {
     pub url: String,
+    stop: oneshot::Sender<()>,
+    server: JoinHandle<std::io::Result<()>>,
@@
 pub async fn start(config: &Config) -> Result<Running> {
-    todo!()
+    let store = Store::open(&config.database).await.context("opening the database")?;
+    let listener = TcpListener::bind(&config.addr).await.with_context(|| format!("binding {}", config.addr))?;
+    let url = format!("http://{}", listener.local_addr()?);
+    let (stop, bell) = oneshot::channel();
+    let closing = async { bell.await.unwrap_or(()) };
+    let server =
+        tokio::spawn(async move { axum::serve(listener, router(store)).with_graceful_shutdown(closing).await });
+    Ok(Running { url, stop, server })
@@
     pub async fn stop(self) -> Result<()> {
-        todo!()
+        let _ = self.stop.send(());
+        self.server.await??;
+        Ok(())
```

## Quiz

The config says `adress = "0.0.0.0:80"`, with a typo. What should your server do?

- [ ] ignore it, users make mistakes
- [ ] guess what was meant
- [x] refuse to start, and name the key it doesn't know
- [ ] start on the normal address, and write it into the log

If the server starts with the wrong address, you search for a long time. An error at the start is better.

## Victory

This is a real program now. Go to `exercises/lesson26/guildboard` and open two terminals:

```sh
cargo run --bin guildboard-server -- board.toml
```

```sh
cargo run --bin guildboard -- add "Slay the slime" -r 50
cargo run --bin guildboard -- list
```

Stop the server and start it again. The quests are still there.
