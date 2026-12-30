use mochi_core::{Cat, Coat, Pet, Pose, Vec2};
use mochi_render::{Renderer, SPAN, Style};

const DESK: [f32; 4] = [-1920., 0., 1920., 1040.];
/// The laser dot and its glow at 100% scaling.
const DOT: f32 = 11.;

struct Hand {
    seed: u32,
    at: Vec2,
}
impl Hand {
    fn random(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Opaque cat pixels under the dot, looking only at frames where they are close.
fn touching(gpu: &mut Renderer, image: &mut [u8], cat: &Cat, dot: Vec2) -> bool {
    under(gpu, image, cat, dot, DOT)
}
fn under(gpu: &mut Renderer, image: &mut [u8], cat: &Cat, dot: Vec2, radius: f32) -> bool {
    let f = cat.frame();
    let side = image.len().isqrt() / 2;
    let half = side as f32 * 0.5;
    let ground = 0.86 * f.pose.elevation().cos() * f.pixels;
    let local = dot - f.origin + Vec2::new(half, half + ground);
    if local.x < -DOT
        || local.y < -DOT
        || local.x > side as f32 + DOT
        || local.y > side as f32 + DOT
    {
        return false;
    }
    let style = Style {
        coat: Coat::Ginger,
        outline: false,
        dark: false,
    };
    // Hearts and Zs may float past the dot; only the cat itself counts. Zs
    // rise from time zero on, so go back some whole breaths before that.
    let breaths = if f.pose.sleep > 0.8 { 1300. } else { 0. };
    let pose = Pose {
        love: 0.,
        time: f.pose.time - breaths * std::f32::consts::TAU / 2.11,
        ..f.pose
    };
    gpu.draw(pose, style, half / f.pixels, 0.86, side as u32, image)
        .unwrap();
    for y in 0..side {
        for x in 0..side {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            // The ground shadow is never this opaque.
            if p.distance(local) < radius && image[4 * (y * side + x) + 3] > 190 {
                return true;
            }
        }
    }
    false
}

/// Touching frames when the screen shows Mochi `late` frames behind the hand.
fn play(pet: Pet, gpu: &mut Renderer, pixels: f32, seed: u32, late: usize) -> (usize, Vec<String>) {
    let side = (2. * SPAN * pixels) as usize;
    let mut image = vec![0; 4 * side * side];
    let (mut bad, mut frames, mut allowed) = (Vec::new(), 0, 0);
    let mut hand = Hand {
        seed,
        at: Vec2::new(0., 520.),
    };
    let mut cat = Cat::new(hand.at);
    cat.set_pet(pet);
    cat.layout(pixels, 14., DESK);
    for step in 0..64 {
        // Flicks, slow drags straight at Mochi, corners, clicks and long rests.
        let from = hand.at;
        let kind = step % 8;
        let reach = [500., 120., 60., 260., 30., 1900., 160., 90.][kind];
        let mut to =
            from + Vec2::from_angle(hand.random() * std::f32::consts::TAU) * reach * hand.random();
        if matches!(kind, 1 | 3 | 6) {
            to = from + (cat.frame().origin - Vec2::Y * 30. - from).normalize_or_zero() * reach;
        }
        to = to.clamp(Vec2::new(DESK[0], DESK[1]), Vec2::new(DESK[2], DESK[3]));
        let time = [0.15, 0.5, 0.3, 0.12, 0.2, 0.3, 1.0, 0.4][kind];
        let moving = (time * 60.) as usize;
        let rest = if step % 20 == 19 {
            540
        } else {
            12 + (hand.random() * 50.) as usize
        };
        let path = |i: usize| {
            let u = (i as f32 / moving as f32).min(1.);
            from.lerp(to, u * u * (3. - 2. * u))
        };
        for i in 1..=moving + rest {
            hand.at = path(i);
            if i == moving + 2 && step % 3 == 0 {
                cat.click(hand.at);
            } else {
                cat.point(hand.at);
            }
            cat.advance(1. / 60.);
            frames += 1;
            allowed += cat.touched() as usize;
            // A resting pose changes slowly, so sample it.
            let settled = i > moving + 90 && i % 15 != 0;
            if !settled && !cat.touched() && touching(gpu, &mut image, &cat, path(i + late)) {
                let jump = cat.frame().pose.jump.is_some();
                bad.push(format!("step {step} frame {i}/{moving} jump {jump}"));
            }
        }
    }
    // Nothing here strokes, holds or shakes Mochi for long.
    assert!(allowed * 10 < frames, "{allowed} of {frames} may touch");
    (frames, bad)
}

#[test]
fn the_dot_never_touches_mochi() {
    check_dot(Pet::Cat);
}
#[test]
fn the_dot_never_touches_corgi() {
    check_dot(Pet::Corgi);
}
fn check_dot(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    for (pixels, seed) in [
        (18., 9),
        (26., 13),
        (36., 3),
        (48., 7),
        (48., 11),
        (64., 5),
        (64., 21),
        (36., 33),
        (48., 45),
        (64., 57),
    ] {
        let (_, bad) = play(pet, &mut gpu, pixels, seed, 0);
        assert!(
            bad.is_empty(),
            "size {pixels}: {} frames, first {:?}",
            bad.len(),
            &bad[..bad.len().min(6)]
        );
    }
}

/// The system draws the dot at once but Mochi a frame later. A sudden dash at
/// Mochi cannot be foreseen, so this is kept rare rather than impossible.
#[test]
fn a_late_screen_rarely_shows_a_touch() {
    check_latency(Pet::Cat);
}
#[test]
fn a_late_screen_rarely_shows_corgi_touching_the_dot() {
    check_latency(Pet::Corgi);
}
fn check_latency(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let (frames, bad) = play(pet, &mut gpu, 48., 7, 1);
    println!("{} of {frames} late frames touch", bad.len());
    assert!(bad.len() * 100 < frames, "{} of {frames}", bad.len());
}

#[test]
fn rolling_on_the_spot_stays_clear_of_the_dot() {
    check_roll(Pet::Cat);
}
#[test]
fn corgi_rolling_on_the_spot_stays_clear_of_the_dot() {
    check_roll(Pet::Corgi);
}
fn check_roll(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let mut bad = Vec::new();
    for pixels in [18., 26., 36., 48., 64.] {
        let side = (2. * SPAN * pixels) as usize;
        let mut image = vec![0; 4 * side * side];
        let mut cat = Cat::new(Vec2::new(0., 520.));
        cat.set_pet(pet);
        cat.layout(pixels, 14., DESK);
        for i in 0..8 {
            let dot = Vec2::new(0., 520.) + Vec2::from_angle(i as f32 * 0.785) * 300.;
            cat.point(dot);
            for _ in 0..300 {
                cat.advance(1. / 60.);
            }
            cat.wheel(-1.);
            for k in 0..100 {
                cat.advance(1. / 60.);
                if touching(&mut gpu, &mut image, &cat, dot) {
                    bad.push(format!("{pixels} way {i} frame {k}"));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} frames: {:?}",
        bad.len(),
        &bad[..bad.len().min(9)]
    );
}

#[test]
fn nothing_covers_the_dot_that_holds_mochi_by_the_scruff() {
    check_hang(Pet::Cat);
}
#[test]
fn nothing_covers_the_dot_that_holds_corgi_by_the_scruff() {
    check_hang(Pet::Corgi);
}
fn check_hang(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let mut bad = Vec::new();
    for pixels in [18., 26., 36., 48., 64.] {
        let side = (2. * SPAN * pixels) as usize;
        let mut image = vec![0; 4 * side * side];
        let mut dot = Vec2::new(0., 520.);
        let mut cat = Cat::new(dot);
        cat.set_pet(pet);
        cat.layout(pixels, 14., DESK);
        cat.hold(true);
        for k in 0..240 {
            // Held still, then swung from side to side, then let go.
            if k > 24 && k < 170 {
                dot.x += 12. * (k as f32 * 0.09).cos();
            }
            if k == 200 {
                cat.hold(false);
            }
            cat.point(dot);
            cat.advance(1. / 60.);
            // The dot without its glow, once Mochi has been picked up.
            if k > 50 && under(&mut gpu, &mut image, &cat, dot, 6.) {
                let swing = cat.frame().pose.swing;
                bad.push(format!("{pixels} at {k}, {swing:.2}, {:?}", cat.act()));
            }
        }
    }
    assert!(bad.is_empty(), "{} frames: {bad:?}", bad.len());
}

#[test]
fn dragging_corgi_to_an_edge_leaves_the_dot_visible() {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let mut bad = Vec::new();
    for px in [18., 26., 36., 48., 64.] {
        let side = (2. * SPAN * px) as usize;
        let mut image = vec![0; 4 * side * side];
        for (x, y) in [
            (0., 0.),
            (900., 0.),
            (0., 550.),
            (1919., 500.),
            (900., 1039.),
            (1919., 1039.),
        ] {
            let start = Vec2::new(900., 500.);
            let mut cat = Cat::new(start);
            cat.set_pet(Pet::Corgi);
            cat.layout(px, 14., [0., 0., 1920., 1040.]);
            cat.hold(true);
            let mut last_head = None;
            for k in 0..150 {
                let dot = start.lerp(Vec2::new(x, y), ((k as f32 - 25.) / 90.).clamp(0., 1.));
                cat.point(dot);
                cat.advance(1. / 60.);
                let frame = cat.frame();
                let head = frame.project(mochi_core::Rig::new(frame.pose).head.center);
                if let Some(prev) = last_head {
                    // The hand and the dot are as large for a tiny pet.
                    assert!(
                        head.distance(prev) < px.max(30.),
                        "jump at {px} px, {x} {y}, frame {k}"
                    );
                }
                last_head = Some(head);
                if cat.act() == Some(mochi_core::Act::Hang)
                    && under(&mut gpu, &mut image, &cat, dot, 6.)
                {
                    bad.push((px, x, y, k, cat.frame().pose.hang));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} frames: {:?}",
        bad.len(),
        &bad[..bad.len().min(25)]
    );
}

#[test]
fn somersaults_on_the_run_stay_clear_of_the_dot() {
    check_moving_roll(Pet::Cat);
}
#[test]
fn corgi_somersaults_on_the_run_stay_clear_of_the_dot() {
    check_moving_roll(Pet::Corgi);
}
fn check_moving_roll(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let side = (2. * SPAN * 48.) as usize;
    let mut image = vec![0; 4 * side * side];
    let mut bad = Vec::new();
    for i in 0..8 {
        for speed in [120., 500., 1100.] {
            let mut dot = Vec2::new(0., 520.);
            let mut cat = Cat::new(dot);
            cat.set_pet(pet);
            cat.layout(48., 14., [-4000., -4000., 4000., 4000.]);
            for _ in 0..60 {
                cat.advance(1. / 60.);
            }
            for k in 0..150 {
                if k % 6 == 0 {
                    cat.wheel(-1.);
                }
                // There, a stop, and straight back.
                let way = [1., 0., -1.][k / 50];
                dot += Vec2::from_angle(i as f32 * 0.785) * way * speed / 60.;
                cat.point(dot);
                cat.advance(1. / 60.);
                if !cat.touched() && touching(&mut gpu, &mut image, &cat, dot) {
                    bad.push(format!("way {i} at {speed} frame {k}"));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} frames: {:?}",
        bad.len(),
        &bad[..bad.len().min(12)]
    );
}
