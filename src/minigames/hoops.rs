use crate::minigames::{draw_frame, MinigameResult};
use macroquad::prelude::*;

const SHOTS: i32 = 3;

enum Phase {
    Aim { left: i32, makes: i32 },
    Shot { t: f32, power: f32, left: i32, makes: i32 },
    Done { tickets: i32, makes: i32 },
}

pub struct Hoops {
    power: f32,
    dir: f32,
    phase: Phase,
}

impl Hoops {
    pub fn new() -> Self {
        Self {
            power: 0.3,
            dir: 1.0,
            phase: Phase::Aim { left: SHOTS, makes: 0 },
        }
    }

    pub fn update(&mut self) -> Option<MinigameResult> {
        match &mut self.phase {
            Phase::Aim { left, makes } => {
                self.power += self.dir * get_frame_time() * 1.25;
                if self.power >= 1.0 {
                    self.power = 1.0;
                    self.dir = -1.0;
                } else if self.power <= 0.0 {
                    self.power = 0.0;
                    self.dir = 1.0;
                }
                if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::E) {
                    self.phase = Phase::Shot {
                        t: 0.0,
                        power: self.power,
                        left: *left,
                        makes: *makes,
                    };
                }
                None
            }
            Phase::Shot { t, power, left, makes } => {
                *t += get_frame_time();
                if *t > 0.7 {
                    let made = (*power - 0.70).abs() < 0.11;
                    if made {
                        *makes += 1;
                    }
                    *left -= 1;
                    if *left <= 0 {
                        let tickets = match *makes {
                            3 => 10,
                            2 => 6,
                            1 => 3,
                            _ => 1,
                        };
                        self.phase = Phase::Done {
                            tickets,
                            makes: *makes,
                        };
                    } else {
                        self.power = 0.25;
                        self.dir = 1.0;
                        self.phase = Phase::Aim {
                            left: *left,
                            makes: *makes,
                        };
                    }
                }
                None
            }
            Phase::Done { tickets, makes } => {
                if is_key_pressed(KeyCode::Space)
                    || is_key_pressed(KeyCode::E)
                    || is_key_pressed(KeyCode::Enter)
                {
                    Some(MinigameResult {
                        tickets: *tickets,
                        summary: format!("Hoops: {makes}/{SHOTS} made"),
                    })
                } else {
                    None
                }
            }
        }
    }

    pub fn draw(&self) {
        draw_frame("Hoops", "3 shots · release in the green zone to swish");
        let cx = screen_width() * 0.5;

        // Backboard
        draw_rectangle(cx - 60.0, 120.0, 120.0, 70.0, Color::from_rgba(230, 230, 240, 255));
        draw_rectangle(cx - 28.0, 145.0, 56.0, 36.0, Color::from_rgba(40, 50, 80, 255));
        // Rim
        draw_circle_lines(cx, 200.0, 24.0, 5.0, Color::from_rgba(255, 90, 30, 255));
        // Net suggestion
        for i in 0..5 {
            let ox = -16.0 + i as f32 * 8.0;
            draw_line(cx + ox, 205.0, cx + ox * 0.6, 235.0, 1.5, Color::from_rgba(220, 220, 230, 180));
        }

        match &self.phase {
            Phase::Aim { left, makes } => {
                draw_power_bar(cx, 380.0, self.power);
                draw_circle(cx, 320.0, 13.0, Color::from_rgba(255, 130, 30, 255));
                draw_text(
                    &format!("Shots left {}   Makes {}", left, makes),
                    cx - 90.0,
                    100.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
            Phase::Shot { t, power, left, makes } => {
                let p = (*t / 0.7).min(1.0);
                let accuracy = 1.0 - (*power - 0.70).abs().min(0.35) / 0.35;
                let y = 320.0 - p * 125.0;
                let x = cx + (0.5 - accuracy) * 40.0 * (1.0 - p);
                draw_circle(x, y, 13.0, Color::from_rgba(255, 130, 30, 255));
                draw_text(
                    &format!("Shots left {}   Makes {}", left, makes),
                    cx - 90.0,
                    100.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
            Phase::Done { tickets, makes } => {
                let msg = match *makes {
                    3 => "PERFECT ROUND!",
                    2 => "Nice shooting!",
                    1 => "One for the board.",
                    _ => "Airballs happen.",
                };
                draw_text(msg, cx - 90.0, 340.0, 28.0, GOLD);
                draw_text(
                    &format!("{makes}/{SHOTS} · +{tickets} tickets · Space"),
                    cx - 110.0,
                    380.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
        }
    }
}

fn draw_power_bar(cx: f32, y: f32, power: f32) {
    let w = 240.0;
    draw_rectangle(cx - w * 0.5, y, w, 18.0, Color::from_rgba(40, 35, 50, 255));
    // Sweet green zone ~0.59-0.81
    draw_rectangle(
        cx - w * 0.5 + w * 0.59,
        y,
        w * 0.22,
        18.0,
        Color::from_rgba(70, 180, 80, 220),
    );
    draw_rectangle(
        cx - w * 0.5,
        y,
        w * power,
        18.0,
        Color::from_rgba(255, 190, 50, 200),
    );
    draw_rectangle_lines(cx - w * 0.5, y, w, 18.0, 2.0, WHITE);
    draw_text("POWER", cx - w * 0.5, y - 6.0, 14.0, GRAY);
}
