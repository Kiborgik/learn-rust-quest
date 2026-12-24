struct Fibonacci {
    current: u64,
    next: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { current: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        todo!()
    }
}

struct Steps {
    pos: u32,
    end: u32,
    step: u32,
}

impl Iterator for Steps {
    fn next(&mut self) -> Option<u32> {
        if self.pos >= self.end {
            return None;
        }
        let value = self.pos;
        self.pos += self.step;
        Some(value)
    }
}

fn even_fibs_below(limit: u64) -> u64 {
    todo!()
}

fn main() {
    let first: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("{:?}", first);
}
