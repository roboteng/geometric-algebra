use crate::ga2::MVec;
use bevy::prelude::*;
use minifb::{Key, Window, WindowOptions};

const WIDTH: usize = 800;
const HEIGHT: usize = 600;

pub struct Graphics {
    window: Window,
    buffer: Vec<u32>,
}

impl Graphics {
    pub fn new() -> Result<Self, minifb::Error> {
        let mut window = Window::new(
            "Geometric Algebra Graphics",
            WIDTH,
            HEIGHT,
            WindowOptions::default(),
        )?;

        // Limit to max ~60 fps update rate
        window.set_target_fps(60);

        let buffer = vec![0; WIDTH * HEIGHT];

        Ok(Graphics { window, buffer })
    }

    pub fn clear(&mut self, color: u32) {
        self.buffer.fill(color);
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x < WIDTH && y < HEIGHT {
            self.buffer[y * WIDTH + x] = color;
        }
    }

    pub fn draw_point(&mut self, point: MVec, color: u32, size: usize) {
        // Check if point is valid (non-zero e0 component for rehomogenization)
        if point.items[crate::ga2::e0].abs() < 1e-6 {
            return; // Skip drawing points at infinity
        }

        // Convert homogeneous point to screen coordinates
        let rehom = point.rehomogenize();

        // Convert from GA coordinates to screen coordinates
        // Assuming GA coordinates are in range [-1, 1] and screen is [0, WIDTH/HEIGHT]
        let x = ((rehom.items[crate::ga2::e01] + 1.0) * 0.5 * WIDTH as f32) as i32;
        let y = ((1.0 - rehom.items[crate::ga2::e20]) * 0.5 * HEIGHT as f32) as i32;

        // Clamp coordinates to screen bounds
        if x < -(size as i32)
            || x > (WIDTH as i32 + size as i32)
            || y < -(size as i32)
            || y > (HEIGHT as i32 + size as i32)
        {
            return; // Skip drawing points outside screen bounds
        }

        // Draw a small square for the point
        let half_size = size as i32 / 2;
        for dy in -half_size..=half_size {
            for dx in -half_size..=half_size {
                let px = x + dx;
                let py = y + dy;
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    self.set_pixel(px as usize, py as usize, color);
                }
            }
        }
    }

    pub fn draw_line(&mut self, line: MVec, color: u32) {
        // Line equation: ax + by + c = 0
        let a = line.items[crate::ga2::e1];
        let b = line.items[crate::ga2::e2];
        let c = line.items[crate::ga2::e0];

        // If line is nearly vertical, iterate over y
        if b.abs() > a.abs() {
            for y in 0..HEIGHT {
                let screen_y = y as f32;
                let ga_y = 1.0 - 2.0 * screen_y / HEIGHT as f32; // Convert screen to GA coords

                if b.abs() > 1e-6 {
                    let ga_x = -(a * ga_y + c) / b;
                    let screen_x = ((ga_x + 1.0) * 0.5 * WIDTH as f32) as i32;

                    if screen_x >= 0 && screen_x < WIDTH as i32 {
                        self.set_pixel(screen_x as usize, y, color);
                    }
                }
            }
        } else {
            // Otherwise iterate over x
            for x in 0..WIDTH {
                let screen_x = x as f32;
                let ga_x = 2.0 * screen_x / WIDTH as f32 - 1.0; // Convert screen to GA coords

                if a.abs() > 1e-6 {
                    let ga_y = -(b * ga_x + c) / a;
                    let screen_y = ((1.0 - ga_y) * 0.5 * HEIGHT as f32) as i32;

                    if screen_y >= 0 && screen_y < HEIGHT as i32 {
                        self.set_pixel(x, screen_y as usize, color);
                    }
                }
            }
        }
    }

    pub fn draw_circle(&mut self, center_x: f32, center_y: f32, radius: f32, color: u32) {
        let cx = ((center_x + 1.0) * 0.5 * WIDTH as f32) as i32;
        let cy = ((1.0 - center_y) * 0.5 * HEIGHT as f32) as i32;
        let r = (radius * WIDTH as f32 * 0.5) as i32;

        // Bresenham's circle algorithm
        let mut x = 0;
        let mut y = r;
        let mut d = 3 - 2 * r;

        while y >= x {
            // Draw 8 octants
            let points = [
                (cx + x, cy + y),
                (cx - x, cy + y),
                (cx + x, cy - y),
                (cx - x, cy - y),
                (cx + y, cy + x),
                (cx - y, cy + x),
                (cx + y, cy - x),
                (cx - y, cy - x),
            ];

            for (px, py) in points {
                if px >= 0 && px < WIDTH as i32 && py >= 0 && py < HEIGHT as i32 {
                    self.set_pixel(px as usize, py as usize, color);
                }
            }

            x += 1;
            if d > 0 {
                y -= 1;
                d = d + 4 * (x - y) + 10;
            } else {
                d = d + 4 * x + 6;
            }
        }
    }

    pub fn update(&mut self) -> bool {
        self.window
            .update_with_buffer(&self.buffer, WIDTH, HEIGHT)
            .is_ok()
    }

    pub fn is_open(&self) -> bool {
        self.window.is_open()
    }

    pub fn is_key_down(&self, key: Key) -> bool {
        self.window.is_key_down(key)
    }

    pub fn get_keys(&self) -> Option<Vec<Key>> {
        let keys = self.window.get_keys();
        if keys.is_empty() { None } else { Some(keys) }
    }
}

// Color constants for convenience
pub mod colors {
    pub const BLACK: u32 = 0x000000;
    pub const WHITE: u32 = 0xFFFFFF;
    pub const RED: u32 = 0xFF0000;
    pub const GREEN: u32 = 0x00FF00;
    pub const BLUE: u32 = 0x0000FF;
    pub const YELLOW: u32 = 0xFFFF00;
    pub const CYAN: u32 = 0x00FFFF;
    pub const MAGENTA: u32 = 0xFF00FF;
    pub const GRAY: u32 = 0x808080;
    pub const DARK_GRAY: u32 = 0x404040;
    pub const LIGHT_GRAY: u32 = 0xC0C0C0;
}

// Manual implementation of Send and Sync for Graphics
// This is safe because we're using Bevy in single-threaded mode
unsafe impl Send for Graphics {}
unsafe impl Sync for Graphics {}

// Manual implementation of Resource trait
impl Resource for Graphics {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graphics_creation() {
        // This test might fail in headless environments
        // Graphics::new().unwrap();
    }
}
