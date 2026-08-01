use crate::world::{world_origin, LocalArcade, DRAW_SCALE};
use macroquad::prelude::*;

const SPEED: f32 = 90.0;
const RADIUS: f32 = 6.0;

pub struct Player {
    pub x: f32,
    pub y: f32,
}

impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn pos(&self) -> Vec2 {
        vec2(self.x, self.y)
    }

    pub fn update(&mut self, arcade: &LocalArcade, speed_mult: f32) {
        let mut dx: f32 = 0.0;
        let mut dy: f32 = 0.0;
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dx -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dx += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dy -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dy += 1.0;
        }

        if dx != 0.0 || dy != 0.0 {
            let len = (dx * dx + dy * dy).sqrt();
            dx /= len;
            dy /= len;
            let dt = get_frame_time();
            let speed = SPEED * speed_mult;
            let nx = self.x + dx * speed * dt;
            let ny = self.y + dy * speed * dt;
            if !arcade.collides(nx, self.y, RADIUS) {
                self.x = nx;
            }
            if !arcade.collides(self.x, ny, RADIUS) {
                self.y = ny;
            }
        }
    }

    pub fn draw(&self, sticker_glow: bool) {
        let origin = world_origin();
        let s = DRAW_SCALE;
        let sx = origin.x + self.x * s;
        let sy = origin.y + self.y * s;

        if sticker_glow {
            let pulse = ((get_time() as f32 * 4.0).sin() * 0.5 + 0.5) * 40.0 + 40.0;
            draw_circle(sx, sy, 16.0, Color::from_rgba(255, 200, 80, pulse as u8));
        }

        let px_size = 3.0;
        let px = |ox: f32, oy: f32, c: Color| {
            draw_rectangle(
                (sx + ox * px_size).floor(),
                (sy + oy * px_size).floor(),
                px_size,
                px_size,
                c,
            );
        };
        let skin = Color::from_rgba(255, 214, 170, 255);
        let shirt = Color::from_rgba(70, 140, 220, 255);
        let pants = Color::from_rgba(50, 60, 90, 255);
        let hair = Color::from_rgba(60, 40, 30, 255);

        for x in -1..=1 {
            px(x as f32, -3.0, hair);
        }
        for x in -1..=1 {
            for y in -2..=-1 {
                px(x as f32, y as f32, skin);
            }
        }
        for x in -2..=2 {
            for y in 0..=2 {
                px(x as f32, y as f32, shirt);
            }
        }
        for x in -1..=1 {
            for y in 3..=4 {
                px(x as f32, y as f32, pants);
            }
        }
    }
}
