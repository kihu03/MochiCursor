//! What Mochi does besides following: when each trick starts, how it plays and
//! whether the dot may touch the cat meanwhile.
use super::*;

/// Mochi lets itself be stroked by a hand slower than this, in units per second.
const GENTLE: f32 = 2.4;
/// Seconds and distance of slow movement at its forehead that make a stroke.
const STROKE: (f32, f32) = (0.15, 0.3);
/// A press with the dot within so many units of Mochi, held this long, picks it up once it
/// is dragged this far at 100% scaling. Dragging earlier is ordinary work.
const REACH: f32 = 1.9;
const HOLD: f32 = 0.3;
const DRAG: f32 = 8.;
/// How fast turns of the wheel are forgotten, so that none pile up.
const FORGET: f32 = 3.;
/// Speed at 100% scaling and number of reversals that count as shaking.
const SHAKE: f32 = 800.;
const REVERSALS: usize = 5;
/// Room the ball needs around its middle.
const ROUND: f32 = 1.16;
const FALL: f32 = 0.35;
/// Room Mochi needs around the dot to hang at all, and to hang fully.
const BELOW: (f32, f32) = (1.5, 2.3);
const ABOVE: (f32, f32) = (0.05, 0.35);
const BESIDE: (f32, f32) = (0.6, 0.95);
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
    fall: f32,
    /// How far Mochi still is from hanging right under the dot.
    slip: Vec2,
    swinging: f32,
    rests: u32,
    rested: bool,
    /// Shaken while hanging: the head spins once it is back on the floor.
    dazed: bool,
}
impl Tricks {
    pub fn release(&mut self) {
        self.held = None;
        self.petting = false;
    }
    /// Whether the button that is down was pressed on Mochi.
    pub fn grip(&self) -> Option<bool> {
        self.held.as_ref().map(|press| press.grab)
    }
    pub fn still(&mut self) {
        self.still = 0.;
    }
    /// The hand has moved a moment ago.
    pub fn lately(&self) -> bool {
        self.still < 2.5
    }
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
            || self.roaming()
    }
    /// Sounds started since the last call.
    pub fn sounds(&mut self) -> Vec<Sound> {
        let mut sounds = std::mem::take(&mut self.tricks.sounds);
        if self.frame.pose.pet == Pet::Corgi {
            for sound in &mut sounds {
                *sound = match *sound {
                    Sound::Meow => Sound::Bark,
                    Sound::Purr => Sound::Pant,
                    other => other,
                };
            }
        }
        sounds
    }
    /// Whether the primary button is down. Holding, then dragging picks Mochi up.
    pub fn hold(&mut self, down: bool) {
        if !down {
            let press = self.tricks.held.take();
            // Pressed and let go again: only a poke.
            if self.roam.on
                && press.is_some_and(|press| press.grab)
                && self.act() != Some(Act::Hang)
                && self.free()
            {
                self.start(if self.frame.pose.sleep > 0.5 {
                    Act::Startle
                } else {
                    Act::Meow
                });
            }
        } else if self.tricks.held.is_none() {
            let near = if self.roam.on {
                self.over(self.hand)
            } else {
                self.frame.origin.distance(self.dot) < REACH * self.frame.pixels + self.radius
            };
            self.tricks.held = Some(Press {
                from: self.hand,
                since: 0.,
                grab: near,
            });
        }
    }
    /// Turn of the wheel in notches, positive away from the hand.
    pub fn wheel(&mut self, notches: f32) {
        if self.minds() {
            self.tricks.notches += notches;
        }
    }
    pub fn meow(&mut self) {
        if self.minds()
            && self.free()
            && !matches!(self.tricks.now, Some((Act::Meow, t)) if t < 0.5)
        {
            self.start(Act::Meow);
        }
    }
    pub fn purr(&mut self) {
        if self.minds() && self.free() {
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
    /// What the hand does is meant for Mochi: always, unless it goes its own way.
    fn minds(&self) -> bool {
        !self.roam.on || self.over(self.hand)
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
            let near = !self.roam.on || self.middle().distance(self.hand) < 2.5 * px;
            if self.act() == Some(Act::Hang) {
                self.tricks.dazed = self.roam.on;
            } else if near && self.free() && self.strike.is_none() {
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
        // Turning on during a somersault earns one more, not one per notch.
        t.wheel = (t.wheel * (-FORGET * dt).exp() + fresh).clamp(-1., 1.);
        if ready && t.wheel.abs() > 0.8 {
            self.roll();
        }
        if let Some(press) = &mut self.tricks.held {
            let dragged = press.from.distance(self.hand) > DRAG * scale;
            press.grab &= self.roam.on || !dragged || press.since >= HOLD;
            press.since += dt;
            let grabbed = press.grab && dragged;
            // A leap is finished first, up to where the paws come down.
            let landed = self.strike.is_none() || self.frame.pose.jump > Some(0.56);
            let stirred = matches!(self.act(), Some(Act::Startle | Act::Dizzy));
            let able =
                (self.free() || self.roam.on && stirred) && landed || self.act() == Some(Act::Drop);
            if grabbed && able {
                self.stop_tap();
                self.strike = None;
                self.start(Act::Hang);
                if self.roam.on {
                    self.attend(self.hand);
                }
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
            if self.roam.on {
                self.settle();
            }
        } else if self.act().is_none() && std::mem::take(&mut self.tricks.dazed) {
            self.tricks.touch = true;
            self.start(Act::Dizzy);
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
        let p = (self.hand - self.head()) / px;
        // A hand is no slower because Mochi is tiny.
        let speed = self.tricks.velocity.length() / px.max(36. * self.radius / 14.);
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
    /// Curl up and tumble on the spot, head first the way Mochi is facing.
    fn roll(&mut self) {
        self.tricks.wheel = 0.;
        self.start(Act::Roll);
    }
    /// How fast the dot goes that Mochi follows.
    fn going(&self) -> Vec2 {
        if self.roam.on {
            Vec2::ZERO
        } else {
            self.tricks.velocity
        }
    }
    /// The nearest place next to the dot with room for the ball.
    fn clearing(&self) -> Vec2 {
        let px = self.frame.pixels;
        let middle = self.frame.pose.project(Vec3::Y * BALL) * px;
        let from = self.frame.origin + middle;
        let [left, top, right, bottom] = self.area;
        let fit = |p: Vec2| {
            let round = Vec2::splat(ROUND * px);
            p.min(Vec2::new(right, bottom) - round)
                .max(Vec2::new(left, top) + round)
        };
        // Right next to the dot, clear of it all the way round.
        let away = from - self.dot;
        let room = ROUND * px + self.radius;
        let clear = |way: Vec2| self.dot + way * room;
        let mut first = away.normalize_or(-Vec2::Y);
        // Rather than being pushed along in front of the dot, get behind it.
        let going = self.going();
        if going.length() > 2.4 * px && first.dot(going.normalize()) > 0. {
            let side = if going.perp_dot(first) < 0. { -1. } else { 1. };
            first = Vec2::from_angle(side).rotate(first);
        }
        let spot = [0., 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, PI]
            .map(|turn| clear(Vec2::from_angle(turn).rotate(first)))
            .into_iter()
            .find(|&p| fit(p) == p)
            .unwrap_or(fit(clear(first)));
        spot - middle
    }
    /// Where Mochi must be for the dot to hold its scruff. The dot keeps its
    /// size whatever Mochi's is, and stays just clear of the fur.
    fn under(&self) -> Vec2 {
        let f = self.frame;
        let rig = Rig::new(f.pose);
        let scruff = f.project(rig.scruff());
        let up = (scruff - f.project(rig.head.center)).normalize_or(-Vec2::Y);
        self.dot - up * 0.5 * self.radius - scruff + f.origin
    }
    /// 1 with enough room to hang, 0 where Mochi has to stand next to the dot.
    fn room(&self) -> f32 {
        let [left, top, right, bottom] = self.area;
        let px = self.frame.pixels;
        let side = (self.dot.x - left).min(right - self.dot.x) / px;
        let below = if self.frame.pose.pet == Pet::Corgi {
            3.45
        } else {
            BELOW.1
        };
        smooth(BELOW.0, below, (bottom - self.dot.y) / px)
            * smooth(ABOVE.0, ABOVE.1, (self.dot.y - top) / px)
            * smooth(BESIDE.0, BESIDE.1, side)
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
        let room = self.room();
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
            is(Act::Roll, 0., 0.74).max(tumbling),
            is(Act::Dizzy, 0.5, UP),
            is(Act::Hang, 0., END) * room,
            is(Act::Dance, 0., 1.2),
            is(Act::Purr, 0., 1.7) + is(Act::Dance, 0., 1.2) + is(Act::Roll, 0., 0.74),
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
            Some(Act::Roll) => (0., 0.6 * pulse(0.76, 0.84, 0.98, t)),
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
                self.frame.pose.spin = TAU * smooth(0.1, 0.78, t);
                // It goes on following the dot, as fast as on its feet.
                let way = self.clearing() - last;
                let next = last + way * (1. - (-PURSUIT * dt).exp());
                let next = self.place(self.around(last, next, dt), self.tricks.touch);
                let going = self.going();
                let yaw = if going.length() > 2.4 * px {
                    going.x.atan2(going.y)
                } else {
                    self.frame.pose.yaw
                };
                (yaw, next)
            }
            Act::Hang if self.frame.pose.pet == Pet::Corgi => (
                0.2 * self.tricks.swinging.signum(),
                last + self.tricks.velocity * dt,
            ),
            Act::Hang => {
                self.tricks.slip *= (-20. * dt).exp();
                let hold = self.under() + self.tricks.slip;
                // No room to hang: stand next to the dot instead.
                let walk = last + (self.stand(last) - last) * (1. - (-PURSUIT * dt).exp());
                let next = self.place(walk.lerp(hold, self.room()), true);
                (0.2 * self.tricks.swinging.signum(), next)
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
        if act == Act::Roll {
            // Clear of the dot in the new pose as well.
            self.frame.origin = self.place(origin, self.tricks.touch);
        } else if s.pet == Pet::Corgi {
            // Swing around the dot on pickup. At an edge, step to its free side
            // before the screen can push the hanging body up through the dot.
            self.lead = Vec2::ZERO;
            let hold = self.under();
            let side = if self.dot.x < (self.area[0] + self.area[2]) * 0.5 {
                1.
            } else {
                -1.
            };
            let beside = self.dot + Vec2::new(side * 1.3, CHEST) * px;
            let goal = beside.lerp(hold, self.room());
            let next = self.circle(hold + self.tricks.slip, goal, dt);
            self.frame.origin = if next.distance(hold) < 0.01 && self.place(hold, true) == hold {
                hold
            } else {
                self.place(next, false)
            };
            self.tricks.slip = self.frame.origin - hold;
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
