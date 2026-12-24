use std::ffi::c_char;

pub const MAX_HP: u32 = 100;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hero {
    pub id: u32,
    pub level: u8,
    pub hp: u32,
}

#[no_mangle]
pub unsafe extern "C" fn hero_heal(hero: *mut Hero, amount: u32) -> bool {
    todo!()
}

#[no_mangle]
pub extern "C" fn hero_title(level: u8) -> *const c_char {
    todo!()
}

fn main() {
    let mut h = Hero { id: 1, level: 12, hp: 40 };
    unsafe { hero_heal(&mut h, 30) };
    println!("{h:?}");
}
