#[derive(Debug, Clone, PartialEq)]
pub struct Fish {
    pub name: &'static str,
    pub weight: u32,
}

pub fn catch() -> Vec<Fish> {
    vec![
        Fish { name: "Trout", weight: 3 },
        Fish { name: "Pike", weight: 8 },
        Fish { name: "Carp", weight: 5 },
        Fish { name: "Minnow", weight: 1 },
    ]
}
