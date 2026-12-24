use std::cell::Cell;

const LINE: usize = 16;
const NOWHERE: usize = usize::MAX;

pub struct Shelf {
    pub width: usize,
    pub height: usize,
    books: Vec<u32>,
    in_hand: Cell<usize>,
    trips: Cell<u32>,
}

impl Shelf {
    pub fn new(width: usize, height: usize) -> Shelf {
        let books = (0..width * height).map(|n| n as u32 % 10).collect();
        Shelf { width, height, books, in_hand: Cell::new(NOWHERE), trips: Cell::new(0) }
    }

    pub fn book(&self, row: usize, column: usize) -> u32 {
        let place = row * self.width + column;
        if self.in_hand.get() != place / LINE {
            self.in_hand.set(place / LINE);
            self.trips.set(self.trips.get() + 1);
        }
        self.books[place]
    }

    pub fn trips(&self) -> u32 {
        self.trips.get()
    }
}
