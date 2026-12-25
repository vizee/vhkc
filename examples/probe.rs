use vhkc::{DriverStatus, Error, Key, KeyboardController as K};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_F13, VK_F18, VK_LSHIFT,
};
fn observe(key: u16, pressed: bool) {
    for _ in 0..100 {
        if (unsafe { GetAsyncKeyState(key.into()) } < 0) == pressed {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("VK {key} did not reach pressed={pressed}");
}
fn main() -> Result<(), Error> {
    match std::env::args().nth(1).as_deref() {
        Some("install") => println!("{:?}", K::install_driver()?),
        Some("uninstall") => println!("{:?}", K::uninstall_driver()?),
        Some("absent") => {
            assert_eq!(K::driver_status()?, DriverStatus::Absent);
            assert!(matches!(K::new(), Err(Error::NotInstalled)));
            println!("absent OK");
        }
        Some("transport") => {
            let mut k = K::new()?;
            assert!(matches!(
                K::driver_status()?,
                DriverStatus::Ready { busy: true, .. }
            ));
            assert!(matches!(K::new(), Err(Error::Busy)));
            assert!(matches!(K::uninstall_driver(), Err(Error::Busy)));
            k.key_down(Key::LeftShift)?;
            for key in [
                Key::F13,
                Key::F13,
                Key::F14,
                Key::F15,
                Key::F16,
                Key::F17,
                Key::F18,
            ] {
                k.key_down(key)?;
            }
            assert!(matches!(k.key_down(Key::F19), Err(Error::Rollover)));
            k.key_up(Key::F13)?;
            k.key_up(Key::F13)?;
            k.key_down(Key::F19)?;
            k.release_all()?;
            drop(k);
            let exit = std::process::Command::new(std::env::current_exe()?)
                .arg("exit-held")
                .status()?;
            assert_eq!(exit.code(), Some(86));
            assert!(matches!(
                K::driver_status()?,
                DriverStatus::Ready { busy: false, .. }
            ));
            let mut again = K::new()?;
            for key in [Key::F13, Key::F14, Key::F15, Key::F16, Key::F17, Key::F18] {
                again.key_down(key)?;
            }
            again.release_all()?;
            println!("transport OK: 6KRO, exclusive access, cleanup and reacquisition (no desktop observation)");
        }
        Some("exit-held") => {
            let mut k = K::new()?;
            k.key_down(Key::F19)?;
            std::process::exit(86)
        }
        Some("recover") => {
            observe(VK_LSHIFT, false);
            let exit = std::process::Command::new(std::env::current_exe()?)
                .arg("crash")
                .status()?;
            assert_eq!(exit.code(), Some(86));
            observe(VK_LSHIFT, false);
            drop(K::new()?);
            println!("cleanup OK");
        }
        Some(mode @ ("keys" | "crash")) => {
            let mut k = K::new()?;
            assert!(matches!(K::new(), Err(Error::Busy)));
            assert!(matches!(K::uninstall_driver(), Err(Error::Busy)));
            k.key_down(Key::LeftShift)?;
            observe(VK_LSHIFT, true);
            if mode == "crash" {
                // Exit without Rust destructors. Only kernel cleanup can release Shift.
                std::process::exit(86)
            }
            for key in [
                Key::F13,
                Key::F13,
                Key::F14,
                Key::F15,
                Key::F16,
                Key::F17,
                Key::F18,
            ] {
                k.key_down(key)?
            }
            assert!(matches!(k.key_down(Key::F19), Err(Error::Rollover)));
            observe(VK_F13, true);
            observe(VK_F18, true);
            k.key_up(Key::F13)?;
            k.key_up(Key::F13)?;
            k.release_all()?;
            observe(VK_F13, false);
            observe(VK_F18, false);
            observe(VK_LSHIFT, false);
            drop(k);
            drop(K::new()?);
            println!("keys OK");
        }
        _ => println!("{:?}", K::driver_status()?),
    }
    Ok(())
}
