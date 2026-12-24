pub fn sum_of_squares(nums: &[u64]) -> u64 {
    nums.par_iter().map(|n| n * n).sum()
}

pub fn is_prime(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| !n.is_multiple_of(d))
}

pub fn count_primes(limit: u64) -> usize {
    todo!()
}
