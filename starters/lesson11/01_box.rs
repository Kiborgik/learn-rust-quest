#[derive(Debug)]
enum Expr {
    Num(i64),
    Add(Expr, Expr),
    Mul(Expr, Expr),
    Neg(Expr),
}

use Expr::*;

fn eval(e: &Expr) -> i64 {
    todo!()
}

fn count_numbers(e: &Expr) -> usize {
    todo!()
}

fn example() -> Expr {
    Mul(Box::new(Add(Box::new(Num(2)), Box::new(Num(3)))), Box::new(Num(4)))
}

fn main() {
    println!("{:?} = {}", example(), eval(&example()));
}
