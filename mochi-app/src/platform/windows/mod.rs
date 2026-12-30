//! Windows layer. The UI thread owns the tray, hotkeys and broadcasts; the
//! stage thread owns the overlay, GPU and cursor, so an open menu never freezes Mochi.
mod cursor;
mod input;
mod overlay;
mod settings;
mod sound;
mod stage;
mod tray;

use super::Options;
use mochi_core::Settings;
use mochi_render::Result;
use stage::Command;
use std::{
    io,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};
use windows_sys::Win32::{
    Foundation::*,
    System::{LibraryLoader::GetModuleHandleW, Threading::*},
    UI::{
        HiDpi::*,
        Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
        WindowsAndMessaging::*,
    },
};

/// Windows may have reloaded the cursor scheme (display change, resume, theme).
static CURSOR_STALE: AtomicBool = AtomicBool::new(false);
const MENU: u32 = WM_APP + 5;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
fn report(text: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(text).as_ptr(),
            wide("Mochi").as_ptr(),
            MB_OK | MB_ICONWARNING | MB_SETFOREGROUND,
        );
    }
}

pub struct Window(HWND);
impl Window {
    fn new(ex_style: u32) -> io::Result<Self> {
        let class = wide("MochiCursor3D");
        unsafe {
            let instance = GetModuleHandleW(null());
            let info = WNDCLASSW {
                lpfnWndProc: Some(procedure),
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                ..Default::default()
            };
            if RegisterClassW(&info) == 0 {
                let e = io::Error::last_os_error();
                if e.raw_os_error() != Some(ERROR_CLASS_ALREADY_EXISTS as i32) {
                    return Err(e);
                }
            }
            let handle = CreateWindowExW(
                ex_style,
                class.as_ptr(),
                wide("Mochi").as_ptr(),
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if handle.is_null() {
                Err(io::Error::last_os_error())
            } else {
                Ok(Self(handle))
            }
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            // Falls through: the default procedure frees the raw input.
            WM_INPUT => input::raw(l),
            WM_NCHITTEST => {
                let through = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & WS_EX_TRANSPARENT as isize;
                return if through != 0 {
                    HTTRANSPARENT
                } else {
                    HTCLIENT as i32
                } as LRESULT;
            }
            WM_SETCURSOR => {
                SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                return 1;
            }
            // While Mochi is carried, no other window sees the drag.
            WM_LBUTTONDOWN => {
                SetCapture(hwnd);
            }
            WM_LBUTTONUP => {
                ReleaseCapture();
            }
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_ENDSESSION if w != 0 => cursor::restore_if_active(),
            WM_DISPLAYCHANGE | WM_POWERBROADCAST | WM_THEMECHANGED => {
                CURSOR_STALE.store(true, Ordering::SeqCst)
            }
            WM_SETTINGCHANGE if w == SPI_SETCURSORS as usize => {
                CURSOR_STALE.store(true, Ordering::SeqCst)
            }
            tray::MESSAGE if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) => {
                PostMessageW(hwnd, MENU, 0, 0);
                return 0;
            }
            _ if msg != 0 && msg == tray::TASKBAR.load(Ordering::Relaxed) => {
                PostMessageW(hwnd, tray::RESTART, 0, 0);
            }
            _ => {}
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}

pub fn restore_cursor() -> Result<()> {
    Ok(cursor::restore()?)
}

/// Held for the lifetime of the process so a second launch leaves at once.
struct Single(HANDLE);
impl Single {
    fn claim() -> io::Result<Option<Self>> {
        unsafe {
            let handle = CreateMutexW(null(), 0, wide("Local\\MochiCursor3D").as_ptr());
            let code = GetLastError();
            if handle.is_null() {
                return Err(io::Error::from_raw_os_error(code as i32));
            }
            let claim = Self(handle);
            Ok((code != ERROR_ALREADY_EXISTS).then_some(claim))
        }
    }
}
impl Drop for Single {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub fn run(options: Options) -> Result<()> {
    let Some(_single) = Single::claim()? else {
        return Ok(());
    };
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    if !options.demo {
        // A previous run may have been killed while the dot was active.
        cursor::restore()?;
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        cursor::restore_if_active();
        previous(info);
    }));
    let result = desktop(options);
    cursor::restore_if_active();
    if let Err(e) = &result
        && options.seconds.is_none()
    {
        report(&format!("Mochi phải dừng lại: {e}"));
    }
    result
}

fn desktop(options: Options) -> Result<()> {
    let mut settings = if options.demo {
        Settings {
            roam: options.roam,
            pet: options.demo_pet,
            ..Settings::default()
        }
    } else {
        settings::load()
    };
    let owner = Window::new(WS_EX_TOOLWINDOW)?;
    if !options.demo {
        // Without it Mochi just never rolls.
        let _ = input::watch_wheel(owner.0);
    }
    let mut renderer = mochi_render::Renderer::new()?;
    let tray = tray::Tray::new(owner.0, &mut renderer)?;
    let (send, receive) = mpsc::channel();
    let ui = unsafe { GetCurrentThreadId() };
    let stage = std::thread::spawn(move || {
        // The error type is not Send, so it crosses the thread as text.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            stage::run(renderer, settings, options, receive).map_err(|e| e.to_string())
        }))
        .unwrap_or_else(|_| Err("lỗi trong lúc vẽ".into()));
        cursor::restore_if_active();
        unsafe { PostThreadMessageW(ui, WM_QUIT, 0, 0) };
        result
    });
    let mut paused = false;
    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
        let chosen = match msg.message {
            WM_HOTKEY => msg.wParam as i32,
            MENU => match tray.show(&settings, paused) {
                Ok(id) => id,
                Err(e) => {
                    report(&format!("Không mở được menu: {e}"));
                    0
                }
            },
            tray::RESTART => {
                let _ = tray.add();
                0
            }
            _ => {
                unsafe {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                continue;
            }
        };
        match chosen {
            0 => continue,
            tray::QUIT => break,
            tray::PAUSE => paused = !paused,
            id => {
                let mut next = settings;
                tray::choose(&mut next, id);
                let saved = if options.demo {
                    Ok(())
                } else {
                    settings::change(&settings, &next)
                };
                match saved {
                    Ok(()) => settings = next,
                    Err(e) => report(&format!("Không lưu được cài đặt: {e}")),
                }
            }
        }
        let _ = send.send(Command { settings, paused });
    }
    // Closing the channel is the stage's signal to leave.
    drop(send);
    match stage.join() {
        Ok(result) => Ok(result?),
        Err(_) => Err("lỗi trong lúc vẽ".into()),
    }
}
