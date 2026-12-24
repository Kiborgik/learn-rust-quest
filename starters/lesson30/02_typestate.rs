use std::marker::PhantomData;

pub struct Locked;
pub struct Unlocked;
pub struct Open;

pub struct Door<S> {
    code: u32,
    _state: PhantomData<S>,
}

impl<S> Door<S> {
    fn into_state<T>(self) -> Door<T> {
        Door { code: self.code, _state: PhantomData }
    }
}

impl Door<Locked> {
    pub fn new(code: u32) -> Door<Locked> {
        Door { code, _state: PhantomData }
    }

    pub fn unlock(self, code: u32) -> Result<Door<Unlocked>, Door<Locked>> {
        if code == self.code { Ok(self.into_state()) } else { Err(Door::new(0)) }
    }
}

impl Door<Unlocked> {}

impl Door<Open> {}

fn main() {
    let door = Door::new(1234);
    let _ = door.unlock(1234);
}
