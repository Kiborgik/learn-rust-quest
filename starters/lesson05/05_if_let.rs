enum Spell {
    Fire(u32),
    Ice(u32),
    Heal,
}

fn describe_drop(drop: Option<&str>) -> String {
    todo!()
}

fn find_even(nums: &[i32]) -> Option<i32> {
    for &n in nums {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn first_even(nums: &[i32]) -> i32 {
    let Some(n) = find_even(nums);
    n
}

fn drain_stack(stack: &mut Vec<u32>) -> u32 {
    let mut total = 0;
    while let item = stack.pop() {
        total += item;
    }
    total
}

fn count_fire(spells: &[Spell]) -> usize {
    todo!()
}

fn main() {
    println!("{}", describe_drop(Some("Amulet")));
    println!("{}", first_even(&[3, 5, 8, 9]));
    let mut stack = vec![1, 2, 3];
    println!("{}", drain_stack(&mut stack));
    println!("{}", count_fire(&[Spell::Fire(3), Spell::Heal, Spell::Ice(2)]));
}
