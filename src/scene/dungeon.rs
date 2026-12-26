use super::{between, ease};
use crate::ui::{Canvas, Film, Role, Size};

const WIDE: usize = 9;
const ROWS: usize = 10;
const WALK: usize = 12;
const FLOOR: i32 = 8;
const CRAB: [&str; 2] = ["\\/oo\\/", " '--'"];
const FLAMES: [&str; 3] = ["(", ")", "\""];
const GOLD: [&str; 2] = ["$ $", "$$$"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Door {
    Closed,
    Open,
    Won,
    Lost,
}

#[derive(Clone)]
pub struct Dungeon {
    pub rooms: Vec<(Door, String)>,
    pub here: usize,
    pub walks: bool,
    pub hearts: usize,
    pub most_hearts: usize,
    pub size: Size,
}

impl Dungeon {
    fn left(&self, room: usize) -> i32 {
        (room * WIDE) as i32
    }

    fn walls(&self, frame: usize, canvas: &mut Canvas) {
        let count = self.rooms.len();
        canvas.write(0, 1, &"_".repeat(count * WIDE + 1), Role::Soft);
        canvas.write(0, FLOOR, &"=".repeat(count * WIDE + 1), Role::Soft);
        for (room, (door, foe)) in self.rooms.iter().enumerate() {
            let x = self.left(room);
            let is_dark = room > self.here;
            for y in 2..FLOOR {
                let is_door = y > 4 && room > 0 && room <= self.here;
                canvas.write(x, y, if is_door { " " } else { "|" }, Role::Soft);
            }
            let role = if is_dark { Role::Line } else { Role::Text };
            canvas.write(x + 4, 2, &(room + 1).to_string(), role);
            if !is_dark {
                canvas.shout(x + 1, 3, FLAMES[(frame / 3 + room) % FLAMES.len()], Role::Gold);
                canvas.write(x + 1, 4, "|", Role::You);
            }
            match door {
                Door::Won => canvas.shout(x + 4, 4, "✔", Role::Good),
                Door::Lost => canvas.shout(x + 4, 4, "✘", Role::Bad),
                Door::Open => canvas.shout(x + 3, 4, foe, Role::Foe),
                Door::Closed => canvas.write(x + 4, 5, "?", Role::Line),
            }
        }
        (2..FLOOR).for_each(|y| canvas.write(self.left(count), y, "|", Role::Soft));
    }
}

impl Film for Dungeon {
    fn size(&self) -> (usize, usize) {
        (self.rooms.len() * WIDE + 1, if self.size == Size::Big { ROWS } else { 1 })
    }

    fn frames(&self) -> usize {
        if self.walks && self.size == Size::Big { WALK + 1 } else { 1 }
    }

    fn in_words(&self) -> String {
        format!("room {} of {}, {} hearts", self.here + 1, self.rooms.len(), self.hearts)
    }

    fn draw(&self, frame: usize, canvas: &mut Canvas) {
        for heart in 0..self.most_hearts {
            let is_left = heart < self.hearts;
            canvas.shout(
                2 * heart as i32 + 1,
                0,
                if is_left { "♥" } else { "♡" },
                if is_left { Role::Bad } else { Role::Line },
            );
        }
        canvas.write(
            2 * self.most_hearts as i32 + 3,
            0,
            &format!("room {} of {}", self.here + 1, self.rooms.len()),
            Role::Soft,
        );
        if self.size == Size::Small {
            return;
        }
        self.walls(frame, canvas);
        let part = if self.walks { ease(frame, WALK) } else { 1.0 };
        let from = self.here.saturating_sub(1);
        let x = between(self.left(from) as f32, self.left(self.here) as f32, part) as i32 + 2;
        let bob = i32::from(self.walks && frame % 4 < 2 && frame < WALK);
        for (row, line) in CRAB.iter().enumerate() {
            canvas.shout(x, FLOOR - 2 + row as i32 - bob, line, Role::You);
        }
        let last = self.rooms.len() - 1;
        if self.here == last {
            canvas.shout(self.left(last) + 5, FLOOR + 1, GOLD[frame / 4 % 2], Role::Gold);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ansi::strip;
    use crate::ui::{picture, still};

    #[test]
    fn the_crab_walks_into_the_next_room() {
        let film = Dungeon {
            rooms: vec![(Door::Won, "(o_o)".into()), (Door::Open, "(x_x)".into()), (Door::Closed, "(?_?)".into())],
            here: 1,
            walks: true,
            hearts: 2,
            most_hearts: 3,
            size: Size::Big,
        };
        let place = |lines: Vec<String>| lines.iter().find_map(|line| strip(line).find("/oo")).unwrap();
        assert!(place(picture(&film, 0)) + WIDE <= place(still(&film)) + 1);
        let last: String = still(&film).iter().map(|line| strip(line) + "\n").collect();
        assert!(last.contains("♥ ♥ ♡") && last.contains("(x_x)") && !last.contains("(?_?)"), "{last}");
    }
}
