use vhkc::{Error, Key, KeyboardController};
fn main() -> Result<(), Error> {
    let mut keyboard = KeyboardController::new()?;
    keyboard.key_down(Key::LeftShift)?;
    keyboard.key_down(Key::A)?;
    keyboard.key_up(Key::A)?;
    keyboard.release_all()
}
