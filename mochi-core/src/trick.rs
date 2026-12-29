//! What Mochi does besides following: when each trick starts, how it plays and
//! whether the dot may touch the cat meanwhile.
use super::*;

/// Mochi lets itself be stroked by a hand slower than this, in units per second.
const GENTLE: f32 = 3.5;
/// Holding the button this long, or dragging this far at 100% scaling, is a grab.
const HOLD: f32 = 0.3;
const DRAG: f32 = 28.;
/// Speed at 100% scaling and number of reversals that count as shaking.
const SHAKE: f32 = 800.;
const REVERSALS: usize = 5;
/// The ball rolls out one full turn of this radius, and back again.
const BALL: f32 = 0.66;
const FALL: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Stretch,
    Startle,
    Roll,
    Dizzy,
    Meow,
    Purr,
    Dance,
    Hang,
    Drop,
}
impl Act {
    fn seconds(self) -> f32 {
        match self {
            Self::Stretch => 1.35,
            Self::Startle => 0.75,
            Self::Roll => 1.15,
            Self::Dizzy => 2.6,
            Self::Meow => 1.,
            Self::Purr => 1.9,
            Self::Dance => 1.35,
            Self::Hang => f32::INFINITY,
            Self::Drop => 0.45,
        }
    }
    /// Light enough to give way to anything else, or to happen on the run.
    fn light(self) -> bool {
        matches!(self, Self::Stretch | Self::Meow | Self::Purr | Self::Dance)
    }
    /// Mochi does not follow the dot meanwhile.
    fn stays(self) -> bool {
        matches!(self, Self::Startle | Self::Dizzy | Self::Drop)
    }
}

/// Everything the tricks remember between frames.
#[derive(Default)]
pub(super) struct Tricks {
    pub now: Option<(Act, f32)>,
    /// The dot may be on Mochi: it is stroked, held, dizzy, or still leaving.
    pub touch: bool,
    pub petting: bool,
    pub sounds: Vec<Sound>,
    held: Option<(Vec2, f32)>,
    /// Seconds the dot has not moved, and Mochi has not walked.
    still: f32,
    calm: f32,
    stroked: f32,
    /// Smoothed velocity of the dot in display pixels per second.
    velocity: Vec2,
    way: Vec2,
    shakes: Vec<f32>,
    wheel: f32,
    tired: f32,
    /// Where a roll started and its direction.
    start: Vec2,
    side: f32,
    /// How far Mochi still is from hanging right under the dot.
    slip: Vec2,
    swinging: f32,
    rests: u32,
    rested: bool,
}

impl Cat {
    /// The trick Mochi is doing, if any.
    pub fn act(&self) -> Option<Act> {
        self.tricks.now.map(|(act, _)| act)
    }
    /// The dot is allowed on Mochi right now, because what it does needs that.
    pub fn touched(&self) -> bool {
        self.tricks.touch
    }
    /// Something moves, so every frame counts.
    pub fn busy(&self) -> bool {
        self.strike.is_some()
            || self.frame.pose.tap.is_some()
            || self.tricks.now.is_some()
            || self.tricks.touch
    }
    /// Sounds started since the last call.
    pub fn sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.tricks.sounds)
    }
    /// Whether the primary button is down. Holding or dragging picks Mochi up.
    pub fn hold(&mut self, down: bool) {
        if !down {
            self.tricks.held = None;
        } else if self.tricks.held.is_none() {
            self.tricks.held = Some((self.dot, 0.));
        }
    }
    /// Turn of the wheel in notches, positive away from the hand.
    pub fn wheel(&mut self, notches: f32) {
        self.tricks.wheel += notches;
    }
    pub fn meow(&mut self) {
        if self.free() && !matches!(self.tricks.now, Some((Act::Meow, t)) if t < 0.5) {
            self.start(Act::Meow);
        }
    }
    pub fn purr(&mut self) {
        if self.free() {
            self.start(Act::Purr);
        }
    }
    pub fn dance(&mut self) {
        if let Some((Act::Dance, t)) = &mut self.tricks.now {
            // Keep the beat while the volume key repeats.
            *t = t.min(0.3);
        } else if self.free() {
            self.start(Act::Dance);
        }
    }
    pub(super) fn free(&self) -> bool {
        self.act().is_none_or(Act::light)
    }
    pub(super) fn start(&mut self, act: Act) {
        self.tricks.now = Some((act, 0.));
        self.frame.pose.beat = 0.;
        // Whatever it is, Mochi is awake now, though it may stay lying down.
        self.idle = self.idle.min(3.);
        let sound = match act {
            Act::Meow | Act::Startle => Sound::Meow,
            Act::Purr => Sound::Purr,
            Act::Dizzy => Sound::Dizzy,
            Act::Hang => Sound::Pop,
            _ => return,
        };
        self.tricks.sounds.push(sound);
    }
    fn head(&self) -> Vec2 {
        self.frame.project(Rig::new(self.frame.pose).head.center)
    }
    /// The dot moves by `step`. Returns whether Mochi lets it come close.
    pub(super) fn welcome(&mut self, step: Vec2) -> bool {
        let px = self.frame.pixels;
        self.tricks.still = 0.;
        if self.frame.pose.sleep > 0.8 && self.free() {
            self.start(Act::Stretch);
        }
        if !self.tricks.petting && self.tricks.calm > 0.5 && self.free() && self.strike.is_none() {
            let to = self.head() - self.dot;
            let slow = self.tricks.velocity.length() < GENTLE * px && step.length() < 0.1 * px;
            if slow && to.length() < 1.7 * px && step.dot(to) > 0. {
                self.tricks.petting = true;
                self.tricks.touch = true;
            }
        }
        self.tricks.petting
    }
    /// Notice what the hand is doing, and pick the trick that answers it.
    pub(super) fn sense(&mut self, dt: f32, step: Vec2) {
        let px = self.frame.pixels;
        let scale = self.radius / 14.;
        let t = &mut self.tricks;
        t.still += dt;
        t.tired -= dt;
        if dt > 0. {
            t.velocity += (step / dt - t.velocity) * (1. - (-30. * dt).exp());
        }
        t.calm = if self.frame.pose.walk < 0.05 {
            t.calm + dt
        } else {
            0.
        };
        if self.frame.pose.walk > 0.3 {
            t.rested = false;
        }

        // Shaking: many quick reversals within a second.
        t.shakes.iter_mut().for_each(|age| *age += dt);
        t.shakes.retain(|&age| age < 0.95);
        if t.velocity.length() > SHAKE * scale {
            let way = t.velocity.normalize();
            if t.way.dot(way) < -0.3 {
                t.shakes.push(0.);
            }
            if t.way.dot(way) < 0.3 {
                t.way = way;
            }
        }
        if t.shakes.len() >= REVERSALS {
            self.tricks.shakes.clear();
            if self.free() && self.strike.is_none() {
                self.frame.pose.tap = None;
                self.tricks.touch = true;
                self.tricks.petting = false;
                self.start(Act::Dizzy);
            }
        }

        if self.tricks.petting {
            let away = self.head().distance(self.dot) / px;
            let t = &mut self.tricks;
            let speed = t.velocity.length() / px;
            // A hand that stops short of the head did not mean to stroke it.
            let patience = if away < 0.8 { 1.5 } else { 0.25 };
            if away > 1.75 || speed > GENTLE * 1.5 || t.still > patience {
                t.petting = false;
                t.stroked = 0.;
            } else if away < 0.8 && speed > 0.15 {
                t.stroked += dt;
                if t.stroked > 0.35 && t.now.is_none_or(|(act, _)| act == Act::Stretch) {
                    self.start(Act::Purr);
                }
            }
        }

        let ready = self.free() && self.strike.is_none() && self.frame.pose.tap.is_none();
        self.tricks.wheel *= (-5. * dt).exp();
        if ready && self.tricks.wheel.abs() > 0.8 && self.tricks.tired <= 0. {
            self.roll();
        }
        if let Some((from, since)) = &mut self.tricks.held {
            *since += dt;
            let grabbed = *since > HOLD || from.distance(self.dot) > DRAG * scale;
            let drop = self.act() == Some(Act::Drop);
            if grabbed && (ready || drop) {
                self.start(Act::Hang);
                self.tricks.petting = false;
                self.tricks.touch = true;
                self.tricks.slip = self.frame.origin - self.under();
                self.tricks.swinging = 0.;
            }
        } else if self.act() == Some(Act::Hang) {
            // Let go: the same place on the screen, but in the air.
            self.frame.origin.y += FALL * self.frame.pose.elevation().cos() * px;
            self.frame.pose.hop = FALL;
            self.start(Act::Drop);
        }
        // Now and then a stretch before lying down.
        if self.idle > 1.8 && !self.tricks.rested {
            self.tricks.rested = true;
            self.tricks.rests += 1;
            if self.tricks.rests.is_multiple_of(3) && self.tricks.now.is_none() {
                self.start(Act::Stretch);
            }
        }
    }
    fn roll(&mut self) {
        let px = self.frame.pixels;
        let from = self.frame.origin;
        let length = BALL * TAU * px;
        let off = (self.dot.x - from.x) / px;
        // Away from the dot if it is beside Mochi, else the way of the wheel.
        let mut side = if off.abs() > 0.4 {
            -off.signum()
        } else {
            -self.tricks.wheel.signum()
        };
        let end = from.x + side * length;
        if end < self.area[0] + px || end > self.area[2] - px {
            side = -side;
        }
        // Without room on that side it has to roll past the dot.
        self.tricks.touch |= side * off > 0.4;
        self.tricks.start = from;
        self.tricks.side = side;
        self.tricks.wheel = 0.;
        self.tricks.tired = Act::Roll.seconds() + 1.;
        self.start(Act::Roll);
    }
    /// Where Mochi must be for its front paws to hold the dot.
    fn under(&self) -> Vec2 {
        let pose = self.frame.pose;
        self.dot - pose.project(Rig::new(pose).grip()) * self.frame.pixels
    }
    /// Play the trick: every pose channel eases in and out by itself.
    pub(super) fn play(&mut self, dt: f32) {
        self.frame.pose.beat += dt;
        if let Some((act, t)) = &mut self.tricks.now {
            *t += dt;
            // Purring lasts as long as the stroking does.
            if *act == Act::Purr && *t > 1.6 && self.tricks.petting && self.tricks.still < 0.4 {
                *t -= 1.3;
                self.tricks.sounds.push(Sound::Purr);
            }
            if *t >= act.seconds() {
                self.tricks.now = None;
            }
        }
        let is = |act: Act, from: f32, to: f32| {
            let on = matches!(self.tricks.now, Some((a, t)) if a == act && t >= from && t < to);
            f32::from(on)
        };
        const END: f32 = f32::INFINITY;
        let goals = [
            is(Act::Stretch, 0., 1.05),
            is(Act::Roll, 0., 1.0),
            is(Act::Dizzy, 0.5, 2.05),
            is(Act::Hang, 0., END),
            is(Act::Dance, 0., 1.2),
            is(Act::Purr, 0., 1.7) + is(Act::Dance, 0., 1.2) + is(Act::Roll, 0., 1.0),
            is(Act::Dizzy, 0., 2.3),
            is(Act::Startle, 0., 0.45),
            is(Act::Purr, 0., 1.7) + is(Act::Meow, 0., 0.9),
        ];
        let s = &mut self.frame.pose;
        let channels = [
            &mut s.stretch,
            &mut s.curl,
            &mut s.flop,
            &mut s.hang,
            &mut s.dance,
            &mut s.happy,
            &mut s.swirl,
            &mut s.puff,
            &mut s.love,
        ];
        for (i, (channel, goal)) in channels.into_iter().zip(goals).enumerate() {
            let rate = [8., 22., 11., 16., 14., 14., 14., 26., 7.][i];
            *channel = damp(*channel, goal, rate, dt);
            if *channel < 0.001 {
                *channel = 0.;
            }
        }
        let (act, t) = self.tricks.now.map_or((None, 0.), |(a, t)| (Some(a), t));
        let mouth = match act {
            Some(Act::Stretch) => 1.6 * pulse(0.2, 0.55, 1.1, t),
            Some(Act::Startle) => 0.8 * pulse(0., 0.08, 0.42, t),
            Some(Act::Meow) => 0.9 * pulse(0., 0.13, 0.52, t),
            Some(Act::Dizzy) => 0.3 * pulse(0.2, 0.6, 2.2, t),
            _ => 0.,
        };
        s.mouth = damp(s.mouth, mouth, 40., dt);
        let (hop, thud) = match act {
            Some(Act::Startle) => {
                let u = (t / 0.42).min(1.);
                (0.75 * 4. * u * (1. - u), pulse(0.38, 0.47, 0.72, t))
            }
            Some(Act::Drop) => {
                let u = (t / 0.15).min(1.);
                (FALL * (1. - u * u), pulse(0.12, 0.2, 0.44, t))
            }
            Some(Act::Roll) => (0., 0.6 * pulse(0.95, 1.03, 1.15, t)),
            _ => (0., 0.),
        };
        (s.hop, s.thud) = (hop, thud);
        let dizzy = if act == Some(Act::Dizzy) {
            smooth(0., 0.2, t) * (1. - smooth(2.2, 2.6, t)) * (1. - s.flop)
        } else {
            0.
        };
        s.sway = damp(s.sway, 0.2 * dizzy * (15. * t).sin(), 30., dt);
        // The body swings behind the hand like a pendulum.
        let hanging = act == Some(Act::Hang);
        let speed = self.tricks.velocity.x / self.frame.pixels;
        let lag = if hanging {
            (speed * -0.03).clamp(-0.65, 0.65)
        } else {
            0.
        };
        // Small steps keep the spring steady at any frame rate.
        for _ in 0..4 {
            let h = dt / 4.;
            self.tricks.swinging += (90. * (lag - s.swing) - 7. * self.tricks.swinging) * h;
            s.swing += self.tricks.swinging * h;
        }
        if !hanging {
            s.swing *= (-14. * dt).exp();
        }
    }
    /// Tricks that carry Mochi themselves. Returns false for all the others.
    pub(super) fn carry(&mut self, dt: f32) -> bool {
        let Some((act, t)) = self.tricks.now else {
            return false;
        };
        let (yaw, origin) = match act {
            Act::Roll => {
                let u = ((t - 0.1) / 0.9).clamp(0., 1.);
                let out = (PI * u).sin().powi(2) * BALL * TAU;
                self.frame.pose.spin = out / BALL;
                let way = Vec2::X * self.tricks.side * out;
                (
                    self.tricks.side * PI * 0.5,
                    self.tricks.start + way * self.frame.pixels,
                )
            }
            Act::Hang => {
                self.tricks.slip *= (-20. * dt).exp();
                (0.2 * self.tricks.swinging.signum(), Vec2::ZERO)
            }
            _ => return false,
        };
        self.relax(dt);
        let s = &mut self.frame.pose;
        s.yaw = wrap(s.yaw + wrap(yaw - s.yaw) * (1. - (-14. * dt).exp()));
        s.walk = damp(s.walk, 0., 19., dt);
        self.frame.origin = if act == Act::Hang {
            self.under() + self.tricks.slip
        } else {
            self.place(origin, self.tricks.touch)
        };
        self.idle = 0.;
        self.trail = self.frame.origin;
        true
    }
    pub(super) fn stays(&self) -> bool {
        self.tricks.petting || self.act().is_some_and(Act::stays)
    }
    /// The dot is off limits again as soon as Mochi has got out from under it.
    pub(super) fn withdraw(&mut self) {
        let needed = matches!(self.act(), Some(Act::Hang | Act::Dizzy | Act::Roll));
        if self.tricks.touch && !needed && !self.tricks.petting {
            let origin = self.frame.origin;
            let outline = self.outline(origin);
            if self.clear(&outline, origin, Vec2::ZERO, None).length() < 0.5 {
                self.tricks.touch = false;
            }
        }
    }
}
