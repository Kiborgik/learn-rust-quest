use crate::files;
use crate::player::Save;
use crate::ui::*;
use crate::view;
use crate::world::World;
use std::io;

pub const CANCELLED: &str = "Cancelled. Nothing changed.";

pub fn print_reset_warning(world: &World, save: &Save) {
    println!();
    say(2, "**RESET** starts the game again from zero.", red);
    let (quests, awards) = (view::several(view::done(world, save), "quest"), view::several(save.awards.len(), "award"));
    say_after(4, "• ", dim, &format!("Your progress is deleted: {} XP, {quests}, {awards}.", save.xp), as_is);
    say_after(4, "• ", dim, "Every exercise file is replaced with the original one.", as_is);
    say(2, &format!("Files you changed are saved in `{}/` first.", files::BACKUP), dim);
    ask_yes();
}

pub fn ask_yes() {
    print!("  Type {} to go on, anything else to cancel: ", bold("yes"));
    flush();
}

pub fn is_yes(answer: &str) -> bool {
    answer.trim().eq_ignore_ascii_case("yes")
}

pub fn full_reset(world: &World) -> io::Result<usize> {
    let restored = files::restore_all(world)?;
    Save::wipe();
    Ok(restored)
}

pub fn report_reset(result: io::Result<usize>) -> bool {
    match &result {
        Ok(count) => say(2, &format!("Done. Progress deleted, {} restored.", view::several(*count, "file")), yellow),
        Err(e) => say(2, &format!("Reset failed, your progress is still here: {e}"), red),
    }
    result.is_ok()
}
