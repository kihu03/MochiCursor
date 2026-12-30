use bytemuck::{Pod, Zeroable};
use glam::{Vec3, vec3};
use mochi_core::{Pet, Rig};
use std::{
    f32::consts::{PI, TAU},
    ops::Range,
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pos: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    batches: Vec<(Range<u32>, Range<u32>)>,
    cat: Range<usize>,
    corgi: Range<usize>,
    pub cat_tail: Range<usize>,
}
fn bell(x: f32) -> f32 {
    (-x * x).exp()
}
fn cubic(a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: f32) -> Vec3 {
    let s = 1. - t;
    a * s * s * s + 3. * b * s * s * t + 3. * c * s * t * t + d * t * t * t
}
fn fill(
    vertices: &mut [Vertex],
    cols: usize,
    rows: usize,
    flip: bool,
    point: impl Fn(f32, f32, usize) -> (Vec3, [f32; 2]),
) {
    let stride = cols + 1;
    for j in 0..=rows {
        for i in 0..=cols {
            let (p, uv) = point(i as f32 / cols as f32, j as f32 / rows as f32, j);
            vertices[j * stride + i] = Vertex {
                pos: p.into(),
                normal: [0.; 3],
                uv,
            };
        }
    }
    for j in 0..=rows {
        for i in 0..=cols {
            let at = |a: usize, b: usize| Vec3::from(vertices[b * stride + a].pos);
            let u = at((i + 1) % cols, j) - at((i + cols - 1) % cols, j);
            let v = at(i, (j + 1).min(rows)) - at(i, j.saturating_sub(1));
            let axis = u.cross(v).normalize_or_zero();
            vertices[j * stride + i].normal = (if flip { -axis } else { axis }).into();
        }
    }
}
impl Mesh {
    fn surface(
        &mut self,
        instances: Range<u32>,
        cols: usize,
        rows: usize,
        reverse: bool,
        point: impl Fn(f32, f32, usize) -> (Vec3, [f32; 2]),
    ) {
        let base = self.vertices.len();
        self.vertices
            .resize(base + (cols + 1) * (rows + 1), Vertex::zeroed());
        fill(&mut self.vertices[base..], cols, rows, reverse, point);
        let start = self.indices.len() as u32;
        for j in 0..rows {
            for i in 0..cols {
                let a = (base + j * (cols + 1) + i) as u32;
                let b = a + cols as u32 + 1;
                self.indices.extend([a, a + 1, b, a + 1, b + 1, b]);
            }
        }
        self.batches
            .push((start..self.indices.len() as u32, instances));
    }
    fn ball(
        &mut self,
        instances: Range<u32>,
        cols: usize,
        rows: usize,
        f: impl Fn(f32, f32, f32) -> Vec3,
    ) {
        self.surface(instances, cols, rows, false, |u, v, _| {
            let (a, b) = ((u - 0.5) * TAU, (v - 0.5) * (PI - 0.0002));
            (f(a.sin() * b.cos(), b.sin(), a.cos() * b.cos()), [u, v])
        })
    }
    pub fn new() -> Self {
        let mut mesh = Self {
            vertices: vec![],
            indices: vec![],
            batches: vec![],
            cat: 0..0,
            corgi: 0..0,
            cat_tail: 0..0,
        };
        mesh.ball(0..1, 64, 48, |x, y, z| {
            vec3(
                x * (1. - 0.06 * y),
                y * (1.06 - 0.06 * y * y),
                z * (1. - 0.095 * y * y),
            )
        });
        mesh.ball(1..2, 112, 72, |x, y, z| {
            let cheek = bell((y + 0.38) / 0.38);
            let muzzle = bell((x.abs() - 0.103) / 0.162) * bell((y + 0.34) / 0.20);
            let socket = bell((x.abs() - 0.43) / 0.21) * bell((y + 0.08) / 0.24);
            vec3(
                x * (1. + 0.072 * cheek - 0.046 * y),
                y * (1.07 - 0.07 * y * y),
                z * (1. + 0.076 * cheek)
                    + if z > 0. {
                        0.097 * muzzle - 0.026 * socket
                    } else {
                        0.
                    },
            )
        });
        let edge = [
            [
                [-0.294, -0.06],
                [-0.256, -0.148],
                [0.199, -0.143],
                [0.235, -0.055],
            ],
            [
                [0.235, -0.055],
                [0.265, 0.018],
                [0.205, 0.302],
                [0.152, 0.342],
            ],
            [
                [0.152, 0.342],
                [0.078, 0.402],
                [-0.338, 0.037],
                [-0.294, -0.06],
            ],
        ];
        mesh.ears(edge, vec3(0.012, 0.068, 0.), 0.44);
        let tail = mesh.vertices.len();
        mesh.surface(13..14, 22, 46, true, |_, _, _| (Vec3::ZERO, [0., 0.]));
        mesh.cat_tail = tail..mesh.vertices.len();
        mesh.cat = 0..mesh.batches.len();
        mesh.corgi();
        mesh.corgi = mesh.cat.end..mesh.batches.len();
        mesh.ball(4..5, 32, 18, |x, y, z| vec3(x * (1. + 0.39 * y), y, z));
        mesh.ball(5..9, 28, 20, |x, y, z| {
            vec3(x * (1. + 0.12 * y), y, z * (1. + 0.12 * y))
        });
        mesh.ball(9..13, 48, 28, |x, y, z| {
            let toes = bell((x.abs() - 0.31) / 0.063) * bell((y + 0.12) / 0.59);
            vec3(
                x,
                y * (1.12 - 0.12 * y * y),
                z * if z > 0. { 1. - 0.135 * toes } else { 1. },
            )
        });
        mesh
    }
    fn ears(&mut self, edge: [[[f32; 2]; 4]; 3], pivot: Vec3, height: f32) {
        let lip = [
            [0.001, 0.032],
            [0.24, 0.038],
            [0.41, 0.060],
            [0.53, 0.094],
            [0.60, 0.124],
            [0.68, 0.150],
            [0.765, 0.15],
            [0.85, 0.132],
            [0.924, 0.106],
            [0.977, 0.069],
            [1., 0.022],
            [0.99, -0.027],
            [0.932, -0.063],
            [0.84, -0.092],
            [0.65, -0.128],
            [0.42, -0.15],
            [0.22, -0.162],
            [0.001, -0.168],
        ];
        self.surface(2..4, 72, lip.len() - 1, true, |u, _, j| {
            let [r, z] = lip[j];
            let k = ((u * 3.) as usize).min(2);
            let [a, b, c, d] = edge[k].map(|[x, y]| vec3(x, y, 0.));
            let p = cubic(a, b, c, d, u * 3. - k as f32);
            let h = pivot.y + (p.y - pivot.y) * r;
            (
                vec3(pivot.x + (p.x - pivot.x) * r, h, z - 0.19 * h),
                [if j < 10 { r } else { 2. - r }, (h + 0.09) / height],
            )
        });
    }
    fn corgi(&mut self) {
        // A long barrel that ends in two round cheeks with a cleft between.
        self.ball(0..1, 112, 72, |x, y, z| {
            let rear = (-z).max(0.).powi(2);
            let cheek = bell((x.abs() - 0.32) / 0.32) * bell((y + 0.08) / 0.47);
            let cleft = bell(x / 0.14) * bell((y + 0.18) / 0.58);
            vec3(
                x * (1. + 0.32 * z * z - 0.06 * y + 0.07 * rear * cheek),
                y * (1. + 0.31 * z * z) - 0.048 * rear * cheek,
                z - rear * (0.105 * cheek - 0.128 * cleft),
            )
        });
        self.ball(1..2, 128, 84, |x, y, z| {
            let cheek = bell((y + 0.36) / 0.34);
            let snout = bell((x / 0.406).powi(2)) * bell((y + 0.40) / 0.37);
            let socket = bell((x.abs() - 0.48) / 0.21) * bell((y + 0.05) / 0.23);
            vec3(
                x * (1. + 0.105 * cheek - 0.02 * y),
                y * (1.07 - 0.07 * y * y),
                z * (1. + 0.04 * cheek + z.max(0.) * (0.39 * snout - 0.045 * socket)),
            )
        });
        self.ears(
            [
                [[-0.28, 0.01], [-0.27, -0.17], [0.20, -0.18], [0.27, 0.02]],
                [[0.27, 0.02], [0.34, 0.22], [0.31, 0.59], [0.19, 0.61]],
                [[0.19, 0.61], [0.07, 0.63], [-0.29, 0.19], [-0.28, 0.01]],
            ],
            vec3(0.043, 0.205, 0.),
            0.7,
        );
        self.ball(14..15, 28, 18, |x, y, z| vec3(x, y, z - 0.32 * y * y));
        // Sweep a few soft locks up from the sides of the bobtail.
        self.ball(13..14, 64, 48, |x, y, z| {
            let t = 0.5 + 0.5 * y;
            let tip = t.powi(8);
            let lock = |d| bell(vec3(x, y, z).distance(d) / 0.42);
            let sides = lock(vec3(0.97, 0.18, 0.04)) + lock(vec3(-0.96, 0.09, -0.24));
            let tuft = sides + lock(vec3(0.26, 0.28, -0.92)) + lock(vec3(-0.54, 0., 0.84));
            let r = 1. + 0.21 * tuft;
            vec3(
                x * r + 0.43 * tip,
                t + 0.18 * tuft,
                z * r + 0.58 * tip + 0.13 * sides,
            )
        });
    }
    pub fn batches(&self, pet: Pet) -> impl Iterator<Item = &(Range<u32>, Range<u32>)> {
        let parts = match pet {
            Pet::Cat => &self.cat,
            Pet::Corgi => &self.corgi,
        };
        self.batches[parts.clone()]
            .iter()
            .chain(&self.batches[self.corgi.end..])
    }
    // Parallel transport keeps the rings smooth through tight bends and the sleeping curl.
    pub fn update_cat_tail(&mut self, rig: &Rig) -> [Vec3; 4] {
        let p = &rig.knots;
        let centers: [Vec3; 41] = std::array::from_fn(|i| {
            let t = i as f32 * 6. / 40.;
            let j = (t as usize).min(5);
            let (a, b, c, d) = (p[j.saturating_sub(1)], p[j], p[j + 1], p[(j + 2).min(6)]);
            cubic(b, b + (c - a) / 6., c - (d - b) / 6., c, t - j as f32)
        });
        let mut axis = Vec3::X;
        let rings: [_; 47] = std::array::from_fn(|j| {
            let i = j.min(40);
            let t = i as f32 / 40.;
            let d = (centers[(i + 1).min(40)] - centers[i.saturating_sub(1)]).normalize();
            if axis.dot(d).abs() > 0.98 {
                axis = if d.y.abs() < 0.95 { Vec3::Y } else { Vec3::Z }
            }
            let a = axis.cross(d).normalize();
            let b = d.cross(a);
            axis = b;
            let r = rig.tail_width * (0.185 - 0.079 * t + 0.036 * bell((t - 0.68) / 0.24));
            let (s, c) = ((j - i) as f32 * (PI - 0.0001) / 12.).sin_cos();
            (
                centers[i] + d * r * s,
                b * r * c,
                a * r * c,
                t * 0.914 + 0.086 * s,
            )
        });
        let vertices = &mut self.vertices[self.cat_tail.clone()];
        fill(vertices, 22, 46, true, |u, _, j| {
            let (p, a, b, t) = rings[j];
            let (s, c) = (TAU * u).sin_cos();
            (p + c * a + s * b, [u, t])
        });
        [centers[10], centers[20], centers[30], centers[40]]
    }
}
