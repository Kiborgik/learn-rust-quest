pub unsafe fn sum_first_unchecked(v: &[u32], n: usize) -> u32 {
    let mut total = 0;
    for i in 0..n {
        total += unsafe { *v.get_unchecked(i) };
    }
    total
}

pub fn sum_first(v: &[u32], n: usize) -> Option<u32> {
    if n > v.len() {
        return None;
    }
    Some(sum_first_unchecked(v, n))
}

pub fn average_first(v: &[u32], n: usize) -> Option<u32> {
    todo!()
}

fn main() {
    println!("{:?}", sum_first(&[1, 2, 3], 2));
}
