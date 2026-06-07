// ─── Canvas & Block Geometry ────────────────────────────────────────────────

pub const CANVAS_W: f32 = 480.0;
pub const CANVAS_H: f32 = 700.0;

pub const BLOCK_HEIGHT: f32 = 28.0;
pub const INITIAL_BLOCK_WIDTH: f32 = 220.0;
pub const MIN_BLOCK_WIDTH: f32 = 8.0;

/// How many px the top of the tower sits above the bottom of the screen.
pub const TOWER_BOTTOM_Y: f32 = CANVAS_H - 60.0;

// ─── In-Game Settings ────────────────────────────────────────────────────────

/// Selectable difficulty levels — each changes speed, tolerance, and recovery.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Difficulty::Easy => "EASY",
            Difficulty::Normal => "NORMAL",
            Difficulty::Hard => "HARD",
        }
    }

    /// Pixels within which a drop counts as "perfect".
    pub fn perfect_tolerance(self) -> f32 {
        match self {
            Difficulty::Easy => 8.0,
            Difficulty::Normal => 3.0,
            Difficulty::Hard => 1.0,
        }
    }

    /// Pixels recovered on a perfect drop.
    pub fn perfect_recovery(self) -> f32 {
        match self {
            Difficulty::Easy => 20.0,
            Difficulty::Normal => 12.0,
            Difficulty::Hard => 6.0,
        }
    }

    /// Global multiplier applied on top of the milestone speed.
    pub fn speed_multiplier(self) -> f32 {
        match self {
            Difficulty::Easy => 0.75,
            Difficulty::Normal => 1.0,
            Difficulty::Hard => 1.4,
        }
    }

    /// Cycle through Easy → Normal → Hard → Easy.
    pub fn next(self) -> Self {
        match self {
            Difficulty::Easy => Difficulty::Normal,
            Difficulty::Normal => Difficulty::Hard,
            Difficulty::Hard => Difficulty::Easy,
        }
    }
}

/// Master volume level.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VolumeLevel {
    Off,
    Low,
    High,
}

impl VolumeLevel {
    pub fn label(self) -> &'static str {
        match self {
            VolumeLevel::Off => "OFF",
            VolumeLevel::Low => "LOW",
            VolumeLevel::High => "HIGH",
        }
    }

    pub fn value(self) -> f32 {
        match self {
            VolumeLevel::Off => 0.0,
            VolumeLevel::Low => 0.45,
            VolumeLevel::High => 1.0,
        }
    }

    pub fn next(self) -> Self {
        match self {
            VolumeLevel::Off => VolumeLevel::Low,
            VolumeLevel::Low => VolumeLevel::High,
            VolumeLevel::High => VolumeLevel::Off,
        }
    }
}

/// All player-adjustable settings. Passed through the game loop so every
/// system reads from a single source of truth.
#[derive(Clone)]
pub struct GameSettings {
    pub difficulty: Difficulty,
    pub volume: VolumeLevel,
    /// If true, a subtle alignment guide line is drawn at the tower edge.
    pub show_guide: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::Normal,
            volume: VolumeLevel::High,
            show_guide: false,
        }
    }
}

// ─── Speed Milestones ────────────────────────────────────────────────────────

/// Returns the block oscillation speed (px/s) for the given tower height,
/// scaled by the current difficulty multiplier.
pub fn speed_for_height(blocks: usize, settings: &GameSettings) -> f32 {
    let base = CANVAS_W * 0.8;
    let milestone_speed = if blocks <= 10 {
        base * 0.5 / 2.0
    } else if blocks <= 30 {
        base * 1.0 / 2.0
    } else {
        base * 2.0 / 2.0
    };
    milestone_speed * settings.difficulty.speed_multiplier()
}

// ─── Color Palette ───────────────────────────────────────────────────────────

/// Background colour (deep dark navy).
pub const COLOR_BG: (u8, u8, u8) = (13, 13, 20);

/// Moving block colour.
pub const COLOR_MOVING: (u8, u8, u8) = (245, 245, 230);

/// Debris / sliced-off piece colour.
pub const COLOR_DEBRIS: (u8, u8, u8) = (180, 80, 80);

/// Returns a tower block colour that shifts hue as the stack grows.
/// Cycles: cool-blue → teal → violet → indigo.
pub fn tower_block_color(index: usize) -> macroquad::color::Color {
    use macroquad::color::Color;
    let t = (index % 60) as f32 / 60.0;
    let stops: [(f32, f32, f32); 4] = [
        (0.118, 0.416, 0.941),
        (0.000, 0.784, 0.667),
        (0.608, 0.365, 0.898),
        (0.118, 0.416, 0.941),
    ];
    let seg = (t * 3.0).floor() as usize;
    let local = (t * 3.0) - seg as f32;
    let (r0, g0, b0) = stops[seg];
    let (r1, g1, b1) = stops[seg + 1];
    Color::new(
        r0 + (r1 - r0) * local,
        g0 + (g1 - g0) * local,
        b0 + (b1 - b0) * local,
        1.0,
    )
}

// ─── Audio Frequencies ───────────────────────────────────────────────────────

pub const SAMPLE_RATE: u32 = 44_100;

/// Chord notes (Hz) played on a perfect drop — a bright major 7th.
pub const PERFECT_CHORD_HZ: &[f32] = &[523.25, 659.25, 783.99, 987.77];

/// Frequency for the miss / thud sound.
pub const MISS_HZ: f32 = 80.0;

/// Duration of sound effects in seconds.
pub const SFX_DURATION_SECS: f32 = 0.18;
pub const MISS_DURATION_SECS: f32 = 0.25;

// ─── UI Button Regions ───────────────────────────────────────────────────────
// All clickable bounding boxes: (x, y, w, h). Shared between ui.rs and game.rs
// so click detection and drawing always use the same coordinates.

// Menu screen
pub const MENU_PLAY_BTN:     (f32, f32, f32, f32) = (130.0, 296.0, 220.0, 50.0);
pub const MENU_SETTINGS_BTN: (f32, f32, f32, f32) = (130.0, 358.0, 220.0, 50.0);

// In-game pause toggle (top-right)
pub const PAUSE_TOGGLE_BTN: (f32, f32, f32, f32) = (438.0, 8.0, 34.0, 34.0);

// Pause overlay (card: x=100, y=225, w=280, h=250)
pub const PAUSE_RESUME_BTN:   (f32, f32, f32, f32) = (110.0, 287.0, 260.0, 42.0);
pub const PAUSE_SETTINGS_BTN: (f32, f32, f32, f32) = (110.0, 340.0, 260.0, 42.0);
pub const PAUSE_MENU_BTN:     (f32, f32, f32, f32) = (110.0, 393.0, 260.0, 42.0);

// Settings screen back button
pub const SETTINGS_BACK_BTN: (f32, f32, f32, f32) = (130.0, 453.0, 220.0, 28.0);
