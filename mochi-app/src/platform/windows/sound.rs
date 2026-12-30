//! Plays Mochi's sounds without holding up the frame loop.
use super::*;
use mochi_core::Sound;
use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

pub struct Speaker {
    waves: Vec<(Sound, Vec<u8>)>,
}
impl Speaker {
    pub fn new() -> Self {
        Self {
            waves: Sound::ALL.map(|s| (s, s.wav())).into(),
        }
    }
    pub fn play(&self, sound: Sound) {
        if let Some((_, wav)) = self.waves.iter().find(|(s, _)| *s == sound) {
            // Windows reads the buffer while it plays; `drop` stops it first.
            // Without a sound device this fails, and Mochi is simply quiet.
            unsafe {
                PlaySoundW(
                    wav.as_ptr().cast(),
                    null_mut(),
                    SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                );
            }
        }
    }
    pub fn stop(&self) {
        unsafe {
            PlaySoundW(null(), null_mut(), 0);
        }
    }
}
impl Drop for Speaker {
    fn drop(&mut self) {
        self.stop();
    }
}
