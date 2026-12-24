pub type Place = (i32, i32);

pub const NORTH: Place = (0, -1);
pub const EAST: Place = (1, 0);
pub const SOUTH: Place = (0, 1);
pub const WEST: Place = (-1, 0);
pub const WAYS: [Place; 4] = [NORTH, EAST, SOUTH, WEST];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
    Door,
    Stairs,
}

pub const SIGNS: [(char, Tile); 4] = [('#', Tile::Wall), ('.', Tile::Floor), ('+', Tile::Door), ('>', Tile::Stairs)];

#[derive(Debug, PartialEq)]
pub enum MapError {
    Empty,
    Crooked { row: usize },
    Unknown { sign: char },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    width: usize,
    tiles: Vec<Tile>,
}

pub fn step((x, y): Place, (dx, dy): Place) -> Place {
    (x + dx, y + dy)
}

impl Map {
    pub fn solid(width: usize, height: usize) -> Map {
        Map { width, tiles: vec![Tile::Wall; width * height] }
    }

    pub fn size(&self) -> (i32, i32) {
        (self.width as i32, (self.tiles.len() / self.width) as i32)
    }

    pub fn parse(text: &str) -> Result<Map, MapError> {
        todo!()
    }

    pub fn tile(&self, place: Place) -> Tile {
        todo!()
    }

    pub fn set(&mut self, place: Place, tile: Tile) {
        todo!()
    }

    pub fn draw(&self, over: impl Fn(Place) -> Option<char>) -> String {
        todo!()
    }
}
