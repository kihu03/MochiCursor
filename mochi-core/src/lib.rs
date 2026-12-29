//! Platform-independent motion and poses for Mochi.
pub use glam::Vec2;
mod outline;
mod rig;
mod settings;
use outline::Outline;
pub use rig::{Part, Rig};
use rig::{foot, pulse, smooth};
pub use settings::{Coat, Settings, Size};
use std::f32::consts::{PI, TAU};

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
/// How quickly the distance to the dot shrinks, per second.
const PURSUIT: f32 = 16.;
/// The screen shows Mochi this much later than the pointer, in seconds.
const LATENCY: f32 = 0.03;
/// A pounce plays this much faster than it was drawn, to keep up with clicks.
const POUNCE: f32 = 1.8;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub yaw: f32,
    pub walk: f32,
    pub loaf: f32,
    pub sleep: f32,
    pub time: f32,
    pub phase: f32,
    pub jump: Option<f32>,
    pub tilt: f32,
    pub ear: f32,
    pub blink: f32,
    pub lean: f32,
    pub head_yaw: f32,
    pub pitch: f32,
    pub look: f32,
    pub gaze: f32,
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
    dot: Vec2,
    /// Left, top, right and bottom of the usable screen around the dot.
    area: [f32; 4],
    /// Radius of the drawn dot in display pixels, and where the hand is taking it.
    radius: f32,
    lead: Vec2,
    seen: Vec2,
    idle: f32,
    speed: f32,
    turn: f32,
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
            area: [f32::MIN, f32::MIN, f32::MAX, f32::MAX],
            radius: 14.,
            lead: Vec2::ZERO,
            seen: point,
            idle: 0.,
            speed: 0.,
            turn: 0.,
        }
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
        self.area = area;
    }
    pub fn point(&mut self, point: Vec2) {
        if point == self.dot {
            return;
        }
        let step = point - self.dot;
        self.idle = 0.;
        self.dot = point;
        // When the hand comes straight at Mochi, it circles around to end up
        // behind the dot again instead of being pushed along in front of it.
        let away = self.middle() - point;
        let reach = away.length();
        if self.strike.is_none() && reach > 0. && reach < 2.2 * self.frame.pixels {
            let toward = step.dot(away) / (reach * self.frame.pixels);
            if toward > 0. {
                let side = if step.perp_dot(away) < 0. { -1. } else { 1. };
                let turn = Vec2::from_angle(side * (toward * 1.3).min(0.5));
                self.frame.origin += turn.rotate(away) - away;
            }
        }
    }
    fn middle(&self) -> Vec2 {
        self.frame.project(glam::Vec3::Y * 0.6)
    }
    /// Move `origin` just enough that Mochi, in its present pose, covers
    /// neither the dot nor the short way the hand is about to take it.
    fn uncover(&self, origin: Vec2) -> Vec2 {
        let frame = Frame {
            origin,
            ..self.frame()
        };
        let outline = Outline::new(frame, self.radius);
        let middle = frame.project(glam::Vec3::Y * 0.6);
        let mut moved = Vec2::ZERO;
        for _ in 0..3 {
            let before = moved;
            for ahead in [0., 0.5, 1.] {
                let dot = self.dot + self.lead * ahead;
                let way = (middle + moved - dot).normalize_or(-Vec2::Y);
                moved += way * outline.escape(dot - moved, way);
            }
            if moved == before {
                break;
            }
        }
        origin + moved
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
        let [left, top, right, bottom] = self.area;
        let inside_x = |x: f32| x.min(right - BODY.x * px).max(left + BODY.x * px);
        // Scale the outline to a unit circle; its lower part is flatter.
        let tall = |y: f32| if y > 0. { EARS } else { TOE };
        let round = |p: Vec2| {
            let d = (p - self.dot) / px;
            let y = d.y - CHEST;
            Vec2::new(d.x / REACH, y / tall(y))
        };
        let u = round(from);
        let r = u.length();
        let u = if r < 0.001 {
            Vec2::new(NEAR, 0.)
        } else {
            u * (r.clamp(NEAR, 1.) / r)
        };
        let goal = self.dot + Vec2::new(u.x * REACH, u.y * tall(u.y) + CHEST) * px;
        let mut at = Vec2::new(inside_x(goal.x), goal.y.min(bottom).max(top + BODY.y * px));
        // Held back by the edge of the screen, step sideways off the dot.
        let v = round(at);
        if v.length() < NEAR - 0.001 {
            let side = if v.x < 0. { -1. } else { 1. };
            let x = side * (NEAR * NEAR - v.y * v.y).sqrt() * REACH * px;
            at.x = inside_x(self.dot.x + x);
        }
        at
    }
    /// Pin the click for one leap. Subsequent motion only changes where pursuit resumes.
    pub fn click(&mut self, point: Vec2) {
        self.point(point);
        if self.strike.is_some() {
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
            yaw,
            jump: Some(0.5),
            ..Pose::default()
        };
        let v = hit.project(glam::Vec3::Z);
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
        let end = self.strike.as_ref().map(|p| p.end + p.drift);
        let home = self.stand(end.unwrap_or(self.frame.origin));
        let p = self.strike.as_mut().unwrap();
        p.elapsed += dt * POUNCE;
        // The whole leap slides along when the hand moves on after clicking.
        let slide = self.dot - p.aim;
        p.drift += (slide - p.drift) * (1. - (-PURSUIT * dt).exp());
        let j = (p.elapsed - p.prep).max(0.);
        let f = &mut self.frame;
        let s = &mut f.pose;
        s.jump = Some(j);
        s.yaw = wrap(p.yaw + p.turn * smooth(0., (p.prep + 0.186).min(0.32), p.elapsed));
        let launch = p
            .start
            .lerp(p.takeoff, smooth(0., p.prep + 0.181, p.elapsed));
        let flight = ((j - 0.181) / 0.311).clamp(0., 1.);
        let travel = 0.36 * flight + 0.64 * smooth(0., 1., flight);
        f.origin = (launch.lerp(p.end, travel) + p.drift).lerp(home, smooth(0.591, 0.94, j));
        s.walk = damp(
            s.walk,
            if p.elapsed < p.prep - 0.08 { 1. } else { 0. },
            19.,
            dt,
        );
        s.phase = (s.phase + dt * s.walk * 20.) % TAU;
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
        s.blink = 0.;
        self.turn = 0.;
        self.speed = 0.;
        if j >= 0.94 {
            self.strike = None;
            s.jump = None;
        }
    }

    pub fn advance(&mut self, dt: f32) {
        let dt = dt.clamp(0., 0.1);
        if dt > 0. {
            let speed = (self.dot - self.seen) / dt;
            self.lead = (speed * LATENCY).clamp_length_max(1.2 * self.frame.pixels);
            self.seen = self.dot;
        }
        self.frame.pose.time = (self.frame.pose.time + dt) % 3600.;
        if self.strike.is_some() {
            self.pounce(dt);
            self.frame.origin = self.uncover(self.frame.origin);
            return;
        }
        // Once settled, only a dot that would be covered moves Mochi, so
        // breathing and tail wags do not make it creep.
        let goal = if self.idle > 0.4 {
            self.frame.origin
        } else {
            self.stand(self.frame.origin)
        };
        let target = self.uncover(goal);
        let resting = self.lead == Vec2::ZERO;
        let f = &mut self.frame;
        let v = target - f.origin;
        let distance = v.length();
        let px = f.pixels;
        self.idle = if resting && distance < 0.25 * px {
            self.idle + dt
        } else {
            0.
        };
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
        self.speed = distance * PURSUIT;
        if distance > 0.05 {
            f.origin += v * (1. - (-PURSUIT * dt).exp());
            // Short corrections are a shuffle of the paws, not a change of heading.
            let diff = if distance > 0.3 * px {
                let d = wrap(v.x.atan2(v.y) - f.pose.yaw);
                // Almost straight behind, keep turning the way it already turns.
                if d.abs() > 2.2 && d * self.turn < 0. {
                    d - TAU * d.signum()
                } else {
                    d
                }
            } else {
                0.
            };
            self.turn = damp(self.turn, (diff * 20.).clamp(-16., 16.), 40., dt);
            f.pose.yaw = wrap(f.pose.yaw + (self.turn * dt).clamp(diff.min(0.), diff.max(0.)));
        } else {
            f.origin = target;
            self.turn = 0.;
        }
        let s = &mut f.pose;
        let pace = if distance < 0.06 * px {
            0.
        } else {
            self.speed / (1.24 * px)
        };
        s.walk = damp(s.walk, pace.min(1.), 13., dt);
        s.phase =
            (s.phase + dt * (5.6 + self.speed / px * 3.48).min(27.) * (s.walk * 2.8).min(1.)) % TAU;
        s.lean = damp(s.lean, (self.turn * 0.15).clamp(-1., 1.), 7., dt);
        let t = s.time;
        let point = self.dot - f.origin;
        if self.idle > 2.4 {
            let home = if point.x < 0. { -0.31 } else { 0.31 };
            s.yaw = wrap(s.yaw + wrap(home - s.yaw) * (1. - (-4.8 * dt).exp()));
        }
        let glance =
            (t * 1.75).sin() * pulse(1.1, 1.8, 2.7, self.idle) + pulse(3.6, 4.05, 4.84, self.idle);
        let err = wrap(point.x.atan2(point.y + px * 0.8) - s.yaw);
        let interest = 1. - smooth(2.1, 3.2, self.idle);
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
        self.frame.origin = self.uncover(self.frame.origin);
    }
}
