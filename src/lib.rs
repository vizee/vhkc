#![cfg(all(windows, target_arch = "x86_64"))]
mod device;
mod driver;
mod key;
use device::*;
pub use key::Key;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverStatus {
    Absent,
    Staged,
    Created {
        problem: u32,
    },
    Ready {
        busy: bool,
        protocol: u8,
        driver_major: u8,
        driver_minor: u8,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Complete,
    RebootRequired,
}
#[derive(Debug)]
pub enum Error {
    Unsupported,
    PermissionDenied,
    Signature(i32),
    Busy,
    NotInstalled,
    NotReady(u32),
    Incompatible(u8),
    Rollover,
    IdentityConflict,
    InvalidResponse,
    ConfigManager(u32),
    Windows(std::io::Error),
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        match e.raw_os_error().map(|n| n as u32) {
            Some(5 | 740 | 1314) => Self::PermissionDenied,
            Some(32 | 33) => Self::Busy,
            Some(234) => Self::Rollover,
            Some(1306) => Self::Incompatible(0),
            Some(
                n @ (577
                | 0x800b0000..=0x800bffff
                | 0xe0000240..=0xe0000245
                | 0xe0000247
                | 0xe000024b),
            ) => Self::Signature(n as i32),
            _ => Self::Windows(e),
        }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
type Result<T> = std::result::Result<T, Error>;
pub struct KeyboardController {
    device: Handle,
    _lease: Handle,
}
impl KeyboardController {
    pub fn driver_status() -> Result<DriverStatus> {
        driver::status()
    }
    pub fn install_driver() -> Result<Outcome> {
        driver::install()
    }
    pub fn uninstall_driver() -> Result<Outcome> {
        driver::uninstall()
    }
    pub fn new() -> Result<Self> {
        let lease = lease()?;
        match driver::status()? {
            DriverStatus::Absent | DriverStatus::Staged => return Err(Error::NotInstalled),
            DriverStatus::Created { problem } => return Err(Error::NotReady(problem)),
            DriverStatus::Ready { busy: true, .. } => return Err(Error::Busy),
            DriverStatus::Ready { protocol, .. } => compatible(protocol)?,
        }
        let device = open()?;
        compatible(device.info()?[0])?;
        device.send(3, 0)?;
        Ok(Self {
            device,
            _lease: lease,
        })
    }
    pub fn key_down(&mut self, k: Key) -> Result<()> {
        self.device.send(1, k as u8)
    }
    pub fn key_up(&mut self, k: Key) -> Result<()> {
        self.device.send(2, k as u8)
    }
    pub fn release_all(&mut self) -> Result<()> {
        self.device.send(0, 0)
    }
}
impl Drop for KeyboardController {
    fn drop(&mut self) {
        let _ = self.release_all();
    }
}
