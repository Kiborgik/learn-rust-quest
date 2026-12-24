use anyhow::anyhow;

pub fn total_gold(lines: &str) -> Result<u32, String> {
    let mut total = 0;
    for line in lines.lines() {
        let gold: u32 = line.trim().parse()?;
        total += gold;
    }
    Ok(total)
}

pub fn hero_level(roster: &str, name: &str) -> anyhow::Result<u32> {
    todo!()
}
