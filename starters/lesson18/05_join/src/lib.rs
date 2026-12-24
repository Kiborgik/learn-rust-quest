pub fn tree_max(v: &[u32]) -> u32 {
    if v.len() <= 1_000 {
        return v.iter().copied().max().unwrap_or(0);
    }
    todo!()
}

pub fn count_paths(w: u32, h: u32) -> u64 {
    if w == 0 || h == 0 {
        return 1;
    }
    todo!()
}
