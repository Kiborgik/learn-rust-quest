use crate::{TABLES, hire, trade, vault};
use sqlx::{AssertSqlSafe, SqlitePool};

const FULL: u32 = 1_000_000;
const WRITES: [&str; 4] = ["INSERT ON heroes", "UPDATE ON heroes", "UPDATE ON items", "INSERT ON trades"];
const BOOKS: &str = "
    SELECT name || ' has ' || gold || ' gold' FROM heroes
    UNION ALL SELECT name || ' belongs to hero ' || owner FROM items
    UNION ALL SELECT 'trade ' || id || ' is item ' || item || ' to hero ' || buyer FROM trades";

async fn run(pool: &SqlitePool, sql: String) {
    sqlx::raw_sql(AssertSqlSafe(sql)).execute(pool).await.expect("the SQL of the test should work");
}

async fn books(pool: &SqlitePool) -> Vec<String> {
    sqlx::query_scalar(BOOKS).fetch_all(pool).await.expect("the tables should be readable")
}

async fn wormy_vault(hunger: u32) -> SqlitePool {
    let pool = vault::open(TABLES).await;
    hire(&pool, &[("Ferris", 100), ("Lumi", 40)]).await.expect("hire should work without the worm");
    run(&pool, "INSERT INTO items (name, price, owner) VALUES ('crown', 30, 1)".into()).await;
    run(&pool, format!("CREATE TABLE worm (hunger INTEGER NOT NULL); INSERT INTO worm VALUES ({hunger})")).await;
    for write in WRITES {
        let name = write.replace(' ', "_");
        let bite = "SELECT CASE WHEN (SELECT hunger FROM worm) = 0 THEN RAISE(ABORT, 'the worm bites') END;";
        let creep = "UPDATE worm SET hunger = hunger - 1;";
        run(&pool, format!("CREATE TRIGGER {name} BEFORE {write} BEGIN {creep} {bite} END")).await;
    }
    pool
}

async fn nibble(work: &str, job: impl AsyncFn(&SqlitePool) -> bool) -> u32 {
    let quiet = wormy_vault(FULL).await;
    let untouched = books(&quiet).await;
    assert!(job(&quiet).await, "{work} fails, also without the worm");
    let done = books(&quiet).await;
    let mut pages = 0;
    for bite in 1.. {
        let pool = wormy_vault(bite).await;
        let fine = job(&pool).await;
        let right = if fine { &done } else { &untouched };
        let wrong: Vec<String> = books(&pool).await.into_iter().filter(|line| !right.contains(line)).collect();
        if !wrong.is_empty() {
            println!("The worm stopped change {bite} of {work}. Wrong lines: {}", wrong.join(", "));
        }
        pages += wrong.len() as u32;
        if fine {
            break;
        }
    }
    pages
}

pub async fn eaten_pages() -> u32 {
    let trade = nibble("a trade", async |pool: &SqlitePool| trade(pool, 1, 2).await.is_ok()).await;
    let crew = [("Ada", 1), ("Bo", 2), ("Cleo", 3)];
    trade + nibble("a hire", async |pool: &SqlitePool| hire(pool, &crew).await.is_ok()).await
}
