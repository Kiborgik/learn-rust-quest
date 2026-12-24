use std::collections::{HashMap, HashSet, VecDeque};

const TURNS: u32 = 100;
const RAGE: u32 = 20;

const MAZES: [&str; 5] = [
    "
#####################
#H.................E#
#####################
#########.M.#########
#####################",
    "
#####################
#H..#.......#.......#
###.#.#####.#.#####.#
#...#.#.....#.#...#.#
#.###.#.#####.#.#.#.#
#.....#.......#.#..E#
#################.###
#######.M.......#####
#####################",
    "
#####################
#H.................E#
#.#########.#######.#
#.#########M#######.#
#.#################.#
#.......#...........#
#######.#.###########
#######...###########
#####################",
    "
#####################
#..........E..#.....#
#.###.#.#.#.###.###.#
#...#.#.#.#.......#.#
#.#.#.#.###.#######.#
#....M#...#.#...#...#
#######.#.###.#.#.#.#
#H................#.#
#####################",
    "
#####################
#......E#.......#...#
#.#####.#.###.#.###.#
#...#...#...#.#.....#
###.#.###.###.#####.#
#.#..M#.......#.....#
#.###.#.###.#.#.#####
#.......#H....#.....#
#####################",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Place {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    North,
    East,
    South,
    West,
    Wait,
}

impl Step {
    pub const WAYS: [Step; 4] = [Step::North, Step::East, Step::South, Step::West];

    pub fn from(self, Place { x, y }: Place) -> Place {
        match self {
            Step::North => Place { x, y: y - 1 },
            Step::East => Place { x: x + 1, y },
            Step::South => Place { x, y: y + 1 },
            Step::West => Place { x: x - 1, y },
            Step::Wait => Place { x, y },
        }
    }
}

pub struct Maze {
    rows: Vec<Vec<char>>,
    pub hero: Place,
    pub bull: Place,
    pub exit: Place,
}

impl Maze {
    pub fn parse(map: &str) -> Maze {
        let rows: Vec<Vec<char>> = map.trim().lines().map(|row| row.chars().collect()).collect();
        let find = |wanted: char| {
            let x_in = |row: &Vec<char>| row.iter().position(|tile| *tile == wanted);
            let (y, x) = rows.iter().enumerate().find_map(|(y, row)| Some((y, x_in(row)?))).expect("a full map");
            Place { x: x as i32, y: y as i32 }
        };
        Maze { hero: find('H'), bull: find('M'), exit: find('E'), rows }
    }

    pub fn is_free(&self, place: Place) -> bool {
        let row = usize::try_from(place.y).ok().and_then(|y| self.rows.get(y));
        let tile = usize::try_from(place.x).ok().and_then(|x| row?.get(x));
        tile.is_some_and(|tile| *tile != '#')
    }

    fn hunt(&mut self) {
        let mut far = HashMap::from([(self.hero, 0)]);
        let mut open = VecDeque::from([self.hero]);
        while let Some(place) = open.pop_front() {
            for next in Step::WAYS.map(|way| way.from(place)) {
                if self.is_free(next) && !far.contains_key(&next) {
                    far.insert(next, far[&place] + 1);
                    open.push_back(next);
                }
            }
        }
        let around = Step::WAYS.map(|way| way.from(self.bull));
        let closest = around.into_iter().filter(|place| far.contains_key(place)).min_by_key(|place| far[place]);
        self.bull = closest.unwrap_or(self.bull);
    }

    fn picture(&self, trail: &HashSet<Place>) -> String {
        let mut picture = String::new();
        for (y, row) in self.rows.iter().enumerate() {
            for (x, tile) in row.iter().enumerate() {
                let place = Place { x: x as i32, y: y as i32 };
                picture.push(match tile {
                    '#' => '#',
                    _ if place == self.bull => 'M',
                    _ if place == self.hero => 'H',
                    _ if place == self.exit => 'E',
                    _ if trail.contains(&place) => '.',
                    _ => ' ',
                });
            }
            picture.push('\n');
        }
        picture
    }
}

fn escape(number: usize, map: &str, next_step: fn(&Maze) -> Step) -> Result<u32, String> {
    let mut maze = Maze::parse(map);
    let mut trail = HashSet::new();
    for turn in 1..=TURNS {
        trail.insert(maze.hero);
        let place = next_step(&maze).from(maze.hero);
        if maze.is_free(place) {
            maze.hero = place;
        }
        if maze.hero == maze.exit {
            return Ok(turn);
        }
        if maze.hero != maze.bull && turn % 3 != 0 {
            maze.hunt();
        }
        if maze.hero == maze.bull {
            return Err(format!("Maze {number}: the Minotaur got you in turn {turn}.\n{}", maze.picture(&trail)));
        }
    }
    Err(format!("Maze {number}: still lost after {TURNS} turns.\n{}", maze.picture(&trail)))
}

pub fn rage(next_step: fn(&Maze) -> Step) -> u32 {
    let mut lost = Vec::new();
    for (number, map) in (1..).zip(MAZES) {
        match escape(number, map, next_step) {
            Ok(turns) => println!("Maze {number}: out after {turns} turns."),
            Err(story) => lost.push(story),
        }
    }
    if let Some(story) = lost.first() {
        println!("{story}");
    }
    lost.len() as u32 * RAGE
}
