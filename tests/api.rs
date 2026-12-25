use vhkc::{DriverStatus, Error, Key, KeyboardController as K, Outcome};
#[test]
fn usage_ids() {
    for (k, id) in [
        (Key::A, 4),
        (Key::Enter, 40),
        (Key::F1, 58),
        (Key::KpEnter, 88),
        (Key::F24, 115),
        (Key::LeftCtrl, 224),
        (Key::RightWin, 231),
    ] {
        assert_eq!(k as u8, id)
    }
}
#[test]
fn errors() {
    for (n, expect) in [
        (5, "PermissionDenied"),
        (32, "Busy"),
        (234, "Rollover"),
        (0x800b0109u32 as i32, "Signature"),
    ] {
        assert!(Error::from(std::io::Error::from_raw_os_error(n))
            .to_string()
            .starts_with(expect));
    }
}
#[test]
#[ignore = "requires a clean Windows test VM"]
fn absent() {
    assert_eq!(K::driver_status().unwrap(), DriverStatus::Absent);
    assert!(matches!(K::new(), Err(Error::NotInstalled)));
    assert_eq!(K::uninstall_driver().unwrap(), Outcome::Complete);
}
#[test]
#[ignore = "changes driver installation on a dedicated test VM"]
fn lifecycle() {
    absent();
    for _ in 0..2 {
        for _ in 0..2 {
            assert_eq!(K::install_driver().unwrap(), Outcome::Complete);
        }
        assert!(matches!(
            K::driver_status(),
            Ok(DriverStatus::Ready {
                busy: false,
                protocol: 1,
                ..
            })
        ));
        let k = K::new().unwrap();
        assert!(matches!(K::new(), Err(Error::Busy)));
        assert!(matches!(K::uninstall_driver(), Err(Error::Busy)));
        drop(k);
        drop(K::new().unwrap());
        assert_eq!(K::uninstall_driver().unwrap(), Outcome::Complete);
        absent();
    }
}
