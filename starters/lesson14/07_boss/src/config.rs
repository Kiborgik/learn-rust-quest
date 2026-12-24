pub struct Config {
    pub name: String,
    pub level: u32,
    pub gold: u32,
}

const PROBLEM: &str = "something went wrong";

pub fn parse_config(text: &str) -> Result<Config, String> {
    let (mut name, mut level, mut gold) = (None, None, 0);
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or(PROBLEM)?;
        let value = value.trim();
        match key.trim() {
            "name" => name = Some(value.to_string()),
            "level" => level = Some(value.parse().map_err(|_| PROBLEM)?),
            "gold" => gold = value.parse().map_err(|_| PROBLEM)?,
            _ => return Err(PROBLEM.to_string()),
        }
    }
    Ok(Config { name: name.ok_or(PROBLEM)?, level: level.ok_or(PROBLEM)?, gold })
}

pub fn load(_file: &str, text: &str) -> Result<Config, String> {
    let config = parse_config(text)?;
    if config.level > 99 {
        return Err(PROBLEM.to_string());
    }
    Ok(config)
}
