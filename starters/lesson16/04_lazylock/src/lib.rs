use regex::Regex;

static CALL: Regex = Regex::new(r"\b[a-z]+!").unwrap();

pub fn is_call(word: &str) -> bool {
    CALL.is_match(word)
}

pub fn count_calls(text: &str) -> usize {
    todo!()
}
