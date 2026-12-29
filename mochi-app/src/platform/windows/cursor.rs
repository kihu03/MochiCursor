use super::*;
use overlay::Dib;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};

static REPLACED: AtomicBool = AtomicBool::new(false);
const ROLES: [u32; 3] = [OCR_NORMAL, OCR_HAND, OCR_APPSTARTING];

pub fn restore() -> io::Result<()> {
    unsafe {
        check(SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0))?;
    }
    REPLACED.store(false, Ordering::SeqCst);
    Ok(())
}
pub fn restore_if_active() {
    if REPLACED.load(Ordering::SeqCst) {
        let _ = restore();
    }
}
pub fn image_handle(pixels: &[u8], side: u32, icon: bool) -> io::Result<HICON> {
    let mut dib = Dib::new(side)?;
    dib.bytes().copy_from_slice(pixels);
    let mask_bits = vec![0u8; (side.div_ceil(16) * 2 * side) as usize];
    unsafe {
        let mask = CreateBitmap(side as i32, side as i32, 1, 1, mask_bits.as_ptr().cast());
        if mask.is_null() {
            return Err(io::Error::last_os_error());
        }
        let info = ICONINFO {
            fIcon: icon.into(),
            xHotspot: side / 2,
            yHotspot: side / 2,
            hbmMask: mask,
            hbmColor: dib.bitmap,
        };
        let handle = CreateIconIndirect(&info);
        let err = io::Error::last_os_error();
        DeleteObject(mask);
        if handle.is_null() {
            Err(err)
        } else {
            Ok(handle)
        }
    }
}
#[derive(Default)]
pub struct Cursor {
    side: Option<u32>,
}
impl Cursor {
    /// Windows reloaded its own scheme; the next apply must install the dot again.
    pub fn forget(&mut self) {
        self.side = None;
    }
    pub fn apply(&mut self, side: Option<u32>) -> io::Result<()> {
        if side == self.side && REPLACED.load(Ordering::SeqCst) == side.is_some() {
            return Ok(());
        }
        let Some(side) = side else {
            restore_if_active();
            self.side = None;
            return Ok(());
        };
        let pixels = mochi_render::laser(side);
        // SetSystemCursor consumes a distinct handle for each role. Roll back the
        // whole set immediately if even one role fails.
        self.side = None;
        for id in ROLES {
            let handle = match image_handle(&pixels, side, false) {
                Ok(h) => h,
                Err(e) => {
                    restore_if_active();
                    return Err(e);
                }
            };
            REPLACED.store(true, Ordering::SeqCst);
            if unsafe { SetSystemCursor(handle, id) } == 0 {
                let e = io::Error::last_os_error();
                restore_if_active();
                return Err(e);
            }
        }
        self.side = Some(side);
        Ok(())
    }
}
impl Drop for Cursor {
    fn drop(&mut self) {
        restore_if_active();
    }
}
