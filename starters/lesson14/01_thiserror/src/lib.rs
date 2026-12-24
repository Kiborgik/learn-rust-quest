mod costs;

use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum ShopError {
    #[error("the shop is closed")]
    Closed,
    NotEnoughGold {
        needed: u32,
        have: u32,
    },
    UnknownItem(String),
}

pub fn buy(item: &str, gold: u32, open: bool) -> Result<u32, ShopError> {
    if !open {
        return Err(ShopError::Closed);
    }
    let Some(price) = costs::cost_of(item) else {
        return Err(ShopError::UnknownItem(item.to_string()));
    };
    if gold < price {
        return Err(ShopError::NotEnoughGold { needed: price, have: gold });
    }
    Ok(gold - price)
}
