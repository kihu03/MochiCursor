use mochi_core::{Cat, Coat, Pet, Vec2};
use mochi_render::{Renderer, SPAN, Style};

const DESK: [f32; 4] = [0., 0., 1920., 1040.];

/// Share of Mochi's opaque pixels that lie outside the usable screen.
fn cut(gpu: &mut Renderer, cat: &Cat) -> f32 {
    let f = cat.frame();
    let side = (2. * SPAN * f.pixels) as usize;
    let mut image = vec![0; 4 * side * side];
    let half = side as f32 * 0.5;
    let style = Style {
        coat: Coat::Ginger,
        outline: false,
        dark: false,
    };
    gpu.draw(
        f.pose,
        style,
        half / f.pixels,
        0.86,
        side as u32,
        &mut image,
    )
    .unwrap();
    let ground = 0.86 * f.pose.elevation().cos() * f.pixels;
    let corner = f.origin - Vec2::new(half, half + ground);
    let (mut all, mut out) = (0, 0);
    for y in 0..side {
        for x in 0..side {
            if image[4 * (y * side + x) + 3] > 190 {
                let p = corner + Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                all += 1;
                out += (p.x < DESK[0] || p.y < DESK[1] || p.x > DESK[2] || p.y > DESK[3]) as i32;
            }
        }
    }
    out as f32 / all as f32
}

#[test]
fn mochi_is_never_cut_off_at_the_edges_of_the_screen() {
    check_screen_edges(Pet::Cat);
}
#[test]
fn corgi_is_never_cut_off_at_the_edges_of_the_screen() {
    check_screen_edges(Pet::Corgi);
}
fn check_screen_edges(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let mut bad = Vec::new();
    for px in [18., 26., 36., 48., 64.] {
        for (x, y) in [
            (0., 0.),
            (1919., 0.),
            (0., 1039.),
            (1919., 1039.),
            (960., 0.),
            (960., 1039.),
            (0., 520.),
            (1919., 520.),
        ] {
            for run in [false, true] {
                let (from, to) = (Vec2::new(960., 520.), Vec2::new(x, y));
                let mut cat = Cat::new(from);
                cat.set_pet(pet);
                cat.layout(px, 14., DESK);
                for i in 1..=45 {
                    let u = i as f32 / 45.;
                    cat.point(from.lerp(to, u * u * (3. - 2. * u)));
                    cat.advance(1. / 60.);
                    if run && i == 38 {
                        cat.click(to);
                    }
                }
                let mut check = |cat: &Cat, when: String| {
                    let part = cut(&mut gpu, cat);
                    if part > 0.005 {
                        bad.push(format!("{px} {to} run {run} {when}: {:.1}%", part * 100.));
                    }
                };
                for k in 0..90 {
                    cat.point(to);
                    cat.advance(1. / 60.);
                    if k % 5 == 0 {
                        check(&cat, format!("arriving {k}"));
                    }
                }
                cat.click(to);
                for k in 0..50 {
                    cat.advance(1. / 60.);
                    if k % 3 == 0 {
                        check(&cat, format!("clicked {k}"));
                    }
                }
                for k in 0..10 {
                    for _ in 0..60 {
                        cat.advance(1. / 60.);
                    }
                    check(&cat, format!("resting {k}"));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} cut frames: {:#?}",
        bad.len(),
        &bad[..bad.len().min(12)]
    );
}

#[test]
fn hanging_at_an_edge_keeps_mochi_whole_and_letting_go_does_not_throw_it() {
    check_hanging_at_edges(Pet::Cat);
}
#[test]
fn hanging_at_an_edge_keeps_corgi_whole_and_letting_go_does_not_throw_it() {
    check_hanging_at_edges(Pet::Corgi);
}
fn check_hanging_at_edges(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let mut bad = Vec::new();
    for (x, y) in [
        (900., 1039.),
        (1919., 1039.),
        (0., 1039.),
        (1919., 500.),
        (0., 500.),
        (900., 960.),
        (900., 0.),
    ] {
        let mut dot = Vec2::new(900., 500.);
        let mut cat = Cat::new(dot);
        cat.set_pet(pet);
        cat.layout(48., 14., DESK);
        cat.hold(true);
        for _ in 0..70 {
            cat.advance(1. / 60.);
        }
        let from = dot;
        let mut worst = 0f32;
        for k in 1..=110 {
            dot = from.lerp(Vec2::new(x, y), (k as f32 / 45.).min(1.));
            cat.point(dot);
            cat.advance(1. / 60.);
            if k % 5 == 0 {
                worst = worst.max(cut(&mut gpu, &cat));
            }
        }
        cat.hold(false);
        let head = |cat: &Cat| {
            let f = cat.frame();
            f.project(mochi_core::Rig::new(f.pose).head.center)
        };
        let mut last = head(&cat);
        let mut throw = 0f32;
        for _ in 0..90 {
            cat.advance(1. / 60.);
            throw = throw.max(head(&cat).distance(last));
            last = head(&cat);
        }
        // The paws reach right to the edge there.
        if worst > 0.09 || throw > 26. {
            bad.push(format!("{x} {y}: {:.1}% cut, {throw:.0} px", worst * 100.));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
