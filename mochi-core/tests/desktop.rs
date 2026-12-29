use mochi_core::{Cat, Vec2};
use std::f32::consts::FRAC_PI_4;

fn direction(i: i32) -> Vec2 {
    let a = i as f32 * FRAC_PI_4;
    Vec2::new(a.sin(), a.cos())
}

#[test]
fn stopping_the_pointer_never_reverses_the_heading() {
    for hz in [30, 60, 144] {
        for direction_index in 0..8 {
            for distance in [20., 40., 60., 100., 300.] {
                let mut cat = Cat::new(Vec2::ZERO);
                let to = direction(direction_index) * distance;
                cat.point(to);
                let mut sign = 0.;
                let mut moved = false;
                for _ in 0..hz * 2 {
                    let prev = cat.frame();
                    cat.advance(1. / hz as f32);
                    let frame = cat.frame();
                    let delta = (frame.pose.yaw - prev.pose.yaw).sin();
                    if delta.abs() > 0.00001 {
                        assert!(
                            sign * delta >= 0.,
                            "{hz} Hz, {distance} px, {direction_index}"
                        );
                        sign = delta.signum();
                    }
                    moved |= prev.origin.distance(frame.origin) > 0.01;
                }
                assert!(moved);
                let at = cat.frame();
                cat.advance(1. / hz as f32);
                assert!(at.origin.distance(cat.frame().origin) < 0.01);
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
fn the_dot_stays_clear_through_rest_and_sleep_and_movement_wakes_mochi() {
    let p = Vec2::new(-1580., -444.);
    let mut cat = Cat::new(p);
    tick(&mut cat, 4.);
    assert!(cat.frame().pose.loaf > 0.95);
    assert!(cat.frame().pose.sleep < 0.01);
    tick(&mut cat, 5.);
    assert!(cat.frame().pose.sleep > 0.99);
    assert!(cat.frame().origin.x - p.x > 1.45 * cat.frame().pixels);
    cat.point(p + Vec2::X * 2.);
    tick(&mut cat, 0.45);
    assert!(cat.frame().pose.loaf < 0.05 && cat.frame().pose.sleep < 0.05);
}

#[test]
fn a_monitor_jump_settles_near_the_dot_at_the_new_scale() {
    let start = Vec2::new(3810., 1500.);
    let end = Vec2::new(-2400., -220.);
    let mut cat = Cat::new(start);
    cat.layout(144., -1., 1.);
    cat.point(end);
    tick(&mut cat, 2.5);
    let f = cat.frame();
    assert!((f.origin - end).length() < 2.2 * f.pixels);
    assert!(end.x - f.origin.x > 1.45 * f.pixels);
    assert!(f.pose.walk < 0.01);
    assert_eq!(f.pixels, 144.);
}

#[test]
fn settings_round_trip_and_reject_incomplete_or_damaged_data() {
    use mochi_core::{Coat, Settings, Size};
    let s = Settings {
        coat: Coat::Calico,
        size: Size::Large,
        outline: true,
        laser: false,
        startup: true,
    };
    assert_eq!(Settings::decode(Some(&s.encode())), s);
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
fn pounce_lands_on_the_clicked_point_across_eight_bearings() {
    use mochi_core::Rig;
    for i in 0..8 {
        let mut cat = Cat::new(Vec2::new(-300., 70.));
        let aim = cat.frame().origin + direction(i) * 270.;
        cat.click(aim);
        let mut grounded = 0;
        for _ in 0..230 {
            cat.advance(1. / 144.);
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
                    let hit = rig.paws[..2].iter().any(|paw| {
                        let p = paw.center;
                        let pixel = frame.project(p.with_y(0.));
                        (p.y - 0.133).abs() < 0.002 && pixel.distance(aim) < 0.05
                    });
                    assert!(hit, "{i} at {t}");
                    grounded += 1;
                }
            }
        }
        assert!(grounded > 6);
        assert!(cat.frame().pose.jump.is_none());
    }
}
