/// Splits gold evenly between heroes. Returns (each hero's share, leftover).
///
/// ```
/// assert_eq!(split_loot(10, 3), (3, 1));
/// assert_eq!(split_loot(9, 3), (3, 0));
/// ```
pub fn split_loot(gold: u32, heroes: u32) -> (u32, u32) {
    (gold / heroes, gold % heroes)
}

/// Capitalizes the first letter of every word.
///
/// ```
/// use l13_06_docs::title_case;
/// assert_eq!(title_case("ferris the crab"), "Ferris The Crab");
/// assert_eq!(title_case("rust"), "Rust");
/// ```
pub fn title_case(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
