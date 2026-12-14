//! Offscreen Bevy playthrough. The capture pass reads the same composed image
//! as the window, including the 3D world, the pixel effects and all menu text.
use crate::{
    game::{Game, Input, Scene},
    playthrough::Driver,
};
use bevy::{
    app::AppExit,
    prelude::*,
    render::view::window::screenshot::{Screenshot, ScreenshotCaptured},
};
use std::path::PathBuf;

#[derive(Resource)]
pub struct Review {
    pub output: PathBuf,
    pub film: bool,
    opening: bool,
    driver: Driver,
    audio: crate::sound::FilmAudio,
    warm: u32,
    pending: bool,
    deferred: Option<Input>,
}
impl Review {
    pub fn new(output: &str, mode: &str) -> Self {
        std::fs::create_dir_all(output).expect("Create the capture folder");
        Self {
            output: output.into(),
            film: matches!(mode, "--film" | "--arrival"),
            opening: mode == "--arrival",
            driver: Driver::default(),
            audio: crate::sound::FilmAudio::default(),
            warm: 80,
            pending: false,
            deferred: None,
        }
    }
}

pub fn step(
    mut review: ResMut<Review>,
    mut g: ResMut<Game>,
    target: Option<Res<super::Output>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    const DT: f32 = 1. / 30.;
    if review.warm > 0 {
        review.warm -= 1;
        return;
    }
    if review.pending {
        return;
    }
    if let Some(i) = review.deferred.take() {
        g.tick(&i, DT);
        return;
    }
    if review.opening && review.driver.frames == 8 * 30 {
        assert_eq!(g.scene, Scene::Court);
        review.audio.save(&review.output.join("sound.wav"));
        println!("Arrival complete in {} frames.", review.driver.frames);
        exit.write(AppExit::Success);
        return;
    }
    if review.driver.done() {
        assert!(g.scene == Scene::Report && g.health > 0 && g.foe.hp == 0 && g.won());
        if review.film {
            review.audio.save(&review.output.join("sound.wav"));
        }
        println!(
            "Case closed in {} frames, {} shots, {} health and {} retries.",
            review.driver.frames, g.shots, g.health, g.retries
        );
        exit.write(AppExit::Success);
        return;
    }
    if review.film {
        review.audio.frame(&g);
    }
    let (input, mark) = review.driver.next(&g, DT);
    let file = if review.film {
        Some(format!("{:05}.png", review.driver.frames - 1))
    } else {
        mark.map(|name| format!("{name}.png"))
    };
    let Some(name) = file else {
        g.tick(&input, DT);
        return;
    };
    if let Some(label) = mark {
        println!(
            "{} {label} {:?} {:?}  {:?}",
            review.driver.frames, g.scene, g.panel, g.player
        );
    }
    let path = review.output.join(name);
    // At the threshold the entrance is intentionally nearly black for a
    // few frames. Reject missing render data even during this transition.
    let highlight = if g.fade > 0.0 { 32 } else { 125 };
    let arrival = g.scene == Scene::Arrival;
    review.pending = true;
    review.deferred = Some(input);
    let shot = target.map_or_else(Screenshot::primary_window, |t| {
        Screenshot::image(t.0.clone())
    });
    commands.spawn(shot).observe(
        move |s: On<ScreenshotCaptured>, mut review: ResMut<Review>| {
            let shot = s
                .image
                .clone()
                .try_into_dynamic()
                .expect("Review image")
                .to_rgb8();
            assert!(
                shot.pixels().any(|p| p[0] > highlight || p[2] > highlight)
                    && shot.pixels().any(|p| p != shot.get_pixel(0, 0)),
                "Empty capture at {path:?}"
            );
            // Rain and titles can pass a brightness test all by themselves.
            // Sample the central strip below the title for actual scenery.
            if arrival {
                let drawn = (240..660)
                    .step_by(12)
                    .flat_map(|y| (180..1260).step_by(12).map(move |x| (x, y)))
                    .filter(|&(x, y)| shot.get_pixel(x, y)[2] > 30)
                    .count();
                assert!(drawn > 300, "Missing street in {path:?}");
            }
            shot.save(&path).expect("Save screenshot");
            review.pending = false;
        },
    );
}
