//! The frame loop: read the pointer, advance Mochi, draw, present.
use super::*;
use mochi_core::{Cat, Vec2};
use mochi_render::{Renderer, SPAN, Style};
use overlay::Overlay;
use std::{
    sync::mpsc::{Receiver, TryRecvError},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Graphics::{Dwm::DwmFlush, Gdi::*},
    UI::{
        Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON},
        Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
    },
};

#[derive(Clone, Copy)]
pub struct Command {
    pub settings: Settings,
    pub paused: bool,
}
/// World height that sits at the middle of the overlay image.
const MIDDLE: f32 = 0.86;
/// The dot's image is this many pixels wide at 100% scaling.
const LASER: f32 = 48.;
/// Radius Mochi stays out of: the dot, its glow and a small gap.
const DOT: f32 = 14.;

struct Screen {
    work: [f32; 4],
    scale: f32,
}
impl Screen {
    fn at(p: POINT) -> io::Result<Self> {
        unsafe {
            let monitor = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            check(GetMonitorInfoW(monitor, &mut info))?;
            let (mut x, mut y) = (96, 96);
            GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            let r = info.rcWork;
            Ok(Self {
                work: [r.left, r.top, r.right, r.bottom].map(|v| v as f32),
                scale: x as f32 / 96.,
            })
        }
    }
}

struct Pointer {
    script: Option<Vec2>,
    down: bool,
}
impl Pointer {
    /// Position and whether the primary button went down since the last call.
    fn read(&mut self, elapsed: f32) -> Option<(POINT, bool)> {
        if let Some(size) = self.script {
            // Quick flicks and stops like a real hand, then a long rest.
            const STOPS: [(f32, f32); 7] = [
                (0.50, 0.50),
                (0.72, 0.52),
                (0.70, 0.25),
                (0.40, 0.60),
                (0.43, 0.60),
                (0.25, 0.30),
                (0.55, 0.55),
            ];
            let t = elapsed % 20.;
            let i = ((t / 1.2) as usize).min(STOPS.len() - 1);
            let since = t - i as f32 * 1.2;
            let u = (since / 0.35).min(1.);
            let u = u * u * (3. - 2. * u);
            let (from, to) = (STOPS[i.saturating_sub(1)], STOPS[i]);
            let x = size.x * (from.0 + (to.0 - from.0) * u);
            let y = size.y * (from.1 + (to.1 - from.1) * u);
            // One click on the run for a pounce, the others at rest for a tap.
            let press = if i == 3 { 0.1 } else { 0.6 };
            let down = i % 2 == 1 && (press..press + 0.1).contains(&since);
            let click = down && !self.down;
            self.down = down;
            return Some((
                POINT {
                    x: x as i32,
                    y: y as i32,
                },
                click,
            ));
        }
        let mut p = POINT::default();
        unsafe {
            // Fails while the secure desktop is up; hold still until it is gone.
            if GetCursorPos(&mut p) == 0 {
                return None;
            }
            let key = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
                VK_RBUTTON
            } else {
                VK_LBUTTON
            };
            let state = GetAsyncKeyState(key as i32);
            let down = state < 0;
            // The low bit catches a click shorter than one frame.
            let click = !self.down && (down || state & 1 != 0);
            self.down = down;
            Some((p, click))
        }
    }
}

fn full_screen_game() -> bool {
    let mut state = 0;
    unsafe {
        SHQueryUserNotificationState(&mut state) == 0 && state == QUNS_RUNNING_D3D_FULL_SCREEN
    }
}
/// Handle this thread's window messages, waiting up to `ms` for one.
fn pump(ms: u32) {
    unsafe {
        MsgWaitForMultipleObjects(0, null(), 0, ms, QS_ALLINPUT);
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            DispatchMessageW(&msg);
        }
    }
}

pub fn run(
    mut renderer: Renderer,
    settings: Settings,
    options: Options,
    commands: Receiver<Command>,
) -> Result<()> {
    let start = Instant::now();
    let mut now = Command {
        settings,
        paused: false,
    };
    let mut pointer = Pointer {
        script: options.demo.then(|| unsafe {
            Vec2::new(
                GetSystemMetrics(SM_CXSCREEN) as f32,
                GetSystemMetrics(SM_CYSCREEN) as f32,
            )
        }),
        down: false,
    };
    // Forget clicks made before Mochi arrived.
    pointer.read(0.);
    let mut overlay = Overlay::new(64)?;
    let mut dot = if options.demo {
        Some(Overlay::new(64)?)
    } else {
        None
    };
    let mut cursor = cursor::Cursor::default();
    let mut cat: Option<Cat> = None;
    let mut last = Instant::now();
    let mut slow_check: Option<Instant> = None;
    let mut game = false;
    let mut last_point = POINT { x: 0, y: 0 };
    let mut frames = 0u32;
    let mut work = Duration::ZERO;
    let mut retries = 0;

    loop {
        loop {
            match commands.try_recv() {
                Ok(c) => now = c,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            }
        }
        let elapsed = start.elapsed().as_secs_f32();
        if options.seconds.is_some_and(|s| elapsed >= s) {
            println!(
                "{} | {frames} frames in {elapsed:.1} s | {:.2} ms per frame",
                renderer.adapter,
                work.as_secs_f64() * 1000. / f64::from(frames.max(1))
            );
            return Ok(());
        }
        if slow_check.is_none_or(|t| t.elapsed() > Duration::from_secs(1)) {
            slow_check = Some(Instant::now());
            game = full_screen_game();
            if !game && !now.paused {
                overlay.raise();
            }
        }
        if now.paused || game {
            overlay.hide();
            if let Some(d) = &mut dot {
                d.hide()
            }
            cursor.apply(None)?;
            pump(200);
            last = Instant::now();
            continue;
        }
        let Some((p, click)) = pointer.read(elapsed) else {
            pump(100);
            last = Instant::now();
            continue;
        };
        let at = Vec2::new(p.x as f32, p.y as f32);
        let mochi = cat.get_or_insert_with(|| Cat::new(at));
        let pose = mochi.frame().pose;
        let still = p.x == last_point.x && p.y == last_point.y && !click;
        let rest = if !still || pose.jump.is_some() || pose.walk > 0.01 || pose.loaf < 0.99 {
            0
        } else if pose.sleep > 0.995 {
            100
        } else {
            33
        };
        if rest > 0 && last.elapsed() < Duration::from_millis(rest) {
            pump(25);
            continue;
        }
        last_point = p;

        let screen = Screen::at(p)?;
        let side = (LASER * screen.scale).round() as u32;
        if options.demo {
            if let Some(d) = &mut dot {
                d.resize(side)?;
                d.image.bytes().copy_from_slice(&mochi_render::laser(side));
                d.present(p.x - side as i32 / 2, p.y - side as i32 / 2)?;
            }
        } else {
            if CURSOR_STALE.swap(false, Ordering::SeqCst) {
                cursor.forget();
            }
            cursor.apply(now.settings.laser.then_some(side))?;
        }
        let pixels = now.settings.size.pixels() * screen.scale;
        mochi.layout(pixels, DOT * screen.scale, screen.work);
        if click {
            mochi.click(at);
        } else {
            mochi.point(at);
        }
        let dt = last.elapsed();
        last = Instant::now();
        mochi.advance(dt.as_secs_f32());

        let begin = Instant::now();
        let f = mochi.frame();
        let side = ((2. * SPAN * f.pixels) as u32).next_multiple_of(2);
        overlay.resize(side)?;
        let style = Style {
            coat: now.settings.coat,
            outline: now.settings.outline,
            dark: false,
        };
        // Exact span for the rounded image, so one world unit is f.pixels.
        let span = side as f32 * 0.5 / f.pixels;
        if let Err(e) = renderer.draw(f.pose, style, span, MIDDLE, side, overlay.image.bytes()) {
            // The driver can be reset or updated underneath a program that runs all day.
            retries += 1;
            if retries > 5 {
                return Err(e);
            }
            pump(1000);
            renderer = Renderer::new()?;
            continue;
        }
        retries = 0;
        let ground = MIDDLE * f.pose.elevation().cos() * f.pixels;
        let half = side as f32 * 0.5;
        overlay.present(
            (f.origin.x - half).round() as i32,
            (f.origin.y - half - ground).round() as i32,
        )?;
        frames += 1;
        work += begin.elapsed();
        pump(0);
        if rest == 0 {
            let wait = Instant::now();
            unsafe { DwmFlush() };
            // DwmFlush can return at once while the display is off.
            if wait.elapsed() + begin.elapsed() < Duration::from_millis(2) {
                std::thread::sleep(Duration::from_millis(8));
            }
        }
    }
}
