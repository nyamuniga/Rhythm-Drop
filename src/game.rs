use macroquad::prelude::*;
use crate::audio::AudioBank;
use crate::block::{Debris, DropResult, MovingBlock};
use crate::constants::*;
use crate::tower::Tower;
use crate::ui;

// ─── State Machine ────────────────────────────────────────────────────────────

#[derive(PartialEq)]
pub enum GameState {
    Menu,
    Settings,
    Paused,
    Playing,
    GameOver,
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

/// Returns true if the mouse was clicked inside `rect` this frame.
fn is_clicked(rect: (f32, f32, f32, f32)) -> bool {
    if !is_mouse_button_pressed(MouseButton::Left) { return false; }
    let (mx, my) = mouse_position();
    mx >= rect.0 && mx <= rect.0 + rect.2 && my >= rect.1 && my <= rect.1 + rect.3
}

// ─── Game ─────────────────────────────────────────────────────────────────────

pub struct Game {
    pub state: GameState,
    pub settings: GameSettings,
    /// Track whether settings was opened from the pause screen so we know
    /// where to return when the player closes settings.
    settings_from_pause: bool,
    tower: Tower,
    moving_block: MovingBlock,
    debris: Vec<Debris>,
    score: u32,
    best_score: u32,
    combo: u32,
    perfect_flash: f32,
    time: f32,
    milestone: u8,
}

impl Game {
    pub fn new() -> Self {
        let settings = GameSettings::default();
        let tower = Tower::new();
        let top = tower.top();
        let speed = speed_for_height(0, &settings);
        let moving = MovingBlock::new(top.width, tower.top_surface_y() - BLOCK_HEIGHT, speed);
        Self {
            state: GameState::Menu,
            settings,
            settings_from_pause: false,
            tower,
            moving_block: moving,
            debris: Vec::new(),
            score: 0,
            best_score: 0,
            combo: 0,
            perfect_flash: 0.0,
            time: 0.0,
            milestone: 1,
        }
    }

    fn reset(&mut self) {
        if self.score > self.best_score {
            self.best_score = self.score;
        }
        self.tower = Tower::new();
        let top = self.tower.top();
        let speed = speed_for_height(0, &self.settings);
        self.moving_block = MovingBlock::new(
            top.width,
            self.tower.top_surface_y() - BLOCK_HEIGHT,
            speed,
        );
        self.debris.clear();
        self.score = 0;
        self.combo = 0;
        self.perfect_flash = 0.0;
        self.milestone = 1;
    }

    fn spawn_next_block(&mut self, width: f32, x: f32) {
        let y = self.tower.top_surface_y() - BLOCK_HEIGHT;
        let height = self.tower.placed_count();
        let speed = speed_for_height(height, &self.settings);
        self.milestone = if height <= 10 { 1 } else if height <= 30 { 2 } else { 3 };
        let mut block = MovingBlock::new(width, y, speed);
        block.x = x;
        self.moving_block = block;
    }

    fn do_drop(&mut self, audio: &AudioBank) {
        let tolerance = self.settings.difficulty.perfect_tolerance();
        let recovery  = self.settings.difficulty.perfect_recovery();
        let volume    = self.settings.volume.value();
        let top       = self.tower.top();
        let result    = self.moving_block.evaluate_drop(top.x, top.width, tolerance);

        match result {
            DropResult::Miss => {
                audio.play_miss(volume);
                self.state = GameState::GameOver;
            }
            DropResult::Perfect => {
                audio.play_perfect(volume);
                self.combo += 1;
                self.score += 100 * self.combo;
                self.perfect_flash = 1.0;
                let recovered = (self.moving_block.width + recovery).min(INITIAL_BLOCK_WIDTH);
                let old_x = self.tower.top().x;
                self.tower.push(old_x, recovered);
                let new_x = (old_x - recovery / 2.0).max(0.0);
                self.spawn_next_block(recovered, new_x);
            }
            DropResult::Hit { new_width, new_x } => {
                let left_over  = new_x - self.moving_block.x;
                let right_over = (self.moving_block.x + self.moving_block.width) - (new_x + new_width);
                let drop_y     = self.moving_block.y;

                if left_over  > 0.0 { self.debris.push(Debris::new(self.moving_block.x, drop_y, left_over,  false)); }
                if right_over > 0.0 { self.debris.push(Debris::new(new_x + new_width,   drop_y, right_over, true));  }

                self.combo = 0;
                self.score += 10;
                self.tower.push(new_x, new_width);

                if new_width < MIN_BLOCK_WIDTH {
                    audio.play_miss(volume);
                    self.state = GameState::GameOver;
                    return;
                }
                self.spawn_next_block(new_width, new_x);
            }
        }
    }

    // ─── Update ──────────────────────────────────────────────────────────────

    pub fn update(&mut self, dt: f32, audio: &AudioBank) {
        self.time += dt;

        let space_or_click = is_key_pressed(KeyCode::Space)
            || is_mouse_button_pressed(MouseButton::Left);

        match self.state {
            // ── Menu ─────────────────────────────────────────────────────────
            GameState::Menu => {
                if is_key_pressed(KeyCode::Space) || is_clicked(MENU_PLAY_BTN) {
                    self.reset();
                    self.state = GameState::Playing;
                } else if is_key_pressed(KeyCode::S) || is_clicked(MENU_SETTINGS_BTN) {
                    self.settings_from_pause = false;
                    self.state = GameState::Settings;
                }
            }

            // ── Settings ─────────────────────────────────────────────────────
            GameState::Settings => {
                // Clicking a row cycles its value
                let card_x = (CANVAS_W - 320.0) / 2.0;
                let card_y = (CANVAS_H - 270.0) / 2.0;

                if is_key_pressed(KeyCode::D) || is_clicked((card_x, card_y + 54.0, 320.0, 52.0)) {
                    self.settings.difficulty = self.settings.difficulty.next();
                }
                if is_key_pressed(KeyCode::V) || is_clicked((card_x, card_y + 112.0, 320.0, 52.0)) {
                    self.settings.volume = self.settings.volume.next();
                }
                if is_key_pressed(KeyCode::G) || is_clicked((card_x, card_y + 170.0, 320.0, 52.0)) {
                    self.settings.show_guide = !self.settings.show_guide;
                }
                // Back
                if is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::S)
                    || is_clicked(SETTINGS_BACK_BTN)
                {
                    self.state = if self.settings_from_pause {
                        GameState::Paused
                    } else {
                        GameState::Menu
                    };
                }
            }

            // ── Playing ──────────────────────────────────────────────────────
            GameState::Playing => {
                self.moving_block.update(dt);
                self.tower.update_scroll(dt);
                self.moving_block.y = self.tower.top_surface_y() - BLOCK_HEIGHT;
                self.perfect_flash = (self.perfect_flash - dt * 3.5).max(0.0);

                for d in &mut self.debris { d.update(dt); }
                self.debris.retain(|d| !d.is_dead());

                // Pause: ESC key or pause button click
                if is_key_pressed(KeyCode::Escape) || is_clicked(PAUSE_TOGGLE_BTN) {
                    self.state = GameState::Paused;
                    return;
                }

                // Drop: Space or click anywhere EXCEPT the pause button
                let pause_click = is_mouse_button_pressed(MouseButton::Left) && {
                    let (mx, my) = mouse_position();
                    let (px, py, pw, ph) = PAUSE_TOGGLE_BTN;
                    mx >= px && mx <= px + pw && my >= py && my <= py + ph
                };
                if (is_key_pressed(KeyCode::Space) || is_mouse_button_pressed(MouseButton::Left))
                    && !pause_click
                {
                    self.do_drop(audio);
                }
            }

            // ── Paused ───────────────────────────────────────────────────────
            GameState::Paused => {
                if is_key_pressed(KeyCode::Escape) || is_clicked(PAUSE_RESUME_BTN) {
                    self.state = GameState::Playing;
                } else if is_clicked(PAUSE_SETTINGS_BTN) || is_key_pressed(KeyCode::S) {
                    self.settings_from_pause = true;
                    self.state = GameState::Settings;
                } else if is_clicked(PAUSE_MENU_BTN) || is_key_pressed(KeyCode::M) {
                    self.reset();
                    self.state = GameState::Menu;
                }
            }

            // ── Game Over ────────────────────────────────────────────────────
            GameState::GameOver => {
                if space_or_click {
                    self.reset();
                    self.state = GameState::Playing;
                }
                if is_key_pressed(KeyCode::Escape) {
                    self.reset();
                    self.state = GameState::Menu;
                }
            }
        }
    }

    // ─── Draw ────────────────────────────────────────────────────────────────

    pub fn draw(&self) {
        let (r, g, b) = COLOR_BG;
        clear_background(Color::from_rgba(r, g, b, 255));

        // Subtle vertical grid lines
        for i in 0..8 {
            let x = i as f32 * (CANVAS_W / 7.0);
            draw_line(x, 0.0, x, CANVAS_H, 1.0, Color::new(1.0, 1.0, 1.0, 0.025));
        }

        match self.state {
            GameState::Menu => {
                self.tower.draw(None);
                ui::draw_menu(self.time);
            }
            GameState::Settings => {
                self.tower.draw(None);
                ui::draw_settings(&self.settings, self.time);
            }
            GameState::Playing => {
                let guide = self.settings.show_guide
                    .then(|| (self.tower.top().x, self.tower.top().width));
                self.tower.draw(guide);

                for d in &self.debris {
                    let (dr, dg, db) = COLOR_DEBRIS;
                    draw_rectangle(d.x, d.y, d.width, BLOCK_HEIGHT,
                        Color::new(dr as f32/255.0, dg as f32/255.0, db as f32/255.0, d.alpha));
                }

                let (mr, mg, mb) = COLOR_MOVING;
                // Glow
                draw_rectangle(
                    self.moving_block.x - 3.0, self.moving_block.y - 3.0,
                    self.moving_block.width + 6.0, BLOCK_HEIGHT + 6.0,
                    Color::new(0.9, 0.9, 0.85, 0.15));
                // Block
                draw_rectangle(
                    self.moving_block.x, self.moving_block.y,
                    self.moving_block.width, BLOCK_HEIGHT,
                    Color::from_rgba(mr, mg, mb, 255));
                // Top sheen
                draw_rectangle(
                    self.moving_block.x + 2.0, self.moving_block.y + 2.0,
                    self.moving_block.width - 4.0, 4.0,
                    Color::new(1.0, 1.0, 1.0, 0.35));

                ui::draw_perfect_flash(self.perfect_flash);
                ui::draw_hud(self.score, self.combo, self.milestone);
                ui::draw_pause_button();
            }
            GameState::Paused => {
                // Draw frozen gameplay beneath the overlay
                let guide = self.settings.show_guide
                    .then(|| (self.tower.top().x, self.tower.top().width));
                self.tower.draw(guide);

                let (mr, mg, mb) = COLOR_MOVING;
                draw_rectangle(
                    self.moving_block.x, self.moving_block.y,
                    self.moving_block.width, BLOCK_HEIGHT,
                    Color::from_rgba(mr, mg, mb, 200));

                ui::draw_hud(self.score, self.combo, self.milestone);
                ui::draw_pause_overlay(self.time);
            }
            GameState::GameOver => {
                self.tower.draw(None);
                ui::draw_game_over(self.score, self.best_score, self.time);
            }
        }
    }
}
