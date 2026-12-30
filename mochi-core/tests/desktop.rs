use mochi_core::{Cat, Pet, Vec2};
use std::f32::consts::FRAC_PI_4;

fn direction(i: i32) -> Vec2 {
    let a = i as f32 * FRAC_PI_4;
    Vec2::new(a.sin(), a.cos())
}

#[test]
fn stopping_the_pointer_never_reverses_the_heading() {
    check_stopping(Pet::Cat);
}
#[test]
fn stopping_the_pointer_never_reverses_corgi() {
    check_stopping(Pet::Corgi);
}
fn check_stopping(pet: Pet) {
    for hz in [30, 60, 144] {
        for direction_index in 0..8 {
            for distance in [20., 40., 60., 100., 300.] {
                let mut cat = Cat::new(Vec2::ZERO);
                cat.set_pet(pet);
                let to = direction(direction_index) * distance;
                cat.point(to);
                let mut sign = 0.;
                for k in 0..hz * 2 {
                    let prev = cat.frame();
                    cat.advance(1. / hz as f32);
                    let frame = cat.frame();
                    let delta = (frame.pose.yaw - prev.pose.yaw).sin();
                    // It may change its mind once while dodging a dot that landed on it.
                    if delta.abs() > 0.00001 && k * 10 >= hz {
                        assert!(
                            sign * delta >= 0.,
                            "{hz} Hz, {distance} px, {direction_index}"
                        );
                        sign = delta.signum();
                    }
                }
                let at = cat.frame();
                cat.advance(1. / hz as f32);
                // Breathing may nudge it a hair further from the dot, no more.
                let creep = at.origin.distance(cat.frame().origin);
                assert!(creep < 0.5, "{hz} {distance} {direction_index}: {creep}");
                assert!(at.pose.walk < 0.01);
            }
        }
    }
}

fn tick(cat: &mut Cat, seconds: f32) {
    for _ in 0..(seconds * 60.) as usize {
        cat.advance(1. / 60.);
    }
}
#[test]
fn idle_leads_to_loaf_then_sleep_and_movement_wakes_mochi() {
    let p = Vec2::new(-1580., -444.);
    let mut cat = Cat::new(p);
    tick(&mut cat, 4.);
    assert!(cat.frame().pose.loaf > 0.95);
    assert!(cat.frame().pose.sleep < 0.01);
    tick(&mut cat, 5.);
    assert!(cat.frame().pose.sleep > 0.99);
    cat.point(p + Vec2::X * 2.);
    tick(&mut cat, 0.45);
    assert!(cat.frame().pose.loaf < 0.05 && cat.frame().pose.sleep < 0.05);
}

const DESK: [f32; 4] = [-1920., 0., 1920., 1040.];

/// Origin relative to the dot, in Mochi's own units.
fn gap(cat: &Cat, dot: Vec2) -> Vec2 {
    (cat.frame().origin - dot) / cat.frame().pixels
}
/// The dot is just outside Mochi's silhouette: close, but not touching.
fn beside(g: Vec2) -> bool {
    let y = g.y - 0.3;
    let r = Vec2::new(g.x / 1.2, y / if y > 0. { 1.6 } else { 0.85 }).length();
    (0.85..1.25).contains(&r)
}

#[test]
fn the_dot_leads_whichever_way_mochi_runs() {
    check_direction(Pet::Cat);
}
#[test]
fn the_dot_leads_whichever_way_corgi_runs() {
    check_direction(Pet::Corgi);
}
fn check_direction(pet: Pet) {
    let run = |way: Vec2| {
        let mut dot = Vec2::new(0., 520.);
        let mut cat = Cat::new(dot);
        cat.set_pet(pet);
        cat.layout(48., 14., DESK);
        for _ in 0..30 {
            dot += way * 12.;
            cat.point(dot);
            cat.advance(1. / 60.);
        }
        let running = cat.frame().pose.yaw;
        tick(&mut cat, 1.);
        (running, gap(&cat, dot))
    };
    // Up: Mochi shows its back and the dot is above its head.
    let (yaw, g) = run(-Vec2::Y);
    assert!(
        yaw.cos() < -0.95 && g.y > 1.65 && g.x.abs() < 0.3,
        "{yaw} {g}"
    );
    // Down: it faces the viewer and the dot is at its paws.
    let (yaw, g) = run(Vec2::Y);
    assert!(yaw.cos() > 0.95 && (-0.8..-0.4).contains(&g.y), "{yaw} {g}");
    // Sideways: the dot is in front of the nose, not behind or underneath.
    for side in [-1., 1.] {
        let (yaw, g) = run(Vec2::X * side);
        assert!(yaw.sin() * side > 0.9 && g.x * side < -0.95, "{yaw} {g}");
    }
}

#[test]
fn mochi_reaches_a_far_dot_in_a_third_of_a_second() {
    check_following(Pet::Cat);
}
#[test]
fn corgi_reaches_a_far_dot_in_a_third_of_a_second() {
    check_following(Pet::Corgi);
}
fn check_following(pet: Pet) {
    for hz in [30, 60, 144] {
        for i in 0..8 {
            let from = Vec2::new(0., 520.);
            let mut cat = Cat::new(from);
            cat.set_pet(pet);
            cat.layout(48., 14., DESK);
            let dot = from + direction(i) * 400.;
            cat.point(dot);
            for _ in 0..hz / 3 {
                cat.advance(1. / hz as f32);
            }
            let after = cat.frame().origin;
            tick(&mut cat, 1.);
            assert!(after.distance(cat.frame().origin) < 12., "{hz} {i}");
            assert!(beside(gap(&cat, dot)), "{hz} {i}");
        }
    }
}

#[test]
fn mochi_keeps_up_with_a_moving_hand() {
    check_speed(Pet::Cat);
}
#[test]
fn corgi_keeps_up_with_a_moving_hand() {
    check_speed(Pet::Corgi);
}
fn check_speed(pet: Pet) {
    let mut cat = Cat::new(Vec2::new(-900., 500.));
    cat.set_pet(pet);
    cat.layout(48., 14., DESK);
    for i in 0..60 {
        let dot = Vec2::new(-900. + i as f32 * 1200. / 60., 500.);
        cat.point(dot);
        cat.advance(1. / 60.);
        assert!(cat.frame().origin.distance(dot) < 130.);
    }
}

#[test]
fn small_moves_within_reach_do_not_drag_mochi_sideways() {
    let mut cat = Cat::new(Vec2::new(0., 500.));
    cat.layout(48., 14., DESK);
    tick(&mut cat, 0.5);
    let x = cat.frame().origin.x;
    for dx in [8., -8., 12., 0.] {
        cat.point(Vec2::new(dx, 500.));
        tick(&mut cat, 0.3);
        assert!((cat.frame().origin.x - x).abs() < 6.);
    }
}

#[test]
fn mochi_stays_on_the_screen_and_clear_of_a_dot_at_the_edge() {
    check_edges(Pet::Cat);
}
#[test]
fn corgi_stays_on_the_screen_and_clear_of_a_dot_at_the_edge() {
    check_edges(Pet::Corgi);
}
fn check_edges(pet: Pet) {
    for dot in [
        Vec2::new(-1919., 3.),
        Vec2::new(-300., 2.),
        Vec2::new(1918., 4.),
        Vec2::new(-1918., 1038.),
        Vec2::new(1918., 1038.),
    ] {
        let mut cat = Cat::new(Vec2::new(-300., 600.));
        cat.set_pet(pet);
        cat.layout(48., 14., DESK);
        cat.point(dot);
        tick(&mut cat, 2.);
        let o = cat.frame().origin;
        assert!(
            o.x - 0.85 * 48. >= DESK[0] && o.x + 0.85 * 48. <= DESK[2],
            "{dot}"
        );
        assert!(o.y - 1.7 * 48. >= DESK[1] && o.y <= DESK[3], "{dot}");
        // Under the top edge the dot is above the ears, not on the face.
        assert!(dot.y > 10. || o.y - dot.y > 1.6 * 48., "{dot}");
    }
}

#[test]
fn a_monitor_jump_settles_beside_the_dot_at_the_new_scale() {
    check_scale(Pet::Cat);
}
#[test]
fn corgi_settles_beside_the_dot_after_a_monitor_jump() {
    check_scale(Pet::Corgi);
}
fn check_scale(pet: Pet) {
    let end = Vec2::new(-2400., -220.);
    let mut cat = Cat::new(Vec2::new(3810., 1500.));
    cat.set_pet(pet);
    cat.layout(96., 14., [-3840., -1080., 0., 1080.]);
    cat.point(end);
    tick(&mut cat, 1.5);
    assert!(beside(gap(&cat, end)));
    assert!(cat.frame().pose.walk < 0.01);
    assert_eq!(cat.frame().pixels, 96.);
}

#[test]
fn a_click_is_answered_quickly_and_never_leaves_the_dot_behind() {
    check_click(Pet::Cat);
}
#[test]
fn corgi_answers_a_click_quickly_without_leaving_the_dot_behind() {
    check_click(Pet::Corgi);
}
fn check_click(pet: Pet) {
    for near in [true, false] {
        let mut dot = Vec2::new(200., 500.);
        let mut cat = Cat::new(dot);
        cat.set_pet(pet);
        cat.layout(48., 14., DESK);
        tick(&mut cat, 0.5);
        if !near {
            dot.x += 200.;
        }
        cat.click(dot);
        let busy = |cat: &Cat| {
            let p = cat.frame().pose;
            // The dot in reach is tapped, a far one is pounced on.
            assert!(if near {
                p.jump.is_none()
            } else {
                p.tap.is_none()
            });
            p.jump.or(p.tap).is_some()
        };
        let mut last = cat.frame().origin;
        let mut frames = 0;
        while busy(&cat) || frames == 0 {
            if frames > 6 {
                dot.x += 15.;
                cat.point(dot);
            }
            cat.advance(1. / 60.);
            let o = cat.frame().origin;
            assert!(o.distance(last) < 40., "{near}: jerk at {frames}");
            // A pounce needs its run-up first.
            let late = near || frames > 16;
            let behind = o.distance(dot);
            assert!(!late || behind < 200., "{near} {frames}: {behind} behind");
            last = o;
            frames += 1;
            assert!(frames < 40, "too slow for repeated clicks");
        }
        assert!(frames > 20, "{near}: nothing happened");
        tick(&mut cat, 0.5);
        assert!(beside(gap(&cat, dot)));
    }
}

#[test]
fn a_tap_puts_one_paw_next_to_the_dot_and_keeps_the_body_still() {
    check_tap(Pet::Cat);
}
#[test]
fn corgi_taps_next_to_the_dot_and_keeps_its_body_still() {
    check_tap(Pet::Corgi);
}
fn check_tap(pet: Pet) {
    use mochi_core::Rig;
    for i in 0..8 {
        let dot = Vec2::new(0., 520.) + direction(i) * 200.;
        let mut cat = Cat::new(Vec2::new(0., 520.));
        cat.set_pet(pet);
        cat.layout(48., 14., DESK);
        cat.point(dot);
        tick(&mut cat, 1.);
        let start = cat.frame().origin;
        cat.click(dot);
        let mut paw = f32::MAX;
        for k in 0..60 {
            // An impatient second click during the tap repeats it once.
            if k == 10 {
                cat.click(dot);
            }
            cat.advance(1. / 60.);
            let f = cat.frame();
            assert!(f.origin.distance(start) < 20., "{i}: steps back at {k}");
            if f.pose.tap.is_some() {
                for p in &Rig::new(f.pose).paws[..2] {
                    paw = paw.min(f.project(p.center).distance(dot));
                }
            }
            assert_eq!(f.pose.tap.is_some(), k < 59, "{i} {k}");
        }
        assert!((20. ..32.).contains(&paw), "{i}: {paw}");
    }
}

#[test]
fn settings_round_trip_and_reject_incomplete_or_damaged_data() {
    use mochi_core::{Coat, Settings, Size};
    let s = Settings {
        pet: Pet::Corgi,
        coat: Coat::Calico,
        size: Size::Large,
        outline: true,
        roam: true,
        laser: false,
        startup: true,
        sound: false,
    };
    assert_eq!(Settings::decode(Some(&s.encode())), s);
    let old = br#"{"coat":"Calico","size":"Large","outline":true,"laser":false,"startup":true,"sound":false}"#;
    assert_eq!(
        Settings::decode(Some(old)),
        Settings {
            pet: Pet::Cat,
            roam: false,
            ..s
        }
    );
    assert_eq!(Settings::default().pet, Pet::Cat);
    for broken in [
        None,
        Some(&b"{bad}"[..]),
        Some(&b"{}"[..]),
        Some(&[0xff][..]),
    ] {
        assert_eq!(Settings::decode(broken), Settings::default());
    }
    assert!(Settings::default().laser && !Settings::default().startup);
}

#[test]
fn pounce_lands_just_short_of_the_clicked_point_across_eight_bearings() {
    check_pounce(Pet::Cat);
}
#[test]
fn corgi_pounce_lands_just_short_of_the_clicked_point_across_eight_bearings() {
    check_pounce(Pet::Corgi);
}
fn check_pounce(pet: Pet) {
    use mochi_core::Rig;
    for i in 0..8 {
        let mut cat = Cat::new(Vec2::new(-300., 70.));
        cat.set_pet(pet);
        let aim = cat.frame().origin + direction(i) * 270.;
        cat.click(aim);
        let mut grounded = 0;
        for _ in 0..460 {
            cat.advance(1. / 288.);
            let frame = cat.frame();
            if let Some(t) = frame.pose.jump {
                let rig = Rig::new(frame.pose);
                if (0.34..0.59).contains(&t) {
                    for paw in &rig.paws[..2] {
                        assert!(paw.axes.z_axis.y < 0. && paw.axes.y_axis.y > 0.);
                    }
                    assert!(rig.head.axes.z_axis.y < 0.);
                }
                if (0.50..0.58).contains(&t) {
                    let short = rig.paws[..2]
                        .iter()
                        .map(|paw| frame.project(paw.center.with_y(0.)).distance(aim))
                        .fold(f32::MAX, f32::min);
                    // Half a paw plus the dot, and not much more.
                    let hit = (14. ..45.).contains(&short);
                    assert!(hit, "{i} at {t}: {short}");
                    grounded += 1;
                }
            }
        }
        assert!(grounded > 6);
        assert!(cat.frame().pose.jump.is_none());
    }
}

#[test]
fn a_resting_mochi_does_not_creep_or_jitter() {
    check_rest(Pet::Cat);
}
#[test]
fn a_resting_corgi_does_not_creep_or_jitter() {
    check_rest(Pet::Corgi);
}
fn check_rest(pet: Pet) {
    for i in 0..8 {
        let mut cat = Cat::new(Vec2::new(0., 520.));
        cat.set_pet(pet);
        cat.layout(48., 14., DESK);
        cat.point(Vec2::new(0., 520.) + direction(i) * 200.);
        tick(&mut cat, 1.);
        let start = cat.frame().origin;
        let (mut path, mut last) = (0., start);
        for _ in 0..90 {
            cat.advance(1. / 60.);
            path += last.distance(cat.frame().origin);
            last = cat.frame().origin;
        }
        assert!(path < 4., "{i}: {path}");
        // Lying down and curling up need room, but only once.
        tick(&mut cat, 9.);
        let asleep = cat.frame().origin;
        tick(&mut cat, 20.);
        assert!(asleep.distance(cat.frame().origin) < 2., "{i} asleep");
        assert!(cat.frame().pose.sleep > 0.99);
    }
}

#[test]
fn a_slow_drag_turns_mochi_around() {
    for hz in [30, 60, 144] {
        for speed in [25., 60., 120.] {
            for i in 0..8 {
                let way = direction(i);
                let mut dot = Vec2::new(0., 520.);
                let mut cat = Cat::new(dot);
                cat.layout(48., 14., DESK);
                // Arrive running the other way, rest, then come back slowly.
                dot -= way * 300.;
                cat.point(dot);
                tick(&mut cat, 1.);
                let start = cat.frame().origin;
                let mut stroked = false;
                for _ in 0..(300. / speed * hz as f32) as i32 {
                    dot += way * speed / hz as f32;
                    cat.point(dot);
                    cat.advance(1. / hz as f32);
                    stroked |= cat.touched();
                }
                // Slowly and straight at its head is a stroke, not a drag.
                if stroked {
                    assert_eq!(i % 4, 0);
                    continue;
                }
                let f = cat.frame();
                assert!((f.origin - start).dot(way) > 100.);
                let facing = Vec2::new(f.pose.yaw.sin(), f.pose.yaw.cos()).dot(way);
                assert!(facing > 0.8, "{hz} Hz, {speed} px/s, {i}: {facing}");
                assert!(f.pose.walk > 0.1, "{speed} px/s slides without steps");
            }
        }
    }
}

#[test]
fn dragging_away_after_a_click_never_makes_mochi_jump() {
    let mut worst = (0f32, String::new());
    for i in 0..8 {
        for wait in 0..30 {
            for (length, frames) in [(364., 14), (150., 10), (600., 20)] {
                for far in [true, false] {
                    let mut dot = Vec2::new(0., 520.);
                    let mut cat = Cat::new(dot);
                    cat.layout(48., 14., DESK);
                    dot += direction(i) * 200.;
                    cat.point(dot);
                    // Click on the run for a pounce, or after settling.
                    tick(&mut cat, if far { 0.04 } else { 1. });
                    cat.click(dot);
                    let mut last = cat.frame().origin;
                    for k in 0..wait + 70 {
                        let moving = (wait..wait + frames).contains(&k);
                        if moving {
                            dot -= direction(i) * length / frames as f32;
                        }
                        cat.point(dot);
                        cat.advance(1. / 60.);
                        let o = cat.frame().origin;
                        // With the hand still, any big step is a jump.
                        if !moving && k > wait + frames && o.distance(last) > worst.0 {
                            worst = (
                                o.distance(last),
                                format!("way {i} wait {wait} length {length} far {far} at {k}"),
                            );
                        }
                        last = o;
                    }
                }
            }
        }
    }
    assert!(worst.0 < 45., "{worst:?}");
}
