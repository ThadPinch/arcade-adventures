use crate::minigames::{draw_frame, MinigameResult};
use macroquad::prelude::*;

const BALLS: i32 = 3;

enum Phase {
    Aim { balls_left: i32, total_score: i32 },
    Rolling {
        t: f32,
        power: f32,
        balls_left: i32,
        total_score: i32,
    },
    Done { tickets: i32, score: i32 },
}

pub struct SkeeBall {
    power: f32,
    dir: f32,
    phase: Phase,
}

impl SkeeBall {
    pub fn new() -> Self {
        Self {
            power: 0.45,
            dir: 1.0,
            phase: Phase::Aim {
                balls_left: BALLS,
                total_score: 0,
            },
        }
    }

    pub fn update(&mut self) -> Option<MinigameResult> {
        match &mut self.phase {
            Phase::Aim { balls_left, total_score } => {
                self.power += self.dir * get_frame_time() * 1.15;
                if self.power >= 1.0 {
                    self.power = 1.0;
                    self.dir = -1.0;
                } else if self.power <= 0.0 {
                    self.power = 0.0;
                    self.dir = 1.0;
                }
                if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::E) {
                    self.phase = Phase::Rolling {
                        t: 0.0,
                        power: self.power,
                        balls_left: *balls_left,
                        total_score: *total_score,
                    };
                }
                None
            }
            Phase::Rolling {
                t,
                power,
                balls_left,
                total_score,
            } => {
                *t += get_frame_time();
                if *t > 0.85 {
                    // Sweet spots near top of meter
                    let score = if *power > 0.88 {
                        50
                    } else if *power > 0.72 {
                        40
                    } else if *power > 0.55 {
                        30
                    } else if *power > 0.35 {
                        20
                    } else {
                        10
                    };
                    *total_score += score;
                    *balls_left -= 1;
                    if *balls_left <= 0 {
                        let tickets = (*total_score / 15).max(1);
                        self.phase = Phase::Done {
                            tickets,
                            score: *total_score,
                        };
                    } else {
                        self.power = 0.4;
                        self.dir = 1.0;
                        self.phase = Phase::Aim {
                            balls_left: *balls_left,
                            total_score: *total_score,
                        };
                    }
                }
                None
            }
            Phase::Done { tickets, score } => {
                if confirm() {
                    Some(MinigameResult {
                        tickets: *tickets,
                        summary: format!("Skee-Ball: {score} pts"),
                    })
                } else {
                    None
                }
            }
        }
    }

    pub fn draw(&self) {
        draw_frame(
            "Skee-Ball",
            "Space: roll when the meter hits the rings you want",
        );
        let cx = screen_width() * 0.5;
        let lane_top = 110.0;
        let lane_bot = screen_height() * 0.68;

        // Lane
        draw_rectangle(cx - 55.0, lane_top, 110.0, lane_bot - lane_top, Color::from_rgba(120, 55, 50, 255));
        draw_rectangle(cx - 48.0, lane_top + 8.0, 96.0, lane_bot - lane_top - 16.0, Color::from_rgba(150, 70, 60, 255));

        // Scoring rings (far -> near)
        let rings = [
            (lane_top + 40.0, 16.0, 50, Color::from_rgba(255, 220, 60, 255)),
            (lane_top + 85.0, 26.0, 40, Color::from_rgba(255, 180, 50, 255)),
            (lane_top + 135.0, 36.0, 30, Color::from_rgba(255, 140, 60, 255)),
            (lane_top + 190.0, 46.0, 20, Color::from_rgba(255, 100, 80, 255)),
            (lane_top + 250.0, 56.0, 10, Color::from_rgba(200, 200, 200, 255)),
        ];
        for (y, r, pts, c) in rings {
            draw_circle_lines(cx, y, r, 3.0, c);
            draw_text(&format!("{pts}"), cx - 10.0, y + 5.0, 16.0, WHITE);
        }

        match &self.phase {
            Phase::Aim { balls_left, total_score } => {
                draw_meter(cx, lane_bot + 30.0, self.power);
                draw_circle(cx, lane_bot - 10.0, 11.0, Color::from_rgba(245, 225, 180, 255));
                draw_text(
                    &format!("Balls {}/{}   Score {}", balls_left, BALLS, total_score),
                    cx - 90.0,
                    95.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
            Phase::Rolling { t, power, balls_left, total_score } => {
                let p = (*t / 0.85).min(1.0);
                // Arc toward rings based on power
                let target_y = lane_bot - 10.0 - p * (80.0 + *power * 220.0);
                draw_circle(cx, target_y, 11.0, Color::from_rgba(245, 225, 180, 255));
                draw_text(
                    &format!("Balls {}/{}   Score {}", balls_left, BALLS, total_score),
                    cx - 90.0,
                    95.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
            Phase::Done { tickets, score } => {
                draw_text(
                    &format!("Final score {score}"),
                    cx - 80.0,
                    lane_bot + 20.0,
                    28.0,
                    GOLD,
                );
                draw_text(
                    &format!("+{tickets} tickets  ·  Space to collect"),
                    cx - 120.0,
                    lane_bot + 50.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
        }
    }
}

fn draw_meter(cx: f32, y: f32, power: f32) {
    let w = 220.0;
    draw_rectangle(cx - w * 0.5, y, w, 16.0, Color::from_rgba(40, 35, 50, 255));
    // Zone markers
    draw_rectangle(cx - w * 0.5 + w * 0.72, y, w * 0.16, 16.0, Color::from_rgba(60, 140, 60, 180));
    draw_rectangle(cx - w * 0.5 + w * 0.88, y, w * 0.12, 16.0, Color::from_rgba(200, 160, 40, 200));
    draw_rectangle(
        cx - w * 0.5,
        y,
        w * power,
        16.0,
        Color::from_rgba(255, 170, 50, 255),
    );
    draw_rectangle_lines(cx - w * 0.5, y, w, 16.0, 2.0, WHITE);
}

fn confirm() -> bool {
    is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Enter)
}
