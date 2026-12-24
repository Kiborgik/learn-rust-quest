static mut VISITS: u32 = 0;
static mut LOG: Vec<String> = Vec::new();

pub fn visit() -> u32 {
    unsafe {
        VISITS += 1;
        VISITS
    }
}

pub fn log(line: &str) {
    unsafe { LOG.push(line.to_string()) }
}

pub fn log_len() -> usize {
    unsafe { LOG.len() }
}

fn main() {
    visit();
    log("hello");
    println!("{} visits, {} log lines", visit(), log_len());
}
