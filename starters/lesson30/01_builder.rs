#[derive(Debug, Clone, PartialEq)]
pub struct Quest {
    pub title: String,
    pub reward: u32,
    pub min_level: u32,
    pub repeatable: bool,
}

#[derive(Default)]
pub struct QuestBuilder {
    title: Option<String>,
    reward: Option<u32>,
    min_level: Option<u32>,
    repeatable: bool,
}

impl Quest {
    pub fn builder() -> QuestBuilder {
        QuestBuilder::default()
    }
}

impl QuestBuilder {
    pub fn title(&mut self, title: &str) {
        self.title = Some(title.to_string());
    }

    pub fn reward(&mut self, gold: u32) {
        self.reward = Some(gold);
    }

    pub fn min_level(&mut self, level: u32) {
        self.min_level = Some(level);
    }

    pub fn repeatable(&mut self, yes: bool) {
        self.repeatable = yes;
    }

    pub fn build(self) -> Result<Quest, String> {
        todo!()
    }
}

fn main() {
    let mut b = Quest::builder();
    b.title("Slay the slime");
    println!("{:?}", b.build());
}
