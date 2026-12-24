const COSTS: &[(&str, u32)] = &[("potion", 5), ("heal", 10), ("fireball", 30), ("sword", 40)];

pub fn cost_of(name: &str) -> Option<u32> {
    COSTS.iter().find(|(known, _)| *known == name).map(|(_, cost)| *cost)
}
