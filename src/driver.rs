use super::{device::*, DriverStatus as State, Error, Outcome, Result};
use std::{
    fs,
    mem::{size_of, zeroed},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    time::Duration,
};
use windows_sys::{
    core::GUID,
    Wdk::System::SystemServices::RtlGetVersion,
    Win32::{
        Devices::DeviceAndDriverInstallation::*, System::SystemInformation::*,
        UI::Shell::IsUserAnAdmin,
    },
};
const CLASS: GUID = GUID::from_u128(0x4d36e97d_e325_11ce_bfc1_08002be10318);
const ID: &str = r"ROOT\VHKC_DE592A8B";
const INF: &[u8] = include_bytes!("../assets/x86_64/vhkc.inf");
const PACKAGE: [(&str, &[u8]); 3] = [
    ("vhkc.inf", INF),
    ("vhkc.sys", include_bytes!("../assets/x86_64/vhkc.sys")),
    ("vhkc.cat", include_bytes!("../assets/x86_64/vhkc.cat")),
];

fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
fn windows() -> Result<PathBuf> {
    unsafe {
        let mut os: OSVERSIONINFOW = zeroed();
        os.dwOSVersionInfoSize = size_of::<OSVERSIONINFOW>() as _;
        let mut cpu: SYSTEM_INFO = zeroed();
        GetNativeSystemInfo(&mut cpu);
        if RtlGetVersion(&mut os) != 0
            || os.dwMajorVersion != 10
            || cpu.Anonymous.Anonymous.wProcessorArchitecture != PROCESSOR_ARCHITECTURE_AMD64
        {
            return Err(Error::Unsupported);
        }
        let mut buf = [0; 260];
        let n = GetSystemWindowsDirectoryW(buf.as_mut_ptr(), 260);
        if n == 0 {
            return Err(last());
        }
        if n >= 260 {
            return Err(Error::Unsupported);
        }
        Ok(PathBuf::from(
            String::from_utf16(&buf[..n as usize]).map_err(|_| Error::InvalidResponse)?,
        ))
    }
}
fn admin() -> Result<()> {
    if unsafe { IsUserAnAdmin() } == 0 {
        Err(Error::PermissionDenied)
    } else {
        Ok(())
    }
}
fn oem() -> Result<Option<PathBuf>> {
    let mut found = None;
    for entry in fs::read_dir(windows()?.join("INF"))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if !name
            .strip_prefix("oem")
            .and_then(|s| s.strip_suffix(".inf"))
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|x| x.is_ascii_digit()))
        {
            continue;
        }
        if entry.metadata()?.len() == INF.len() as u64 && fs::read(entry.path())? == INF {
            if found.is_some() {
                return Err(Error::IdentityConflict);
            }
            found = Some(PathBuf::from(name));
        }
    }
    Ok(found)
}
fn property(node: u32, id: u32) -> Result<String> {
    unsafe {
        let mut buf = [0u16; 512];
        let mut len = 1024;
        cm(CM_Get_DevNode_Registry_PropertyW(
            node,
            id,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
            0,
        ))?;
        Ok(String::from_utf16_lossy(&buf[..len as usize / 2])
            .trim_end_matches('\0')
            .to_owned())
    }
}
fn locate() -> Result<Option<u32>> {
    unsafe {
        let mut n = 0;
        let rc = CM_Locate_DevNodeW(&mut n, INSTANCE, 0);
        if rc == CR_NO_SUCH_DEVNODE {
            return Ok(None);
        }
        cm(rc)?;
        if !property(n, CM_DRP_HARDWAREID)?.eq_ignore_ascii_case(ID)
            || !property(n, CM_DRP_CLASSGUID)?
                .eq_ignore_ascii_case("{4d36e97d-e325-11ce-bfc1-08002be10318}")
        {
            return Err(Error::IdentityConflict);
        }
        Ok(Some(n))
    }
}
fn started(node: u32) -> Result<(bool, u32)> {
    unsafe {
        let (mut flags, mut problem) = (0, 0);
        cm(CM_Get_DevNode_Status(&mut flags, &mut problem, node, 0))?;
        Ok((flags & DN_STARTED != 0 && problem == 0, problem))
    }
}
// Never remove or rebind a node that another package has taken over.
fn verify_binding(node: u32, expected: Option<&Path>, allow_unbound: bool) -> Result<()> {
    use windows_sys::Win32::Devices::Properties::{
        DEVPKEY_Device_DriverInfPath, DEVPROP_TYPE_STRING,
    };
    let mut buf = [0u16; 260];
    let mut bytes = 520;
    let mut ty = 0;
    let rc = unsafe {
        CM_Get_DevNode_PropertyW(
            node,
            &DEVPKEY_Device_DriverInfPath,
            &mut ty,
            buf.as_mut_ptr().cast(),
            &mut bytes,
            0,
        )
    };
    if allow_unbound && rc == CR_NO_SUCH_VALUE {
        return Ok(());
    }
    cm(rc)?;
    let name = String::from_utf16_lossy(&buf[..bytes as usize / 2]);
    if ty != DEVPROP_TYPE_STRING
        || !expected.is_some_and(|p| {
            name.trim_end_matches('\0')
                .eq_ignore_ascii_case(&p.to_string_lossy())
        })
    {
        return Err(Error::IdentityConflict);
    }
    Ok(())
}
fn keyboard(parent: u32, depth: u8) -> Result<bool> {
    unsafe {
        if depth == 0 {
            return Ok(false);
        }
        let mut node = 0;
        let mut rc = CM_Get_Child(&mut node, parent, 0);
        while rc == 0 {
            if started(node)?.0 {
                match property(node, CM_DRP_SERVICE) {
                    Ok(s) if s.eq_ignore_ascii_case("kbdhid") => return Ok(true),
                    Err(Error::ConfigManager(CR_NO_SUCH_VALUE)) | Ok(_) => {}
                    Err(e) => return Err(e),
                }
                if keyboard(node, depth - 1)? {
                    return Ok(true);
                }
            }
            rc = CM_Get_Sibling(&mut node, node, 0);
        }
        if rc != CR_NO_SUCH_DEVNODE {
            cm(rc)?
        }
        Ok(false)
    }
}
pub fn status() -> Result<State> {
    windows()?;
    let Some(node) = locate()? else {
        return Ok(if oem()?.is_some() {
            State::Staged
        } else {
            State::Absent
        });
    };
    let (running, problem) = started(node)?;
    if !running || !keyboard(node, 4)? {
        return Ok(State::Created { problem });
    }
    let [protocol, busy, driver_major, driver_minor] = open()?.info()?;
    Ok(State::Ready {
        busy: busy != 0,
        protocol,
        driver_major,
        driver_minor,
    })
}
struct Set(HDEVINFO);
impl Drop for Set {
    fn drop(&mut self) {
        unsafe {
            SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}
fn device(create: bool) -> Result<(Set, SP_DEVINFO_DATA)> {
    unsafe {
        let h = SetupDiCreateDeviceInfoList(&CLASS, null_mut());
        if h == -1 {
            return Err(last());
        }
        let set = Set(h);
        let mut d: SP_DEVINFO_DATA = zeroed();
        d.cbSize = size_of::<SP_DEVINFO_DATA>() as _;
        if create {
            check(SetupDiCreateDeviceInfoW(
                h,
                INSTANCE,
                &CLASS,
                null(),
                null_mut(),
                0,
                &mut d,
            ))?;
            let ids: Vec<u16> = ID.encode_utf16().chain([0, 0]).collect();
            check(SetupDiSetDeviceRegistryPropertyW(
                h,
                &mut d,
                SPDRP_HARDWAREID,
                ids.as_ptr().cast(),
                (ids.len() * 2) as _,
            ))?;
            check(SetupDiRegisterDeviceInfo(
                h,
                &mut d,
                0,
                None,
                null(),
                null_mut(),
            ))?;
        } else {
            check(SetupDiOpenDeviceInfoW(h, INSTANCE, null_mut(), 0, &mut d))?;
        }
        Ok((set, d))
    }
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        for (name, _) in PACKAGE {
            let _ = fs::remove_file(self.0.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}
fn stage() -> Result<()> {
    // A fresh child of the protected system directory. Never reuse an existing path.
    let dir = windows()?.join("System32").join(format!(
        "vhkc-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    fs::create_dir(&dir)?;
    let tmp = Temp(dir);
    for (name, data) in PACKAGE {
        fs::write(tmp.0.join(name), data)?
    }
    unsafe {
        check(SetupCopyOEMInfW(
            wide(&tmp.0.join("vhkc.inf")).as_ptr(),
            null(),
            SPOST_PATH,
            0,
            null_mut(),
            0,
            null_mut(),
            null_mut(),
        ))?;
    }
    if oem()?.is_none() {
        return Err(Error::IdentityConflict);
    }
    Ok(())
}
pub fn install() -> Result<Outcome> {
    let _guard = lease()?;
    let state = status()?;
    if let State::Ready { protocol, .. } = state {
        compatible(protocol)?;
        return Ok(Outcome::Complete);
    }
    admin()?;
    if oem()?.is_none() {
        stage()?
    }
    let package = oem()?.ok_or(Error::IdentityConflict)?;
    let (set, d) = device(!matches!(state, State::Created { .. }))?;
    verify_binding(d.DevInst, Some(&package), true)?;
    let mut reboot = 0;
    unsafe {
        check(DiInstallDevice(
            null_mut(),
            set.0,
            &d,
            null(),
            0,
            &mut reboot,
        ))?;
    }
    drop(set);
    if reboot != 0 {
        return Ok(Outcome::RebootRequired);
    }
    let mut p = 0;
    for _ in 0..100 {
        match status() {
            Ok(State::Ready { protocol, .. }) => {
                compatible(protocol)?;
                verify_binding(locate()?.ok_or(Error::NotReady(0))?, Some(&package), false)?;
                return Ok(Outcome::Complete);
            }
            Ok(State::Created { problem }) => p = problem,
            Ok(_) | Err(Error::NotReady(_)) => {}
            Err(e) => return Err(e),
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    if p == 52 {
        return Err(Error::Signature(52));
    }
    Err(Error::NotReady(p))
}
pub fn uninstall() -> Result<Outcome> {
    let _guard = lease()?;
    let state = status()?;
    if state == State::Absent {
        return Ok(Outcome::Complete);
    }
    if matches!(state, State::Ready { busy: true, .. }) {
        return Err(Error::Busy);
    }
    admin()?;
    let pkg = oem()?;
    if state != State::Staged {
        let (set, d) = device(false)?;
        verify_binding(
            d.DevInst,
            pkg.as_deref(),
            matches!(state, State::Created { .. }),
        )?;
        let mut reboot = 0;
        unsafe {
            check(DiUninstallDevice(null_mut(), set.0, &d, 0, &mut reboot))?;
        }
        if reboot != 0 {
            return Ok(Outcome::RebootRequired);
        }
    }
    if let Some(name) = pkg {
        if oem()?.as_ref() != Some(&name) {
            return Err(Error::IdentityConflict);
        }
        unsafe {
            check(SetupUninstallOEMInfW(wide(&name).as_ptr(), 0, null_mut()))?;
        }
    }
    Ok(Outcome::Complete)
}
