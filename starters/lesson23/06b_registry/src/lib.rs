mod mock;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hero {
    pub id: u32,
    pub name: String,
    pub class: String,
    pub level: u32,
}

pub struct Registry {}

impl Registry {
    pub fn new(base: &str) -> Result<Registry> {
        todo!()
    }

    pub async fn list(&self, class: Option<&str>) -> Result<Vec<Hero>> {
        todo!()
    }

    pub async fn get(&self, id: u32) -> Result<Option<Hero>> {
        todo!()
    }

    pub async fn create(&self, name: &str, class: &str) -> Result<Hero> {
        todo!()
    }
}
