use crate::ui::lines_passed;
use std::cell::{Cell, RefCell};
use std::io::{self, BufRead};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::Duration;

pub struct Input {
    lines: Receiver<String>,
    ahead: RefCell<Option<String>>,
    is_script: bool,
    is_over: Cell<bool>,
}

pub enum Heard {
    Line(String),
    Nothing,
    Closed,
}

impl From<Receiver<String>> for Input {
    fn from(lines: Receiver<String>) -> Input {
        Input { lines, ahead: RefCell::new(None), is_script: false, is_over: Cell::new(false) }
    }
}

impl Input {
    pub fn listen() -> Input {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            for line in io::stdin().lock().lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Input::from(receiver)
    }

    #[cfg(test)]
    pub fn open() -> (mpsc::Sender<String>, Input) {
        let (sender, receiver) = mpsc::channel();
        (sender, Input { is_script: true, ..Input::from(receiver) })
    }

    #[cfg(test)]
    pub fn of(lines: &[&str]) -> Input {
        let (sender, input) = Input::open();
        lines.iter().for_each(|line| sender.send(line.to_string()).expect("the receiver is here"));
        input
    }

    pub fn enter(&self) -> Option<()> {
        if self.is_script { Some(()) } else { self.line().map(|_| ()) }
    }

    pub fn is_waiting(&self) -> bool {
        let mut ahead = self.ahead.borrow_mut();
        if ahead.is_none() {
            match self.lines.try_recv() {
                Ok(line) => {
                    lines_passed(1);
                    *ahead = Some(line);
                }
                Err(problem) => self.is_over.set(problem == TryRecvError::Disconnected),
            }
        }
        ahead.is_some()
    }

    pub fn forget_enter(&self) {
        if !self.is_script {
            self.ahead.borrow_mut().take_if(|line| line.trim().is_empty());
        }
    }

    pub fn is_closed(&self) -> bool {
        self.is_over.get()
    }

    pub fn line(&self) -> Option<String> {
        if let Some(line) = self.ahead.take() {
            return Some(line);
        }
        let line = self.lines.recv().ok();
        lines_passed(line.iter().len());
        line
    }

    pub fn within(&self, time: Duration) -> Heard {
        if self.is_waiting() {
            return self.line().map_or(Heard::Closed, Heard::Line);
        }
        match self.lines.recv_timeout(time) {
            Ok(line) => {
                lines_passed(1);
                Heard::Line(line)
            }
            Err(RecvTimeoutError::Timeout) => Heard::Nothing,
            Err(RecvTimeoutError::Disconnected) => Heard::Closed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::{Blank, Shot, page, stage};

    fn typed(lines: &[&str]) -> Input {
        let (sender, receiver) = mpsc::channel();
        lines.iter().for_each(|line| sender.send(line.to_string()).unwrap());
        Input::from(receiver)
    }

    #[test]
    fn an_enter_that_ends_a_film_is_used_up() {
        let input = typed(&["", "go 3"]);
        for _ in 0..2 {
            assert!(input.is_waiting());
            input.forget_enter();
        }
        assert_eq!(input.line().as_deref(), Some("go 3"));
    }

    #[test]
    fn a_key_press_moves_the_page_once() {
        let stage = page(&[Shot::BIG], &|shot| stage(&Blank, shot)).unwrap();
        let before = stage.up().unwrap();
        let input = typed(&[""]);
        assert!(input.is_waiting());
        assert_eq!(stage.up(), Some(before + 1));
        input.line();
        assert_eq!(stage.up(), Some(before + 1));
    }
}
