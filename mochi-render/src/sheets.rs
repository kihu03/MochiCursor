use super::{Coat, Pose, Renderer, Result, Style};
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
            let mut a = 0.74 * (-((r - 6.).max(0.) / 5.).powi(2)).exp() * (15. - r).clamp(0., 1.);
            let mut c = [255. * a, 5. * a, 32. * a];
            for (radius, rgb) in [
                (7.4, [255., 242., 245.]),
                (6.4, [84., 0., 15.]),
                (5.36, [255., 0., 20.]),
                (2.05, [255., 251., 241.]),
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
    let (side, cols, rows): (usize, usize, usize) = match which {
        "headings" => (429, 4, 2),
        "poses" => (440, 4, 2),
        "coats" => (383, 5, 2),
        "laser" => (150, 4, 2),
        "overview" => (390, 2, 1),
        _ => return Err("expected headings, poses, coats, laser or overview".into()),
    };
    let dot = which == "laser";
    let mut renderer = if dot { None } else { Some(Renderer::new()?) };
    let w = side * cols;
    let h = side * rows;
    let mut rgb = vec![0; 3 * w * h];
    let mut tile = vec![0; 4 * side * side];
    for i in 0..cols * rows {
        let (pose, coat, span, cy, dark) = cell(which, i);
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
        let d = if (dot && i >= cols) || (!dot && dark) {
            64
        } else {
            32
        };
        let cursor = laser(d as u32);
        let cx = if dot { side / 2 } else { side / 11 };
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
                if dot || which == "overview" {
                    let u = (x + d / 2).wrapping_sub(cx);
                    let v = (y + d / 2).wrapping_sub(side / 2);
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
