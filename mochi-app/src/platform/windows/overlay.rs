use super::*;
use windows_sys::Win32::Graphics::Gdi::*;

pub struct Dib {
    pub bitmap: HBITMAP,
    old: HGDIOBJ,
    pub dc: HDC,
    data: *mut u8,
    pub side: u32,
}
impl Dib {
    pub fn new(side: u32) -> io::Result<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side as i32,
                biHeight: -(side as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        // A top-down DIB is exactly the renderer's premultiplied BGRA layout.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return Err(io::Error::last_os_error());
            }
            let mut ptr = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut ptr, null_mut(), 0);
            if bitmap.is_null() {
                let e = io::Error::last_os_error();
                DeleteDC(dc);
                return Err(e);
            }
            let old = SelectObject(dc, bitmap);
            if old.is_null() {
                let e = io::Error::last_os_error();
                DeleteObject(bitmap);
                DeleteDC(dc);
                return Err(e);
            }
            Ok(Self {
                dc,
                bitmap,
                old,
                data: ptr.cast(),
                side,
            })
        }
    }
    pub fn bytes(&mut self) -> &mut [u8] {
        // The slice cannot outlive this DIB or overlap another writer.
        unsafe { std::slice::from_raw_parts_mut(self.data, (self.side * self.side * 4) as usize) }
    }
}
impl Drop for Dib {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}
pub struct Overlay {
    pub window: Window,
    pub image: Dib,
    visible: bool,
    solid: bool,
}
impl Overlay {
    pub fn new(side: u32) -> io::Result<Self> {
        let window = Window::new(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        )?;
        Ok(Self {
            window,
            image: Dib::new(side)?,
            visible: false,
            solid: false,
        })
    }
    pub fn resize(&mut self, side: u32) -> io::Result<()> {
        if side != self.image.side {
            self.image = Dib::new(side)?;
        }
        Ok(())
    }
    pub fn hide(&mut self) {
        if self.visible {
            unsafe {
                ShowWindow(self.window.0, SW_HIDE);
            }
            self.visible = false;
        }
    }
    /// Whether the mouse belongs to Mochi or goes through to the window behind.
    /// Windows still lets it through wherever the image is fully transparent.
    pub fn catch(&mut self, solid: bool) {
        if solid != self.solid {
            let through = WS_EX_TRANSPARENT as isize;
            unsafe {
                let style = GetWindowLongPtrW(self.window.0, GWL_EXSTYLE) & !through;
                let style = if solid { style } else { style | through };
                SetWindowLongPtrW(self.window.0, GWL_EXSTYLE, style);
            }
            self.solid = solid;
        }
    }
    /// Make the empty pixels around `x`, `y` in the image catch the mouse too,
    /// so that nothing slips between the hairs.
    pub fn fill(&mut self, x: i32, y: i32, reach: i32) {
        let side = self.image.side as i32;
        let bytes = self.image.bytes();
        for v in (y - reach).max(0)..(y + reach).min(side) {
            for u in (x - reach).max(0)..(x + reach).min(side) {
                let alpha = &mut bytes[(4 * (v * side + u) + 3) as usize];
                *alpha = (*alpha).max(1);
            }
        }
    }
    /// Go back above windows that became topmost later.
    pub fn raise(&mut self) {
        if self.visible {
            unsafe {
                SetWindowPos(
                    self.window.0,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
    pub fn present(&mut self, left: i32, top: i32) -> io::Result<()> {
        let side = self.image.side as i32;
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            check(UpdateLayeredWindow(
                self.window.0,
                null_mut(),
                &POINT { x: left, y: top },
                &SIZE { cx: side, cy: side },
                self.image.dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            ))?;
            if !self.visible {
                check(SetWindowPos(
                    self.window.0,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                ))?;
                self.visible = true;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_solid_overlay_catches_the_mouse_and_only_where_it_is_drawn() {
        let mut overlay = Overlay::new(40).unwrap();
        overlay.image.bytes().fill(0);
        overlay.fill(10, 10, 6);
        overlay.present(300, 300).unwrap();
        let window = overlay.window.0;
        let hit = |x, y| unsafe { WindowFromPoint(POINT { x, y }) } == window;
        assert!(!hit(310, 310));
        overlay.catch(true);
        assert!(hit(310, 310));
        assert!(!hit(335, 335));
        overlay.catch(false);
        assert!(!hit(310, 310));
    }
}
