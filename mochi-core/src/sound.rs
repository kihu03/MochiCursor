//! Short sounds made from scratch, as WAV files in memory. A platform only
//! has to play them.
use std::f32::consts::{PI, TAU};

const RATE: f32 = 22050.;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    Meow,
    Purr,
    Bark,
    Pant,
    Pop,
    Dizzy,
}
impl Sound {
    pub const ALL: [Self; 6] = [
        Self::Meow,
        Self::Purr,
        Self::Bark,
        Self::Pant,
        Self::Pop,
        Self::Dizzy,
    ];
    /// Mono 16-bit PCM.
    pub fn wav(self) -> Vec<u8> {
        let (samples, gain) = match self {
            Self::Meow => (meow(), 0.32),
            Self::Purr => (purr(), 0.45),
            Self::Bark => (bark(), 0.31),
            Self::Pant => (pant(), 0.24),
            Self::Pop => (pop(), 0.3),
            Self::Dizzy => (dizzy(), 0.22),
        };
        let size = samples.len() as u32 * 2;
        let rate = RATE as u32;
        let mut wav = Vec::with_capacity(44 + size as usize);
        wav.extend(b"RIFF");
        wav.extend((36 + size).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend([1, 0, 1, 0]);
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * 2).to_le_bytes());
        wav.extend([2, 0, 16, 0]);
        wav.extend(b"data");
        wav.extend(size.to_le_bytes());
        for s in samples {
            let v = ((s * gain).clamp(-1., 1.) * 32767.) as i16;
            wav.extend(v.to_le_bytes());
        }
        wav
    }
}
/// Fill `seconds` with a function of time, faded at both ends.
fn synth(seconds: f32, ends: (f32, f32), mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    (0..(seconds * RATE) as usize)
        .map(|i| {
            let t = i as f32 / RATE;
            let fade = (t / ends.0).min(1.) * ((seconds - t) / ends.1).min(1.);
            f(t) * fade
        })
        .collect()
}
/// "Mee" rises, "ow" falls; two formants glide from one vowel to the other.
fn meow() -> Vec<f32> {
    const LONG: f32 = 0.42;
    let mut phase = 0.;
    synth(LONG, (0.028, 0.09), |t| {
        let u = t / LONG;
        let bend = if u < 0.32 {
            0.72 + 0.36 * (u / 0.32 * PI * 0.5).sin()
        } else {
            1.08 - 0.52 * ((u - 0.32) / 0.68).powf(1.35)
        };
        let vibrato = 0.022 * ((u - 0.2) * 3.).clamp(0., 1.) * (TAU * 6.2 * t).sin();
        let pitch = 760. * bend * (1. + vibrato);
        phase += pitch / RATE;
        let (f1, f2) = if u < 0.35 {
            let k = u / 0.35;
            (380. + 160. * k, 2350. - 450. * k)
        } else {
            let k = (u - 0.35) / 0.65;
            (540. + 140. * k, 1900. - 850. * k)
        };
        let formant = |f: f32, at: f32, wide: f32| 2.4 * (-0.5 * ((f - at) / wide).powi(2)).exp();
        let sum: f32 = (1..=12)
            .map(|h| {
                let h = h as f32;
                let f = pitch * h;
                let amp = formant(f, f1, 240.) + 0.75 * formant(f, f2, 420.) + 0.18;
                amp / h.powf(1.15) * (TAU * h * phase).sin()
            })
            .sum();
        (sum * 0.55).tanh() * (u * 3.2).min(PI * 0.5).sin()
    })
}
fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / (1 << 23) as f32 - 1.
}
/// A soft flutter of about 25 beats a second that breathes in and out.
fn purr() -> Vec<f32> {
    let (mut seed, mut low, mut lower) = (12345u32, 0., 0.);
    synth(1.35, (0.1, 0.25), |t| {
        let raw = 0.65 * (1.6 * (-14. * (t * 25.5).fract()).exp() - 0.2) + 0.35 * noise(&mut seed);
        let a = 1. - (-TAU * 520. / RATE).exp();
        low += a * (raw - low);
        lower += a * (low - lower);
        (lower * 2.2).tanh() * (0.65 + 0.35 * (TAU * 1.6 * t).sin())
    })
}
/// A little "ruff": a sharp attack, rough harmonics, then a breathy release.
fn bark() -> Vec<f32> {
    let (mut phase, mut seed, mut air) = (0., 735u32, 0.);
    synth(0.24, (0.009, 0.12), |t| {
        air += 0.48 * (noise(&mut seed) - air);
        let pitch = 215. + 182. * (-((t - 0.045) / 0.055).powi(2)).exp();
        phase += TAU * pitch * (1. + 0.16 * air) / RATE;
        let voice = phase.sin() + 0.81 * (2. * phase).sin() + 0.38 * (4. * phase).sin();
        let rasp = 0.73 + 0.27 * (0.5 * phase).sin();
        (voice * rasp * (-9. * t).exp() + 0.42 * air).tanh()
    })
}
/// Three short, soft puffs of filtered air.
fn pant() -> Vec<f32> {
    let (mut seed, mut low, mut high) = (31337u32, 0., 0.);
    synth(0.87, (0.03, 0.13), |t| {
        let puff = (-((t % 0.29 - 0.09) / 0.068).powi(2)).exp();
        high += (0.32 + 0.15 * puff) * (noise(&mut seed) - high);
        low += 0.14 * (high - low);
        (1.5 * (high - low) + 0.16 * (TAU * 285. * t).sin()) * puff
    })
}
fn pop() -> Vec<f32> {
    let mut phase = 0.;
    synth(0.13, (0.01, 0.03), |t| {
        phase += (340. + 620. * (t / 0.13).powf(0.7)) / RATE;
        (TAU * phase).sin() * (-14. * t).exp()
    })
}
fn dizzy() -> Vec<f32> {
    let mut phase = 0.;
    synth(0.6, (0.02, 0.12), |t| {
        phase += (920. - 900. * t + 95. * (TAU * 9. * t).sin()) / RATE;
        (TAU * phase).sin() * 0.65
    })
}
