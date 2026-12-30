//! The prototype's local coordinates are +Y up, +Z towards the nose.
use super::{Frame, Pet, Pose, Vec2};
use glam::{EulerRot, Mat3, Vec3, Vec4, vec3, vec4};
use std::f32::consts::PI;
pub(super) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(super) fn pulse(a: f32, b: f32, c: f32, x: f32) -> f32 {
    smooth(a, b, x) * (1. - smooth(b, c, x))
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn rot(a: f32, b: f32, c: f32) -> Mat3 {
    Mat3::from_euler(EulerRot::YXZ, a, b, c)
}
fn scaled(m: Mat3, r: Vec3) -> Mat3 {
    m * Mat3::from_diagonal(r)
}
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub center: Vec3,
    pub axes: Mat3,
}
impl Part {
    fn new(center: Vec3, m: Mat3, r: Vec3) -> Self {
        Self {
            center,
            axes: scaled(m, r),
        }
    }
}
pub struct Rig {
    pub body: Part,
    pub head: Part,
    pub nose: Part,
    pub tongue: Option<Part>,
    pub ears: [Part; 2],
    pub paws: [Part; 4],
    pub legs: [Part; 4],
    pub knots: [Vec3; 7],
    pub tail_width: f32,
    pub face: Vec4,
    pub leap: f32,
    pub reach: f32,
    /// Smiling eyes, dizzy eyes, how startled, and the angle of the dizzy swirl.
    pub mood: Vec4,
}
/// A little drawing that floats around Mochi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sign {
    Heart,
    Star,
    Note,
    Snore,
}
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    pub sign: Sign,
    /// Offset from the origin as `Pose::project` gives it, in Mochi's units.
    pub at: Vec2,
    pub size: f32,
    pub alpha: f32,
    pub angle: f32,
    pub behind: bool,
}
/// Height of the middle of the curled up ball.
pub(super) const BALL: f32 = 0.7;
/// In half sizes of the head.
const SCRUFF: Vec3 = vec3(0., 1.02, -0.06);
/// Radians per second of a dance; a hop on every half turn.
const BEAT: f32 = 10.;
/// Half the length of a step.
pub(super) fn stride(run: f32) -> f32 {
    0.195 + 0.24 * run
}
pub(super) fn rear(yaw: f32) -> f32 {
    smooth(0.4, 0.997, -yaw.cos())
}
pub(super) fn lead(yaw: f32) -> f32 {
    if yaw.sin() < 0. { 1. } else { -1. }
}
pub(super) fn foot(yaw: f32, first: bool) -> Vec3 {
    let r = rear(yaw);
    vec3(
        lead(yaw) * (if first { 1. } else { -1. }) * (0.235 + 0.188 * r),
        0.,
        if first {
            1.427 + 0.258 * r
        } else {
            1.244 + 0.382 * r
        },
    )
}
impl Pose {
    /// How far a tap has lowered the shoulder, put out the paw and lifted it.
    fn dab(self) -> (f32, f32, f32) {
        let t = self.tap.unwrap_or(-1.);
        let still = 1. - self.walk;
        (
            still * smooth(0., 0.11, t) * (1. - smooth(0.36, 0.5, t)),
            still * smooth(0.03, 0.14, t) * (1. - smooth(0.34, 0.47, t)),
            // Two quick pats: the first from higher up.
            pulse(0.02, 0.1, 0.175, t) + 0.62 * pulse(0.19, 0.25, 0.315, t),
        )
    }
    pub fn elevation(self) -> f32 {
        let j = self.jump.unwrap_or(-1.);
        0.315
            + self.sleep * 0.11
            + 0.892
                * rear(self.yaw)
                * (smooth(0., 0.324, j) * (1. - smooth(0.60, 0.912, j))).max(0.62 * self.dab().0)
    }
    pub fn view(self) -> Mat3 {
        Mat3::from_rotation_x(self.elevation()) * Mat3::from_rotation_y(self.yaw)
    }
    pub fn project(self, p: Vec3) -> Vec2 {
        (self.view() * p).truncate() * Vec2::new(1., -1.)
    }
}
impl Frame {
    pub fn project(self, p: Vec3) -> Vec2 {
        self.origin + self.pixels * self.pose.project(p)
    }
}
impl Rig {
    pub fn new(s: Pose) -> Self {
        let (t, ph, w, lo, sl, j) = (
            s.time,
            s.phase,
            s.walk,
            s.loaf,
            s.sleep,
            s.jump.unwrap_or(-1.),
        );
        let dog = s.pet == Pet::Corgi;
        let gather = pulse(0., 0.165, 0.28, j);
        let fly = ((j - 0.183) / 0.355).clamp(0., 1.);
        let leap = 4. * fly * (1. - fly);
        let reach = smooth(0.164, 0.34, j) * (1. - smooth(0.598, 0.843, j));
        let focus = smooth(0., 0.146, j) * (1. - smooth(0.69, 0.92, j));
        let land = pulse(0.443, 0.562, 0.737, j);
        let rebound = pulse(0.568, 0.759, 0.94, j);
        let (dip, dab, lift_paw) = s.dab();
        let (hang, curl, bow) = (s.hang, s.curl, s.stretch);
        // A dance hops on every beat.
        let paw = if s.paw == 0. { lead(s.yaw) } else { s.paw };
        let hop = s.hop + 0.2 * s.dance * (s.beat * BEAT).sin().abs();
        let limp = s.flop.max(s.swirl * 0.4);
        let breath = (t * (2.66 - 0.55 * sl)).sin() * (1. - w);
        let up = 0.5 - 0.5 * (ph * 2. - 0.55).cos();
        let squash = gather * 0.245 + land * 0.248 - rebound * 0.058
            + (0.5 - up) * 0.068 * w
            + 0.24 * s.thud;
        let bounce = w * up * 0.061 + breath * 0.009 + 0.426 * leap;
        let side = ph.sin() * w;
        let weight = (ph * 2. - 0.4).cos() * w;
        let root = -0.078 * gather + 0.081 * reach + 0.067 * land;
        let mut center = vec3(
            0.023 * side + 0.258 * sl,
            0.543 + bounce - 0.084 * lo - 0.22 * squash - 0.045 * dip,
            -0.161 + root + 0.002 * sl,
        )
        .lerp(vec3(0., 0.7, -0.12), curl)
        .lerp(vec3(0., 0.6, -0.2), bow)
        .lerp(vec3(0., 0.56, -0.1), hang);
        if dog {
            center.z -= 0.065 * (1. - curl) * (1. - hang);
            center.y -= 0.035 * lo;
        }
        let body_rot = rot(
            -0.056 * side - 0.30 * sl,
            0.133 * leap + 0.125 * gather + 0.24 * land + 0.11 * dip + 0.36 * bow - 1.2 * hang
                + 0.09 * s.run * w * (ph - 0.6).sin(),
            0.045 * side - s.lean * 0.06 - 0.07 * paw * dip,
        );
        let mut shape = vec3(
            0.623 + 0.045 * lo + 0.027 * sl + 0.128 * squash - 0.045 * leap,
            0.543 + 0.012 * breath - 0.086 * lo - 0.229 * squash + 0.027 * leap,
            0.715 + 0.034 * lo + 0.066 * leap + 0.07 * bow - 0.05 * curl + 0.09 * hang,
        );
        if dog {
            let long = (1. - curl) * (1. - hang);
            shape += vec3(-0.057, -0.074 * (1. - curl), 0.24 * long);
        }
        let body = Part::new(center, body_rot, shape);
        let hr = 0.5 - 0.5 * (ph * 2. - 0.94).cos();
        let mut h = vec3(
            0.027 * side - 0.288 * sl,
            0.854 + 0.016 * breath + 0.063 * hr * w - 0.102 * lo - 0.128 * sl - 0.633 * squash
                + 0.373 * leap
                - 0.063 * land
                - 0.1 * dip,
            0.431 + 0.059 * lo + 0.028 * sl + 0.095 * reach + 0.021 * land + root,
        )
        .lerp(vec3(0., 0.74, 0.3), curl)
        .lerp(vec3(0., 0.66, 0.6), bow)
        .lerp(vec3(0., 1.2, 0.12), hang);
        let mut radius = vec3(
            0.724 + 0.043 * squash + 0.009 * lo,
            0.589 - 0.102 * squash - 0.061 * sl + 0.012 * leap,
            0.589,
        );
        if dog {
            radius -= vec3(0.087, 0.046, 0.073);
            h.z += (0.055 + 0.065 * lo - 0.04 * reach - 0.075 * dip) * (1. - curl) * (1. - hang);
            h.y += (0.045 - 0.08 * sl) * (1. - curl) * (1. - hang);
            h.x += 0.11 * sl;
        }
        let yaw = s.yaw;
        let sq = yaw.cos().powi(2);
        let inward =
            -yaw.sin() * (0.745 - 0.23 * sq + 0.012 * lo) * smooth(-0.83, -0.14, yaw.cos());
        let ha = mix(
            inward * (if dog { 0.57 } else { 1. }) * (1. - 0.384 * focus)
                + s.head_yaw * (1. - focus)
                + 0.028 * side,
            0.426,
            sl,
        ) * (1. - curl)
            * (1. - 0.6 * hang);
        let hm = rot(
            ha,
            -0.22 + s.pitch * (1. - focus) + 0.022 * weight + 0.282 * focus + 0.121 * reach
                - 0.069 * land
                + 0.084 * sl
                + 0.1 * dip
                + 0.85 * curl
                - 0.1 * bow
                - 0.12 * s.mouth
                - 0.1 * hang,
            s.tilt - 0.027 * side - 0.03 * s.lean + 0.025 * reach + 0.229 * sl,
        );
        let head = Part::new(h, hm, radius);
        let nose = if dog {
            Part::new(
                h + hm * vec3(0., -radius.y * 0.26, radius.z * 1.32),
                hm,
                vec3(0.115, 0.078, 0.068),
            )
        } else {
            Part::new(
                h + hm * vec3(0., -radius.y * 0.273, radius.z * 1.103),
                hm,
                vec3(0.048, 0.031, 0.033),
            )
        };
        let ears = [-1., 1.].map(|k| {
            let twitch = if k > 0. { s.ear } else { -s.ear * 0.22 };
            let base = if dog {
                vec3(k * 0.408, radius.y * 0.535, -0.032)
            } else {
                vec3(k * 0.47, radius.y * 0.675, 0.045)
            };
            let at = h + hm * base;
            let axis = hm
                * rot(
                    k * 0.255,
                    0.018
                        + 0.086 * (2. * ph - 1.4).sin() * w
                        + 0.24 * gather
                        + 0.25 * leap
                        + 0.21 * sl
                        + twitch * 0.65
                        - 0.5 * s.puff,
                    k * (-0.037 - 0.205 * sl + 0.114 * gather
                        - 0.176 * leap
                        - 0.072 * w * (ph * 2. - 0.9).cos()
                        - twitch),
                );
            if dog {
                let fold = rot(
                    0.,
                    -0.48 * curl - 0.36 * sl,
                    -k * (0.43 * sl + 0.17 * hang + 0.24 * curl),
                );
                Part::new(at, axis * fold, vec3(k, 1. - 0.25 * curl, 1.))
            } else {
                Part::new(at, axis, vec3(k, 1., 1.))
            }
        });
        let paws: [Part; 4] = std::array::from_fn(|i| {
            let k = if i % 2 == 1 { 1. } else { -1. };
            let front = i < 2;
            // Diagonal pairs in a trot, front and hind pairs in a run.
            let (trot, bound) = [
                (0., 0.),
                (PI, 0.7),
                (PI + 0.24, PI + 0.9),
                (0.24, PI + 0.24),
            ][i];
            let g = ph + mix(trot, bound, s.run);
            // A foot on the floor goes back evenly, as the floor does.
            let sweep = mix(g.cos(), g.cos().asin() * 2. / PI, 0.85);
            let lift = g.sin().max(0.) * w;
            let pt = vec3(
                k * if front { 0.303 } else { 0.329 } + side * 0.011,
                0.138 + 0.16 * lift,
                (if front { 0.46 } else { -0.524 }) - stride(s.run) * sweep * w,
            );
            let tuck = if front {
                vec3(k * 0.251 - 0.13 * sl, 0.103 - 0.035 * sl, 0.68 + 0.051 * sl)
            } else {
                vec3(k * 0.324, 0.132, -0.484)
            };
            let mut at = pt.lerp(tuck, lo);
            if dog {
                at.z += if front { 0.035 + 0.08 * lo } else { -0.20 };
                at.y -= 0.045 * lift;
            }
            if front {
                let first = k == lead(yaw);
                let down = smooth(0.335, if first { 0.492 } else { 0.526 }, j);
                let mut landing = foot(yaw, first);
                landing.x += k * 0.111 * (1. - down);
                landing.y =
                    0.133 + (1. - down) * (if first { 0.368 - 0.05 } else { 0.368 + 0.05 }) * leap;
                at = at.lerp(landing, reach);
                at.y += 0.087 * pulse(0.613, 0.731, 0.844, j) + 0.077 * leap * (1. - reach);
                if k == paw {
                    at = at.lerp(s.aim, dab);
                    // A low dot is patted from above; a high one is poked at,
                    // so the paw never swings through it.
                    let high = smooth(0.2, 0.42, s.aim.y).max(rear(yaw));
                    at.y += mix(0.36, 0.05, high) * lift_paw * dab;
                    at.z += mix(0.1, -0.36, high) * lift_paw * dab;
                }
            } else {
                at.z -= 0.359 * leap;
                at.y += 0.306 * leap
            }
            let step = (s.beat * BEAT).sin() * k;
            at.y += 0.24 * s.dance * step.max(0.) * f32::from(front);
            let still = 1. - s.dance * 0.3;
            at.x *= still;
            // Tucked in, reaching out, sprawling, and dangling.
            at = at
                .lerp(
                    if front {
                        vec3(k * 0.26, 0.34, 0.72)
                    } else {
                        vec3(k * 0.3, 0.22, 0.12)
                    },
                    curl,
                )
                .lerp(
                    if front {
                        vec3(k * 0.31, 0.12, 1.12)
                    } else {
                        vec3(k * 0.33, 0.138, if dog { -0.77 } else { -0.5 })
                    },
                    bow,
                )
                .lerp(
                    if front {
                        vec3(k * 0.34, 0.22, 0.72)
                    } else {
                        vec3(k * 0.4, 0.2, -0.2)
                    },
                    limp,
                )
                .lerp(
                    if front {
                        vec3(k * 0.25, 0.5 + 0.02 * (t * 3. + k).sin(), 0.7)
                    } else {
                        vec3(k * 0.26, -0.26 + 0.03 * (t * 3. - k).sin(), 0.26)
                    },
                    hang,
                );
            let tapping = if front && k == paw { dab } else { 0. };
            let push = if front { reach.max(tapping) } else { 0. };
            let toe = mix(
                0.056 + 0.574 * (1. - smooth(0.364, 0.492, j)),
                0.1 - 0.45 * lift_paw,
                tapping,
            );
            let m = rot(
                k * 0.099 * (1. - push),
                mix(-0.09 - 0.34 * lift, toe, push) + hang * if front { 0.75 } else { 0.7 },
                -k * push * 0.04,
            );
            Part::new(
                at,
                m,
                vec3(
                    0.19 * (1. + 0.072 * push),
                    0.141 - 0.008 * push - 0.022 * lo,
                    0.213 + 0.012 * push,
                ),
            )
        });
        let legs = std::array::from_fn(|i| {
            let k = if i % 2 == 1 { 1. } else { -1. };
            let mut z = if i < 2 { 0.54 } else { -0.313 };
            if dog {
                z += (if i < 2 { 0.12 } else { -0.17 }) * (1. - hang) * (1. - curl);
            }
            let hip = center + body_rot * vec3(k * 0.309, -0.053, z);
            let at = paws[i].center;
            let v = hip - at;
            let a = v.normalize();
            let b = Vec3::X.cross(a).normalize_or(Vec3::Z);
            Part::new(
                (hip + at) * 0.5,
                Mat3::from_cols(a.cross(b), a, b),
                vec3(0.184, 0.123 + v.length() * 0.5, 0.207),
            )
        });
        let knots = if dog {
            s.bobtail(body, body_rot)
        } else {
            s.cat_tail(center, bounce, root, gather, leap, land)
        };
        let mut face = vec4(
            (1. - s.blink)
                * (1. - s.happy)
                * (1. - smooth(0.9, 1.4, s.mouth))
                * (1. - smooth(0.09, 0.78, sl))
                * (1. - 0.26 * gather - 0.41 * land)
                * (1. - 0.28 * hang),
            0.28 * reach * (1. - land) + 0.12 * dab + s.mouth,
            s.look * (1. - focus),
            mix(s.gaze, -0.21, focus),
        );
        let tongue = if dog {
            let pant = 0.49 + 0.15 * w + 0.11 * (s.beat * 21.67).sin() * s.happy;
            face.y = face.y.max(pant * (1. - sl) * (1. - curl) * (1. - hang));
            let open = face.y.min(1.4);
            let tip = vec3(0., -0.525 - 0.13 * open, 1.17 - 0.18 * open);
            Some(Part::new(
                h + head.axes * tip,
                head.axes,
                vec3(0.145, 0.155, 0.066) * smooth(0., 0.36, open).max(0.01),
            ))
        } else {
            None
        };
        let mut rig = Self {
            body,
            head,
            nose,
            tongue,
            ears,
            paws,
            legs,
            knots,
            tail_width: if dog {
                0.97 + 0.17 * s.puff - 0.30 * curl - 0.18 * hang
            } else {
                1. + 0.148 * lo + 0.212 * sl + 0.75 * s.puff
            },
            face,
            leap: leap.max((s.hop * 1.6).min(1.)).max(hang),
            reach,
            mood: vec4(s.happy, s.swirl, s.puff, t * 5.),
        };
        rig.turn(s, hop);
        rig
    }
    /// Tumble, topple, swing or hop as one solid piece.
    fn turn(&mut self, s: Pose, hop: f32) {
        // The horizontal axis that points at the viewer.
        let facing = Mat3::from_rotation_y(-s.yaw) * Vec3::Z;
        let sway = s.sway + 0.17 * s.dance * (s.beat * BEAT).sin();
        let steps = [
            (Vec3::Y * BALL, Mat3::from_rotation_x(s.spin)),
            (Vec3::Y * 0.66, Mat3::from_rotation_z(-1.32 * s.flop)),
            (vec3(0., 0.78, 0.), Mat3::from_axis_angle(facing, s.swing)),
            (Vec3::ZERO, Mat3::from_axis_angle(facing, sway)),
        ];
        for (pivot, m) in steps {
            if m != Mat3::IDENTITY {
                self.each(|p| *p = pivot + m * (*p - pivot), m);
            }
        }
        self.each(|p| p.y += hop, Mat3::IDENTITY);
    }
    fn each(&mut self, shift: impl Fn(&mut Vec3), m: Mat3) {
        let single = [&mut self.body, &mut self.head, &mut self.nose];
        for part in single
            .into_iter()
            .chain(&mut self.tongue)
            .chain(&mut self.ears)
            .chain(&mut self.paws)
            .chain(&mut self.legs)
        {
            shift(&mut part.center);
            part.axes = m * part.axes;
        }
        self.knots.iter_mut().for_each(shift);
    }
    /// Where Mochi is held: the back of the top of its head.
    pub fn scruff(&self) -> Vec3 {
        self.head.center + self.head.axes * SCRUFF
    }
}
impl Pose {
    fn bobtail(self, body: Part, axis: Mat3) -> [Vec3; 7] {
        let wag =
            (self.time * 9. + self.phase).sin() * (0.08 + 0.12 * self.happy + 0.09 * self.walk);
        let wag = wag * (1. - self.sleep);
        let lift =
            0.32 + 0.05 * self.puff - 0.12 * self.loaf - 0.38 * smooth(0.6, 0.94, self.yaw.cos());
        let scale = 1. - 0.42 * self.curl - 0.29 * self.hang;
        let base = body.center - body.axes.z_axis * 0.69 + body.axes.y_axis * (0.57 * scale);
        let tail = axis * vec3(wag, lift, -0.42) * scale;
        std::array::from_fn(|i| base + tail * (i as f32 / 6.))
    }
    fn cat_tail(
        self,
        center: Vec3,
        bounce: f32,
        root: f32,
        gather: f32,
        leap: f32,
        land: f32,
    ) -> [Vec3; 7] {
        let s = self;
        let (t, ph, w, lo, sl, yaw) = (s.time, s.phase, s.walk, s.loaf, s.sleep, s.yaw);
        let (hang, curl, bow) = (s.hang, s.curl, s.stretch);
        let sq = yaw.cos().powi(2);
        let delay = (t * 2.43 - 1.).sin() + 0.32 * (t * 3.87).sin();
        let wag = 0.115 * delay + 0.105 * w * (ph - 1.63).sin() - 0.122 * s.lean;
        let droop = -0.16 * gather + 0.115 * w * (ph * 2. - 1.56).sin() - 0.143 * land;
        let spread = sq * (1. - leap * 0.84);
        let sink = pulse(-0.15, 0.53, 1.16, yaw.sin()) * smooth(-0.46, 0.42, yaw.cos());
        let raise = w * 0.058 - 0.444 * sink * (1. - leap) - 0.046 * spread
            + 0.074 * pulse(-1., -0.57, -0.08, yaw.sin());
        let standing = [
            center + vec3(0.079, 0.031, -0.534),
            vec3(
                0.11 + 0.092 * spread,
                0.641 + 0.64 * bounce,
                -0.873 + 0.094 * spread + root,
            ),
            vec3(
                0.154 + wag * 0.23 + 0.366 * spread,
                0.774 + 0.71 * bounce + droop * 0.18,
                -1.048 + 0.183 * spread - 0.109 * leap,
            ),
            vec3(
                0.195 + wag * 0.43 + 0.628 * spread,
                1.006 + 0.55 * bounce + droop * 0.46 - 0.142 * spread + 0.33 * raise,
                -1.123 + 0.365 * spread - 0.208 * leap,
            ),
            vec3(
                0.227 + wag * 0.63 + 0.78 * spread,
                1.207 + 0.41 * bounce + droop * 0.81 - 0.169 * spread + 0.66 * raise,
                -1.079 + 0.411 * spread - 0.316 * leap,
            ),
            vec3(
                0.309 + wag * 0.86 + 0.634 * spread,
                1.295 + 0.35 * bounce + droop - 0.065 * spread + raise,
                -0.913 + 0.342 * spread - 0.476 * leap,
            ),
            vec3(
                0.351 + wag + 0.505 * spread,
                1.228 + 0.28 * bounce + droop + 0.019 * spread + raise,
                -0.741 + 0.26 * spread - 0.576 * leap,
            ),
        ];
        let loaf = [
            center + vec3(0.05, 0.045, -0.53),
            vec3(0.444, 0.335, -0.858),
            vec3(0.708, 0.205, -0.535),
            vec3(0.819, 0.151, -0.108),
            vec3(0.757, 0.152, 0.261),
            vec3(0.71, 0.15, 0.548),
            vec3(0.598 + 0.032 * delay, 0.166, 0.789),
        ];
        let sleep = [
            vec3(0.267, 0.421, -0.621),
            vec3(0.813, 0.32, -0.589),
            vec3(0.973, 0.21, -0.104),
            vec3(0.909, 0.17, 0.459),
            vec3(0.652, 0.175, 0.835),
            vec3(0.196, 0.179, 1.077),
            vec3(-0.296 + 0.016 * delay, 0.188, 1.165),
        ];
        let wrapped = [
            vec3(0.04, 0.6, -0.46),
            vec3(0.09, 0.2, -0.72),
            vec3(0.12, -0.02, -0.36),
            vec3(0.12, -0.06, -0.02),
            vec3(0.1, -0.02, 0.32),
            vec3(0.06, 0.12, 0.62),
            vec3(0.02, 0.3, 0.84),
        ];
        let dangling = [
            vec3(0.05, 0.3, -0.36),
            vec3(0.13, 0.08, -0.5),
            vec3(0.27, -0.08, -0.5),
            vec3(0.45, -0.14, -0.44),
            vec3(0.62, -0.07, -0.38),
            vec3(0.73, 0.08, -0.32),
            vec3(0.75 + 0.04 * delay, 0.25, -0.28),
        ];
        std::array::from_fn(|i| {
            // Stretching lifts the tail high; a fright does too.
            let high = bow.max(s.puff) * i as f32 / 6.;
            standing[i]
                .lerp(loaf[i], lo)
                .lerp(sleep[i], sl)
                .lerp(wrapped[i], curl)
                .lerp(dangling[i], hang)
                + vec3(0., 0.3 * high, 0.)
        })
    }
    /// Hearts, notes, stars and snores, each a function of time alone.
    pub fn marks(self) -> impl Iterator<Item = Mark> {
        let head = Rig::new(self).head.center;
        let top = self.project(head) + Vec2::Y * -0.62;
        let mut marks = Vec::new();
        let mut rise = |sign, weight: f32, clock: f32, n: usize, life: f32, size: f32| {
            for i in 0..n {
                let since = clock - i as f32 * life / n as f32;
                if weight < 0.02 || since < 0. {
                    continue;
                }
                let k = (since / life) as usize;
                let age = (since / life).fract();
                let side = if (i + k * n).is_multiple_of(2) {
                    1.
                } else {
                    -1.
                };
                let drift = 0.09 * (age * 7. + i as f32).sin();
                let x = if sign == Sign::Snore {
                    0.32 + 0.42 * age
                } else {
                    side * (0.34 + 0.22 * age)
                };
                marks.push(Mark {
                    sign,
                    at: top + Vec2::new(x + drift, -0.02 - 0.62 * age),
                    size: size * (0.55 + 0.45 * smooth(0., 0.35, age)),
                    alpha: weight * smooth(0., 0.14, age) * (1. - smooth(0.62, 1., age)),
                    angle: 0.22 * (age * 5. + i as f32 * 2.).sin(),
                    behind: false,
                });
            }
        };
        rise(Sign::Heart, self.love, self.beat, 2, 1.1, 0.16);
        rise(Sign::Note, self.dance, self.beat, 2, 0.9, 0.19);
        let deep = smooth(0.8, 1., self.sleep);
        rise(Sign::Snore, deep, self.time, 3, 3.6, 0.17);
        if self.swirl > 0.02 {
            for i in 0..4 {
                let a = self.time * 4.2 + i as f32 * PI * 0.5;
                marks.push(Mark {
                    sign: Sign::Star,
                    at: top + Vec2::new(0.62 * a.cos(), 0.06 + 0.17 * a.sin()),
                    size: 0.125 + 0.025 * a.sin(),
                    alpha: self.swirl,
                    angle: a,
                    behind: a.sin() < 0.,
                });
            }
        }
        marks.into_iter()
    }
}
