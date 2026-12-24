struct Scroll {
    title: &str,
    lines: Vec<&str>,
}

struct Tokens {
    rest: &str,
}

fn parse(text: &str) -> Scroll {
    todo!()
}

impl Scroll {
    fn longest_line(&self) -> Option<&str> {
        todo!()
    }

    fn find(&self, word: &str) -> Option<&str> {
        todo!()
    }
}

impl Iterator for Tokens {
    type Item = &str;

    fn next(&mut self) -> Option<&str> {
        todo!()
    }
}

fn tokens(text: &str) -> Tokens {
    todo!()
}

fn title_or(scroll: &Scroll, fallback: &str) -> &str {
    todo!()
}

fn main() {
    let scroll = parse("The Crab Codex\nFirst, be kind.\nSecond, be brave.");
    println!("{}: {} lines", title_or(&scroll, "Untitled"), scroll.lines.len());
    println!("{:?} {:?}", scroll.longest_line(), scroll.find("kind"));
    println!("{}", tokens("be kind to crabs").count());
}
