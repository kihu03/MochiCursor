//! Platform-independent motion and poses for Mochi.
pub use glam::Vec2;
mod rig;
mod settings;
pub use rig::{Part, Rig};
use rig::{foot, pulse, smooth};
pub use settings::{Coat, Settings, Size};
use std::f32::consts::{PI, TAU};

pub const DEFAULT_SCALE: f32 = 72.0;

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
}

pub struct Cat {
    strike: Option<Strike>,
    frame: Frame,
    target: Vec2,
    margin: Vec2,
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
fn offset(pixels: f32) -> Vec2 {
    Vec2::new(1.54, 0.92) * pixels
}

impl Cat {
    pub fn new(point: Vec2) -> Self {
        let origin = point + offset(DEFAULT_SCALE);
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
            target: origin,
            margin: offset(DEFAULT_SCALE),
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
    /// Set world-unit size in display pixels and which sides of the point have room.
    pub fn layout(&mut self, pixels: f32, horizontal: f32, vertical: f32) {
        let point = self.target - self.margin;
        self.frame.pixels = pixels;
        self.margin =
            Vec2::new(1.54 * horizontal, if vertical > 0. { 0.92 } else { -0.48 }) * pixels;
        self.point(point);
    }
    pub fn point(&mut self, point: Vec2) {
        let goal = point + self.margin;
        if goal != self.target {
            self.idle = 0.;
            self.target = goal;
        }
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
        let end = point - hit.project(foot(yaw, true)) * pixels;
        let v = hit.project(glam::Vec3::Z);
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
        });
        self.idle = 0.;
    }
    fn pounce(&mut self, dt: f32) {
        let p = self.strike.as_mut().unwrap();
        p.elapsed += dt;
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
        f.origin = launch
            .lerp(p.end, travel)
            .lerp(self.target, smooth(0.591, 0.94, j));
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
        self.frame.pose.time = (self.frame.pose.time + dt) % 3600.;
        if self.strike.is_some() {
            self.pounce(dt);
            return;
        }
        let f = &mut self.frame;
        // A discontinuous jump between remote surfaces must not send the cat
        // through an invisible gap for several seconds.
        let step = self.target - f.origin;
        if step.length() > f.pixels * 13. {
            f.origin = self.target - step.normalize() * f.pixels * 4.;
        }
        let v = self.target - f.origin;
        let distance = v.length();
        let px = f.pixels;
        self.idle = if distance < 0.5 { self.idle + dt } else { 0. };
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
        let speed = (distance * 7.).min(px * 5.15);
        self.speed = damp(
            self.speed,
            speed,
            if speed > self.speed { 7. } else { 17. },
            dt,
        );
        if distance > 0.05 {
            let stride = (self.speed * dt).min(distance);
            f.origin += v * (stride / distance);
            if distance > 0.5 {
                let diff = wrap(v.x.atan2(v.y) - f.pose.yaw);
                self.turn = damp(self.turn, (diff * 8.).clamp(-7., 7.), 22., dt);
                f.pose.yaw = wrap(f.pose.yaw + (self.turn * dt).clamp(diff.min(0.), diff.max(0.)));
            }
        } else {
            f.origin = self.target;
            self.turn = 0.;
        }
        let s = &mut f.pose;
        s.walk = damp(s.walk, (self.speed / (1.24 * px)).min(1.), 13., dt);
        s.phase = (s.phase + dt * (5.6 + self.speed / px * 3.48) * (s.walk * 2.8).min(1.)) % TAU;
        s.lean = damp(s.lean, self.turn * 0.15, 7., dt);
        let t = s.time;
        let point = self.target - self.margin - f.origin;
        if self.idle > 2.4 {
            let home = if self.margin.x > 0. { -0.31 } else { 0.31 };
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
    }
}
