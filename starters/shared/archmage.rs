const ARCHMAGE_HP: u32 = 300;
const YOUR_HP: u32 = 100;
const MOST_MANA: u32 = 6;

pub enum Move {
    Strike,
    Fireball,
    Shield,
    Rest,
}

pub struct View {
    pub turn: u32,
    pub hp: u32,
    pub mana: u32,
    pub foe_hp: u32,
    pub foe_glows: bool,
}

pub trait Duelist {
    fn name(&self) -> String;
    fn next_move(&mut self, view: &View) -> Move;
}

pub fn duel(bot: &mut dyn Duelist) -> u32 {
    let (mut hp, mut mana, mut foe_hp) = (YOUR_HP, 0, ARCHMAGE_HP);
    let mut turn = 0;
    while hp > 0 && foe_hp > 0 && turn < 99 {
        turn += 1;
        let foe_glows = turn % 4 == 0;
        let mut damage = if foe_glows { 40 } else { 4 };
        match bot.next_move(&View { turn, hp, mana, foe_hp, foe_glows }) {
            Move::Strike => foe_hp = foe_hp.saturating_sub(10),
            Move::Fireball if mana >= 3 => {
                mana -= 3;
                foe_hp = foe_hp.saturating_sub(45);
            }
            Move::Fireball => {}
            Move::Shield => damage = 0,
            Move::Rest => mana = MOST_MANA.min(mana + 2),
        }
        hp = hp.saturating_sub(damage);
    }
    foe_hp
}
