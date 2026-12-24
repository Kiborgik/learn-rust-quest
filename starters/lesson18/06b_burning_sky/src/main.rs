use rayon::prelude::*;

const WIDTH: usize = 60;
const HEIGHT: usize = 21;
const MOST_STEPS: usize = 36;
const SHADES: &[u8] = b".,:;+*%#$@";

fn steps(cx: f64, cy: f64) -> usize {
    todo!()
}

fn row(line: usize) -> String {
    let cy = -1.2 + 2.4 * line as f64 / (HEIGHT - 1) as f64;
    let shade = |column: usize| {
        let cx = -2.1 + 2.9 * column as f64 / WIDTH as f64;
        SHADES[steps(cx, cy) / 4] as char
    };
    (0..WIDTH).map(shade).collect()
}

fn main() {
    (0..HEIGHT).into_par_iter().for_each(|line| println!("{}", row(line)));
}
