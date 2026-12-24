pub mod capture;

use tracing::{info, instrument};

pub fn brew(potion: &str, strength: u32, secret_recipe: &str) -> String {
    info!("bubbling");
    format!("{potion} x{strength} ({} steps)", secret_recipe.len())
}
