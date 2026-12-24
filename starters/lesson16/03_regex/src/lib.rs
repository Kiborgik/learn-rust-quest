use regex::Regex;

pub fn first_dice(text: &str) -> Option<(u32, u32)> {
    let re = Regex::new(r"(\d)d(\d)").unwrap();
    let caps = re.captures(text)?;
    Some((caps[1].parse().ok()?, caps[2].parse().ok()?))
}

pub fn all_dice(text: &str) -> Vec<String> {
    todo!()
}
