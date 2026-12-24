use std::io::{self, Read, Write};
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::{env, fs, process};

const DROWNED: usize = 1_000_000;

pub struct Room(PathBuf);

impl Room {
    pub fn new(name: &str) -> Room {
        let path = env::temp_dir().join(format!("rust-quest-{}-{name}", process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("room for a folder");
        Room(path)
    }

    pub fn with(self, files: &[(&str, &str)]) -> Room {
        for (name, text) in files {
            let path = self.join(name);
            fs::create_dir_all(path.parent().expect("inside of the room")).expect("a folder");
            fs::write(path, text).expect("a file");
        }
        self
    }
}

impl Deref for Room {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub struct River<I> {
    lines: I,
    cup: Vec<u8>,
    drunk: usize,
}

impl<I: Iterator<Item = io::Result<String>>> River<I> {
    pub fn new(lines: impl IntoIterator<IntoIter = I>) -> Self {
        River { lines: lines.into_iter(), cup: Vec::new(), drunk: 0 }
    }
}

impl<I: Iterator<Item = io::Result<String>>> Read for River<I> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if self.drunk > DROWNED {
            return Err(io::Error::other("you have read a million bytes, and this river never ends"));
        }
        if self.cup.is_empty() {
            let Some(line) = self.lines.next() else { return Ok(0) };
            self.cup = (line? + "\n").into_bytes();
        }
        let size = self.cup.len().min(out.len());
        out[..size].copy_from_slice(&self.cup[..size]);
        self.cup.drain(..size);
        self.drunk += size;
        Ok(size)
    }
}

pub struct Paper {
    pub text: Vec<u8>,
    pub trips: u32,
    room: usize,
}

impl Paper {
    pub fn with_room_for(bytes: usize) -> Paper {
        Paper { text: Vec::new(), trips: 0, room: bytes }
    }
}

impl Write for Paper {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.trips += 1;
        if self.text.len() + bytes.len() > self.room {
            return Err(io::ErrorKind::StorageFull.into());
        }
        self.text.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
