#[derive(Debug, PartialEq)]
pub struct Roster {
    guild: String,
    members: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub struct BadRoster(String);

impl Roster {
    pub fn new(guild: impl Into<String>, members: impl IntoIterator<Item = impl Into<String>>) -> Roster {
        Roster { guild: guild.into(), members: members.into_iter().map(Into::into).collect() }
    }
}

fn main() {
    let roster = Roster::new("Iron Crabs", ["Ferris", "Lumi"]);
    println!("{roster}");
    println!("{:?}", "Moon Owls: Corro".parse::<Roster>());
}
