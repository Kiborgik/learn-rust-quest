use std::io::{self, BufRead};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

pub struct Input(Receiver<String>);

pub enum Heard {
    Line(String),
    Nothing,
    Closed,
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
        Input(receiver)
    }

    #[cfg(test)]
    pub fn open() -> (mpsc::Sender<String>, Input) {
        let (sender, receiver) = mpsc::channel();
        (sender, Input(receiver))
    }

    #[cfg(test)]
    pub fn of(lines: &[&str]) -> Input {
        let (sender, input) = Input::open();
        lines.iter().for_each(|line| sender.send(line.to_string()).expect("the receiver is here"));
        input
    }

    pub fn line(&self) -> Option<String> {
        self.0.recv().ok()
    }

    pub fn within(&self, time: Duration) -> Heard {
        match self.0.recv_timeout(time) {
            Ok(line) => Heard::Line(line),
            Err(RecvTimeoutError::Timeout) => Heard::Nothing,
            Err(RecvTimeoutError::Disconnected) => Heard::Closed,
        }
    }
}
