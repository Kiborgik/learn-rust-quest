fn gems_before_cave_in(mine: [[u32; 4]; 3]) -> u32 {
    let mut gems = 0;
    for row in mine {
        for cell in row {
            if cell == 0 {
                break;
            }
            gems += cell;
        }
    }
    gems
}

fn safe_rows(mine: [[u32; 4]; 3]) -> u32 {
    todo!()
}

fn main() {
    let mine = [[1, 2, 3, 4], [5, 0, 7, 8], [9, 9, 9, 9]];
    println!("Gems collected: {}", gems_before_cave_in(mine));

    let cursed = [[1, 13, 1, 1], [2, 2, 2, 2], [3, 3, 3, 13]];
    println!("Safe rows: {}", safe_rows(cursed));
}
