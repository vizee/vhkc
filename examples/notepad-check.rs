// Console-only end-to-end smoke test. All keystrokes go through the driver.
use std::{mem, thread::sleep, time::Duration};
use vhkc::{Key::*, KeyboardController};
use windows_sys::Win32::{
    Foundation::HWND,
    System::RemoteDesktop::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
fn console() -> bool {
    let mut session = 0;
    unsafe {
        ProcessIdToSessionId(std::process::id(), &mut session) != 0
            && session != 0
            && session == WTSGetActiveConsoleSessionId()
    }
}
fn class(hwnd: HWND) -> String {
    let mut name = [0; 128];
    let n = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), 128) };
    String::from_utf16_lossy(&name[..n as usize]).to_ascii_lowercase()
}
fn editor() -> Option<(HWND, HWND)> {
    if !console() {
        return None;
    }
    unsafe {
        let mut gui: GUITHREADINFO = mem::zeroed();
        gui.cbSize = mem::size_of::<GUITHREADINFO>() as _;
        if GetGUIThreadInfo(0, &mut gui) == 0
            || gui.hwndActive != GetForegroundWindow()
            || class(gui.hwndActive) != "notepad"
            || !matches!(
                class(gui.hwndFocus).as_str(),
                "edit" | "richeditd2dpt" | "richedit50w"
            )
        {
            return None;
        }
        if [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN]
            .iter()
            .any(|v| GetAsyncKeyState(*v as i32) < 0)
            || GetKeyState(VK_CAPITAL as i32) & 1 != 0
        {
            return None;
        }
        Some((gui.hwndActive, gui.hwndFocus))
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    if !console() {
        return Err("BLOCKED: local console required".into());
    }
    if std::env::args().nth(1).as_deref() != Some("type") {
        return Err("Usage: notepad-check.exe type".into());
    }
    println!("Focus an empty Notepad editor in 10 seconds. US layout, Caps Lock off.");
    sleep(Duration::from_secs(10));
    let target = editor().ok_or("BLOCKED: check Notepad focus, modifiers and Caps Lock")?;
    let mut k = KeyboardController::new()?;
    for key in [H, E, L, L, O, Space, V, H, K, C] {
        if editor() != Some(target) {
            return Err("STOP: focus or session changed".into());
        }
        k.key_down(key)?;
        sleep(Duration::from_millis(65));
        k.key_up(key)?;
        sleep(Duration::from_millis(65));
    }
    k.release_all()?;
    println!("Reports submitted. Verify the editor text independently.");
    Ok(())
}
