//! Going its own way. Mochi then follows a dot of its own that nobody sees, so
//! it walks, lies down and sleeps as usual, and the hand is only a visitor.
use super::*;

/// Mochi keeps this far from a hand it does not mean to visit, in its units.
const SHY: f32 = 2.6;
/// It pounces at clicks up to this far away, but not at every one of them.
const HUNT: f32 = 6.;
const HUNTS: f32 = 12.;
/// It looks at a hand that moves this close.
const WATCH: f32 = 7.;
/// Easier to hit than the bare drawing, in display pixels at 100% scaling.
const GRIP: f32 = 3.;

#[derive(Default)]
pub(super) struct Roam {
    pub on: bool,
    goal: Vec2,
    /// Units per second it wants to go, and goes. It stands at 0.
    speed: f32,
    pace: f32,
    wait: f32,
    /// Going to sit next to the hand.
    visit: bool,
    hunted: f32,
    seed: u32,
}
impl Roam {
    fn random(&mut self, from: f32, to: f32) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        from + (to - from) * (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }
    /// Mostly a short stop, sometimes long enough to lie down, or for a nap.
    fn rest(&mut self) {
        self.pace = 0.;
        self.visit = false;
        self.wait = match self.random(0., 1.) {
            x if x < 0.5 => self.random(1.2, 4.),
            x if x < 0.85 => self.random(5., 12.),
            _ => self.random(25., 60.),
        };
    }
}

impl Cat {
    /// Follow the dot, or go its own way.
    pub fn roam(&mut self, on: bool) {
        if on == self.roam.on {
            return;
        }
        self.roam.on = on;
        self.tricks.release();
        if on {
            self.roam.seed ^= (self.hand.x * 31. + self.hand.y) as i32 as u32;
            self.settle();
            self.roam.wait = 1.;
        } else {
            self.attend(self.hand);
        }
    }
    /// The hand is on Mochi itself, not on the screen behind it.
    pub fn over(&self, p: Vec2) -> bool {
        Outline::new(self.frame(), GRIP * self.radius / 14.).covers(p)
    }
    /// The mouse belongs to Mochi now, not to the program behind it.
    pub fn catches(&self) -> bool {
        self.roam.on && self.tricks.grip().unwrap_or_else(|| self.over(self.hand))
    }
    /// The point whose screen Mochi is on.
    pub fn place_on_screen(&self) -> Vec2 {
        if self.roam.on && self.act() != Some(Act::Hang) {
            self.frame.origin
        } else {
            self.hand
        }
    }
    pub(super) fn roaming(&self) -> bool {
        self.roam.on && self.roam.pace > 0.
    }
    /// How far the dot counts as one on the screen, from 0 to 1. Nobody sees
    /// the dot of a pet that goes its own way, except where the hand is.
    pub(super) fn real(&self) -> f32 {
        if !self.roam.on {
            return 1.;
        }
        1. - smooth(1., 3., self.dot.distance(self.hand) / self.frame.pixels)
    }
    /// Take up another dot without noticing any movement.
    pub(super) fn attend(&mut self, dot: Vec2) {
        (self.dot, self.seen) = (dot, dot);
        self.lead = Vec2::ZERO;
        self.swerve = 0.;
    }
    /// Put the dot where Mochi needs no step to stand at it, `way` from it.
    fn aside(&mut self, way: Vec2) {
        let u = way * -0.94;
        let tall = if u.y > 0. { EARS } else { TOE };
        let at = Vec2::new(u.x * self.berth(), u.y * tall + CHEST);
        self.attend(self.frame.origin - at * self.frame.pixels);
        self.tricks.touch = true;
    }
    /// Stay here, facing the same way.
    pub(super) fn settle(&mut self) {
        let yaw = self.frame.pose.yaw;
        self.aside(Vec2::new(yaw.sin(), yaw.cos()));
        self.roam.rest();
        self.roam.wait = self.roam.wait.min(4.);
    }
    /// The hand moves while Mochi goes its own way.
    pub(super) fn visited(&mut self, hand: Vec2) {
        self.hand = hand;
        self.tricks.still();
        if self.over(hand) && self.free() && self.frame.pose.sleep > 0.8 {
            self.start(Act::Stretch);
        }
        if self.tricks.petting {
            self.idle = self.idle.min(5.);
        }
    }
    /// Whether Mochi pounces at a click next to it.
    pub(super) fn hunts(&mut self, click: Vec2) -> bool {
        let far = self.middle().distance(click) > HUNT * self.frame.pixels;
        let calm = self.free() && self.strike.is_none() && self.frame.pose.tap.is_none();
        let awake = self.frame.pose.sleep < 0.2;
        if far || !calm || !awake || self.roam.hunted > 0. || self.over(click) {
            return false;
        }
        self.roam.hunted = HUNTS;
        self.roam.rest();
        self.attend(click);
        true
    }
    /// Where to look: at the hand if it does something close by.
    pub(super) fn watched(&self) -> Option<Vec2> {
        let close = self.middle().distance(self.hand) < WATCH * self.frame.pixels;
        let awake = self.frame.pose.sleep < 0.2;
        (self.roam.on && close && awake && self.tricks.lately()).then_some(self.hand)
    }
    /// Lead the way: move the dot that Mochi follows.
    pub(super) fn wander(&mut self, dt: f32) {
        self.roam.hunted -= dt;
        if self.act() == Some(Act::Hang) {
            self.dot = self.hand;
            return;
        }
        let px = self.frame.pixels;
        let busy = self.strike.is_some() || self.frame.pose.tap.is_some();
        if busy || !self.free() || self.tricks.petting || self.catches() {
            self.roam.pace = 0.;
            self.roam.wait = self.roam.wait.max(1.5);
            return;
        }
        // Let a yawn or a dance finish.
        if self.act().is_some() {
            return;
        }
        if self.roam.pace == 0. {
            self.roam.wait -= dt;
            if self.roam.wait > 0. {
                return;
            }
            if self.frame.pose.sleep > 0.5 {
                self.start(Act::Stretch);
                return;
            }
            if !self.set_out() {
                self.roam.wait = 1.;
                return;
            }
        }
        let to = self.roam.goal - self.dot;
        let left = to.length() / px;
        let hand = self.hand - self.middle();
        let blocked = !self.roam.visit
            && hand.length() < SHY * px
            && hand.dot(to) > 0.5 * hand.length() * to.length();
        // A hand that goes on is not worth a visit.
        let missed = self.roam.visit && self.hand != self.roam.goal;
        if left < 0.05 || blocked || missed {
            self.roam.rest();
            return;
        }
        self.roam.pace = damp(self.roam.pace, self.roam.speed, 3.5, dt);
        let pace = self.roam.pace * (left / 1.5).clamp(0.2, 1.);
        self.dot += to.clamp_length_max(pace * px * dt);
    }
    /// Choose somewhere to go, out of the hand's way.
    fn set_out(&mut self) -> bool {
        let px = self.frame.pixels;
        let [left, top, right, bottom] = self.area;
        let (low, high) = (
            Vec2::new(left + 1.2 * px, top + 2. * px),
            Vec2::new(right - 1.2 * px, bottom - 0.4 * px),
        );
        if self.area[0] == f32::MIN || low.x >= high.x || low.y >= high.y {
            return false;
        }
        let from = self.middle();
        let hand = self.hand;
        let within = hand.clamp(low, high) == hand;
        let gap = from.distance(hand) / px;
        self.roam.visit =
            within && gap > 4. && !self.tricks.lately() && self.roam.random(0., 1.) < 0.16;
        let goal = if self.roam.visit {
            Some(hand)
        } else {
            (0..16).find_map(|_| {
                let angle = self.roam.random(0., TAU);
                let far = self.roam.random(3., 14.) * px;
                let goal = (from + Vec2::from_angle(angle) * far).clamp(low, high);
                let way = goal - from;
                let along = ((hand - from).dot(way) / way.length_squared()).clamp(0., 1.);
                let clear = (from + way * along).distance(hand) > SHY.min(gap * 0.95) * px;
                (way.length() > 2.5 * px && clear && goal.distance(hand) > SHY * px).then_some(goal)
            })
        };
        let Some(goal) = goal else {
            return false;
        };
        self.roam.goal = goal;
        self.roam.speed = if self.roam.random(0., 1.) < 0.25 {
            self.roam.random(5.5, 7.5)
        } else {
            self.roam.random(2., 3.)
        };
        self.roam.pace = 0.3;
        self.aside((goal - self.frame.origin).normalize_or(Vec2::Y));
        true
    }
}
