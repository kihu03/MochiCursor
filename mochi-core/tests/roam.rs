//! Going its own way: walking about, and what the hand can do to Mochi.
use mochi_core::{Act, Cat, Pet, Vec2};

const PETS: [Pet; 2] = [Pet::Cat, Pet::Corgi];

const DESK: [f32; 4] = [0., 0., 1920., 1040.];

struct Scene {
    cat: Cat,
    hand: Vec2,
    dt: f32,
    step: f32,
}
impl Scene {
    fn new(pet: Pet, hz: f32, pixels: f32, hand: Vec2) -> Self {
        let mut cat = Cat::new(Vec2::new(900., 500.));
        cat.set_pet(pet);
        cat.layout(pixels, 14., DESK);
        cat.point(Vec2::new(900., 500.));
        for _ in 0..60 {
            cat.advance(1. / 60.);
        }
        cat.roam(true);
        cat.point(hand);
        Self {
            cat,
            hand,
            dt: 1. / hz,
            step: 0.,
        }
    }
    fn frame(&mut self) {
        let last = self.cat.frame().origin;
        self.cat.point(self.hand);
        self.cat.advance(self.dt);
        self.step = self.step.max(self.cat.frame().origin.distance(last));
    }
    fn rest(&mut self, seconds: f32) {
        for _ in 0..(seconds / self.dt) as usize {
            self.frame();
        }
    }
    fn go(&mut self, to: Vec2, seconds: f32) {
        let from = self.hand;
        let n = (seconds / self.dt) as usize;
        for i in 1..=n {
            self.hand = from.lerp(to, i as f32 / n as f32);
            self.frame();
        }
    }
    /// The middle of the body on the screen.
    fn body(&self) -> Vec2 {
        let f = self.cat.frame();
        f.origin - Vec2::Y * 0.5 * f.pixels
    }
    /// Put the hand on Mochi, wherever it is.
    fn reach(&mut self) {
        for _ in 0..(0.5 / self.dt) as usize {
            self.hand = self.hand.lerp(self.body(), 0.3);
            self.frame();
        }
        assert!(self.cat.over(self.hand));
    }
    fn press(&mut self) {
        self.cat.click(self.hand);
        self.cat.hold(true);
        self.frame();
    }
}

#[test]
fn mochi_walks_about_by_itself_and_keeps_off_the_hand() {
    for pet in PETS {
        for pixels in [18., 48., 64.] {
            for hz in [30., 60., 144.] {
                let mut s = Scene::new(pet, hz, pixels, Vec2::new(960., 520.));
                s.go(Vec2::new(1000., 540.), 0.2);
                s.rest(2.);
                let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
                let (mut slept, mut walked, mut stood) = (false, 0, 0);
                s.step = 0.;
                for _ in 0..(240. * hz) as usize {
                    s.frame();
                    let f = s.cat.frame();
                    (low, high) = (low.min(f.origin), high.max(f.origin));
                    assert!(
                        (0. ..=1920.).contains(&f.origin.x) && (0. ..=1041.).contains(&f.origin.y)
                    );
                    assert!(!s.cat.catches(), "in the way of a hand that rests");
                    slept |= f.pose.sleep > 0.9;
                    if f.pose.walk > 0.5 {
                        walked += 1;
                    } else {
                        stood += 1;
                    }
                }
                let roamed = high - low;
                assert!(roamed.min_element() > 5. * pixels, "{pixels}: {roamed}");
                assert!(slept && walked > 0 && stood > walked, "{walked} {stood}");
                assert!(
                    s.step < 9.5 * pixels / hz + 1.5,
                    "{pixels} {hz}: {}",
                    s.step
                );
            }
        }
    }
}

#[test]
fn mochi_can_be_picked_up_and_stays_where_it_is_put_down() {
    for pet in PETS {
        for pixels in [18., 26., 48.] {
            for hz in [30., 60., 144.] {
                let mut s = Scene::new(pet, hz, pixels, Vec2::new(300., 300.));
                s.rest(3.);
                s.reach();
                s.press();
                assert!(s.cat.catches());
                s.go(Vec2::new(1400., 640.), 0.6);
                assert_eq!(s.cat.act(), Some(Act::Hang));
                s.rest(0.6);
                assert!(s.cat.catches(), "the drag must not reach other programs");
                let hung = s.cat.frame().origin;
                assert!((hung.x - 1400.).abs() < pixels && hung.y > 640.);
                s.cat.hold(false);
                s.step = 0.;
                s.rest(1.);
                let put = s.cat.frame().origin;
                assert!(
                    put.distance(hung) < 0.9 * pixels,
                    "{pixels} {hz}: {hung} {put}"
                );
                assert!(s.cat.act().is_none());
                assert!(s.step < 0.5 * pixels, "jumps {}", s.step);
            }
        }
    }
}

#[test]
fn a_poke_is_answered_and_shaking_makes_dizzy() {
    for pet in PETS {
        let mut s = Scene::new(pet, 60., 48., Vec2::new(300., 300.));
        s.reach();
        s.press();
        s.cat.hold(false);
        assert_eq!(s.cat.act(), Some(Act::Meow));
        s.rest(1.5);
        s.press();
        for i in 0..60 {
            s.hand.x += if i / 5 % 2 == 0 { 30. } else { -30. };
            s.frame();
        }
        assert_eq!(s.cat.act(), Some(Act::Hang));
        s.cat.hold(false);
        s.rest(0.8);
        assert_eq!(s.cat.act(), Some(Act::Dizzy));
    }
}

#[test]
fn work_elsewhere_on_the_screen_is_left_alone() {
    for pet in PETS {
        let mut s = Scene::new(pet, 60., 48., Vec2::new(200., 200.));
        s.rest(1.);
        s.cat.wheel(-3.);
        s.cat.meow();
        s.cat.purr();
        s.press();
        assert!(!s.cat.catches());
        assert_eq!(s.cat.act(), None);
        // Selecting text or dragging a file right across Mochi.
        let over = s.body();
        s.go(over, 0.5);
        assert!(!s.cat.catches(), "a drag from elsewhere must pass through");
        assert_ne!(s.cat.act(), Some(Act::Hang));
        s.cat.hold(false);
        s.reach();
        s.cat.wheel(-1.);
        s.rest(0.1);
        assert_eq!(s.cat.act(), Some(Act::Roll));
    }
}

#[test]
fn a_click_close_by_is_hunted_but_not_every_time() {
    for pet in PETS {
        let mut s = Scene::new(pet, 60., 48., Vec2::new(300., 300.));
        s.rest(0.5);
        s.hand = s.body() + Vec2::new(180., 20.);
        s.press();
        s.cat.hold(false);
        s.rest(0.1);
        assert!(s.cat.frame().pose.jump.is_some());
        s.rest(1.5);
        assert!(s.cat.frame().origin.distance(s.hand) < 100.);
        s.hand = s.body() + Vec2::new(-180., 20.);
        s.press();
        s.cat.hold(false);
        s.rest(0.1);
        assert!(s.cat.frame().pose.jump.is_none());
    }
}

#[test]
fn following_starts_again_when_it_is_asked_to() {
    for pet in PETS {
        let mut s = Scene::new(pet, 60., 48., Vec2::new(1600., 800.));
        s.rest(20.);
        s.cat.roam(false);
        s.rest(1.);
        assert!(s.cat.frame().origin.distance(s.hand) < 100.);
        assert!(!s.cat.catches());
    }
}
