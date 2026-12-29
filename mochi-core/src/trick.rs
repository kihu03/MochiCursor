//! What Mochi does besides following: when each trick starts, how it plays and
//! whether the dot may touch the cat meanwhile.
use super::*;

/// Mochi lets itself be stroked by a hand slower than this, in units per second.
const GENTLE: f32 = 2.4;
/// Seconds and distance of slow movement at its forehead that make a stroke.
const STROKE: (f32, f32) = (0.15, 0.3);
/// A press within so many units of Mochi, held this long, picks it up once it
/// is dragged this far at 100% scaling. Dragging earlier is ordinary work.
const REACH: f32 = 2.2;
const HOLD: f32 = 0.3;
const DRAG: f32 = 8.;
/// Notches of the wheel that make a flick, and how fast they are forgotten.
const FLICK: f32 = 4.;
const FORGET: f32 = 3.;
/// Least time between two rolls and between two twitches of the ear.
const RESPITE: f32 = 3.;
const TWITCH: f32 = 1.2;
/// Speed at 100% scaling and number of reversals that count as shaking.
const SHAKE: f32 = 800.;
const REVERSALS: usize = 5;
/// Room the ball needs around its middle, and how many turns it makes.
const ROUND: f32 = 1.16;
const TURNS: f32 = 2.;
const FALL: f32 = 0.35;
/// Height Mochi needs below and above the dot to hang at all, and to hang fully.
const BELOW: (f32, f32) = (0.6, 1.35);
const ABOVE: (f32, f32) = (0.7, 1.35);
/// Getting up from a dizzy spell takes from here to the end.
const UP: f32 = 2.05;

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
            Self::Roll => 1.4,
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
    fn stays(self, t: f32) -> bool {
        self == Self::Startle || self == Self::Dizzy && t < UP
    }
}

struct Press {
    from: Vec2,
    since: f32,
    /// It may still become a grab.
    grab: bool,
}

/// Everything the tricks remember between frames.
#[derive(Default)]
pub(super) struct Tricks {
    pub now: Option<(Act, f32)>,
    /// The dot may be on Mochi: it is stroked, held, dizzy, or still leaving.
    pub touch: bool,
    pub petting: bool,
    pub sounds: Vec<Sound>,
    held: Option<Press>,
    /// Seconds the dot has not moved, and Mochi has not walked.
    still: f32,
    calm: f32,
    stroked: f32,
    /// Seconds, length and approach of a movement that may become a stroke.
    woo: (f32, f32, f32),
    /// Smoothed velocity of the dot in display pixels per second.
    velocity: Vec2,
    way: Vec2,
    shakes: Vec<f32>,
    wheel: f32,
    notches: f32,
    tired: f32,
    /// Seconds until the ear may twitch again.
    ear: f32,
    /// Where the ball turns, and how many times it has.
    spot: Vec2,
    rolls: u32,
    seen: Vec2,
    fall: f32,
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
            || self.tricks.ear > TWITCH - 0.5
    }
    /// Sounds started since the last call.
    pub fn sounds(&mut self) -> Vec<Sound> {
        std::mem::take(&mut self.tricks.sounds)
    }
    /// Whether the primary button is down. Holding, then dragging picks Mochi up.
    pub fn hold(&mut self, down: bool) {
        if !down {
            self.tricks.held = None;
        } else if self.tricks.held.is_none() {
            let near = self.frame.origin.distance(self.dot) < REACH * self.frame.pixels;
            self.tricks.held = Some(Press {
                from: self.dot,
                since: 0.,
                grab: near,
            });
        }
    }
    /// Turn of the wheel in notches, positive away from the hand.
    pub fn wheel(&mut self, notches: f32) {
        self.tricks.notches += notches;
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
    /// Twist of the ear that heard the wheel: two quick flicks.
    pub(super) fn twitch(&self) -> f32 {
        let t = TWITCH - self.tricks.ear;
        0.62 * pulse(0., 0.09, 0.24, t) + 0.5 * pulse(0.2, 0.3, 0.48, t)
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
    /// The dot moves. Returns whether Mochi is being stroked.
    pub(super) fn welcome(&mut self) -> bool {
        self.tricks.still = 0.;
        if self.frame.pose.sleep > 0.8 && self.free() {
            self.start(Act::Stretch);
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
        t.ear = (t.ear - dt).max(0.);
        if dt > 0. {
            t.velocity += (step / dt - t.velocity) * (1. - (-30. * dt).exp());
        }
        t.calm = if self.frame.pose.walk < 0.05 {
            t.calm + dt
        } else {
            0.
        };
        if self.frame.pose.walk > 0.3 && self.idle < 0.4 {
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
                self.stop_tap();
                self.tricks.touch = true;
                self.tricks.petting = false;
                self.start(Act::Dizzy);
            }
        }

        self.stroke(dt, step);
        let ready = self.free() && self.strike.is_none() && self.frame.pose.tap.is_none();
        let fresh = std::mem::take(&mut self.tricks.notches);
        let t = &mut self.tricks;
        t.wheel = t.wheel * (-FORGET * dt).exp() + fresh;
        if fresh != 0. && t.ear <= 0. {
            t.ear = TWITCH;
        }
        if ready && t.wheel.abs() > FLICK && t.tired <= 0. {
            self.roll();
        }
        if let Some(press) = &mut self.tricks.held {
            let dragged = press.from.distance(self.dot) > DRAG * scale;
            press.grab &= !dragged || press.since >= HOLD;
            press.since += dt;
            let grabbed = press.grab && dragged;
            // A leap is finished first, up to where the paws come down.
            let landed = self.strike.is_none() || self.frame.pose.jump > Some(0.56);
            let able = self.free() && landed || self.act() == Some(Act::Drop);
            if grabbed && able {
                self.stop_tap();
                self.strike = None;
                self.start(Act::Hang);
                self.tricks.petting = false;
                self.tricks.touch = true;
                self.tricks.slip = self.frame.origin - self.under();
                self.tricks.swinging = 0.;
            }
        } else if self.act() == Some(Act::Hang) {
            // Let go: the same place on the screen, but in the air.
            let fall = FALL * self.frame.pose.hang;
            self.tricks.fall = fall;
            self.frame.origin.y += fall * self.frame.pose.elevation().cos() * px;
            self.frame.pose.hop = fall;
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
    /// Tell a hand that strokes Mochi's head from one that just passes by.
    fn stroke(&mut self, dt: f32, step: Vec2) {
        let px = self.frame.pixels;
        let p = (self.dot - self.head()) / px;
        let speed = self.tricks.velocity.length() / px;
        let able = self.free() && self.strike.is_none() && self.frame.pose.tap.is_none();
        let t = &mut self.tricks;
        // Cosine of the angle between where the hand goes and Mochi's head.
        let aim = t.velocity.normalize_or_zero().dot(-p.normalize_or_zero());
        if t.petting {
            let near = p.length() < 1.3 && p.y < 0.6 || p.length() < 2.1 && aim > 0.5;
            if !near || speed > GENTLE * 2.5 {
                // Look where the dot went.
                self.idle = 0.;
                t.petting = false;
            } else if t.still > 1.5 {
                t.petting = false;
            } else if p.length() < 0.8 && speed > 0.15 {
                t.stroked += dt;
                if t.stroked > 0.35 && t.now.is_none_or(|(act, _)| act == Act::Stretch) {
                    self.start(Act::Purr);
                }
            }
            return;
        }
        t.stroked = 0.;
        // Around the forehead, from just above the ears down to the eyes.
        let forehead = p.x.abs() < 1.05 && (-1.45..0.25).contains(&p.y);
        // From elsewhere the hand has to head straight for it.
        let near = forehead || p.length() < 1.9 && aim > 0.85;
        let begun = t.woo.0 > 0.;
        if !able || !near || speed > GENTLE || t.still > 0.12 || !begun && t.calm < 0.5 {
            t.woo = (0., 0., 0.);
            return;
        }
        let step = step / px;
        t.woo.0 += dt;
        t.woo.1 += step.length();
        t.woo.2 -= step.dot(p.normalize_or_zero());
        if t.woo.0 > STROKE.0 && t.woo.1 > STROKE.1 && t.woo.2 > STROKE.1 * 0.5 {
            t.petting = true;
            t.touch = true;
            t.woo = (0., 0., 0.);
        }
    }
    /// Curl up and tumble on the spot, another way every time.
    fn roll(&mut self) {
        let px = self.frame.pixels;
        let middle = self.frame.pose.project(Vec3::Y * BALL) * px;
        let from = self.frame.origin + middle;
        let [left, top, right, bottom] = self.area;
        let fit = |p: Vec2| {
            let round = Vec2::splat(ROUND * px);
            p.min(Vec2::new(right, bottom) - round)
                .max(Vec2::new(left, top) + round)
        };
        // Just clear of the dot, all the way round.
        let away = from - self.dot;
        let room = ROUND * px + self.radius;
        let clear = |way: Vec2| self.dot + way * away.length().max(room);
        let first = away.normalize_or(-Vec2::Y);
        let spot = [0., 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, PI]
            .map(|turn| clear(Vec2::from_angle(turn).rotate(first)))
            .into_iter()
            .find(|&p| fit(p) == p)
            .unwrap_or(fit(clear(first)));
        self.tricks.spot = spot - middle;
        // Eight ways in an order that never looks like a pattern of two.
        const WAYS: [f32; 8] = [0., 3., 6., 1., 4., 7., 2., 5.];
        self.frame.pose.tumble = WAYS[self.tricks.rolls as usize % 8] * PI * 0.25;
        self.tricks.rolls += 1;
        self.tricks.seen = self.dot;
        self.tricks.wheel = 0.;
        self.tricks.tired = Act::Roll.seconds() + RESPITE;
        self.start(Act::Roll);
    }
    /// Where Mochi must be for its front paws to hold the dot.
    fn under(&self) -> Vec2 {
        let pose = Pose {
            grab: Vec2::ZERO,
            ..self.frame.pose
        };
        self.dot - pose.project(Rig::new(pose).grip()) * self.frame.pixels
    }
    /// 1 with enough height to hang, 0 where Mochi has to stand on the floor.
    fn height(&self) -> f32 {
        let below = (self.area[3] - self.dot.y) / self.frame.pixels;
        let above = (self.dot.y - self.area[1]) / self.frame.pixels;
        smooth(BELOW.0, BELOW.1, below) * smooth(ABOVE.0, ABOVE.1, above)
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
        // A leap that ended in a grab.
        if self.strike.is_none()
            && let Some(j) = self.frame.pose.jump
        {
            let j = j + dt * POUNCE;
            self.frame.pose.jump = (j < 0.94).then_some(j);
        }
        let height = self.height();
        // Stay curled up until it is the right way up again.
        let spin = self.frame.pose.spin;
        let tumbling = f32::from((spin - (spin / TAU).round() * TAU).abs() > 0.7);
        let is = |act: Act, from: f32, to: f32| {
            let on = matches!(self.tricks.now, Some((a, t)) if a == act && t >= from && t < to);
            f32::from(on)
        };
        const END: f32 = f32::INFINITY;
        let goals = [
            is(Act::Stretch, 0., 1.05),
            is(Act::Roll, 0., 1.15).max(tumbling),
            is(Act::Dizzy, 0.5, UP),
            is(Act::Hang, 0., END) * height,
            is(Act::Dance, 0., 1.2),
            is(Act::Purr, 0., 1.7) + is(Act::Dance, 0., 1.2) + is(Act::Roll, 0., 1.15),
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
                (self.tricks.fall * (1. - u * u), pulse(0.12, 0.2, 0.44, t))
            }
            Some(Act::Roll) => (0., 0.6 * pulse(1.16, 1.25, 1.4, t)),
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
        let last = self.frame.origin;
        let px = self.frame.pixels;
        let (yaw, origin) = match act {
            Act::Roll => {
                // The dot has gone somewhere else, or came too close.
                let middle = self.frame.pose.project(Vec3::Y * BALL) * px;
                let near = (self.tricks.spot + middle).distance(self.dot) < 0.9 * px;
                if near || self.dot.distance(self.tricks.seen) > px {
                    self.tricks.now = None;
                    return false;
                }
                self.frame.pose.spin = TURNS * TAU * smooth(0.12, 1.22, t);
                let next = last + (self.tricks.spot - last) * (1. - (-12. * dt).exp());
                (self.frame.pose.yaw, next)
            }
            Act::Hang => {
                self.tricks.slip *= (-20. * dt).exp();
                // Find the place with the arms at rest, or their reach would
                // push the body further away every frame.
                self.frame.pose.grab = Vec2::ZERO;
                let hold = self.under() + self.tricks.slip;
                // Too low to hang: stand next to the dot instead.
                let walk = last + (self.stand(last) - last) * (1. - (-PURSUIT * dt).exp());
                let next = self.place(walk.lerp(hold, self.height()), true);
                // At the side of the screen it turns to hold the dot in front.
                let [left, _, right, _] = self.area;
                let need = |room: f32| ((1.1 - room / px) / 0.7).clamp(0., 1.);
                let side = need(right - self.dot.x) - need(self.dot.x - left);
                let sway = 0.2 * self.tricks.swinging.signum() * (1. - side.abs());
                (1.25 * side + sway, next)
            }
            _ => return false,
        };
        self.relax(dt);
        self.swerve = 0.;
        self.frame.origin = origin;
        let s = &mut self.frame.pose;
        s.yaw = wrap(s.yaw + wrap(yaw - s.yaw) * (1. - (-14. * dt).exp()));
        s.run = damp(s.run, 0., 12., dt);
        let pace = if act == Act::Hang {
            (origin.distance(last) / (dt.max(0.001) * 1.24 * px)).min(1.) * (1. - s.hang)
        } else {
            0.
        };
        s.walk = damp(s.walk, pace, 19., dt);
        s.phase = (s.phase + dt * 20. * s.walk) % TAU;
        if act == Act::Hang && s.hang > 0.3 {
            // Whatever keeps the body away, the arms make up for it.
            let miss = (self.under() - origin) / (px * self.frame.pose.hang);
            self.frame.pose.grab = miss.clamp_length_max(0.72);
        }
        self.idle = 0.;
        self.trail = self.frame.origin;
        true
    }
    /// A hand that may be about to stroke Mochi: wait and see.
    pub(super) fn wooed(&self) -> bool {
        self.tricks.woo.0 > 0.
    }
    pub(super) fn stays(&self) -> bool {
        self.tricks.petting || self.tricks.now.is_some_and(|(act, t)| act.stays(t))
    }
    /// The dot is off limits again as soon as Mochi has got out from under it.
    pub(super) fn withdraw(&mut self) {
        let needed = self.stays() || self.act() == Some(Act::Hang);
        if self.tricks.touch && !needed {
            let origin = self.frame.origin;
            let outline = self.outline(origin);
            if self.clear(&outline, origin, Vec2::ZERO, None).length() < 0.2 {
                self.tricks.touch = false;
            }
        }
    }
}
