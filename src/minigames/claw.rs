use crate::minigames::{draw_frame, MinigameResult};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

enum Phase {
    Move,
    Dropping { t: f32 },
    Lift { t: f32, won: bool, near: bool },
    Done { tickets: i32, won: bool },
}

pub struct ClawCrane {
    claw_x: f32,
    prize_x: f32,
    /// Extra decoy prizes
    decoys: Vec<f32>,
    phase: Phase,
    shake: f32,
}

impl ClawCrane {
    pub fn new() -> Self {
        let prize_x = gen_range(0.25_f32, 0.75);
        let mut decoys = vec![
            gen_range(0.1, 0.9),
            gen_range(0.1, 0.9),
            gen_range(0.1, 0.9),
        ];
        decoys.retain(|d| (*d - prize_x).abs() > 0.12);
        Self {
            claw_x: 0.5,
            prize_x,
            decoys,
            phase: Phase::Move,
            shake: 0.0,
        }
    }

    pub fn update(&mut self) -> Option<MinigameResult> {
        self.shake = (self.shake - get_frame_time() * 4.0).max(0.0);
        match &mut self.phase {
            Phase::Move => {
                if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                    self.claw_x = (self.claw_x - get_frame_time() * 0.5).max(0.05);
                }
                if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                    self.claw_x = (self.claw_x + get_frame_time() * 0.5).min(0.95);
                }
                if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::E) {
                    self.phase = Phase::Dropping { t: 0.0 };
                }
                None
            }
            Phase::Dropping { t } => {
                *t += get_frame_time();
                if *t > 0.9 {
                    let dist = (self.claw_x - self.prize_x).abs();
                    let won = dist < 0.065;
                    let near = dist < 0.12;
                    self.shake = 1.0;
                    self.phase = Phase::Lift { t: 0.0, won, near };
                }
                None
            }
            Phase::Lift { t, won, near } => {
                *t += get_frame_time();
                if *t > 1.1 {
                    let tickets = if *won {
                        14
                    } else if *near {
                        4
                    } else {
                        1
                    };
                    self.phase = Phase::Done {
                        tickets,
                        won: *won,
                    };
                }
                None
            }
            Phase::Done { tickets, won } => {
                if is_key_pressed(KeyCode::Space)
                    || is_key_pressed(KeyCode::E)
                    || is_key_pressed(KeyCode::Enter)
                {
                    Some(MinigameResult {
                        tickets: *tickets,
                        summary: if *won {
                            "Claw: JACKPOT plush!".into()
                        } else {
                            "Claw: slipped through...".into()
                        },
                    })
                } else {
                    None
                }
            }
        }
    }

    pub fn draw(&self) {
        draw_frame("Claw Crane", "A/D aim over the pink prize · Space drop");
        let left = 130.0;
        let right = screen_width() - 130.0;
        let top = 115.0;
        let bottom = screen_height() - 130.0;

        // Glass case
        draw_rectangle(left, top, right - left, bottom - top, Color::from_rgba(25, 45, 65, 255));
        draw_rectangle_lines(left, top, right - left, bottom - top, 3.0, Color::from_rgba(180, 220, 255, 200));

        // Floor prizes
        for d in &self.decoys {
            let sx = left + *d * (right - left);
            draw_rectangle(sx - 10.0, bottom - 28.0, 20.0, 20.0, Color::from_rgba(100, 180, 120, 255));
        }
        let prize_sx = left + self.prize_x * (right - left);
        let prize_y = match &self.phase {
            Phase::Lift { t, won, .. } if *won => bottom - 28.0 - (*t / 1.1) * 120.0,
            _ => bottom - 28.0,
        };
        draw_rectangle(
            prize_sx - 12.0,
            prize_y,
            24.0,
            24.0,
            Color::from_rgba(255, 120, 180, 255),
        );
        draw_circle(prize_sx, prize_y + 8.0, 4.0, WHITE);

        let shake_x = (self.shake * 6.0) * (get_time() as f32 * 40.0).sin();
        let claw_sx = left + self.claw_x * (right - left) + shake_x;
        let claw_y = match &self.phase {
            Phase::Dropping { t } => top + 16.0 + (*t / 0.9) * (bottom - top - 80.0),
            Phase::Lift { t, .. } => {
                let down = bottom - 64.0;
                down - (*t / 1.1) * (down - top - 16.0)
            }
            _ => top + 16.0,
        };

        draw_line(claw_sx, top, claw_sx, claw_y, 2.5, LIGHTGRAY);
        draw_rectangle(claw_sx - 18.0, claw_y, 36.0, 12.0, Color::from_rgba(210, 210, 220, 255));
        let open = matches!(self.phase, Phase::Move | Phase::Dropping { .. });
        let spread = if open { 14.0 } else { 6.0 };
        draw_line(claw_sx - 16.0, claw_y + 12.0, claw_sx - spread, claw_y + 34.0, 3.0, GRAY);
        draw_line(claw_sx + 16.0, claw_y + 12.0, claw_sx + spread, claw_y + 34.0, 3.0, GRAY);

        if let Phase::Done { tickets, won } = &self.phase {
            let msg = if *won { "YOU GOT IT!" } else { "So close..." };
            draw_text(msg, screen_width() * 0.5 - 70.0, bottom + 28.0, 28.0, GOLD);
            draw_text(
                &format!("+{tickets} tickets · Space"),
                screen_width() * 0.5 - 80.0,
                bottom + 56.0,
                18.0,
                GRAY,
            );
        }
    }
}
