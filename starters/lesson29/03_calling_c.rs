use std::ffi::{CString, c_char, c_int};

extern "C" {
    fn abs(x: c_int) -> c_int;
    fn strlen(s: *const c_char) -> usize;
}

pub fn c_abs(x: i32) -> Option<i32> {
    todo!()
}

pub fn c_strlen(text: &str) -> Option<usize> {
    todo!()
}

fn main() {
    println!("{:?} {:?}", c_abs(-7), c_strlen("hello"));
}
