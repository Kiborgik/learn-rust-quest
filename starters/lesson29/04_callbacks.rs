use std::ffi::{c_int, c_void};

unsafe extern "C" {
    fn qsort(
        base: *mut c_void,
        count: usize,
        size: usize,
        compare: extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hero {
    pub id: u32,
    pub level: u32,
}

extern "C" fn desc(a: *const c_void, b: *const c_void) -> c_int {
    0
}

pub fn sort_desc(values: &mut [i32]) {
    unsafe { qsort(values.as_mut_ptr().cast(), values.len(), size_of::<i32>(), desc) }
}

pub fn sort_heroes(heroes: &mut [Hero]) {
    todo!()
}

fn main() {
    let mut v = [3, 9, 1];
    sort_desc(&mut v);
    println!("{v:?}");
}
