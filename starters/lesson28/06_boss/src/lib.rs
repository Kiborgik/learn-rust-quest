pub const BIG_DEPOSIT: u32 = 500;

pub trait Clock {
    fn today(&self) -> u32;
}

#[cfg_attr(test, mockall::automock)]
pub trait Herald {
    fn announce(&mut self, message: &str);
}

#[derive(Debug, Clone, PartialEq)]
pub struct Deposit {
    pub hero: String,
    pub gold: u32,
    pub day: u32,
}

pub fn full_weeks(from: u32, to: u32) -> u32 {
    (to - from + 6) / 7
}

pub struct Vault<C: Clock, H: Herald> {
    clock: C,
    herald: H,
    deposits: Vec<Deposit>,
}

impl<C: Clock, H: Herald> Vault<C, H> {
    pub fn new(clock: C, herald: H) -> Self {
        Vault { clock, herald, deposits: Vec::new() }
    }

    pub fn deposit(&mut self, hero: &str, gold: u32) -> Result<(), String> {
        if gold == 0 {
            return Err("nothing to deposit".to_string());
        }
        let day = self.clock.today();
        self.deposits.push(Deposit { hero: hero.to_string(), gold, day });
        self.herald.announce(&format!("{hero} stored {gold} gold!"));
        Ok(())
    }

    pub fn worth(&self, hero: &str) -> u64 {
        let today = self.clock.today();
        self.deposits
            .iter()
            .filter(|d| d.hero == hero)
            .map(|d| {
                let weeks = full_weeks(d.day, today);
                (d.gold + d.gold * weeks / 100) as u64
            })
            .sum()
    }

    pub fn statement(&self) -> String {
        let mut sorted: Vec<&Deposit> = self.deposits.iter().collect();
        sorted.sort_by(|a, b| a.hero.cmp(&b.hero));
        let mut lines: Vec<String> =
            sorted.iter().map(|d| format!("day {:>3}  {:<8}{:>6}", d.day, d.hero, d.gold)).collect();
        let total: u64 = self.deposits.iter().map(|d| d.gold as u64).sum();
        lines.push(format!("{:<17}{:>6}", "total", total));
        lines.join("\n")
    }
}
