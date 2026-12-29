//! What the hand does: buttons, wheel and volume keys, or a script for the demo.
use super::*;
use mochi_core::{Cat, Vec2};
use std::sync::atomic::AtomicI32;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT,
    KeyboardAndMouse::{
        GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON, VK_VOLUME_DOWN, VK_VOLUME_MUTE,
        VK_VOLUME_UP,
    },
    RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT, RIDEV_INPUTSINK, RIM_TYPEMOUSE,
    RegisterRawInputDevices,
};

/// Wheel travel since the stage last looked, in 120ths of a notch.
static WHEEL: AtomicI32 = AtomicI32::new(0);

/// Ask Windows for a copy of the wheel's messages. Unlike a hook, this cannot
/// slow the mouse down for other programs.
pub fn watch_wheel(owner: HWND) -> io::Result<()> {
    let mouse = RAWINPUTDEVICE {
        usUsagePage: 1,
        usUsage: 2,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: owner,
    };
    unsafe {
        check(RegisterRawInputDevices(
            &mouse,
            1,
            size_of::<RAWINPUTDEVICE>() as u32,
        ))
    }
}
pub fn raw(handle: LPARAM) {
    unsafe {
        let mut data = RAWINPUT::default();
        let mut size = size_of::<RAWINPUT>() as u32;
        let read = GetRawInputData(
            handle as HRAWINPUT,
            RID_INPUT,
            (&raw mut data).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        if read == u32::MAX || data.header.dwType != RIM_TYPEMOUSE {
            return;
        }
        let button = data.data.mouse.Anonymous.Anonymous;
        if u32::from(button.usButtonFlags) & RI_MOUSE_WHEEL != 0 {
            WHEEL.fetch_add(i32::from(button.usButtonData as i16), Ordering::Relaxed);
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Key(bool);
impl Key {
    /// Whether it went down since the last call.
    fn pressed(&mut self, key: u16) -> bool {
        let state = unsafe { GetAsyncKeyState(key as i32) };
        let down = state < 0;
        // The low bit catches a press shorter than one frame.
        let pressed = !self.0 && (down || state & 1 != 0);
        self.0 = down;
        pressed
    }
}

#[derive(Clone, Copy, Default)]
pub struct Hand {
    pub at: POINT,
    pub click: bool,
    pub held: bool,
    meow: bool,
    purr: bool,
    dance: bool,
    wheel: f32,
}
impl Hand {
    pub fn acts(&self) -> bool {
        self.click || self.held || self.meow || self.purr || self.dance || self.wheel != 0.
    }
    pub fn touch(&self, mochi: &mut Cat) {
        let at = Vec2::new(self.at.x as f32, self.at.y as f32);
        if self.click {
            mochi.click(at);
        } else {
            mochi.point(at);
        }
        mochi.hold(self.held);
        if self.meow {
            mochi.meow();
        }
        if self.purr {
            mochi.purr();
        }
        if self.dance {
            mochi.dance();
        }
        if self.wheel != 0. {
            mochi.wheel(self.wheel);
        }
    }
}

pub struct Reader {
    /// Screen size for the demo.
    script: Option<Vec2>,
    before: f32,
    left: Key,
    right: Key,
    middle: Key,
    volume: [Key; 3],
}
impl Reader {
    pub fn new(demo: bool) -> Self {
        let script = demo.then(|| unsafe {
            Vec2::new(
                GetSystemMetrics(SM_CXSCREEN) as f32,
                GetSystemMetrics(SM_CYSCREEN) as f32,
            )
        });
        let mut reader = Self {
            script,
            before: 0.,
            left: Key(false),
            right: Key(false),
            middle: Key(false),
            volume: [Key(false); 3],
        };
        // Forget presses made before Mochi arrived.
        reader.read(0.);
        reader
    }
    pub fn read(&mut self, elapsed: f32) -> Option<Hand> {
        if let Some(size) = self.script {
            let hand = script(size, self.before % CYCLE, elapsed % CYCLE);
            self.before = elapsed;
            return Some(hand);
        }
        let mut at = POINT::default();
        // Fails while the secure desktop is up; hold still until it is gone.
        if unsafe { GetCursorPos(&mut at) } == 0 {
            return None;
        }
        let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
        let (first, second) = if swapped {
            (VK_RBUTTON, VK_LBUTTON)
        } else {
            (VK_LBUTTON, VK_RBUTTON)
        };
        let click = self.left.pressed(first);
        let mut dance = false;
        for (key, code) in
            self.volume
                .iter_mut()
                .zip([VK_VOLUME_UP, VK_VOLUME_DOWN, VK_VOLUME_MUTE])
        {
            dance |= key.pressed(code);
        }
        Some(Hand {
            at,
            click,
            held: self.left.0,
            meow: self.right.pressed(second),
            purr: self.middle.pressed(VK_MBUTTON),
            dance,
            wheel: WHEEL.swap(0, Ordering::Relaxed) as f32 / 120.,
        })
    }
}

const CYCLE: f32 = 42.;
/// Quick flicks and stops like a real hand, then every trick, then a long rest.
fn script(size: Vec2, before: f32, t: f32) -> Hand {
    const STOPS: [(f32, f32, f32); 12] = [
        (0.0, 0.50, 0.50),
        (1.2, 0.72, 0.52),
        (2.4, 0.70, 0.25),
        (3.6, 0.40, 0.60),
        (4.8, 0.43, 0.60),
        (6.0, 0.25, 0.30),
        (7.2, 0.55, 0.55),
        // The drag while holding the button.
        (22.0, 0.75, 0.40),
        (22.8, 0.45, 0.35),
        (23.6, 0.62, 0.45),
        (24.8, 0.60, 0.55),
        (CYCLE, 0.60, 0.55),
    ];
    let i = STOPS.iter().rposition(|s| s.0 <= t).unwrap_or(0);
    let (from, to) = (STOPS[i.saturating_sub(1)], STOPS[i]);
    let u = ((t - to.0) / 0.35).min(1.);
    let u = u * u * (3. - 2. * u);
    let mut x = size.x * (from.1 + (to.1 - from.1) * u);
    let y = size.y * (from.2 + (to.2 - from.2) * u);
    // Shaking from side to side.
    if (16.5..17.4).contains(&t) {
        x += 130. * ((t - 16.5) * 28.).sin();
    }
    let at = |moment: f32| before < moment && t >= moment;
    Hand {
        at: POINT {
            x: x as i32,
            y: y as i32,
        },
        // Taps at rest, a pounce on the run, the grab and the rude awakening.
        click: [1.8, 3.7, 6.6, 21.4, 38.].into_iter().any(at),
        held: (21.4..24.4).contains(&t),
        purr: at(8.6),
        meow: at(11.),
        // One notch for the ear, then a flick for the roll.
        wheel: -([10.8, 12.3, 12.35, 12.4, 12.45, 12.5, 12.55]
            .into_iter()
            .filter(|&moment| at(moment))
            .count() as f32),
        dance: at(14.4),
    }
}
