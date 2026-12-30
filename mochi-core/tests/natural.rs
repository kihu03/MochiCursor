//! Situations from real use that once looked wrong.
use mochi_core::{Act, Cat, Pet, Rig, Vec2};

const DESK: [f32; 4] = [0., 0., 1920., 1040.];

struct Scene {
    cat: Cat,
    dot: Vec2,
    dt: f32,
    /// Longest step of Mochi in one frame since it was last reset.
    step: f32,
    touched: usize,
    seen: Vec<Option<Act>>,
}
impl Scene {
    fn new(hz: f32) -> Self {
        let dot = Vec2::new(900., 500.);
        let mut cat = Cat::new(dot);
        cat.layout(48., 14., DESK);
        let mut scene = Self {
            cat,
            dot,
            dt: 1. / hz,
            step: 0.,
            touched: 0,
            seen: vec![],
        };
        scene.rest(1.);
        scene.reset();
        scene
    }
    fn reset(&mut self) {
        (self.step, self.touched) = (0., 0);
        self.seen.clear();
    }
    /// Go to `to` in `seconds`, evenly or slowing down like a hand does.
    fn go(&mut self, to: Vec2, seconds: f32, eased: bool) {
        let from = self.dot;
        let n = (seconds / self.dt).round().max(1.) as usize;
        for i in 1..=n {
            let u = i as f32 / n as f32;
            let u = if eased { u * u * (3. - 2. * u) } else { u };
            self.dot = from.lerp(to, u);
            self.frame();
        }
    }
    fn rest(&mut self, seconds: f32) {
        for _ in 0..(seconds / self.dt).round() as usize {
            self.frame();
        }
    }
    fn frame(&mut self) {
        let last = self.cat.frame().origin;
        self.cat.point(self.dot);
        self.cat.advance(self.dt);
        self.step = self.step.max(self.cat.frame().origin.distance(last));
        self.touched += self.cat.touched() as usize;
        if self.seen.last() != Some(&self.cat.act()) {
            self.seen.push(self.cat.act());
        }
    }
    fn gap(&self) -> f32 {
        self.cat.frame().origin.distance(self.dot)
    }
    fn paws(&self) -> [Vec2; 2] {
        let f = self.cat.frame();
        let paws = Rig::new(f.pose).paws;
        [f.project(paws[0].center), f.project(paws[1].center)]
    }
}
fn way(i: usize) -> Vec2 {
    Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4)
}

#[test]
fn only_a_slow_stroke_counts_as_petting() {
    for hz in [30., 60., 120., 144.] {
        // A click after a tiny slip is still a tap.
        let mut s = Scene::new(hz);
        s.go(s.dot - Vec2::Y, 0.02, false);
        s.rest(0.15);
        s.cat.click(s.dot);
        assert!(s.cat.frame().pose.tap.is_some(), "{hz}");
        for i in 0..8 {
            // Away and back over the place where Mochi was.
            let mut s = Scene::new(hz);
            let home = s.dot;
            s.go(home + way(i) * 300., 0.33, true);
            s.rest(1.);
            s.go(home, 0.5, true);
            s.rest(1.);
            assert_eq!(s.touched, 0, "{hz} Hz, back from {i}");
            // The hand settles on something next to Mochi.
            let mut s = Scene::new(hz);
            s.go(s.dot + way(i) * 57., 0.35, true);
            s.rest(1.);
            assert_eq!(s.touched, 0, "{hz} Hz, small move {i}");
        }
        let mut s = Scene::new(hz);
        s.go(s.dot - Vec2::Y * 225., 0.375, false);
        s.rest(1.);
        assert_eq!(s.touched, 0, "{hz} Hz, straight up");
    }
}

#[test]
fn moving_the_dot_during_a_roll_never_makes_mochi_leap() {
    check_moving_roll(Pet::Cat);
}
#[test]
fn moving_the_dot_during_a_roll_never_makes_corgi_leap() {
    check_moving_roll(Pet::Corgi);
}
fn check_moving_roll(pet: Pet) {
    for x in (800..=1150).step_by(25) {
        for y in (380..=550).step_by(17) {
            for wait in [0.1, 0.17, 0.4] {
                let mut s = Scene::new(60.);
                s.cat.set_pet(pet);
                s.cat.wheel(-1.);
                s.rest(wait);
                s.go(Vec2::new(x as f32, y as f32), 0.33, false);
                s.reset();
                s.rest(1.5);
                assert!(s.step < 45., "{x} {y} {wait}: {} px at once", s.step);
            }
        }
    }
    // Gone far away: Mochi gets going before it gets fast.
    let mut s = Scene::new(60.);
    s.cat.set_pet(pet);
    s.cat.wheel(-1.);
    s.rest(0.25);
    s.go(Vec2::new(1600., 350.), 0.25, false);
    let mut last = 0.;
    for _ in 0..60 {
        s.step = 0.;
        s.frame();
        assert!(s.step < last + 45., "{last} then {}", s.step);
        last = s.step;
    }
    assert!(s.gap() < 130.);
}

#[test]
fn mochi_catches_up_after_a_trick_that_held_it_back() {
    for startle in [true, false] {
        let mut s = Scene::new(60.);
        if startle {
            s.rest(10.);
            s.cat.click(s.dot);
        } else {
            for i in 0..54 {
                let x = 900. + 130. * (i as f32 / 60. * 28.).sin();
                s.dot = Vec2::new(x, 500.);
                s.frame();
            }
            assert_eq!(s.cat.act(), Some(Act::Dizzy));
        }
        s.go(Vec2::new(1600., 350.), 0.17, false);
        s.rest(4.);
        assert!(s.gap() < 130., "startle {startle}: {} px away", s.gap());
    }
}

#[test]
fn one_notch_rolls_mochi_even_after_a_long_frame() {
    for ms in [16., 45., 66., 90.] {
        let mut s = Scene::new(60.);
        s.cat.wheel(-1.);
        s.cat.advance(ms / 1000.);
        assert_eq!(s.cat.act(), Some(Act::Roll), "{ms} ms");
    }
}

#[test]
fn a_tap_keeps_its_paw_and_a_cancelled_one_leaves_nothing_behind() {
    for i in 0..32 {
        let mut s = Scene::new(60.);
        let to = s.dot + Vec2::from_angle(i as f32 * 0.19635) * 200.;
        s.go(to, 0.4, true);
        s.rest(0.6);
        s.cat.click(s.dot);
        let mut last = s.paws();
        let mut reach = [0f32; 2];
        let home = last;
        for k in 0..28 {
            s.frame();
            let now = s.paws();
            for p in 0..2 {
                reach[p] = reach[p].max(now[p].distance(home[p]));
                assert!(now[p].distance(last[p]) < 24., "{i}: paw {p} jumps at {k}");
            }
            last = now;
        }
        assert!(reach[0].max(reach[1]) > 8., "{i}: no tap");
    }
    let mut s = Scene::new(60.);
    s.cat.click(s.dot);
    s.rest(0.07);
    s.cat.click(s.dot);
    for i in 0..22 {
        let side = if (i / 3) % 2 == 0 { 120. } else { -120. };
        s.dot = Vec2::new(900. + side, 500.);
        s.frame();
    }
    assert_eq!(s.cat.act(), Some(Act::Dizzy));
    s.rest(4.);
    s.cat.click(s.dot);
    s.rest(0.6);
    assert!(s.cat.frame().pose.tap.is_none(), "taps twice");
}

#[test]
fn only_a_press_held_next_to_mochi_and_then_dragged_picks_it_up() {
    for hz in [30., 60., 144.] {
        // Held still, then dragged, even while it still taps.
        let mut s = Scene::new(hz);
        s.cat.click(s.dot);
        s.cat.hold(true);
        s.rest(0.4);
        assert!(
            !s.seen.contains(&Some(Act::Hang)),
            "{hz} Hz: grabbed too soon"
        );
        s.go(s.dot + Vec2::X * 180., 0.2, false);
        assert_eq!(s.cat.act(), Some(Act::Hang), "{hz} Hz");
        for i in 0..8 {
            // Selecting text or moving a window: off at once, and slowly later.
            for seconds in [0.2, 0.6, 1.2] {
                let mut s = Scene::new(hz);
                s.cat.click(s.dot);
                s.cat.hold(true);
                s.go(s.dot + way(i) * 200., seconds, true);
                s.rest(1.);
                s.go(s.dot + way(i) * 60., 0.5, true);
                assert!(!s.seen.contains(&Some(Act::Hang)), "{hz} Hz, {i}");
            }
            // Pressed far away from Mochi.
            let mut s = Scene::new(hz);
            s.dot += way(i) * 260.;
            s.cat.click(s.dot);
            s.cat.hold(true);
            s.rest(1.);
            s.go(s.dot + way(i) * 60., 0.3, false);
            assert!(!s.seen.contains(&Some(Act::Hang)), "{hz} Hz, far {i}");
        }
    }
}

#[test]
fn every_somersault_is_finished_before_the_next_one_starts() {
    check_rolls(Pet::Cat);
}
#[test]
fn corgi_finishes_each_somersault_before_the_next_one_starts() {
    check_rolls(Pet::Corgi);
}
fn check_rolls(pet: Pet) {
    for hz in [30., 60., 144.] {
        // Seconds between notches: slow reading up to a spinning wheel.
        for gap in [0.5, 0.2, 0.05, 0.01] {
            let mut s = Scene::new(hz);
            s.cat.set_pet(pet);
            let (mut rolls, mut last, mut next) = (0, None, 0.);
            let mut before = s.cat.frame().pose;
            let mut was = None;
            for k in 0..(8. * hz) as usize {
                let t = k as f32 / hz;
                while next <= t && t < 5. {
                    s.cat.wheel(-1.);
                    next += gap;
                }
                s.frame();
                let now = s.cat.frame().pose;
                let act = s.cat.act();
                if act == Some(Act::Roll) && was != act {
                    assert_eq!(before.spin, 0., "{hz} Hz, {gap}: still turning");
                    assert!(before.curl < 0.1, "{hz} Hz, {gap}: starts half curled");
                    assert!(last.is_none_or(|l| t - l > 0.9), "{hz} Hz, {gap}: too soon");
                    last = Some(t);
                    rolls += 1;
                }
                // Forwards only, and never cut short.
                assert!(
                    now.spin >= before.spin || before.spin > 6.2,
                    "{hz} Hz, {gap}"
                );
                (before, was) = (now, act);
            }
            assert!((4..=6).contains(&rolls), "{hz} Hz, {gap}: {rolls} rolls");
            // None are left over from before the wheel stopped.
            assert!(last.unwrap() < 6.3, "{hz} Hz, {gap}: still going");
            assert!(s.step < 8., "{hz} Hz, {gap}: rolls away");
        }
        // The hand leaves: finish the somersault on the way.
        let mut s = Scene::new(hz);
        s.cat.set_pet(pet);
        s.cat.wheel(-1.);
        s.rest(0.2);
        s.go(s.dot + Vec2::X * 500., 0.3, false);
        assert_eq!(s.cat.act(), Some(Act::Roll), "{hz} Hz: cut short");
        s.rest(1.5);
        assert!(s.cat.act().is_none() && s.gap() < 130.);
    }
}

#[test]
fn a_hand_coming_straight_at_mochi_does_not_make_it_snap() {
    for i in 0..8 {
        let mut s = Scene::new(60.);
        s.go(s.dot + way(i) * 260., 0.33, true);
        s.rest(1.);
        s.reset();
        let to = s.dot - way(i) * 200.;
        let mut last = 0.;
        let from = s.dot;
        for k in 1..=20 {
            s.step = 0.;
            s.dot = from.lerp(to, k as f32 / 20.);
            s.frame();
            assert!(s.step < last + 19., "{i} at {k}: {last} then {}", s.step);
            last = s.step;
        }
    }
}

#[test]
fn feet_on_the_floor_mostly_stay_where_they_are() {
    check_steps(Pet::Cat);
}
#[test]
fn corgi_feet_on_the_floor_mostly_stay_where_they_are() {
    check_steps(Pet::Corgi);
}
fn check_steps(pet: Pet) {
    for (speed, most) in [(60., 0.2), (300., 0.35), (600., 0.45)] {
        let mut s = Scene::new(60.);
        s.cat.set_pet(pet);
        s.go(Vec2::new(300., 500.), 0.5, true);
        s.rest(1.);
        s.go(Vec2::new(900., 500.), 600. / speed, false);
        let (mut slip, mut gone) = (0., 0.);
        let mut last = s.cat.frame();
        for _ in 0..(400. / speed * 60.) as usize {
            s.dot.x += speed / 60.;
            s.frame();
            let now = s.cat.frame();
            let (a, b) = (Rig::new(last.pose), Rig::new(now.pose));
            for i in 0..4 {
                let low = a.paws[i].center.y.max(b.paws[i].center.y) < 0.145;
                if low {
                    let x = |f: mochi_core::Frame, r: &Rig| f.project(r.paws[i].center).x;
                    slip += (x(now, &b) - x(last, &a)).abs();
                    gone += now.origin.x - last.origin.x;
                }
            }
            last = now;
        }
        println!("M {speed} px/s: feet slide {:.2} of the way", slip / gone);
        assert!(slip < most * gone, "{speed} px/s: {}", slip / gone);
    }
}

#[test]
fn getting_up_from_a_dizzy_spell_never_throws_mochi() {
    for hz in [30., 60., 144.] {
        for i in 0..8 {
            let mut s = Scene::new(hz);
            for k in 0..(0.92 * hz) as usize {
                let x = 900. + 130. * (k as f32 / hz * 28.).sin();
                s.dot = Vec2::new(x.round(), 500.);
                s.frame();
            }
            assert_eq!(s.cat.act(), Some(Act::Dizzy));
            s.go(Vec2::new(900., 500.) + way(i) * 380., 0.2, false);
            s.reset();
            s.rest(4.);
            assert!(s.step < 2700. / hz, "{hz} Hz, {i}: {} px at once", s.step);
            assert!(s.gap() < 130., "{hz} Hz, {i}: left behind");
        }
    }
}

#[test]
fn a_new_work_area_moves_mochi_without_a_jump() {
    // Over to a monitor whose taskbar stands right at the seam, and back.
    let (here, next) = ([0., 0., 1920., 1040.], [1980., 0., 3840., 1040.]);
    for (from, to, x, step) in [(here, next, 1919., 1.), (next, here, 1981., -62.)] {
        let mut s = Scene::new(60.);
        s.cat.layout(48., 14., from);
        s.go(Vec2::new(x, 500.), 0.5, true);
        s.rest(1.5);
        s.reset();
        s.dot.x += step;
        s.cat.layout(48., 14., to);
        s.rest(1.5);
        assert!(s.step < 45., "{} px at once", s.step);
        let x = s.cat.frame().origin.x;
        assert!(x > to[0] && x < to[2], "{x} is not on the new screen");
    }
}

#[test]
fn mochi_keeps_up_with_the_hand_while_it_somersaults() {
    check_rolling_speed(Pet::Cat);
}
#[test]
fn corgi_keeps_up_with_the_hand_while_it_somersaults() {
    check_rolling_speed(Pet::Corgi);
}
fn check_rolling_speed(pet: Pet) {
    for hz in [30., 60., 144.] {
        for speed in [150., 500., 1100.] {
            for i in 0..8 {
                // The same way with and without scrolling.
                let run = |scroll: bool| {
                    let mut s = Scene::new(hz);
                    s.cat.set_pet(pet);
                    s.cat.layout(48., 14., [-4000., -4000., 5000., 5000.]);
                    s.rest(1.);
                    let (mut far, mut turns, mut before) = (0f32, 0, 0.);
                    for k in 0..(3. * hz) as usize {
                        if scroll && k % (hz / 10.) as usize == 0 {
                            s.cat.wheel(-1.);
                        }
                        s.dot += way(i) * speed / hz;
                        s.frame();
                        far = far.max(s.gap());
                        let f = s.cat.frame().pose;
                        turns += (before > 5. && f.spin < 1.) as i32;
                        before = f.spin;
                        // Head over heels the way it goes.
                        if scroll && speed > 200. && k as f32 > hz && f.spin > 1. {
                            let ahead = Vec2::new(f.yaw.sin(), f.yaw.cos()).dot(way(i));
                            assert!(ahead > 0.7, "{hz} Hz, {speed}, {i}: faces {ahead}");
                        }
                    }
                    assert_eq!(s.touched, 0);
                    (far, turns, s.step)
                };
                let (plain, _, stride) = run(false);
                let (far, turns, step) = run(true);
                assert!(turns >= 2, "{hz} Hz, {speed}, {i}: {turns} turns");
                assert!(
                    far < plain + 45.,
                    "{hz} Hz, {speed}, {i}: {far}, else {plain}"
                );
                assert!(
                    step < stride + 800. / hz,
                    "{hz} Hz, {speed}, {i}: {step}, else {stride}"
                );
            }
        }
    }
}

#[test]
fn mochi_of_any_size_can_be_picked_up_from_any_side() {
    for (pet, pixels) in [18., 26., 36., 64.]
        .into_iter()
        .flat_map(|px| [(Pet::Cat, px), (Pet::Corgi, px)])
    {
        for i in 0..8 {
            let mut s = Scene::new(60.);
            s.cat.set_pet(pet);
            s.cat.layout(pixels, 14., DESK);
            s.go(s.dot + way(i) * 250., 0.4, true);
            s.rest(1.);
            s.cat.click(s.dot);
            s.cat.hold(true);
            s.rest(0.4);
            s.go(s.dot + Vec2::X * 60., 0.4, true);
            assert_eq!(s.cat.act(), Some(Act::Hang), "{pet:?} {pixels} {i}");
        }
    }
}
