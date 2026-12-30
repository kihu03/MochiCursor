//! The frame loop: read the pointer, advance Mochi, draw, present.
use super::*;
use input::Reader;
use mochi_core::{Cat, Sound, Vec2};
use mochi_render::{Renderer, SPAN, Style};
use overlay::Overlay;
use sound::Speaker;
use std::{
    sync::mpsc::{Receiver, TryRecvError},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Graphics::{Dwm::DwmFlush, Gdi::*},
    UI::Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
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
/// Mochi may reach this far onto a neighbouring monitor, at 100% scaling.
const NEIGHBOUR: f32 = 170.;
/// Extra room for the white outline, in Mochi's units.
const RIM: f32 = 0.03;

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
            let scale = x as f32 / 96.;
            let sides = |r: RECT| [r.left, r.top, r.right, r.bottom];
            let reach = (NEIGHBOUR * scale) as i32;
            let (whole, work) = (sides(info.rcMonitor), sides(info.rcWork));
            let work = widen(whole, work, p, reach, |x, y| {
                let next = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL);
                let mut info = info;
                if next.is_null() || GetMonitorInfoW(next, &mut info) == 0 {
                    return false;
                }
                let r = info.rcWork;
                (r.left..r.right).contains(&x) && (r.top..r.bottom).contains(&y)
            });
            Ok(Self {
                work: work.map(|v| v as f32),
                scale,
            })
        }
    }
}
/// Let Mochi stand across the seam to the next monitor, unless there is a
/// taskbar or a gap: `there` tells whether a point is free on any monitor.
fn widen(
    whole: [i32; 4],
    mut work: [i32; 4],
    p: POINT,
    reach: i32,
    there: impl Fn(i32, i32) -> bool,
) -> [i32; 4] {
    for (side, out) in [(0, -reach), (2, reach)] {
        // The whole height of Mochi has to fit on the other side.
        let x = whole[side] + out;
        let open = [-reach, 0, reach / 2].into_iter().all(|dy| {
            let y = (p.y + dy).clamp(work[1], work[3] - 1);
            there(x, y) && there(whole[side] + out.signum(), y)
        });
        if open && work[side] == whole[side] {
            work[side] = x;
        }
    }
    for (side, out) in [(1, -reach), (3, reach)] {
        let y = whole[side] + out;
        let open = [-reach / 2, 0, reach / 2].into_iter().all(|dx| {
            let x = (p.x + dx).clamp(work[0], work[2] - 1);
            there(x, y) && there(x, whole[side] + out.signum())
        });
        if open && work[side] == whole[side] {
            work[side] = y;
        }
    }
    work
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
    let mut pointer = Reader::new(options.demo);
    let speaker = Speaker::new();
    let mut last_call: Option<Instant> = None;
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
    let mut rested = false;

    loop {
        loop {
            match commands.try_recv() {
                Ok(c) => {
                    if now.settings.pet != c.settings.pet {
                        speaker.stop();
                        last_call = None;
                    }
                    now = c;
                }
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
            // Clicks and scrolling meanwhile were not meant for Mochi.
            let _ = pointer.read(elapsed);
            last = Instant::now();
            continue;
        }
        let Some(hand) = pointer.read(elapsed) else {
            pump(100);
            last = Instant::now();
            continue;
        };
        let p = hand.at;
        let at = Vec2::new(p.x as f32, p.y as f32);
        let mochi = cat.get_or_insert_with(|| Cat::new(at));
        mochi.set_pet(now.settings.pet);
        let pose = mochi.frame().pose;
        let still = p.x == last_point.x && p.y == last_point.y && !hand.acts();
        let rest = if !still || mochi.busy() || pose.walk > 0.01 || pose.loaf < 0.99 {
            0
        } else if pose.sleep > 0.995 {
            // Enough for breathing and the drifting Zs.
            66
        } else {
            33
        };
        if rest > 0 && last.elapsed() < Duration::from_millis(rest) {
            pump(25);
            continue;
        }
        last_point = p;

        mochi.roam(now.settings.roam);
        let home = mochi.place_on_screen();
        let screen = Screen::at(POINT {
            x: home.x as i32,
            y: home.y as i32,
        })?;
        // The pointer may be on another monitor than Mochi.
        let side = (LASER * Screen::at(p)?.scale).round() as u32;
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
        let rim = if now.settings.outline {
            RIM * pixels
        } else {
            0.
        };
        mochi.layout(pixels, DOT * screen.scale + rim, screen.work);
        let mut dt = last.elapsed();
        last = Instant::now();
        // Whatever the hand did just now, it did after Mochi's long blink.
        let usual = Duration::from_millis(17);
        if rested && dt > usual {
            mochi.advance((dt - usual).as_secs_f32());
            dt = usual;
        }
        rested = rest > 0;
        hand.touch(mochi);
        mochi.advance(dt.as_secs_f32());
        for sound in mochi.sounds() {
            // Right clicks are part of work: do not answer every one aloud.
            let call = matches!(sound, Sound::Meow | Sound::Bark);
            let again = last_call.is_some_and(|t| t.elapsed() < Duration::from_secs(3));
            if !now.settings.sound || options.demo || call && again {
                continue;
            }
            if call {
                last_call = Some(Instant::now());
            }
            speaker.play(sound);
        }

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
        let left = (f.origin.x - half).round() as i32;
        let top = (f.origin.y - half - ground).round() as i32;
        let catches = mochi.catches();
        if catches {
            overlay.fill(p.x - left, p.y - top, 12);
        }
        overlay.present(left, top)?;
        overlay.catch(catches);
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mochi_may_cross_a_seam_but_not_a_gap_or_a_taskbar() {
        let whole = [0, 0, 1920, 1080];
        let work = [0, 0, 1920, 1040];
        // A second monitor to the left that starts 300 px lower.
        let there = |x: i32, y: i32| {
            (0..1920).contains(&x) && (0..1080).contains(&y)
                || (-1920..0).contains(&x) && (300..1380).contains(&y)
        };
        let at = |x, y| widen(whole, work, POINT { x, y }, 170, there);
        assert_eq!(at(5, 700), [-170, 0, 1920, 1040]);
        // Too high up: the other monitor is not there.
        assert_eq!(at(5, 350), work);
        assert_eq!(at(1900, 700)[2], 1920);
        // The taskbar is in between.
        let bar = widen(
            whole,
            [60, 0, 1920, 1080],
            POINT { x: 70, y: 700 },
            170,
            there,
        );
        assert_eq!(bar[0], 60);
        // Or it stands on the other side of the seam.
        let there = |x: i32, y: i32| there(x, y) && !(-60..0).contains(&x);
        assert_eq!(widen(whole, work, POINT { x: 5, y: 700 }, 170, there), work);
    }
}
