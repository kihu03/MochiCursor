use mochi_core::{Act, Cat, Pet, Rig, Sign, Sound, Vec2, Vec3};

const DESK: [f32; 4] = [0., 0., 1920., 1040.];
const DT: f32 = 1. / 60.;

fn cat(dot: Vec2) -> Cat {
    let mut cat = Cat::new(dot);
    cat.layout(48., 14., DESK);
    tick(&mut cat, 1.);
    cat
}
fn tick(cat: &mut Cat, seconds: f32) {
    for _ in 0..(seconds * 60.) as usize {
        cat.advance(DT);
    }
}
/// Move the dot there in a straight line, looking at every frame.
fn drag(cat: &mut Cat, dot: &mut Vec2, to: Vec2, speed: f32, mut see: impl FnMut(&Cat, Vec2)) {
    let n = (dot.distance(to) / speed * 60.).ceil().max(1.);
    let step = (to - *dot) / n;
    for _ in 0..n as usize {
        *dot += step;
        cat.point(*dot);
        cat.advance(DT);
        see(cat, *dot);
    }
}
fn scruff(cat: &Cat) -> Vec2 {
    let f = cat.frame();
    f.project(Rig::new(f.pose).scruff())
}
/// Every trick must end by itself with Mochi standing normally and clear of the dot.
fn back_to_normal(cat: &mut Cat) {
    tick(cat, 1.2);
    let p = cat.frame().pose;
    assert_eq!(cat.act(), None);
    assert!(!cat.touched(), "still allowed to touch");
    for (name, v) in [
        ("curl", p.curl),
        ("flop", p.flop),
        ("hang", p.hang),
        ("dance", p.dance),
        ("swirl", p.swirl),
        ("puff", p.puff),
        ("hop", p.hop),
        ("thud", p.thud),
        ("spin", p.spin),
        ("swing", p.swing),
        ("sway", p.sway),
        ("mouth", p.mouth),
    ] {
        assert!(v.abs() < 0.02, "{name} is left at {v}");
    }
}

#[test]
fn holding_the_button_makes_mochi_hang_from_the_dot_and_drop() {
    check_hang(Pet::Cat);
}
#[test]
fn holding_the_button_makes_corgi_hang_from_the_dot_and_drop() {
    check_hang(Pet::Corgi);
}
fn check_hang(pet: Pet) {
    let mut dot = Vec2::new(900., 400.);
    let mut cat = cat(dot);
    cat.set_pet(pet);
    cat.sounds();
    cat.click(dot);
    cat.hold(true);
    tick(&mut cat, 0.5);
    assert_ne!(cat.act(), Some(Act::Hang));
    drag(&mut cat, &mut dot, Vec2::new(912., 400.), 120., |_, _| {});
    tick(&mut cat, 1.);
    assert_eq!(cat.act(), Some(Act::Hang));
    assert_eq!(cat.sounds(), [Sound::Pop]);
    let mut swing: f32 = 0.;
    drag(
        &mut cat,
        &mut dot,
        Vec2::new(1500., 500.),
        1200.,
        |cat, dot| {
            assert!(
                (scruff(cat).distance(dot) - 7.).abs() < 1.5,
                "slips off the dot"
            );
            swing = swing.min(cat.frame().pose.swing);
        },
    );
    // Going right, the body trails to the left.
    assert!(swing < -0.2, "{swing}");
    let before = cat.frame();
    let feet = before.project(Rig::new(before.pose).paws[2].center);
    cat.hold(false);
    cat.advance(DT);
    assert_eq!(cat.act(), Some(Act::Drop));
    let after = cat.frame();
    let now = after.project(Rig::new(after.pose).paws[2].center);
    assert!(now.distance(feet) < 14., "jumps on release: {feet} {now}");
    back_to_normal(&mut cat);
}

#[test]
fn a_plain_click_or_a_tiny_slip_of_the_hand_is_not_a_grab() {
    let mut dot = Vec2::new(900., 400.);
    let mut cat = cat(dot);
    cat.click(dot);
    cat.hold(true);
    drag(&mut cat, &mut dot, Vec2::new(906., 402.), 60., |cat, _| {
        assert_ne!(cat.act(), Some(Act::Hang));
    });
    cat.hold(false);
    tick(&mut cat, 1.);
    assert_eq!(cat.act(), None);
}

#[test]
fn gentle_strokes_on_the_head_make_mochi_purr_and_leaving_ends_it() {
    check_strokes(Pet::Cat);
}
#[test]
fn gentle_strokes_on_the_head_make_corgi_pant_and_leaving_ends_it() {
    check_strokes(Pet::Corgi);
}
fn check_strokes(pet: Pet) {
    let mut dot = Vec2::new(900., 500.);
    let mut cat = cat(dot);
    cat.set_pet(pet);
    cat.sounds();
    let f = cat.frame();
    let head = f.project(Rig::new(f.pose).head.center);
    let see = |cat: &Cat, _| assert!(cat.frame().origin.distance(f.origin) < 20., "walks off");
    drag(&mut cat, &mut dot, head, 90., see);
    for i in 0..6 {
        let side = if i % 2 == 0 { 18. } else { -18. };
        drag(&mut cat, &mut dot, head + Vec2::new(side, 0.), 70., see);
    }
    assert_eq!(cat.act(), Some(Act::Purr));
    assert!(
        cat.touched()
            && cat.sounds().contains(&match pet {
                Pet::Cat => Sound::Purr,
                Pet::Corgi => Sound::Pant,
            })
    );
    let pose = cat.frame().pose;
    assert!(pose.happy > 0.9);
    assert!(pose.marks().any(|m| m.sign == Sign::Heart && m.alpha > 0.1));
    // Off in a hurry: Mochi follows again.
    drag(&mut cat, &mut dot, Vec2::new(1400., 500.), 900., |_, _| {});
    tick(&mut cat, 1.);
    assert!(cat.frame().origin.distance(dot) < 130.);
    back_to_normal(&mut cat);
}

#[test]
fn a_dot_parked_on_mochi_is_uncovered_smoothly() {
    check_parked(Pet::Cat);
}
#[test]
fn a_dot_parked_on_corgi_is_uncovered_smoothly() {
    check_parked(Pet::Corgi);
}
fn check_parked(pet: Pet) {
    let mut dot = Vec2::new(900., 500.);
    let mut cat = cat(dot);
    cat.set_pet(pet);
    let f = cat.frame();
    let head = f.project(Rig::new(f.pose).head.center);
    drag(&mut cat, &mut dot, head, 90., |_, _| {});
    assert!(cat.touched());
    let mut last = cat.frame().origin;
    for _ in 0..300 {
        cat.advance(DT);
        assert!(cat.frame().origin.distance(last) < 25., "snaps away");
        last = cat.frame().origin;
    }
    assert!(!cat.touched());
}

#[test]
fn shaking_makes_mochi_dizzy_but_ordinary_moves_do_not() {
    let shake = |speed: f32, width: f32| {
        let mut dot = Vec2::new(900., 500.);
        let mut cat = cat(dot);
        let mut dizzy = false;
        for i in 0..10 {
            let x = if i % 2 == 0 { width } else { -width };
            drag(
                &mut cat,
                &mut dot,
                Vec2::new(900. + x, 500.),
                speed,
                |cat, _| dizzy |= cat.act() == Some(Act::Dizzy),
            );
        }
        (cat, dizzy)
    };
    let (mut cat, dizzy) = shake(3000., 130.);
    assert!(dizzy);
    tick(&mut cat, 1.);
    let pose = cat.frame().pose;
    assert!(pose.swirl > 0.9 && pose.flop > 0.9);
    assert!(pose.marks().any(|m| m.sign == Sign::Star));
    tick(&mut cat, 2.);
    back_to_normal(&mut cat);
    assert!(!shake(500., 130.).1, "slow strokes");
    assert!(!shake(3000., 900.).1, "long flicks across the screen");
}

#[test]
fn a_click_on_a_sleeping_mochi_startles_it_and_moving_wakes_it_with_a_stretch() {
    let dot = Vec2::new(900., 500.);
    let mut sleeper = cat(dot);
    tick(&mut sleeper, 11.);
    let pose = sleeper.frame().pose;
    assert!(pose.sleep > 0.99 && pose.marks().any(|m| m.sign == Sign::Snore));
    sleeper.sounds();
    sleeper.click(dot);
    assert_eq!(sleeper.act(), Some(Act::Startle));
    assert_eq!(sleeper.sounds(), [Sound::Meow]);
    let mut top: f32 = 0.;
    for _ in 0..30 {
        sleeper.advance(DT);
        top = top.max(sleeper.frame().pose.hop);
    }
    assert!(top > 0.7);
    back_to_normal(&mut sleeper);
    assert!(sleeper.frame().pose.sleep < 0.01);

    let mut sleeper = cat(dot);
    tick(&mut sleeper, 11.);
    sleeper.point(dot + Vec2::new(0., 6.));
    tick(&mut sleeper, 0.5);
    assert_eq!(sleeper.act(), Some(Act::Stretch));
    assert!(sleeper.frame().pose.mouth > 1.);
    // The hand hurries off: Mochi follows instead of finishing.
    sleeper.point(dot + Vec2::new(500., 0.));
    tick(&mut sleeper, 0.4);
    assert!(sleeper.frame().origin.distance(dot + Vec2::new(500., 0.)) < 140.);
}

#[test]
fn the_wheel_rolls_mochi_head_first_on_the_spot() {
    check_roll(Pet::Cat);
}
#[test]
fn the_wheel_rolls_corgi_head_first_on_the_spot() {
    check_roll(Pet::Corgi);
}
fn check_roll(pet: Pet) {
    for x in [40., 900., 1880.] {
        let mut dot = Vec2::new(900., 500.);
        let mut cat = cat(dot);
        cat.set_pet(pet);
        drag(&mut cat, &mut dot, Vec2::new(x, 500.), 1500., |_, _| {});
        tick(&mut cat, 1.);
        for i in 0..8 {
            // From all sides, so that it faces another way every time.
            let way = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
            let to = Vec2::new(x, 500.) + way * 30.;
            drag(&mut cat, &mut dot, to, 600., |_, _| {});
            tick(&mut cat, 0.8);
            let start = cat.frame();
            cat.wheel(-1.);
            cat.advance(DT);
            assert_eq!(cat.act(), Some(Act::Roll), "{x}");
            let (mut spin, mut last) = (0f32, start.origin);
            let mut first = None;
            for k in 0..65 {
                cat.advance(DT);
                let f = cat.frame();
                assert!(f.origin.distance(last) < 20., "{x} jerks at {k}");
                assert!(f.origin.distance(start.origin) < 90., "{x} rolls away");
                assert!((0. ..=1920.).contains(&f.origin.x));
                last = f.origin;
                spin = spin.max(f.pose.spin);
                // The head goes over towards where Mochi is looking.
                if first.is_none() && f.pose.spin > 1. {
                    let rig = Rig::new(f.pose);
                    let top = rig.body.axes * Vec3::Y;
                    first = Some(top.z);
                }
            }
            assert!(spin > 6.2, "{x}: {spin}");
            let turned = (cat.frame().pose.yaw - start.pose.yaw).sin().abs();
            assert!(turned < 0.5, "{x} faces another way: {turned}");
            assert!(first.unwrap() > 0.4, "{x}: not head first");
            back_to_normal(&mut cat);
        }
    }
}

#[test]
fn meow_purr_and_dance_show_their_signs_and_end() {
    for (act, sign, sound) in [
        (Act::Meow, Sign::Heart, Some(Sound::Meow)),
        (Act::Purr, Sign::Heart, Some(Sound::Purr)),
        (Act::Dance, Sign::Note, None),
    ] {
        let mut cat = cat(Vec2::new(900., 500.));
        cat.sounds();
        match act {
            Act::Meow => cat.meow(),
            Act::Purr => cat.purr(),
            _ => cat.dance(),
        }
        assert_eq!(cat.sounds().first().copied(), sound);
        tick(&mut cat, 0.6);
        assert_eq!(cat.act(), Some(act));
        assert!(cat.frame().pose.marks().any(|m| m.sign == sign));
        tick(&mut cat, 1.8);
        back_to_normal(&mut cat);
    }
}

#[test]
fn any_mix_of_input_stays_smooth_finite_and_on_the_screen() {
    let mut seed = 9u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut dot = Vec2::new(900., 500.);
    let mut cat = cat(dot);
    for _ in 0..1500 {
        let to = Vec2::new(random() * 1920., random() * 1040.);
        let to = dot.lerp(to, random() * random());
        cat.hold(random() < 0.25);
        match (random() * 12.) as usize {
            0 | 1 => cat.click(dot),
            2 => cat.meow(),
            3 => cat.purr(),
            4 => cat.dance(),
            5 | 6 => cat.wheel(random() * 16. - 8.),
            _ => {}
        }
        let speed = 40. + random() * random() * 4000.;
        drag(&mut cat, &mut dot, to, speed, |cat, _| {
            let f = cat.frame();
            assert!(f.origin.is_finite() && f.pose.yaw.is_finite());
            assert!(Rig::new(f.pose).body.axes.is_finite());
            if !matches!(cat.act(), Some(Act::Hang)) {
                let [l, t, r, b] = DESK;
                let o = f.origin;
                assert!(
                    o.x > l - 1. && o.x < r + 1. && o.y > t && o.y < b + 40.,
                    "{o}"
                );
            }
        });
        if random() < 0.1 {
            tick(&mut cat, random() * 9.);
        }
    }
    cat.hold(false);
    tick(&mut cat, 4.);
    back_to_normal(&mut cat);
}

#[test]
fn switching_pets_keeps_the_pose_and_changes_the_voice() {
    let dot = Vec2::new(900., 500.);
    let mut pet = cat(dot);
    let before = pet.frame();
    pet.set_pet(Pet::Corgi);
    assert_eq!(pet.frame().origin, before.origin);
    assert_eq!(pet.frame().pose.yaw, before.pose.yaw);
    assert_eq!(pet.frame().pose.pet, Pet::Corgi);
    pet.meow();
    pet.purr();
    assert_eq!(pet.sounds(), [Sound::Bark, Sound::Pant]);
    tick(&mut pet, 11.);
    pet.click(dot);
    assert_eq!(pet.sounds(), [Sound::Bark]);
    tick(&mut pet, 1.);
    pet.set_pet(Pet::Cat);
    pet.meow();
    pet.purr();
    assert_eq!(pet.sounds(), [Sound::Meow, Sound::Purr]);
}

#[test]
fn every_sound_is_a_valid_quiet_wav_without_clicks() {
    for sound in Sound::ALL {
        let wav = sound.wav();
        assert_eq!((&wav[..4], &wav[8..12]), (&b"RIFF"[..], &b"WAVE"[..]));
        let size = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
        assert_eq!(size, wav.len() - 44);
        let samples: Vec<i32> = wav[44..]
            .as_chunks()
            .0
            .iter()
            .map(|&b| i32::from(i16::from_le_bytes(b)))
            .collect();
        let peak = samples.iter().map(|s| s.abs()).max().unwrap();
        assert!((1500..16000).contains(&peak), "{sound:?} {peak}");
        let ends = samples[0].abs().max(samples[samples.len() - 1].abs());
        assert!(ends < 200, "{sound:?} clicks: {ends}");
    }
}
