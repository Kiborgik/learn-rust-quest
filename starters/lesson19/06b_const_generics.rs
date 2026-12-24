fn total(rolls: [u32; 3]) -> u32 {
    rolls.iter().sum()
}

struct Board<const W: usize, const H: usize> {
    tiles: [[char; W]; H],
}

impl Board {
    const AREA: usize = W * H;

    fn new(fill: char) -> Self {
        Board { tiles: [[fill; W]; H] }
    }

    fn turned(&self) -> Self {
        todo!()
    }
}

fn main() {
    let board = Board::<3, 2>::new('.');
    println!("{} tiles, {} rows after turning", Board::<3, 2>::AREA, board.turned().tiles.len());
    println!("{}", total([1, 2, 3]));
}
