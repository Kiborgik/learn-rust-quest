use rayon::prelude::*;

pub fn with_crew<T: Send>(threads: usize, job: impl FnOnce() -> T + Send) -> (T, usize) {
    todo!()
}

pub fn total_weight(items: &[u64]) -> u64 {
    items.par_iter().sum()
}
