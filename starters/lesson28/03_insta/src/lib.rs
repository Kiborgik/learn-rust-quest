pub type Quest = (u32, &'static str, u32, bool);

pub fn render_board(quests: &[Quest]) -> String {
    quests
        .iter()
        .map(|(id, title, gold, done)| {
            let mark = if *done { ' ' } else { 'x' };
            format!("[{mark}] #{id} {title:<16} {gold:>4}g")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn render_receipt(hero: &str, items: &[(&str, u32)]) -> String {
    let mut out = format!("Receipt for {hero}\n");
    for (item, price) in items {
        out += &format!("  {item:<12}{price:>5}\n");
    }
    let total: u32 = items.iter().map(|(_, p)| p).sum();
    out += &format!("  {:<12}{total:>5}", "TOTAL");
    out
}
