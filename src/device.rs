use super::{Error, Result};
use std::ptr::{null, null_mut};
use windows_sys::{
    core::{w, GUID},
    Win32::{
        Devices::DeviceAndDriverInstallation::*,
        Foundation::*,
        Storage::FileSystem::*,
        System::{Threading::CreateEventW, IO::DeviceIoControl},
    },
};
const INTERFACE: GUID = GUID::from_u128(0xde592a8b_a362_4aa1_8bd4_9370ac27b318);
pub const INSTANCE: *const u16 = w!("ROOT\\VHKC_DE592A8B\\0000");
const ABI: u8 = 1;
pub fn compatible(v: u8) -> Result<()> {
    if v == ABI {
        Ok(())
    } else {
        Err(Error::Incompatible(v))
    }
}
pub fn last() -> Error {
    std::io::Error::last_os_error().into()
}
pub fn check(ok: i32) -> Result<()> {
    if ok == 0 {
        Err(last())
    } else {
        Ok(())
    }
}
pub fn cm(n: u32) -> Result<()> {
    if n == 0 {
        Ok(())
    } else {
        Err(Error::ConfigManager(n))
    }
}
pub struct Handle(HANDLE);
// Owned synchronous handles can be closed on any thread.
unsafe impl Send for Handle {}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub fn lease() -> Result<Handle> {
    unsafe {
        let h = CreateEventW(
            null(),
            1,
            0,
            w!("Global\\VHKC-de592a8b-a362-4aa1-8bd4-9370ac27b318"),
        );
        if h.is_null() {
            return Err(last());
        }
        let guard = Handle(h);
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err(Error::Busy);
        }
        Ok(guard)
    }
}
pub fn open() -> Result<Handle> {
    unsafe {
        let mut path = [0; 1024];
        cm(CM_Get_Device_Interface_ListW(
            &INTERFACE,
            INSTANCE,
            path.as_mut_ptr(),
            1024,
            0,
        ))?;
        if path[0] == 0 {
            return Err(Error::NotReady(0));
        }
        let h = CreateFileW(
            path.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            0,
            null_mut(),
        );
        if h == INVALID_HANDLE_VALUE {
            return Err(last());
        }
        Ok(Handle(h))
    }
}
impl Handle {
    fn ioctl(&self, code: u32, input: &[u8], output: &mut [u8]) -> Result<()> {
        let mut n = 0;
        unsafe {
            check(DeviceIoControl(
                self.0,
                code,
                input.as_ptr().cast(),
                input.len() as _,
                output.as_mut_ptr().cast(),
                output.len() as _,
                &mut n,
                null_mut(),
            ))?;
        }
        if n as usize != output.len() {
            return Err(Error::InvalidResponse);
        }
        Ok(())
    }
    pub fn info(&self) -> Result<[u8; 4]> {
        let mut b = [0; 4];
        self.ioctl(0x22e000, &[], &mut b)?;
        Ok(b)
    }
    pub fn send(&self, op: u8, key: u8) -> Result<()> {
        self.ioctl(0x22e004, &[ABI, op, key, 0], &mut [])
    }
}
#[test]
fn rejects_version() {
    assert!(matches!(compatible(2), Err(Error::Incompatible(2))))
}

#[test]
#[ignore = "requires the installed test driver on a dedicated VM"]
fn kernel_validation() {
    let a = open().unwrap();
    let b = open().unwrap();
    assert!(a.ioctl(0x22e004, &[ABI, 1, 4], &mut []).is_err());
    assert!(a.ioctl(0x22e000, &[], &mut [0; 3]).is_err());
    assert!(matches!(
        a.ioctl(0x22e004, &[ABI + 1, 3, 0, 0], &mut []),
        Err(Error::Incompatible(_))
    ));
    a.send(3, 0).unwrap();
    assert!(matches!(b.send(3, 0), Err(Error::Busy)));
    assert!(matches!(b.send(0, 0), Err(Error::PermissionDenied)));
    assert!(a.send(1, 0xff).is_err());
    assert!(a.send(4, 0).is_err());
    drop(a);
    b.send(3, 0).unwrap();
}
