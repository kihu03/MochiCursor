//! What Mochi covers on the screen, used to keep it off the dot.
use crate::{Frame, Pet, Rig, Vec2};
use glam::{Mat2, Mat3, Vec3, vec3};

/// A few ellipses that together cover the drawn pet.
pub struct Outline {
    parts: Vec<(Vec2, Mat2)>,
    /// Corners of the box around the pet itself, without the margin.
    pub low: Vec2,
    pub high: Vec2,
}

impl Outline {
    /// `margin` widens every part, in display pixels.
    pub fn new(frame: Frame, margin: f32) -> Self {
        let rig = Rig::new(frame.pose);
        let view = frame.pose.view();
        let mut parts = Vec::with_capacity(33);
        let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
        let mut add = |center: Vec3, axes: Mat3, grow: f32| {
            // An ellipsoid projects to the ellipse with this shape matrix.
            let m = view * axes * (grow * frame.pixels);
            let (x, y) = (m.row(0), -m.row(1));
            let shape = Mat2::from_cols_array(&[x.dot(x), x.dot(y), x.dot(y), y.dot(y)]);
            // Smallest simple ellipse that contains it widened by the margin.
            let k = margin / ((shape.x_axis.x + shape.y_axis.y) * 0.5).sqrt();
            let extra = margin * margin * (1. + 1. / k.max(1e-4));
            let wide = shape * (1. + k) + Mat2::from_diagonal(Vec2::splat(extra));
            let center = frame.project(center);
            let half = Vec2::new(shape.x_axis.x, shape.y_axis.y).map(f32::sqrt);
            low = low.min(center - half);
            high = high.max(center + half);
            parts.push((center, wide.inverse()));
        };
        let dog = frame.pose.pet == Pet::Corgi;
        add(
            rig.body.center,
            rig.body.axes,
            if dog { 1.14 } else { 1.06 },
        );
        add(rig.head.center, rig.head.axes, 1.13);
        if dog {
            add(
                rig.head.center + rig.head.axes * vec3(0., -0.32, 1.),
                rig.head.axes * Mat3::from_diagonal(vec3(0.50, 0.46, 0.38)),
                1.,
            );
            add(rig.nose.center, rig.nose.axes, 1.1);
            if let Some(tongue) = rig.tongue {
                add(tongue.center, tongue.axes, 1.1);
            }
        }
        for ear in rig.ears {
            let (offset, shape) = if dog {
                // The tip leans out and back from the base.
                (
                    vec3(0.04, 0.215, -0.04),
                    Mat3::from_cols(Vec3::X * 0.33, vec3(0.10, 0.45, -0.085), Vec3::Z * 0.2),
                )
            } else {
                (
                    vec3(-0.02, 0.1, -0.02),
                    Mat3::from_diagonal(vec3(0.29, 0.27, 0.17)),
                )
            };
            add(ear.center + ear.axes * offset, ear.axes * shape, 1.1);
        }
        for part in rig.paws.iter().chain(&rig.legs) {
            add(part.center, part.axes, 1.1);
        }
        // Wide enough for the lobes of the heart-shaped bobtail.
        let tail = if dog { 0.24 } else { 0.19 };
        for pair in rig.knots.windows(2) {
            for t in [0., 0.5, 1.] {
                let r = Mat3::from_diagonal(Vec3::splat(tail * rig.tail_width));
                add(pair[0].lerp(pair[1], t), r, 1.);
            }
        }
        Self { parts, low, high }
    }
    pub fn covers(&self, p: Vec2) -> bool {
        self.parts.iter().any(|&(center, m)| {
            let p = p - center;
            p.dot(m * p) < 1.
        })
    }
    /// How far the outline must travel along the unit vector `way` to uncover `dot`.
    pub fn escape(&self, dot: Vec2, way: Vec2) -> f32 {
        let mut far = 0.;
        // Leaving one part may lead into the next, so repeat until clear.
        for _ in 0..self.parts.len() {
            let before = far;
            for &(center, m) in &self.parts {
                let p = dot - way * far - center;
                let c = p.dot(m * p) - 1.;
                if c < 0. {
                    let a = way.dot(m * way);
                    let b = -way.dot(m * p);
                    far += ((b * b - a * c).sqrt() - b) / a + 0.01;
                }
            }
            if far == before {
                break;
            }
        }
        far
    }
}
