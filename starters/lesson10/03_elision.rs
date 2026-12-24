struct Library {
    motto: String,
}

impl Library {
    fn motto(&self) -> &str {
        &self.motto
    }

    fn echo(&self, request: &str) -> &str {
        if self.motto.contains(request) { request } else { &self.motto }
    }
}

fn last_word(text: &str) -> &str {
    text.split_whitespace().last().unwrap_or("")
}

fn which_has(a: &str, b: &str, keyword: &str) -> &str {
    if a.contains(keyword) {
        a
    } else if b.contains(keyword) {
        b
    } else {
        ""
    }
}

fn main() {
    let lib = Library { motto: String::from("knowledge is power") };
    println!("{}", lib.motto());
    println!("{}", lib.echo("power"));
    println!("{}", last_word("the final page"));
    println!("{}", which_has("cats", "dogs", "og"));
}
