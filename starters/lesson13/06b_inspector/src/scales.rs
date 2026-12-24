#[deprecated(note = "it always rounds down, use `pounds`")]
pub fn old_pounds(grams: u32) -> u32 {
    grams / 500
}
