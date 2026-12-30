use mochi_core::{Coat, Pet, Pose};
use mochi_render::{Renderer, SPAN, Style};

/// The overlay is exactly this square, so ink on its border means a clipped pet.
#[test]
fn no_pose_reaches_the_edge_of_the_overlay() {
    check_bounds(Pet::Cat);
}
#[test]
fn no_corgi_pose_reaches_the_edge_of_the_overlay() {
    check_bounds(Pet::Corgi);
}
fn check_bounds(pet: Pet) {
    let mut gpu = Renderer::new().expect("needs a GPU or software adapter");
    let side = 200usize;
    let mut image = vec![0; 4 * side * side];
    let mut cut = Vec::new();
    for i in 0..16 {
        let yaw = i as f32 * std::f32::consts::FRAC_PI_8 - std::f32::consts::PI;
        let base = Pose {
            pet,
            yaw,
            time: 1.7,
            ..Pose::default()
        };
        let mut poses = vec![
            ("stand", base),
            ("loaf", Pose { loaf: 1., ..base }),
            (
                "sleep",
                Pose {
                    loaf: 1.,
                    sleep: 1.,
                    ..base
                },
            ),
        ];
        for k in 0..4 {
            let phase = k as f32 * 1.57;
            poses.push((
                "run",
                Pose {
                    walk: 1.,
                    run: 1.,
                    phase,
                    ..base
                },
            ));
            poses.push((
                "tap",
                Pose {
                    tap: Some(0.1 * k as f32),
                    aim: mochi_core::Vec3::new(0.35, 0.18, 1.45),
                    ..base
                },
            ));
            poses.push((
                "walk",
                Pose {
                    walk: 1.,
                    phase,
                    ..base
                },
            ));
        }
        for k in 0..19 {
            let jump = Some(k as f32 * 0.05);
            poses.push(("jump", Pose { jump, ..base }));
        }
        for k in 0..12 {
            let a = k as f32 * std::f32::consts::FRAC_PI_6;
            let b = Pose {
                time: a,
                beat: 1. + a,
                ..base
            };
            let swing = 0.75 * a.sin();
            for (name, pose) in [
                (
                    "roll",
                    Pose {
                        curl: 1.,
                        spin: a,
                        ..b
                    },
                ),
                (
                    "hang",
                    Pose {
                        hang: 1.,
                        swing,
                        ..b
                    },
                ),
                (
                    "flop",
                    Pose {
                        flop: 1.,
                        swirl: 1.,
                        ..b
                    },
                ),
                ("dance", Pose { dance: 1., ..b }),
                ("purr", Pose { love: 1., ..b }),
                (
                    "startle",
                    Pose {
                        hop: 0.75,
                        puff: 1.,
                        ..b
                    },
                ),
                (
                    "stretch",
                    Pose {
                        stretch: 1.,
                        mouth: 1.6,
                        ..b
                    },
                ),
            ] {
                // Mochi has turned to the viewer before it hangs at full length.
                if name != "hang" || yaw.cos() > 0. {
                    poses.push((name, pose));
                }
            }
        }
        for (name, pose) in poses {
            let style = Style {
                coat: Coat::Ginger,
                outline: true,
                dark: false,
            };
            gpu.draw(pose, style, SPAN, 0.86, side as u32, &mut image)
                .unwrap();
            let alpha = |x: usize, y: usize| image[4 * (y * side + x) + 3];
            let edge = (0..side)
                .flat_map(|k| [(k, 0), (k, side - 1), (0, k), (side - 1, k)])
                .map(|(x, y)| alpha(x, y))
                .max()
                .unwrap();
            assert!(alpha(side / 2, side / 2) > 200, "{name} is missing");
            if edge > 10 {
                cut.push((name, i, pose.jump, edge));
            }
        }
    }
    assert!(cut.is_empty(), "{cut:?}");
}
