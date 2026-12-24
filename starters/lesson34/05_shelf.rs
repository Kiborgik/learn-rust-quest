mod shelf;

use shelf::Shelf;

fn sum(shelf: &Shelf) -> u32 {
    let mut total = 0;
    for column in 0..shelf.width {
        for row in 0..shelf.height {
            total += shelf.book(row, column);
        }
    }
    total
}

fn brightest_row(shelf: &Shelf) -> Option<usize> {
    todo!()
}

fn main() {
    let shelf = Shelf::new(640, 100);
    println!("sum {}, {} trips to the cellar", sum(&shelf), shelf.trips());
}
