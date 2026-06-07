use macroquad::prelude::*;
use crate::constants::{
    CANVAS_W, CANVAS_H,
    GameSettings, Difficulty,
    MENU_PLAY_BTN, MENU_SETTINGS_BTN,
    PAUSE_TOGGLE_BTN,
    PAUSE_RESUME_BTN, PAUSE_SETTINGS_BTN, PAUSE_MENU_BTN,
    SETTINGS_BACK_BTN,
};

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn is_mouse_over(rect: (f32, f32, f32, f32)) -> bool {
    let (mx, my) = mouse_position();
    mx >= rect.0 && mx <= rect.0 + rect.2 && my >= rect.1 && my <= rect.1 + rect.3
}

fn draw_centered_text(text: &str, y: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (CANVAS_W - dims.width) / 2.0, y, size, color);
}

fn draw_centered_text_in(text: &str, bx: f32, bw: f32, y: f32, size: f32, color: Color) {
    let dims = measure_text(text, None, size as u16, 1.0);
    draw_text(text, bx + (bw - dims.width) / 2.0, y, size, color);
}

fn draw_rect_outline(x: f32, y: f32, w: f32, h: f32, thick: f32, color: Color) {
    draw_rectangle(x, y, w, thick, color);
    draw_rectangle(x, y + h - thick, w, thick, color);
    draw_rectangle(x, y, thick, h, color);
    draw_rectangle(x + w - thick, y, thick, h, color);
}

/// A panel card — used for overlays and info displays (game-over, settings, pause).
fn draw_glass_card(x: f32, y: f32, w: f32, h: f32) {
    // Drop shadow
    draw_rectangle(x + 5.0, y + 5.0, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
    // Fill — noticeably lighter than background so it reads as a panel
    draw_rectangle(x, y, w, h, Color::new(0.10, 0.12, 0.24, 0.94));
    // Visible border
    draw_rect_outline(x, y, w, h, 1.5, Color::new(0.38, 0.50, 1.0, 0.55));
    // Top sheen
    draw_rectangle(x + 2.0, y + 2.0, w - 4.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.10));
}

/// A clickable button with a clear border and hover highlight.
fn draw_btn(rect: (f32, f32, f32, f32), label: &str, size: f32, col: Color) {
    let (x, y, w, h) = rect;
    let hovered = is_mouse_over(rect);
    if hovered {
        // Bright lit-up hover state
        draw_rectangle(x + 3.0, y + 3.0, w, h, Color::new(0.0, 0.0, 0.0, 0.45));
        draw_rectangle(x, y, w, h, Color::new(0.14, 0.22, 0.52, 0.97));
        draw_rect_outline(x, y, w, h, 2.0, Color::new(0.55, 0.70, 1.0, 0.95));
        // Left accent bar
        draw_rectangle(x + 1.0, y + 5.0, 3.0, h - 10.0, Color::new(0.55, 0.75, 1.0, 1.0));
    } else {
        // Resting state — still clearly visible
        draw_rectangle(x + 3.0, y + 3.0, w, h, Color::new(0.0, 0.0, 0.0, 0.40));
        draw_rectangle(x, y, w, h, Color::new(0.09, 0.11, 0.23, 0.93));
        draw_rect_outline(x, y, w, h, 1.5, Color::new(0.35, 0.45, 0.85, 0.60));
        draw_rectangle(x + 2.0, y + 2.0, w - 4.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.09));
    }
    let text_alpha = if hovered { 1.0 } else { 0.92 };
    draw_centered_text_in(
        label, x, w,
        y + h / 2.0 + size * 0.36,
        size,
        Color::new(col.r, col.g, col.b, text_alpha),
    );
}

// ─── HUD ──────────────────────────────────────────────────────────────

pub fn draw_hud(score: u32, combo: u32, milestone: u8) {
    draw_text("SCORE", 18.0, 20.0, 14.0, Color::new(0.6, 0.6, 0.7, 0.7));
    draw_text(format!("{:06}", score).as_str(), 18.0, 48.0, 38.0, Color::new(0.95, 0.95, 0.90, 1.0));

    // Combo badge — sits below score so it never overlaps the pause button
    if combo >= 2 {
        let combo_str = format!("×{} COMBO", combo);
        let dims = measure_text(&combo_str, None, 18, 1.0);
        let bx = 18.0;
        let by = 54.0;
        draw_rectangle(bx - 4.0, by, dims.width + 12.0, 24.0, Color::new(1.0, 0.84, 0.0, 0.18));
        draw_rect_outline(bx - 4.0, by, dims.width + 12.0, 24.0, 1.0, Color::new(1.0, 0.84, 0.0, 0.55));
        draw_text(&combo_str, bx, by + 17.0, 18.0, Color::new(1.0, 0.88, 0.2, 1.0));
    }

    let speed_label = match milestone {
        1 => "● LEISURELY",
        2 => "●● STANDARD",
        _ => "●●● FRENETIC",
    };
    let col = match milestone {
        1 => Color::new(0.2, 0.9, 0.5, 0.75),
        2 => Color::new(0.2, 0.7, 1.0, 0.75),
        _ => Color::new(1.0, 0.35, 0.35, 0.75),
    };
    let dims = measure_text(speed_label, None, 13, 1.0);
    draw_text(speed_label, CANVAS_W - dims.width - 12.0, CANVAS_H - 14.0, 13.0, col);
}

// ─── Pause Toggle Button ──────────────────────────────────────────────────────

/// Small pause button rendered in the top-right corner during gameplay.
pub fn draw_pause_button() {
    let (bx, by, bw, bh) = PAUSE_TOGGLE_BTN;
    let hovered = is_mouse_over(PAUSE_TOGGLE_BTN);

    // Always-visible background
    draw_rectangle(bx, by, bw, bh,
        Color::new(0.09, 0.11, 0.23, 0.92));
    draw_rect_outline(bx, by, bw, bh, 1.5,
        Color::new(0.35, 0.45, 0.85, if hovered { 0.95 } else { 0.60 }));

    // Two vertical bars (pause icon)
    let bar_w = 6.0;
    let bar_h = 14.0;
    let cx = bx + bw / 2.0;
    let cy = by + bh / 2.0;
    let bar_col = Color::new(0.85, 0.88, 1.0, if hovered { 1.0 } else { 0.88 });
    draw_rectangle(cx - bar_w - 3.0, cy - bar_h / 2.0, bar_w, bar_h, bar_col);
    draw_rectangle(cx + 3.0,         cy - bar_h / 2.0, bar_w, bar_h, bar_col);
}

// ─── Perfect Flash ────────────────────────────────────────────────────────────

pub fn draw_perfect_flash(alpha: f32) {
    if alpha <= 0.0 { return; }
    draw_rectangle(0.0, 0.0, CANVAS_W, CANVAS_H, Color::new(1.0, 0.92, 0.3, alpha * 0.18));
    draw_centered_text("PERFECT!", CANVAS_H * 0.38, 42.0, Color::new(1.0, 0.92, 0.3, alpha));
}

// ─── Menu Screen ─────────────────────────────────────────────────────────────

pub fn draw_menu(time: f32) {
    // Pulsing title
    let pulse = 1.0 + (time * 2.2).sin() * 0.04;
    let title = "RHYTHM DROP";
    let title_size = (52.0 * pulse) as u16;
    let dims = measure_text(title, None, title_size, 1.0);
    draw_text(
        title,
        (CANVAS_W - dims.width) / 2.0,
        CANVAS_H * 0.31,
        title_size as f32,
        Color::new(0.95, 0.95, 0.88, 1.0),
    );

    draw_centered_text(
        "A PRECISION STACKING GAME",
        CANVAS_H * 0.31 + 30.0,
        14.0,
        Color::new(0.55, 0.55, 0.70, 0.85),
    );

    // PLAY button
    let play_alpha = 0.7 + (time * 3.0).sin() * 0.3;
    draw_btn(MENU_PLAY_BTN, "PLAY", 22.0, Color::new(0.9, 0.95, 1.0, play_alpha));

    // SETTINGS button
    draw_btn(MENU_SETTINGS_BTN, "SETTINGS", 18.0, Color::new(0.75, 0.75, 0.90, 1.0));

    draw_centered_text(
        "Drop blocks. Stay on target. Survive.",
        CANVAS_H * 0.76,
        13.0,
        Color::new(0.40, 0.40, 0.55, 0.60),
    );
}

// ─── Pause Overlay ────────────────────────────────────────────────────────────

pub fn draw_pause_overlay(time: f32) {
    draw_rectangle(0.0, 0.0, CANVAS_W, CANVAS_H, Color::new(0.0, 0.0, 0.0, 0.60));

    // Card: x=100, y=225, w=280, h=250
    draw_glass_card(100.0, 225.0, 280.0, 250.0);

    draw_centered_text("PAUSED", 268.0, 30.0, Color::new(0.85, 0.85, 1.0, 1.0));

    draw_btn(PAUSE_RESUME_BTN,   "RESUME",    18.0, Color::new(0.4, 1.0, 0.6, 1.0));
    draw_btn(PAUSE_SETTINGS_BTN, "SETTINGS",  16.0, Color::new(0.75, 0.75, 0.90, 1.0));
    draw_btn(PAUSE_MENU_BTN,     "MAIN MENU", 16.0, Color::new(0.70, 0.70, 0.80, 0.90));

    let blink = if (time * 2.5).sin() > 0.0 { 0.5f32 } else { 0.2 };
    draw_centered_text("ESC  to resume", 475.0, 12.0, Color::new(0.5, 0.5, 0.65, blink));
}

// ─── Settings Screen ─────────────────────────────────────────────────────────

pub fn draw_settings(settings: &GameSettings, time: f32) {
    draw_rectangle(0.0, 0.0, CANVAS_W, CANVAS_H, Color::new(0.0, 0.0, 0.0, 0.55));

    let card_w = 320.0;
    let card_h = 270.0;
    let card_x = (CANVAS_W - card_w) / 2.0;
    let card_y = (CANVAS_H - card_h) / 2.0;

    draw_glass_card(card_x, card_y, card_w, card_h);
    draw_centered_text("SETTINGS", card_y + 38.0, 28.0, Color::new(0.9, 0.9, 1.0, 1.0));

    // Difficulty row (clickable)
    let diff_col = match settings.difficulty {
        Difficulty::Easy   => Color::new(0.2, 0.9, 0.5, 1.0),
        Difficulty::Normal => Color::new(0.2, 0.7, 1.0, 1.0),
        Difficulty::Hard   => Color::new(1.0, 0.35, 0.35, 1.0),
    };
    let diff_hovered = is_mouse_over((card_x, card_y + 54.0, card_w, 52.0));
    if diff_hovered {
        draw_rectangle(card_x, card_y + 54.0, card_w, 52.0, Color::new(1.0,1.0,1.0,0.05));
    }
    draw_text("DIFFICULTY", card_x + 20.0, card_y + 72.0, 13.0, Color::new(0.55, 0.55, 0.70, 0.8));
    draw_text(settings.difficulty.label(), card_x + 20.0, card_y + 94.0, 22.0, diff_col);
    draw_text("[D]", card_x + card_w - 44.0, card_y + 94.0, 13.0, Color::new(0.4, 0.4, 0.55, 0.65));

    // Volume row (clickable)
    let vol_hovered = is_mouse_over((card_x, card_y + 112.0, card_w, 52.0));
    if vol_hovered {
        draw_rectangle(card_x, card_y + 112.0, card_w, 52.0, Color::new(1.0,1.0,1.0,0.05));
    }
    draw_text("VOLUME", card_x + 20.0, card_y + 130.0, 13.0, Color::new(0.55, 0.55, 0.70, 0.8));
    draw_text(settings.volume.label(), card_x + 20.0, card_y + 152.0, 22.0, Color::new(0.9, 0.75, 0.2, 1.0));
    draw_text("[V]", card_x + card_w - 44.0, card_y + 152.0, 13.0, Color::new(0.4, 0.4, 0.55, 0.65));

    // Guide row (clickable)
    let guide_hovered = is_mouse_over((card_x, card_y + 170.0, card_w, 52.0));
    if guide_hovered {
        draw_rectangle(card_x, card_y + 170.0, card_w, 52.0, Color::new(1.0,1.0,1.0,0.05));
    }
    let guide_val = if settings.show_guide { "ON" } else { "OFF" };
    let guide_col = if settings.show_guide { Color::new(0.2, 0.9, 0.5, 1.0) } else { Color::new(0.55, 0.55, 0.70, 0.8) };
    draw_text("ALIGN GUIDE", card_x + 20.0, card_y + 188.0, 13.0, Color::new(0.55, 0.55, 0.70, 0.8));
    draw_text(guide_val, card_x + 20.0, card_y + 210.0, 22.0, guide_col);
    draw_text("[G]", card_x + card_w - 44.0, card_y + 210.0, 13.0, Color::new(0.4, 0.4, 0.55, 0.65));

    // BACK button
    let blink = if (time * 2.5).sin() > 0.0 { 0.75f32 } else { 0.45 };
    draw_btn(SETTINGS_BACK_BTN, "< BACK", 15.0, Color::new(0.7, 0.7, 0.85, blink));
}

// ─── Game Over Screen ─────────────────────────────────────────────────────────

pub fn draw_game_over(score: u32, best: u32, time: f32) {
    draw_rectangle(0.0, 0.0, CANVAS_W, CANVAS_H, Color::new(0.0, 0.0, 0.0, 0.65));

    let card_w = 300.0;
    let card_h = 220.0;
    let card_x = (CANVAS_W - card_w) / 2.0;
    let card_y = (CANVAS_H - card_h) / 2.0;

    draw_glass_card(card_x, card_y, card_w, card_h);
    draw_centered_text("GAME OVER", card_y + 44.0, 34.0, Color::new(1.0, 0.35, 0.35, 1.0));
    draw_centered_text("SCORE", card_y + 82.0, 13.0, Color::new(0.55, 0.55, 0.70, 0.7));
    draw_centered_text(&format!("{:06}", score), card_y + 108.0, 38.0, Color::new(0.95, 0.95, 0.88, 1.0));

    if best > 0 {
        let (best_str, col) = if score >= best && score > 0 {
            ("★ NEW BEST!".to_string(), Color::new(1.0, 0.88, 0.2, 1.0))
        } else {
            (format!("BEST  {:06}", best), Color::new(0.55, 0.55, 0.70, 0.75))
        };
        draw_centered_text(&best_str, card_y + 140.0, 15.0, col);
    }

    let blink = if (time * 2.5).sin() > 0.0 { 1.0f32 } else { 0.4 };
    draw_centered_text("SPACE / CLICK TO RESTART", card_y + 185.0, 14.0, Color::new(0.7, 0.7, 0.85, blink));
    draw_centered_text("ESC → MENU", card_y + 205.0, 12.0, Color::new(0.45, 0.45, 0.60, blink * 0.7));
}
