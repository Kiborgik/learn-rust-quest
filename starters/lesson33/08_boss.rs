mod labyrinth;

use labyrinth::{Maze, Step};

fn next_step(maze: &Maze) -> Step {
    Step::East
}

fn main() {
    println!("HP {}", labyrinth::rage(next_step));
}
