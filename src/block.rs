use crate::constants::*;

// ─── Drop Result ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum DropResult {
    /// Perfect flush — no overhang at all.
    Perfect,
    /// Partial hit — new block width after slicing.
    Hit { new_width: f32, new_x: f32 },
    /// Complete miss — block didn't land on tower at all.
    Miss,
}

// ─── Debris (falling sliced piece) ───────────────────────────────────────────

pub struct Debris {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub vy: f32,
    pub alpha: f32,
}

impl Debris {
    pub fn new(x: f32, y: f32, width: f32, _fling_right: bool) -> Self {
        Self {
            x,
            y,
            width,
            vy: 120.0,
            alpha: 1.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.y += self.vy * dt;
        self.vy += 400.0 * dt; // gravity
        self.alpha = (self.alpha - dt * 1.8).max(0.0);
    }

    pub fn is_dead(&self) -> bool {
        self.alpha <= 0.0
    }
}

// ─── Moving Block ─────────────────────────────────────────────────────────────

pub struct MovingBlock {
    pub x: f32,      // left edge
    pub y: f32,      // top edge (fixed while oscillating)
    pub width: f32,
    pub direction: f32, // +1 = right, -1 = left
    pub speed: f32,  // px/sec
}

impl MovingBlock {
    pub fn new(width: f32, y: f32, speed: f32) -> Self {
        Self {
            x: (CANVAS_W - width) / 2.0,
            y,
            width,
            direction: 1.0,
            speed,
        }
    }

    /// Advance oscillation. Bounces off canvas walls.
    pub fn update(&mut self, dt: f32) {
        self.x += self.direction * self.speed * dt;

        if self.x + self.width >= CANVAS_W {
            self.x = CANVAS_W - self.width;
            self.direction = -1.0;
        } else if self.x <= 0.0 {
            self.x = 0.0;
            self.direction = 1.0;
        }
    }

    /// Evaluate the drop against the top of the tower.
    /// `tower_x` and `tower_w` are the left edge and width of the top placed block.
    /// `tolerance` is the pixel window for a "perfect" drop (from GameSettings).
    pub fn evaluate_drop(&self, tower_x: f32, tower_w: f32, tolerance: f32) -> DropResult {
        let m_left = self.x;
        let m_right = self.x + self.width;
        let t_left = tower_x;
        let t_right = tower_x + tower_w;

        // Intersection
        let overlap_left = m_left.max(t_left);
        let overlap_right = m_right.min(t_right);
        let overlap = overlap_right - overlap_left;

        if overlap <= 0.0 {
            return DropResult::Miss;
        }

        let new_width = overlap;

        if (new_width - tower_w).abs() <= tolerance {
            DropResult::Perfect
        } else {
            DropResult::Hit {
                new_width,
                new_x: overlap_left,
            }
        }
    }
}
