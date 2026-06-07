use macroquad::prelude::*;

mod audio;
mod block;
mod constants;
mod game;
mod tower;
mod ui;

use audio::AudioBank;
use constants::{CANVAS_H, CANVAS_W};
use game::Game;

// ─── Icon ─────────────────────────────────────────────────────────────────────

/// Build a `miniquad::conf::Icon` by embedding `icon.png` at compile time and
/// resizing it to the three sizes macroquad/miniquad expects.
fn build_icon() -> miniquad::conf::Icon {
    let png_bytes = include_bytes!("../icon.png");

    let src = image::load_from_memory(png_bytes)
        .expect("failed to decode icon.png")
        .into_rgba8();

    fn resize(src: &image::RgbaImage, side: u32) -> Vec<u8> {
        image::imageops::resize(src, side, side, image::imageops::FilterType::Lanczos3)
            .into_raw()
    }

    let s16 = resize(&src, 16);
    let s32 = resize(&src, 32);
    let s64 = resize(&src, 64);

    let mut small  = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big    = [0u8; 64 * 64 * 4];

    small.copy_from_slice(&s16);
    medium.copy_from_slice(&s32);
    big.copy_from_slice(&s64);

    miniquad::conf::Icon { small, medium, big }
}

// ─── Window Config ────────────────────────────────────────────────────────────

fn window_conf() -> Conf {
    Conf {
        window_title: "Rhythm Drop".to_string(),
        window_width: CANVAS_W as i32,
        window_height: CANVAS_H as i32,
        window_resizable: false,
        icon: Some(build_icon()),
        ..Default::default()
    }
}

// ─── Entry Point ──────────────────────────────────────────────────────────────

#[macroquad::main(window_conf)]
async fn main() {
    let audio = AudioBank::load().await;
    let mut game = Game::new();

    loop {
        let dt = get_frame_time().min(0.05);
        game.update(dt, &audio);
        game.draw();
        next_frame().await;
    }
}
