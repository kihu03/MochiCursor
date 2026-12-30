use super::{Coat, Pet, Pose, Renderer, Result, Style};
use mochi_core::{Rig, Size, Vec2, Vec3};
use std::{
    f32::consts::{FRAC_PI_4, PI},
    fs::File,
    io::BufWriter,
    path::Path,
};

/// The system cursor, demo and test sheets all use these premultiplied pixels.
pub fn laser(side: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity(side as usize * side as usize * 4);
    let scale = side as f32 / 32.;
    for y in 0..side {
        for x in 0..side {
            let center = (side / 2) as f32;
            let r = (x as f32 - center).hypot(y as f32 - center) / scale;
            let mut a = 0.6 * (-((r - 3.5).max(0.) / 3.2).powi(2)).exp() * (15. - r).clamp(0., 1.);
            let mut c = [255. * a, 5. * a, 32. * a];
            for (radius, rgb) in [
                (4.3, [120., 0., 16.]),
                (3.7, [255., 0., 20.]),
                (1.45, [255., 251., 241.]),
            ] {
                let k = ((radius - r) * scale + 0.5).clamp(0., 1.);
                a += k * (1. - a);
                for i in 0..3 {
                    c[i] += k * (rgb[i] - c[i]);
                }
            }
            data.extend([
                c[2].round() as u8,
                c[1].round() as u8,
                c[0].round() as u8,
                (a * 255.).round() as u8,
            ]);
        }
    }
    data
}

fn cell(which: &str, i: usize) -> (Pose, Coat, f32, f32, bool) {
    let mut p = Pose {
        time: 0.4,
        tilt: 0.035,
        ..Pose::default()
    };
    let mut coat = Coat::Ginger;
    let (mut span, mut cy, mut dark) = (1.50, 0.825, false);
    match which {
        "poses" => {
            p = Pose::default();
            span = 1.48;
            cy = 0.80;
            match i {
                0 => {
                    p.yaw = -0.48;
                    p.tilt = -0.068
                }
                1 => {
                    p.yaw = 1.13;
                    p.phase = 2.19;
                    p.walk = 1.
                }
                2 => {
                    p.yaw = -0.52;
                    p.loaf = 1.;
                    p.tilt = 0.07;
                    cy = 0.64
                }
                3 => {
                    p.yaw = -0.22;
                    p.loaf = 1.;
                    p.sleep = 1.;
                    cy = 0.51
                }
                8 | 9 => {
                    p.yaw = if i == 8 { -1.45 } else { 2.24 };
                    p.walk = 1.;
                    p.run = 1.;
                    p.phase = if i == 8 { 2.19 } else { 0.4 };
                }
                10 | 11 => {
                    p.yaw = 1.16;
                    p.tap = Some(if i == 10 { 0.1 } else { 0.175 });
                    p.aim = Vec3::new(-0.32, 0.14, 1.32);
                    span = 1.82;
                }
                _ => {
                    let jump = [0.165, 0.357, 0.553, 0.809][i - 4];
                    p.yaw = 1.07;
                    p.jump = Some(jump);
                    p.time = 0.55 + jump;
                    span = 1.785;
                    cy = 0.92
                }
            }
        }
        "tricks" => {
            p = Pose::default();
            (span, cy) = (1.93, 0.86);
            p.time = 0.9;
            p.beat = 1.1;
            p.yaw = -0.4;
            match i {
                0 => (p.yaw, p.stretch, p.mouth) = (0.9, 1., 1.6),
                1 => (p.hop, p.puff, p.mouth) = (0.6, 1., 0.5),
                2 => (p.yaw, p.curl, p.happy) = (1.57, 1., 1.),
                3 => (p.yaw, p.curl, p.happy, p.spin) = (1.57, 1., 1., 2.),
                4 => (p.swirl, p.sway) = (0.8, 0.14),
                5 => (p.flop, p.swirl, p.mouth) = (1., 1., 0.35),
                6 => (p.mouth, p.love) = (0.9, 1.),
                7 => (p.happy, p.love, p.loaf) = (1., 1., 1.),
                8 => (p.happy, p.dance) = (1., 1.),
                9 => (p.yaw, p.hang) = (0.25, 1.),
                10 => (p.yaw, p.hang, p.swing) = (-0.25, 1., 0.5),
                _ => (p.loaf, p.sleep, p.time) = (1., 1., 4.),
            }
        }
        "coats" => {
            dark = i >= 5;
            p.yaw = if dark { 1.12 } else { -0.48 };
            p.walk = if dark { 0.81 } else { 0. };
            p.tilt = if dark { 0.02 } else { -0.068 };
            p.phase = 2.31;
            coat = Coat::ALL[i % 5];
            span = 1.49;
            cy = 0.82;
        }
        "overview" => {
            p.yaw = -0.48;
            p.tilt = -0.068;
            span = 1.73;
            cy = 0.82;
            dark = i > 0
        }
        _ => {
            p.yaw = i as f32 * FRAC_PI_4;
            if p.yaw > PI {
                p.yaw -= 2. * PI
            }
        }
    }
    (p, coat, span, cy, dark)
}

fn background(x: usize, y: usize, side: usize, index: usize, dark: bool, dot: bool) -> [u8; 3] {
    if dot {
        return match index % 4 {
            0 => [255; 3],
            1 => [0; 3],
            2 => [255, 0, 0],
            _ => [
                [38, 58, 113],
                [252, 198, 35],
                [245, 61, 84],
                [251, 240, 219],
                [29, 192, 179],
                [25, 31, 44],
            ][(x / 9 + 3 * (y / 12) + (x + y) / 19) % 6],
        };
    }
    let (a, b) = if dark {
        ([55, 52, 73], [41, 40, 56])
    } else {
        ([248, 245, 248], [236, 233, 243])
    };
    std::array::from_fn(|i| ((a[i] * (side - y) + b[i] * y) / side) as u8)
}
fn over(bg: &mut [u8], fg: &[u8]) {
    for i in 0..3 {
        bg[i] = fg[2 - i].saturating_add(((bg[i] as u32 * (255 - fg[3] as u32) + 127) / 255) as u8);
    }
}
pub fn render_sheet(path: &Path, which: &str) -> Result<()> {
    let (pet, which) = match which.strip_prefix("corgi-") {
        Some(name @ ("headings" | "poses" | "tricks" | "overview")) => (Pet::Corgi, name),
        _ => (Pet::Cat, which),
    };
    let (side, cols, rows): (usize, usize, usize) = match which {
        "headings" => (429, 4, 2),
        "poses" => (440, 4, if pet == Pet::Corgi { 3 } else { 2 }),
        "tricks" => (400, 4, 3),
        "coats" => (383, 5, 2),
        "laser" => (150, 4, 2),
        "overview" => (390, 2, 1),
        "real-size" => (202, 8, 6),
        _ => return Err("expected headings, poses, tricks, overview (optionally prefixed corgi-), coats, laser or real-size".into()),
    };
    let dot = which == "laser";
    let mut renderer = if dot { None } else { Some(Renderer::new()?) };
    let w = side * cols;
    let h = side * rows;
    let mut rgb = vec![0; 3 * w * h];
    let mut tile = vec![0; 4 * side * side];
    for i in 0..cols * rows {
        let (mut pose, coat, mut span, cy, mut dark) = cell(which, i);
        pose.pet = pet;
        if which == "real-size" {
            let row = i / cols;
            dark = row >= 3;
            span = side as f32 * 0.5 / Size::ALL[row % 3].pixels();
            pose.pet = Pet::ALL[i % 2];
            pose.yaw = [0., -0.94, 1.57, 3.04][i % cols / 2];
            if i % cols / 2 == 2 {
                pose.walk = 1.;
                pose.run = 1.;
                pose.phase = 2.19;
            }
        }
        if pet == Pet::Corgi && matches!(which, "headings" | "poses") {
            span = span.max(1.64);
        }
        if let Some(gpu) = renderer.as_mut() {
            gpu.draw(
                pose,
                Style {
                    coat,
                    outline: false,
                    dark,
                },
                span,
                cy,
                side as u32,
                &mut tile,
            )?;
        }
        let holding = pet == Pet::Corgi && pose.hang > 0.;
        let d = if holding {
            48
        } else if (dot && i >= cols) || (!dot && dark) {
            64
        } else {
            32
        };
        let cursor = laser(d as u32);
        let (cx, cursor_y) = if holding {
            let rig = Rig::new(pose);
            let grip = pose.project(rig.scruff());
            let up = (grip - pose.project(rig.head.center)).normalize();
            let at = Vec2::splat(side as f32 / 2.)
                + (grip - pose.project(Vec3::Y * cy)) * (side as f32 / (2. * span))
                + up * 7.;
            (at.x.round() as usize, at.y.round() as usize)
        } else {
            (if dot { side / 2 } else { side / 11 }, side / 2)
        };
        for y in 0..side {
            for x in 0..side {
                let row = (i / cols) * side + y;
                let out = 3 * (row * w + (i % cols) * side + x);
                let pixel = &mut rgb[out..out + 3];
                pixel.copy_from_slice(&background(x, y, side, i, dark, dot));
                let src = 4 * (y * side + x);
                if !dot {
                    over(pixel, &tile[src..src + 4]);
                }
                if dot || which == "overview" || holding {
                    let u = (x + d / 2).wrapping_sub(cx);
                    let v = (y + d / 2).wrapping_sub(cursor_y);
                    if u < d && v < d {
                        over(pixel, &cursor[4 * (v * d + u)..]);
                    }
                }
            }
        }
    }
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png = encoder.write_header()?;
    png.write_image_data(&rgb)?;
    png.finish()?;
    Ok(())
}
