use macroquad::prelude::*;
use crate::constants::*;

// ─── Placed Block ─────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct PlacedBlock {
    pub x: f32,
    pub width: f32,
    pub color: Color,
}

// ─── Tower ───────────────────────────────────────────────────────────────────

pub struct Tower {
    /// Blocks stored bottom-up (index 0 = ground block).
    pub blocks: Vec<PlacedBlock>,
    /// Camera scroll offset — how many pixels the tower has risen above baseline.
    pub scroll_y: f32,
    /// Target scroll (animated).
    target_scroll_y: f32,
}

impl Tower {
    pub fn new() -> Self {
        // Seed with a wide foundation block.
        let ground = PlacedBlock {
            x: (CANVAS_W - INITIAL_BLOCK_WIDTH) / 2.0,
            width: INITIAL_BLOCK_WIDTH,
            color: tower_block_color(0),
        };
        Self {
            blocks: vec![ground],
            scroll_y: 0.0,
            target_scroll_y: 0.0,
        }
    }

    /// The topmost placed block.
    pub fn top(&self) -> &PlacedBlock {
        self.blocks.last().expect("tower is never empty")
    }

    /// How many blocks have been successfully placed (excluding ground).
    pub fn placed_count(&self) -> usize {
        self.blocks.len().saturating_sub(1)
    }

    /// Push a new block onto the tower.
    pub fn push(&mut self, x: f32, width: f32) {
        let idx = self.blocks.len();
        self.blocks.push(PlacedBlock {
            x,
            width,
            color: tower_block_color(idx),
        });
        // Scroll up one block height when the tower grows past halfway.
        let tower_pixel_height = self.blocks.len() as f32 * BLOCK_HEIGHT;
        let visible_threshold = CANVAS_H * 0.45;
        if tower_pixel_height > visible_threshold {
            self.target_scroll_y += BLOCK_HEIGHT;
        }
    }

    /// Smooth the camera scroll toward target.
    pub fn update_scroll(&mut self, dt: f32) {
        let diff = self.target_scroll_y - self.scroll_y;
        self.scroll_y += diff * (dt * 12.0).min(1.0);
    }

    /// Y position of the top surface of the topmost block (screen space).
    pub fn top_surface_y(&self) -> f32 {
        let stack_top_index = self.blocks.len() as f32; // 1-based
        TOWER_BOTTOM_Y - stack_top_index * BLOCK_HEIGHT + self.scroll_y
    }

    /// Draw all tower blocks. Optionally draws an alignment guide line.
    pub fn draw(&self, guide: Option<(f32, f32)>) {
        for (i, block) in self.blocks.iter().enumerate() {
            let y = TOWER_BOTTOM_Y - (i as f32 + 1.0) * BLOCK_HEIGHT + self.scroll_y;

            // Cull off-screen blocks.
            if y > CANVAS_H || y + BLOCK_HEIGHT < 0.0 {
                continue;
            }

            // Subtle inner highlight on top edge.
            draw_rectangle(block.x, y, block.width, BLOCK_HEIGHT, block.color);
            draw_rectangle(
                block.x + 1.0,
                y + 1.0,
                block.width - 2.0,
                3.0,
                Color::new(1.0, 1.0, 1.0, 0.15),
            );
        }

        // Alignment guide — dashed lines at the edges of the top block.
        if let Some((gx, gw)) = guide {
            let top_y = self.top_surface_y();
            draw_line(gx, 0.0, gx, top_y, 1.0, Color::new(1.0, 1.0, 1.0, 0.18));
            draw_line(gx + gw, 0.0, gx + gw, top_y, 1.0, Color::new(1.0, 1.0, 1.0, 0.18));
        }
    }
}
