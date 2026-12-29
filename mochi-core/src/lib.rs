//! Platform-independent motion and poses for Mochi.
pub use glam::Vec2;
mod settings;
pub use settings::{Coat, Settings, Size};

pub const DEFAULT_SCALE: f32 = 72.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub yaw: f32,
    pub walk: f32,
    pub loaf: f32,
    pub sleep: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub origin: Vec2,
    pub pixels: f32,
    pub pose: Pose,
}

pub struct Cat {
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
        self.frame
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
    pub fn advance(&mut self, dt: f32) {
        let dt = dt.clamp(0., 0.1);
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
        f.pose.walk = damp(f.pose.walk, (self.speed / (1.24 * px)).min(1.), 13., dt);
    }
}
