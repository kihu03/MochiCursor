//! Platform-independent motion and poses for Mochi.
pub use glam::{Vec2, Vec3};
mod outline;
mod rig;
mod roam;
mod settings;
mod sound;
mod trick;
use glam::{Mat2, vec3};
use outline::Outline;
use rig::{BALL, foot, lead, pulse, rear, smooth, stride};
pub use rig::{Mark, Part, Rig, Sign};
use roam::Roam;
pub use settings::{Coat, Pet, Settings, Size};
pub use sound::Sound;
use std::f32::consts::{PI, TAU};
pub use trick::Act;
use trick::Tricks;

pub const DEFAULT_SCALE: f32 = 48.0;
/// The outline of Mochi around the middle of its paws, in its own units: half
/// width, then the height of the middle and how far it goes down and up from
/// there. The dot always rests on this edge.
const REACH: f32 = 1.2;
const CHEST: f32 = 0.3;
const TOE: f32 = 0.85;
const EARS: f32 = 1.6;
/// Half width and height Mochi needs on the screen.
const BODY: Vec2 = Vec2::new(0.9, 1.75);
/// Mochi turns towards where it has actually gone over this many units.
const LEASH: f32 = 0.2;
/// How fast it may swing around the dot to its other side, in radians per second.
const SWING: f32 = 16.;
/// A click with the dot already this close to its place is answered by a tap.
const NEAR_BY: f32 = 0.5;
const TAP: f32 = 0.5;
/// How quickly the distance to the dot shrinks, per second.
const PURSUIT: f32 = 16.;
/// The screen shows Mochi this much later than the pointer, in seconds.
const LATENCY: f32 = 0.03;
/// How quickly a new speed of the hand is believed, per second.
const SURE: f32 = 30.;
/// A pounce plays this much faster than it was drawn, to keep up with clicks.
const POUNCE: f32 = 1.8;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub pet: Pet,
    pub yaw: f32,
    pub walk: f32,
    pub loaf: f32,
    pub sleep: f32,
    pub time: f32,
    pub phase: f32,
    pub jump: Option<f32>,
    /// Seconds into a tap with one front paw, and where that paw goes.
    pub tap: Option<f32>,
    pub aim: Vec3,
    /// Side of the tapping paw, 1 or -1, kept for the whole tap.
    pub paw: f32,
    /// From a trot at 0 to a bounding run at 1.
    pub run: f32,
    pub tilt: f32,
    pub ear: f32,
    pub blink: f32,
    pub lean: f32,
    pub head_yaw: f32,
    pub pitch: f32,
    pub look: f32,
    pub gaze: f32,
    /// How far each trick has taken over, from 0 to 1.
    pub stretch: f32,
    pub curl: f32,
    pub flop: f32,
    pub hang: f32,
    pub dance: f32,
    pub happy: f32,
    pub swirl: f32,
    pub puff: f32,
    pub love: f32,
    pub thud: f32,
    /// Mouth opening: about 1 for a meow, more for a yawn.
    pub mouth: f32,
    /// Height above the floor, in Mochi's units.
    pub hop: f32,
    /// Angles of the tumbling ball, the hanging body and a stagger.
    pub spin: f32,
    pub swing: f32,
    pub sway: f32,
    /// Seconds since Mochi started to purr, meow or dance.
    pub beat: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub origin: Vec2,
    pub pixels: f32,
    pub pose: Pose,
}

struct Strike {
    start: Vec2,
    end: Vec2,
    takeoff: Vec2,
    yaw: f32,
    turn: f32,
    elapsed: f32,
    prep: f32,
    pixels: f32,
    aim: Vec2,
    drift: Vec2,
}

pub struct Cat {
    strike: Option<Strike>,
    frame: Frame,
    /// What Mochi follows: the hand, unless it goes its own way.
    dot: Vec2,
    hand: Vec2,
    felt: Vec2,
    /// Left, top, right and bottom of the usable screen around the dot.
    /// Where Mochi may be, on its way to the limits of the screen it is on.
    area: [f32; 4],
    screen: [f32; 4],
    /// Radius of the drawn dot in display pixels, and where the hand is taking it.
    radius: f32,
    lead: Vec2,
    seen: Vec2,
    /// A point dragged behind Mochi on a short leash; it shows the way it goes.
    trail: Vec2,
    /// Angle Mochi still has to circle to get out of the hand's way.
    swerve: f32,
    /// Seconds since it was last held in place, to set off gently.
    free_for: f32,
    /// Another click came while Mochi was tapping.
    again: bool,
    idle: f32,
    speed: f32,
    turn: f32,
    tricks: Tricks,
    roam: Roam,
}
fn wrap(angle: f32) -> f32 {
    angle.sin().atan2(angle.cos())
}
fn damp(x: f32, goal: f32, k: f32, dt: f32) -> f32 {
    goal + (x - goal) * (-k * dt).exp()
}
impl Cat {
    pub fn new(point: Vec2) -> Self {
        let origin = point - Vec2::Y * (TOE - CHEST) * DEFAULT_SCALE;
        Self {
            strike: None,
            frame: Frame {
                origin,
                pixels: DEFAULT_SCALE,
                pose: Pose {
                    yaw: -0.48,
                    ..Pose::default()
                },
            },
            dot: point,
            hand: point,
            felt: point,
            area: [f32::MIN, f32::MIN, f32::MAX, f32::MAX],
            screen: [f32::MIN, f32::MIN, f32::MAX, f32::MAX],
            radius: 14.,
            lead: Vec2::ZERO,
            seen: point,
            trail: origin,
            swerve: 0.,
            free_for: 1.,
            again: false,
            idle: 0.,
            speed: 0.,
            turn: 0.,
            tricks: Tricks::default(),
            roam: Roam::default(),
        }
    }
    pub fn set_pet(&mut self, pet: Pet) {
        self.frame.pose.pet = pet;
    }
    pub fn frame(&self) -> Frame {
        let mut f = self.frame;
        if let Some(p) = &self.strike {
            f.pixels = p.pixels;
        }
        f
    }
    /// Set world-unit size and dot radius in display pixels, and the screen
    /// Mochi must stay inside.
    pub fn layout(&mut self, pixels: f32, radius: f32, area: [f32; 4]) {
        self.frame.pixels = pixels;
        self.radius = radius;
        if self.area[0] == f32::MIN {
            self.area = area;
        }
        self.screen = area;
    }
    pub fn point(&mut self, point: Vec2) {
        if self.roam.on {
            if point != self.hand {
                self.visited(point);
            }
            return;
        }
        self.hand = point;
        if point == self.dot {
            return;
        }
        let step = point - self.dot;
        self.dot = point;
        if self.welcome() {
            // Being stroked: stay, lie down if it likes, but do not fall asleep.
            self.idle = self.idle.min(5.);
            self.swerve = 0.;
            return;
        }
        self.idle = 0.;
        if self.stays() || !self.free() {
            return;
        }
        // When the hand comes straight at Mochi, it circles around to end up
        // behind the dot again instead of being pushed along in front of it.
        let away = self.middle() - point;
        let reach = away.length();
        if self.strike.is_none() && reach > 0. && reach < 2.2 * self.frame.pixels {
            let toward = step.dot(away) / (reach * self.frame.pixels);
            if toward > 0. {
                // Once it has picked a side it sticks to it.
                let side = if self.swerve != 0. {
                    self.swerve.signum()
                } else if step.perp_dot(away) < 0. {
                    -1.
                } else {
                    1.
                };
                self.swerve = side * (self.swerve.abs() + toward * 1.3).min(1.);
            }
        }
    }
    fn middle(&self) -> Vec2 {
        self.frame.project(Vec3::Y * 0.6)
    }
    fn outline(&self, origin: Vec2) -> Outline {
        let frame = Frame {
            origin,
            ..self.frame()
        };
        // The scruff can touch the glow around the dot.
        let held = frame.pose.pet == Pet::Corgi && self.act() == Some(Act::Hang);
        Outline::new(frame, if held { 0.5 * self.radius } else { self.radius })
    }
    /// How far an `outline` drawn at `origin` and already `moved` must go to
    /// cover neither the dot nor the short way the hand is about to take it,
    /// straight away from the dot or only along `way`.
    fn clear(&self, outline: &Outline, origin: Vec2, mut moved: Vec2, way: Option<Vec2>) -> Vec2 {
        let middle = origin + self.middle() - self.frame.origin;
        for _ in 0..3 {
            let before = moved;
            for ahead in [0., 0.5, 1.] {
                let dot = self.dot + self.lead * ahead;
                let way = way.unwrap_or((middle + moved - dot).normalize_or(-Vec2::Y));
                moved += way * outline.escape(dot - moved, way);
            }
            if moved == before {
                break;
            }
        }
        moved
    }
    /// Where to `put` the pet. It keeps clear of the dot as far as that is
    /// `real`.
    fn place(&self, origin: Vec2, touch: bool) -> Vec2 {
        let real = if touch { 0. } else { self.real() };
        if real == 0. || real == 1. {
            return self.put(origin, real == 0.);
        }
        self.put(origin, true).lerp(self.put(origin, false), real)
    }
    /// The nearest place to `origin` where the present pose is completely on
    /// the screen and off the dot, unless they may `touch`. The dot wins if
    /// there is no such place.
    fn put(&self, origin: Vec2, touch: bool) -> Vec2 {
        let outline = self.outline(origin);
        let [left, top, right, bottom] = self.area;
        let fit = |moved: Vec2| {
            (moved.min(Vec2::new(right, bottom) - outline.high))
                .max(Vec2::new(left, top) - outline.low)
        };
        if touch {
            return origin + fit(Vec2::ZERO);
        }
        let straight = self.clear(&outline, origin, fit(Vec2::ZERO), None);
        let held = fit(straight);
        if held == straight {
            return origin + straight;
        }
        // Squeezed between the dot and an edge: slide along the edge instead.
        [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y]
            .map(|way| self.clear(&outline, origin, held, Some(way)))
            .into_iter()
            .filter(|&moved| fit(moved) == moved)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .map_or(origin + straight, |moved| origin + moved)
    }
    /// Go from `last` to `next`, but around the dot rather than through it.
    fn around(&self, last: Vec2, next: Vec2, dt: f32) -> Vec2 {
        if self.tricks.touch {
            return next;
        }
        self.circle(last, next, dt)
    }
    /// How far to the side of the dot the pet stands, in its units.
    fn berth(&self) -> f32 {
        match self.frame.pose.pet {
            Pet::Cat => REACH,
            Pet::Corgi => 1.27,
        }
    }
    fn circle(&self, last: Vec2, next: Vec2, dt: f32) -> Vec2 {
        let center = self.dot - (self.middle() - self.frame.origin);
        let (a, b) = (last - center, next - center);
        let turn = a.perp_dot(b).atan2(a.dot(b));
        let most = SWING * dt;
        if turn.abs() <= most || a.length() > 2.6 * self.frame().pixels {
            return next;
        }
        center + Vec2::from_angle(most * turn.signum()).rotate(a.normalize()) * b.length()
    }
    /// Where Mochi stands when coming from `from`: the nearest place that puts
    /// the dot on the edge of its outline. Running up, the dot is above its
    /// ears; running down, at its paws. It depends on position only, never on
    /// the heading, so turning cannot move the goal and make Mochi flip back
    /// and forth.
    fn stand(&self, from: Vec2) -> Vec2 {
        // A little slack lets the dot wander without dragging Mochi along.
        const NEAR: f32 = 0.88;
        let px = self.frame.pixels;
        let reach = self.berth();
        let [left, top, right, bottom] = self.area;
        let inside_x = |x: f32| x.min(right - BODY.x * px).max(left + BODY.x * px);
        // Scale the outline to a unit circle; its lower part is flatter.
        let tall = |y: f32| if y > 0. { EARS } else { TOE };
        let round = |p: Vec2| {
            let d = (p - self.dot) / px;
            let y = d.y - CHEST;
            Vec2::new(d.x / reach, y / tall(y))
        };
        let u = round(from);
        let r = u.length();
        let u = if r < 0.001 {
            Vec2::new(NEAR, 0.)
        } else {
            u * (r.clamp(NEAR, 1.) / r)
        };
        let goal = self.dot + Vec2::new(u.x * reach, u.y * tall(u.y) + CHEST) * px;
        let mut at = Vec2::new(inside_x(goal.x), goal.y.min(bottom).max(top + BODY.y * px));
        // Held back by the edge of the screen, step sideways off the dot.
        let v = round(at);
        if v.length() < NEAR - 0.001 {
            let side = if v.x < 0. { -1. } else { 1. };
            let x = side * (NEAR * NEAR - v.y * v.y).sqrt() * reach * px;
            at.x = inside_x(self.dot.x + x);
        }
        at
    }
    /// Pin the click for one leap. Subsequent motion only changes where pursuit resumes.
    pub fn click(&mut self, point: Vec2) {
        let asleep = self.frame.pose.sleep > 0.5;
        self.point(point);
        if self.roam.on && !self.hunts(point) {
            return;
        }
        if self.strike.is_some() || !self.free() {
            return;
        }
        if asleep {
            self.start(Act::Startle);
            return;
        }
        if self.tricks.petting {
            self.start(Act::Purr);
            return;
        }
        if self.act() != Some(Act::Meow) {
            self.tricks.now = None;
        }
        self.swerve = 0.;
        if self.frame.pose.tap.is_some() {
            self.again = true;
            return;
        }
        let there = self.stand(self.frame.origin).distance(self.frame.origin);
        if there < NEAR_BY * self.frame.pixels {
            self.start_tap();
            self.idle = 0.;
            return;
        }
        let start = self.frame.origin;
        let pixels = self.frame.pixels;
        let delta = point - start;
        // Invert projection on the floor. The overhead view on a rearward
        // leap has a varying elevation, hence the short bisection.
        let mut yaw = delta.x.atan2(delta.y / 0.315_f32.sin());
        if delta.y < 0. {
            let (mut low, mut high) = (PI * 0.5, PI);
            for _ in 0..16 {
                let mid = (low + high) * 0.5;
                let e = Pose {
                    yaw: mid,
                    jump: Some(0.5),
                    ..Pose::default()
                }
                .elevation();
                if delta.x.abs() * mid.cos() * e.sin() > delta.y * mid.sin() {
                    low = mid
                } else {
                    high = mid
                }
            }
            yaw = delta.x.signum() * (low + high) * 0.5;
        }
        let hit = Pose {
            pet: self.frame.pose.pet,
            yaw,
            jump: Some(0.5),
            ..Pose::default()
        };
        let v = hit.project(Vec3::Z);
        // The paws come down just short of the dot.
        let end = point - hit.project(foot(yaw, true)) * pixels;
        let landed = Outline::new(
            Frame {
                origin: end,
                pixels,
                pose: hit,
            },
            self.radius,
        );
        let back = -v.normalize();
        let end = end + back * landed.escape(point, back);
        let travel = ((end - start).dot(v) / v.length_squared()).clamp(0.17 * pixels, 2.5 * pixels);
        let takeoff = end - v * travel;
        let run = ((delta.length() / pixels - 4.4) / 8.).clamp(0., 0.68);
        let from = self.frame.pose.yaw;
        let turn = wrap(yaw - from);
        self.strike = Some(Strike {
            start,
            end,
            takeoff,
            yaw: from,
            turn,
            elapsed: 0.,
            prep: run + 0.105 * smooth(0.92, 2.92, turn.abs()),
            pixels,
            aim: point,
            drift: Vec2::ZERO,
        });
        self.idle = 0.;
    }
    fn pounce(&mut self, dt: f32) {
        let home = self.stand(self.frame.origin);
        let p = self.strike.as_mut().unwrap();
        p.elapsed += dt * POUNCE;
        // The whole leap slides along when the hand moves on after clicking.
        let j = (p.elapsed - p.prep).max(0.);
        // Once the front paws are down they stay where they are.
        if j < 0.5 {
            let slide = self.dot - p.aim;
            p.drift += (slide - p.drift) * (1. - (-PURSUIT * dt).exp());
        }
        let left = home.distance(p.end + p.drift);
        let f = &mut self.frame;
        let s = &mut f.pose;
        s.jump = Some(j);
        s.yaw = wrap(p.yaw + p.turn * smooth(0., (p.prep + 0.186).min(0.32), p.elapsed));
        let launch = p
            .start
            .lerp(p.takeoff, smooth(0., p.prep + 0.181, p.elapsed));
        let flight = ((j - 0.181) / 0.311).clamp(0., 1.);
        let travel = 0.36 * flight + 0.64 * smooth(0., 1., flight);
        f.origin = (launch.lerp(p.end, travel) + p.drift).lerp(home, smooth(0.56, 0.88, j));
        s.walk = damp(
            s.walk,
            // Walk up the rest of the way if the dot has gone on.
            if p.elapsed < p.prep - 0.08 || j > 0.62 && left > 0.4 * p.pixels {
                1.
            } else {
                0.
            },
            19.,
            dt,
        );
        s.phase = (s.phase + dt * s.walk * 20.) % TAU;
        s.blink = 0.;
        let done = j >= 0.94;
        self.relax(dt);
        if done {
            self.strike = None;
            self.frame.pose.jump = None;
        }
    }
    /// Let go of everything that belongs to resting and looking around.
    fn relax(&mut self, dt: f32) {
        let s = &mut self.frame.pose;
        for ch in [
            &mut s.sleep,
            &mut s.loaf,
            &mut s.look,
            &mut s.gaze,
            &mut s.lean,
            &mut s.head_yaw,
            &mut s.pitch,
            &mut s.tilt,
        ] {
            *ch *= (-22. * dt).exp();
        }
        self.turn = 0.;
        self.speed = 0.;
    }

    fn facing(&self) -> f32 {
        let d = (self.dot - self.frame.origin) / self.frame.pixels;
        d.x.atan2(d.y + 0.8)
    }
    fn start_tap(&mut self) {
        self.frame.pose.tap = Some(0.);
        self.frame.pose.paw = lead(self.facing());
    }
    /// Forget the tap, and the one that was to follow.
    fn stop_tap(&mut self) {
        self.frame.pose.tap = None;
        self.again = false;
    }
    /// Which way to face to tap the dot, and where to put the paw for it.
    fn reach(&mut self) -> f32 {
        let px = self.frame.pixels;
        let d = (self.dot - self.frame.origin) / px;
        let facing = self.facing();
        let paw = self.frame.pose.paw;
        // Aim for the final view of the tap, not for the way there.
        let view = Pose {
            yaw: facing,
            tap: Some(0.2),
            paw,
            ..Pose::default()
        };
        // Seen from behind, the paw comes up beside the ear.
        let back = rear(facing);
        let start = vec3(
            (0.17 + 0.3 * back) * paw,
            0.14 + 0.6 * back,
            0.95 - 0.1 * back,
        );
        let at = view.project(start);
        // Half a paw short of the dot's own clearance.
        let gap = d - at;
        let gap = gap - gap.normalize_or_zero() * (self.radius / px + 0.21);
        // The smallest natural change of the paw that closes the gap.
        let m = view.view();
        let (jx, jy) = (m.row(0), -m.row(1));
        let ease = vec3(0.12, 0.35, 1.);
        let k = Mat2::from_cols_array(&[
            jx.dot(ease * jx) + 0.02,
            jx.dot(ease * jy),
            jx.dot(ease * jy),
            jy.dot(ease * jy) + 0.02,
        ])
        .inverse()
            * gap;
        self.frame.pose.aim = (start + ease * (jx * k.x + jy * k.y))
            .clamp(vec3(-0.66, 0.13, 0.7), vec3(0.66, 1.05, 1.55));
        facing
    }

    pub fn advance(&mut self, dt: f32) {
        let dt = dt.clamp(0., 0.1);
        if self.roam.on {
            self.wander(dt);
        }
        let step = self.dot - self.seen;
        let stroke = self.hand - self.felt;
        if dt > 0. {
            self.felt = self.hand;
            let ahead = (step / dt * LATENCY).clamp_length_max(1.2 * self.frame.pixels);
            // Trust a sudden move little by little, a stop at once.
            self.lead = if step == Vec2::ZERO {
                step
            } else {
                self.lead + (ahead - self.lead) * (1. - (-SURE * dt).exp())
            };
            self.seen = self.dot;
        }
        self.frame.pose.time = (self.frame.pose.time + dt) % 3600.;
        // Slide the limits over to a new screen, so they never shove Mochi.
        for (side, to) in self.area.iter_mut().zip(self.screen) {
            *side = damp(*side, to, 12., dt);
            if (*side - to).abs() < 0.5 {
                *side = to;
            }
        }
        self.sense(dt, stroke);
        self.play(dt);
        if self.carry(dt) {
            // A somersault never stopped following, so it needs no new start.
            if self.act() != Some(Act::Roll) {
                self.free_for = 0.;
            }
            return;
        }
        // Roll on to the nearest upright position.
        let s = &mut self.frame.pose;
        let up = (s.spin / TAU).round() * TAU;
        s.spin = damp(s.spin, up, 16., dt);
        if (s.spin - up).abs() < 0.02 {
            s.spin = 0.;
        }
        let touch = self.tricks.touch;
        if self.strike.is_some() {
            let last = self.frame.origin;
            self.pounce(dt);
            let next = self.around(last, self.place(self.frame.origin, touch), dt);
            self.frame.origin = self.place(next, touch);
            self.withdraw();
            self.trail = self.frame.origin;
            return;
        }
        let tapping = self.frame.pose.tap.map(|t| {
            let t = t + dt;
            if t < TAP {
                self.frame.pose.tap = Some(t);
            } else if std::mem::take(&mut self.again) {
                self.start_tap();
            } else {
                self.frame.pose.tap = None;
            }
            self.reach()
        });
        // Once settled, only a dot that would be covered moves Mochi, so
        // breathing and tail wags do not make it creep.
        let stays = self.stays();
        self.free_for = if stays { 0. } else { self.free_for + dt };
        let last = self.frame.origin;
        // An old plan to dodge means nothing after standing still.
        if self.wooed() || stays {
            self.swerve = 0.;
        }
        if self.swerve != 0. {
            let part = self.swerve * (1. - (-22. * dt).exp());
            self.swerve -= part;
            if self.swerve.abs() < 0.01 || step == Vec2::ZERO {
                self.swerve = 0.;
            }
            let away = self.middle() - self.dot;
            self.frame.origin += Vec2::from_angle(part).rotate(away) - away;
        }
        let goal = if self.idle > 0.4 || stays || self.wooed() {
            self.frame.origin
        } else {
            self.stand(self.frame.origin)
        };
        let target = self.place(goal, touch && stays);
        if self.act() == Some(Act::Stretch) {
            // Too far to reach from here: no time for a stretch.
            if target.distance(self.frame.origin) > NEAR_BY * self.frame.pixels {
                self.tricks.now = None;
            }
        }
        // Slow drags never get far ahead of Mochi, so the way it has really
        // gone counts as well as the way it still has to go.
        if self.idle > 0.4 || stays || self.wooed() {
            self.trail = last;
        }
        let gone = last - self.trail;
        let leash = LEASH * self.frame.pixels;
        if gone.length() > leash {
            self.trail = last - gone.normalize() * leash;
        }
        let resting = step == Vec2::ZERO;
        let watched = self.watched();
        let f = &mut self.frame;
        let v = target - f.origin;
        let distance = v.length();
        let px = f.pixels;
        self.idle = if resting && distance < 0.25 * px {
            self.idle + dt
        } else {
            0.
        };
        // These are done standing up.
        if stays && !self.tricks.petting {
            // The dot may be gone by the time it ends, so look again then.
            self.idle = 0.;
        } else if matches!(self.tricks.now, Some((Act::Stretch | Act::Dance, _))) {
            self.idle = self.idle.min(0.5);
        }
        f.pose.loaf = damp(
            f.pose.loaf,
            if self.idle > 2.6 { 1. } else { 0. },
            if self.idle > 2.6 { 4.1 } else { 10. },
            dt,
        );
        f.pose.sleep = damp(
            f.pose.sleep,
            if self.idle > 6.15 { 1. } else { 0. },
            if self.idle > 6.15 { 2.45 } else { 11. },
            dt,
        );
        let pursuit = if f.pose.pet == Pet::Corgi {
            17.5
        } else {
            PURSUIT
        };
        let rate = pursuit * smooth(-0.06, 0.22, self.free_for);
        self.speed = distance * rate;
        if distance > 0.05 || tapping.is_some() {
            f.origin += v * (1. - (-rate * dt).exp());
            // Short corrections are a shuffle of the paws, not a change of heading.
            let heading = if distance > 0.3 * px {
                Some(v)
            } else {
                (gone.length() >= leash * 0.999).then_some(gone)
            };
            let facing = match tapping {
                Some(yaw) if distance < NEAR_BY * px => Some(yaw),
                _ => heading.map(|v| v.x.atan2(v.y)),
            };
            let diff = facing.map_or(0., |yaw| {
                let d = wrap(yaw - f.pose.yaw);
                // The way it has gone is only a rough guide while it slows down.
                let slack = if distance <= 0.3 * px { 0.35 } else { 0.06 };
                if tapping.is_none() && d.abs() < slack {
                    return 0.;
                }
                // Almost straight behind, keep turning the way it already turns.
                if d.abs() > 2.2 && d * self.turn < 0. {
                    d - TAU * d.signum()
                } else {
                    d
                }
            });
            self.turn = damp(self.turn, (diff * 20.).clamp(-16., 16.), 40., dt);
            f.pose.yaw = wrap(f.pose.yaw + (self.turn * dt).clamp(diff.min(0.), diff.max(0.)));
        } else {
            f.origin = target;
            self.turn = 0.;
        }
        let s = &mut f.pose;
        let pace = if resting && distance < 0.06 * px {
            0.
        } else {
            self.speed / (1.24 * px)
        };
        // The paw is busy: only shuffle a little to make room for it.
        let most = if tapping.is_some() && distance < NEAR_BY * px {
            0.15
        } else {
            1.
        };
        // Shuffling round to lie down.
        let home = if self.dot.x < f.origin.x { -0.31 } else { 0.31 };
        let round = if self.idle > 2.4 {
            wrap(home - s.yaw)
        } else {
            0.
        };
        let pace = pace.max((round.abs() * 1.5 - 0.1).clamp(0., 0.45));
        s.walk = damp(s.walk, pace.min(most), 13., dt);
        let speed = self.speed / px;
        s.run = damp(s.run, smooth(2., 11., speed), 12., dt);
        // As many steps as it takes for the feet to keep up with the floor.
        let steps = (speed * PI * 0.5 / stride(s.run)).clamp(8., 32.);
        s.phase = (s.phase + dt * steps * (s.walk * 2.8).min(1.)) % TAU;
        s.lean = damp(s.lean, (self.turn * 0.15).clamp(-1., 1.), 7., dt);
        let t = s.time;
        let point = watched.unwrap_or(self.dot) - f.origin;
        s.yaw = wrap(s.yaw + round * (1. - (-3.6 * dt).exp()));
        let glance =
            (t * 1.75).sin() * pulse(1.1, 1.8, 2.7, self.idle) + pulse(3.6, 4.05, 4.84, self.idle);
        let err = wrap(point.x.atan2(point.y + px * 0.8) - s.yaw);
        let interest = if watched.is_some() {
            1.
        } else {
            1. - smooth(2.1, 3.2, self.idle)
        };
        s.head_yaw = damp(
            s.head_yaw,
            (err * 0.58).clamp(-0.62, 0.62) * interest + 0.172 * glance,
            10.,
            dt,
        );
        s.look = damp(
            s.look,
            (err * 0.24).clamp(-0.15, 0.15) * interest + 0.13 * glance,
            14.,
            dt,
        );
        let y = (point.y / px + 0.81).clamp(-0.24, 0.24) * interest;
        s.pitch = damp(s.pitch, y + 0.041 * glance, 6., dt);
        s.gaze = damp(s.gaze, -y * 0.68, 9., dt);
        s.tilt = 0.068 * (1.77 * t).sin() * (1. - s.walk) * (1. - s.sleep);
        let k = t % 5.23 - 1.6;
        s.ear = 0.39 * pulse(0., 0.086, 0.27, k) - 0.163 * pulse(0.14, 0.28, 0.46, k)
            + 0.129 * pulse(0.32, 0.44, 0.57, k);
        s.blink = pulse(-0.082, 0., 0.123, t % 3.61 - 2.4);
        let next = self.around(last, self.frame.origin, dt);
        self.frame.origin = self.place(next, touch);
        self.withdraw();
    }
}
