use std::cell::Cell;

thread_local! {
    static TALLY: Cell<u64> = const { Cell::new(0) };
}

pub fn tick() {
    let _ = TALLY.try_with(|tally| tally.set(tally.get() + 1));
}

pub fn count<T>(job: impl FnOnce() -> T) -> (T, u64) {
    let before = TALLY.get();
    let result = job();
    (result, TALLY.get() - before)
}
