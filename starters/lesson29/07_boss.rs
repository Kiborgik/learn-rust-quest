use std::mem::MaybeUninit;

pub struct Cage<T, const N: usize> {
    cells: [MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> Cage<T, N> {
    pub fn new() -> Self {
        Cage { cells: [const { MaybeUninit::uninit() }; N], len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.cells[self.len].write(value);
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        None
    }

    pub fn as_slice(&self) -> &[T] {
        &[]
    }
}

fn main() {
    let mut cage: Cage<String, 4> = Cage::new();
    cage.push("shadow".into()).unwrap();
    cage.push("whisper".into()).unwrap();
    println!("{:?}", cage.as_slice());
    println!("{:?}", cage.pop());
}
