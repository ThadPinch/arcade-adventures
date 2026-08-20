use crate::minigames::{draw_frame, MinigameResult};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

struct Target {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    alive: bool,
    points: i32,
}

enum Phase {
    Playing { time_left: f32 },
    Done { tickets: i32, score: i32 },
}

pub struct TargetGallery {
    targets: Vec<Target>,
    /// Aim point in 0..1 for both axes
    cursor_x: f32,
    cursor_y: f32,
    score: i32,
    hits: i32,
    phase: Phase,
    muzzle: f32,
}

impl TargetGallery {
    pub fn new() -> Self {
        let mut targets = Vec::new();
        for i in 0..6 {
            let points = if i % 3 == 0 { 3 } else { 1 };
            targets.push(Target {
                x: gen_range(0.1, 0.9),
                y: 0.18 + (i % 3) as f32 * 0.22,
                vx: gen_range(0.12, 0.32) * if i % 2 == 0 { 1.0 } else { -1.0 },
                vy: gen_range(-0.08, 0.08),
                alive: true,
                points,
            });
        }
        Self {
            targets,
            cursor_x: 0.5,
            cursor_y: 0.5,
            score: 0,
            hits: 0,
            phase: Phase::Playing { time_left: 10.0 },
            muzzle: 0.0,
        }
    }

    pub fn update(&mut self) -> Option<MinigameResult> {
        self.muzzle = (self.muzzle - get_frame_time() * 6.0).max(0.0);
        match &mut self.phase {
            Phase::Playing { time_left } => {
                *time_left -= get_frame_time();
                for t in &mut self.targets {
                    if !t.alive {
                        continue;
                    }
                    t.x += t.vx * get_frame_time();
                    t.y += t.vy * get_frame_time();
                    if t.x < 0.08 || t.x > 0.92 {
                        t.vx *= -1.0;
                        t.x = t.x.clamp(0.08, 0.92);
                    }
                    if t.y < 0.12 || t.y > 0.85 {
                        t.vy *= -1.0;
                        t.y = t.y.clamp(0.12, 0.85);
                    }
                }

                let aim_speed = 0.85;
                if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                    self.cursor_x = (self.cursor_x - get_frame_time() * aim_speed).max(0.05);
                }
                if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                    self.cursor_x = (self.cursor_x + get_frame_time() * aim_speed).min(0.95);
                }
                if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
                    self.cursor_y = (self.cursor_y - get_frame_time() * aim_speed).max(0.08);
                }
                if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
                    self.cursor_y = (self.cursor_y + get_frame_time() * aim_speed).min(0.92);
                }

                if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::E) {
                    self.muzzle = 1.0;
                    for t in &mut self.targets {
                        if t.alive
                            && (t.x - self.cursor_x).abs() < 0.055
                            && (t.y - self.cursor_y).abs() < 0.07
                        {
                            t.alive = false;
                            self.score += t.points;
                            self.hits += 1;
                            break;
                        }
                    }
                }

                if *time_left <= 0.0 || self.targets.iter().all(|t| !t.alive) {
                    let tickets = (self.score).max(1);
                    self.phase = Phase::Done {
                        tickets,
                        score: self.score,
                    };
                }
                None
            }
            Phase::Done { tickets, score } => {
                if is_key_pressed(KeyCode::Space)
                    || is_key_pressed(KeyCode::E)
                    || is_key_pressed(KeyCode::Enter)
                {
                    Some(MinigameResult {
                        tickets: *tickets,
                        summary: format!("Gallery: {score} pts ({} hits)", self.hits),
                    })
                } else {
                    None
                }
            }
        }
    }

    pub fn draw(&self) {
        draw_frame(
            "Target Gallery",
            "WASD aim scope · Space shoot · gold = 3 pts · 10s",
        );
        let left = 100.0;
        let top = 110.0;
        let w = screen_width() - 200.0;
        let h = screen_height() - 220.0;
        draw_rectangle(left, top, w, h, Color::from_rgba(35, 40, 55, 255));
        for i in 1..3 {
            let y = top + h * (i as f32 / 3.0);
            draw_line(left, y, left + w, y, 1.0, Color::from_rgba(60, 65, 80, 255));
        }

        for t in &self.targets {
            if !t.alive {
                continue;
            }
            let x = left + t.x * w;
            let y = top + t.y * h;
            let color = if t.points >= 3 {
                Color::from_rgba(255, 200, 60, 255)
            } else {
                Color::from_rgba(220, 60, 60, 255)
            };
            draw_circle(x, y, 18.0, color);
            draw_circle(x, y, 10.0, WHITE);
            draw_circle(x, y, 4.0, color);
        }

        let cx = left + self.cursor_x * w;
        let cy = top + self.cursor_y * h;
        // Scope reticle
        draw_circle_lines(cx, cy, 18.0, 2.0, Color::from_rgba(255, 255, 120, 220));
        draw_circle_lines(cx, cy, 6.0, 1.5, Color::from_rgba(255, 255, 120, 180));
        draw_line(cx - 14.0, cy, cx + 14.0, cy, 2.0, Color::from_rgba(255, 255, 120, 200));
        draw_line(cx, cy - 14.0, cx, cy + 14.0, 2.0, Color::from_rgba(255, 255, 120, 200));
        // Dim crosshair guides
        draw_line(cx, top, cx, top + h, 1.0, Color::from_rgba(255, 255, 120, 40));
        draw_line(left, cy, left + w, cy, 1.0, Color::from_rgba(255, 255, 120, 40));

        if self.muzzle > 0.0 {
            draw_circle(
                cx,
                cy,
                10.0 * self.muzzle,
                Color::from_rgba(255, 220, 100, (200.0 * self.muzzle) as u8),
            );
        }

        match &self.phase {
            Phase::Playing { time_left } => {
                draw_text(
                    &format!(
                        "Score {}   Hits {}   {:.1}s",
                        self.score, self.hits, time_left
                    ),
                    left,
                    top - 8.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
            Phase::Done { tickets, score } => {
                draw_text(
                    &format!("{score} pts -> +{tickets} tickets · Space"),
                    left,
                    top + h + 28.0,
                    22.0,
                    GOLD,
                );
            }
        }
    }
}
