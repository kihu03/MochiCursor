use super::*;
use mochi_core::{Coat, Pet, Size};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, Shell::*};

pub const PAUSE: i32 = 1;
pub const QUIT: i32 = 2;
pub const MESSAGE: u32 = WM_APP + 3;
pub const LASER: i32 = 3;
pub const OUTLINE: i32 = 4;
pub const START: i32 = 5;
pub const SOUND: i32 = 6;
const CAT: i32 = 7;
const CORGI: i32 = 8;
pub const ROAM: i32 = 9;
pub const COATS: i32 = 10;
pub const SIZES: i32 = 20;
pub const RESTART: u32 = WM_APP + 4;
pub static TASKBAR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn hotkey(owner: HWND, id: i32, key: char) -> String {
    for (mods, name) in [
        (MOD_ALT | MOD_SHIFT, "Alt+Shift"),
        (MOD_CONTROL | MOD_ALT | MOD_SHIFT, "Ctrl+Alt+Shift"),
        (MOD_CONTROL | MOD_ALT, "Ctrl+Alt"),
    ] {
        if unsafe { RegisterHotKey(owner, id, mods | MOD_NOREPEAT, key as u32) } != 0 {
            return format!("{name}+{key}");
        }
    }
    "Chỉ dùng menu".to_string()
}
pub fn choose(s: &mut Settings, id: i32) {
    match id {
        CAT => s.pet = Pet::Cat,
        CORGI => s.pet = Pet::Corgi,
        LASER => s.laser = !s.laser,
        OUTLINE => s.outline = !s.outline,
        START => s.startup = !s.startup,
        SOUND => s.sound = !s.sound,
        ROAM => s.roam = !s.roam,
        _ => {
            if let Some(c) = usize::try_from(id - COATS)
                .ok()
                .and_then(|i| Coat::ALL.get(i))
            {
                s.coat = *c
            }
            if let Some(z) = usize::try_from(id - SIZES)
                .ok()
                .and_then(|i| Size::ALL.get(i))
            {
                s.size = *z
            }
        }
    }
}
struct Menu(HMENU);
impl Menu {
    fn new() -> io::Result<Self> {
        let h = unsafe { CreatePopupMenu() };
        if h.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(h))
        }
    }
    fn item(&self, id: i32, label: &str, checked: bool) -> io::Result<()> {
        let flags = if checked { MF_CHECKED } else { MF_STRING };
        unsafe {
            check(AppendMenuW(
                self.0,
                flags,
                id as usize,
                wide(label).as_ptr(),
            ))
        }
    }
    fn sub(&self, label: &str, sub: Self) -> io::Result<()> {
        unsafe {
            check(AppendMenuW(
                self.0,
                MF_POPUP,
                sub.0 as usize,
                wide(label).as_ptr(),
            ))?;
        }
        std::mem::forget(sub); // DestroyMenu owns all attached submenus.
        Ok(())
    }
    fn separator(&self) -> io::Result<()> {
        unsafe { check(AppendMenuW(self.0, MF_SEPARATOR, 0, null())) }
    }
}
impl Drop for Menu {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.0);
        }
    }
}

pub struct Tray {
    data: NOTIFYICONDATAW,
    pub pause_key: String,
    pub quit_key: String,
}
impl Tray {
    pub fn new(owner: HWND, renderer: &mut mochi_render::Renderer) -> Result<Self> {
        let mut bgra = vec![0; 4 * 48 * 48];
        renderer.draw(
            mochi_core::Pose::default(),
            mochi_render::Style {
                coat: Coat::Ginger,
                outline: true,
                dark: false,
            },
            1.17,
            0.84,
            48,
            &mut bgra,
        )?;
        let icon = cursor::image_handle(&bgra, 48, true)?;
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: owner,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: MESSAGE,
            hIcon: icon,
            ..Default::default()
        };
        let tip = wide("MochiCursor · Thú cưng đuổi đốm laser");
        data.szTip[..tip.len()].copy_from_slice(&tip);
        let tray = Self {
            data,
            pause_key: hotkey(owner, PAUSE, 'P'),
            quit_key: hotkey(owner, QUIT, 'Q'),
        };
        TASKBAR.store(
            unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
            std::sync::atomic::Ordering::Relaxed,
        );
        tray.add()?;
        Ok(tray)
    }
    pub fn add(&self) -> io::Result<()> {
        unsafe { check(Shell_NotifyIconW(NIM_ADD, &self.data)) }
    }
    fn menu(&self, s: &Settings, paused: bool) -> io::Result<Menu> {
        let m = Menu::new()?;
        let action = if paused {
            "Tiếp tục"
        } else {
            "Tạm dừng"
        };
        m.item(PAUSE, &format!("{action}\t{}", self.pause_key), false)?;
        m.separator()?;
        m.item(ROAM, "Đi lại tự do", s.roam)?;
        let pets = Menu::new()?;
        pets.item(CAT, "Mèo Mochi", s.pet == Pet::Cat)?;
        pets.item(CORGI, "Chó Corgi", s.pet == Pet::Corgi)?;
        m.sub("Thú cưng", pets)?;
        if s.pet == Pet::Cat {
            let colors = Menu::new()?;
            for (i, label) in ["Kem", "Cam vằn", "Tam thể", "Xám", "Đen"]
                .iter()
                .enumerate()
            {
                colors.item(COATS + i as i32, label, s.coat == Coat::ALL[i])?;
            }
            m.sub("Màu lông", colors)?;
        }
        let sizes = Menu::new()?;
        for (i, label) in ["Tí hon", "Rất nhỏ", "Nhỏ", "Vừa", "Lớn"]
            .iter()
            .enumerate()
        {
            sizes.item(SIZES + i as i32, label, s.size == Size::ALL[i])?;
        }
        m.sub("Kích thước", sizes)?;
        m.item(OUTLINE, "Viền trắng", s.outline)?;
        m.item(LASER, "Đốm laser", s.laser)?;
        m.item(SOUND, "Âm thanh", s.sound)?;
        m.item(START, "Khởi động cùng Windows", s.startup)?;
        m.separator()?;
        m.item(QUIT, &format!("Thoát\t{}", self.quit_key), false)?;
        Ok(m)
    }
    pub fn show(&self, s: &Settings, paused: bool) -> io::Result<i32> {
        let m = self.menu(s, paused)?;
        let mut p = POINT::default();
        unsafe {
            check(GetCursorPos(&mut p))?;
            // Only the invisible menu owner participates in tray interaction.
            SetForegroundWindow(self.data.hWnd);
            let cmd = TrackPopupMenu(
                m.0,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                p.x,
                p.y,
                0,
                self.data.hWnd,
                null(),
            );
            PostMessageW(self.data.hWnd, WM_NULL, 0, 0);
            Ok(cmd)
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        unsafe {
            UnregisterHotKey(self.data.hWnd, PAUSE);
            UnregisterHotKey(self.data.hWnd, QUIT);
            Shell_NotifyIconW(NIM_DELETE, &self.data);
            DestroyIcon(self.data.hIcon);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_menu_entry_changes_exactly_its_own_setting() {
        let base = Settings::default();
        let after = |id| {
            let mut s = base;
            choose(&mut s, id);
            s
        };
        for (i, coat) in Coat::ALL.into_iter().enumerate() {
            assert_eq!(after(COATS + i as i32), Settings { coat, ..base });
        }
        let mut s = after(COATS + 2);
        choose(&mut s, CORGI);
        assert_eq!(
            s,
            Settings {
                pet: Pet::Corgi,
                coat: Coat::Calico,
                ..base
            }
        );
        choose(&mut s, CAT);
        assert_eq!(s, after(COATS + 2));
        for (i, size) in Size::ALL.into_iter().enumerate() {
            assert_eq!(after(SIZES + i as i32), Settings { size, ..base });
        }
        assert_eq!(after(ROAM), Settings { roam: true, ..base });
        assert_eq!(
            after(LASER),
            Settings {
                laser: false,
                ..base
            }
        );
        assert_eq!(
            after(OUTLINE),
            Settings {
                outline: true,
                ..base
            }
        );
        assert_eq!(
            after(START),
            Settings {
                startup: true,
                ..base
            }
        );
        assert_eq!(
            after(SOUND),
            Settings {
                sound: false,
                ..base
            }
        );
        assert_eq!(after(99), base);
    }
}
