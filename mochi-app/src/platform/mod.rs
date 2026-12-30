//! Everything that talks to the desktop. A platform supplies `run` and
//! `restore_cursor`; core and renderer stay free of OS calls.
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{restore_cursor, run};

#[cfg(not(windows))]
mod unsupported {
    pub fn run(_: super::Options) -> mochi_render::Result<()> {
        Err("this platform has no desktop layer yet".into())
    }
    pub fn restore_cursor() -> mochi_render::Result<()> {
        Ok(())
    }
}
#[cfg(not(windows))]
pub use unsupported::{restore_cursor, run};

#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Drive a scripted pointer and leave the real cursor and settings alone.
    pub demo: bool,
    /// Let the demo's Mochi go its own way.
    pub roam: bool,
    pub demo_pet: mochi_core::Pet,
    /// Quit by itself after this many seconds.
    pub seconds: Option<f32>,
}
