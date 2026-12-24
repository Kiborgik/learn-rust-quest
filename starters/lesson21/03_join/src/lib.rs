use std::time::Duration;
use tokio::time::sleep;

async fn forge() -> String {
    sleep(Duration::from_secs(2)).await;
    "sword".into()
}

async fn brew() -> String {
    sleep(Duration::from_secs(1)).await;
    "potion".into()
}

async fn count_gold() -> u32 {
    sleep(Duration::from_secs(1)).await;
    40
}

pub async fn prepare() -> (String, String, u32) {
    let sword = forge().await;
    let potion = brew().await;
    let gold = count_gold().await;
    (sword, potion, gold)
}

async fn check_armor(ok: bool) -> Result<u32, String> {
    sleep(Duration::from_secs(1)).await;
    if ok { Ok(10) } else { Err("armor is cracked".into()) }
}

async fn check_boots(ok: bool) -> Result<u32, String> {
    sleep(Duration::from_secs(3)).await;
    if ok { Ok(5) } else { Err("boots have holes".into()) }
}

pub async fn gear_up(armor_ok: bool, boots_ok: bool) -> Result<u32, String> {
    todo!()
}
