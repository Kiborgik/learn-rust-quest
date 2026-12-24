fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b' ' {
            return &s[0..i + 1];
        }
    }
    s
}

fn middle(items: &[i32]) -> &[i32] {
    todo!()
}

fn sum(numbers: &[u32]) -> u32 {
    todo!()
}

fn keep_first_word() -> String {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    word.to_string()
}

fn main() {
    println!("[{}]", first_word("treasure map"));
    println!("{:?}", middle(&[1, 2, 3, 4, 5]));
    println!("{}", sum(&[1, 2, 3]));
    println!("{}", keep_first_word());
}
