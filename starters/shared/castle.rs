pub const SERVANTS: [&str; 6] = ["Ada", "Bo", "Cleo", "Dag", "Enzo", "Fay"];
pub const ROOMS: u32 = 20;

pub fn toll(room: u32) -> u32 {
    room % 3
}

pub fn walk(servant: &str, room: u32, gold: u32) -> u32 {
    let shadow = servant.bytes().fold(room, |shadow, byte| shadow.wrapping_mul(33) ^ u32::from(byte));
    let stolen = if shadow % 53 == 44 { 3 + shadow % 5 } else { 0 };
    gold - toll(room) - stolen
}

pub fn caught(servant: &str, rooms: &[u32]) -> bool {
    let robbed: Vec<u32> = (1..=ROOMS).filter(|room| walk(servant, *room, 100) < 100 - toll(*room)).collect();
    !robbed.is_empty() && robbed == rooms
}
