use super::*;
use std::{fs, os::windows::ffi::OsStrExt, path::PathBuf};
use windows_sys::Win32::System::Registry::*;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "MochiCursor3D";
fn file() -> io::Result<PathBuf> {
    Ok(PathBuf::from(
        std::env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("LOCALAPPDATA"))?,
    )
    .join("MochiCursor/settings-3d.json"))
}
pub fn load() -> Settings {
    let bytes = file().ok().and_then(|p| fs::read(p).ok());
    let mut settings = Settings::decode(bytes.as_deref());
    // Windows' own list decides, whatever the file says.
    if let Ok(on) = runs(RUN) {
        settings.startup = on;
    }
    settings
}
/// Save `next`, leaving Windows' startup list as it was if that fails.
pub fn change(old: &Settings, next: &Settings) -> io::Result<()> {
    if next.startup == old.startup {
        return save(next);
    }
    run_value(RUN, next.startup)?;
    save(next).inspect_err(|_| {
        let _ = run_value(RUN, old.startup);
    })
}
fn save(settings: &Settings) -> io::Result<()> {
    let path = file()?;
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, settings.encode())?;
    fs::rename(tmp, path)
}
fn runs(key: &str) -> io::Result<bool> {
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            wide(VALUE).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            null_mut(),
        )
    };
    if code == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    status(code).map(|()| true)
}
fn status(code: u32) -> io::Result<()> {
    if code == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(code as i32))
    }
}
fn run_value(key: &str, enable: bool) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let value: Vec<u16> = std::iter::once(34)
        .chain(exe.as_os_str().encode_wide())
        .chain([34, 0])
        .collect();
    let name = wide(VALUE);
    unsafe {
        let mut handle = null_mut();
        status(RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(key).as_ptr(),
            0,
            null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            null(),
            &mut handle,
            null_mut(),
        ))?;
        let code = if enable {
            RegSetValueExW(
                handle,
                name.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            )
        } else {
            RegDeleteValueW(handle, name.as_ptr())
        };
        RegCloseKey(handle);
        if !enable && code == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        status(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_uses_a_quoted_path_and_removes_only_its_value() {
        let name = format!(
            "Software\\MochiCursorTest-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let key = wide(&name);
        let read = || {
            let mut data = vec![0u16; 32768];
            let mut n = (data.len() * 2) as u32;
            status(unsafe {
                RegGetValueW(
                    HKEY_CURRENT_USER,
                    key.as_ptr(),
                    wide(VALUE).as_ptr(),
                    RRF_RT_REG_SZ,
                    null_mut(),
                    data.as_mut_ptr().cast(),
                    &mut n,
                )
            })?;
            Ok::<_, io::Error>(String::from_utf16_lossy(&data[..n as usize / 2 - 1]))
        };
        let written = run_value(&name, true).and_then(|_| read());
        let on = runs(&name);
        let removed = run_value(&name, false).and_then(|_| read());
        let off = runs(&name);
        let cleanup = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, key.as_ptr()) };
        assert_eq!(cleanup, ERROR_SUCCESS);
        assert!(on.unwrap() && !off.unwrap());
        assert_eq!(
            written.unwrap(),
            format!("\"{}\"", std::env::current_exe().unwrap().display())
        );
        assert_eq!(
            removed.unwrap_err().raw_os_error(),
            Some(ERROR_FILE_NOT_FOUND as i32)
        );
    }
}
