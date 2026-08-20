use crate::minigames::{draw_frame, MinigameResult};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

struct Hole {
    x: f32,
    y: f32,
    up: f32,
    bonus: bool,
}

enum Phase {
    Playing { time_left: f32 },
    Done {
        tickets: i32,
        hits: i32,
        combo_best: i32,
    },
}

pub struct WhackACritter {
    holes: Vec<Hole>,
    hits: i32,
    combo: i32,
    combo_best: i32,
    spawn_timer: f32,
    phase: Phase,
    flash: Option<(usize, f32)>,
}

impl WhackACritter {
    pub fn new() -> Self {
        let positions = [
            (0.2, 0.32),
            (0.5, 0.32),
            (0.8, 0.32),
            (0.35, 0.62),
            (0.65, 0.62),
        ];
        let holes = positions
            .iter()
            .map(|(x, y)| Hole {
                x: *x,
                y: *y,
                up: 0.0,
                bonus: false,
            })
            .collect();
        Self {
            holes,
            hits: 0,
            combo: 0,
            combo_best: 0,
            spawn_timer: 0.25,
            phase: Phase::Playing { time_left: 12.0 },
            flash: None,
        }
    }

    fn whack(&mut self, idx: usize) {
        if self.holes[idx].up > 0.0 {
            let bonus = self.holes[idx].bonus;
            self.holes[idx].up = 0.0;
            self.hits += if bonus { 3 } else { 1 };
            self.combo += 1;
            self.combo_best = self.combo_best.max(self.combo);
            self.flash = Some((idx, 0.2));
        } else {
            self.combo = 0;
        }
    }

    pub fn update(&mut self) -> Option<MinigameResult> {
        if let Some((_, t)) = &mut self.flash {
            *t -= get_frame_time();
            if *t <= 0.0 {
                self.flash = None;
            }
        }

        if let Phase::Done {
            tickets,
            hits,
            combo_best,
        } = &self.phase
        {
            if is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::E)
                || is_key_pressed(KeyCode::Enter)
            {
                return Some(MinigameResult {
                    tickets: *tickets,
                    summary: format!("Whack: {hits} pts (combo x{combo_best})"),
                });
            }
            return None;
        }

        let mut time_left = match &self.phase {
            Phase::Playing { time_left } => *time_left,
            Phase::Done { .. } => unreachable!(),
        };

        time_left -= get_frame_time();
        self.spawn_timer -= get_frame_time();

        for h in &mut self.holes {
            if h.up > 0.0 {
                h.up -= get_frame_time();
            }
        }

        if self.spawn_timer <= 0.0 {
            let haste = 1.0 + (12.0 - time_left) * 0.04;
            self.spawn_timer = gen_range(0.28, 0.55) / haste;
            let idx = gen_range(0, self.holes.len());
            if self.holes[idx].up <= 0.0 {
                self.holes[idx].bonus = gen_range(0, 8) == 0;
                self.holes[idx].up = if self.holes[idx].bonus {
                    gen_range(0.7, 1.0)
                } else {
                    gen_range(0.45, 0.85)
                };
            }
        }

        for (i, key) in [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
        ]
        .iter()
        .enumerate()
        {
            if is_key_pressed(*key) {
                self.whack(i);
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            let left = 100.0;
            let top = 110.0;
            let w = screen_width() - 200.0;
            let h = screen_height() - 220.0;
            let mut hit_idx = None;
            for (i, hole) in self.holes.iter().enumerate() {
                let hx = left + hole.x * w;
                let hy = top + hole.y * h;
                if (mx - hx).hypot(my - hy) < 32.0 {
                    hit_idx = Some(i);
                    break;
                }
            }
            if let Some(i) = hit_idx {
                self.whack(i);
            }
        }

        if time_left <= 0.0 {
            let combo_bonus = self.combo_best / 3;
            let tickets = ((self.hits + combo_bonus) / 2).max(1);
            self.phase = Phase::Done {
                tickets,
                hits: self.hits,
                combo_best: self.combo_best,
            };
        } else {
            self.phase = Phase::Playing { time_left };
        }
        None
    }

    pub fn draw(&self) {
        draw_frame(
            "Whack-a-Critter",
            "Click or 1-5 · gold critters = 3 pts · combos boost tickets",
        );
        let left = 100.0;
        let top = 110.0;
        let w = screen_width() - 200.0;
        let h = screen_height() - 220.0;
        draw_rectangle(left, top, w, h, Color::from_rgba(50, 95, 55, 255));

        for (i, hole) in self.holes.iter().enumerate() {
            let hx = left + hole.x * w;
            let hy = top + hole.y * h;
            draw_rectangle(hx - 22.0, hy + 6.0, 44.0, 16.0, Color::from_rgba(25, 35, 25, 255));
            draw_text(&(i + 1).to_string(), hx - 5.0, hy + 40.0, 18.0, LIGHTGRAY);

            if let Some((fi, t)) = self.flash {
                if fi == i {
                    draw_circle(
                        hx,
                        hy - 8.0,
                        22.0,
                        Color::from_rgba(255, 255, 180, (180.0 * t / 0.2) as u8),
                    );
                }
            }

            if hole.up > 0.0 {
                let rise = (hole.up.min(0.25) / 0.25).min(1.0);
                let gold = hole.bonus;
                draw_mole(hx, hy - 4.0 - rise * 6.0, gold);
            }
        }

        match &self.phase {
            Phase::Playing { time_left } => {
                draw_text(
                    &format!(
                        "Hits {}   Combo x{}   {:.1}s",
                        self.hits, self.combo, time_left
                    ),
                    left,
                    top - 8.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
            Phase::Done {
                tickets,
                hits,
                combo_best,
            } => {
                draw_text(
                    &format!(
                        "{hits} pts · best combo x{combo_best} -> +{tickets} tickets · Space"
                    ),
                    left,
                    top + h + 28.0,
                    20.0,
                    GOLD,
                );
            }
        }
    }
}

fn draw_mole(hx: f32, hy: f32, gold: bool) {
    let fur = if gold {
        Color::from_rgba(220, 175, 50, 255)
    } else {
        Color::from_rgba(110, 75, 55, 255)
    };
    let belly = if gold {
        Color::from_rgba(255, 220, 120, 255)
    } else {
        Color::from_rgba(180, 140, 110, 255)
    };
    let snout = Color::from_rgba(240, 180, 170, 255);

    // Body (oval-ish via stacked circles)
    draw_circle(hx, hy + 4.0, 16.0, fur);
    draw_circle(hx, hy - 2.0, 14.0, fur);
    // Belly
    draw_circle(hx, hy + 6.0, 9.0, belly);
    // Ears
    draw_circle(hx - 11.0, hy - 10.0, 5.0, fur);
    draw_circle(hx + 11.0, hy - 10.0, 5.0, fur);
    draw_circle(hx - 11.0, hy - 10.0, 2.5, snout);
    draw_circle(hx + 11.0, hy - 10.0, 2.5, snout);
    // Snout
    draw_circle(hx, hy + 2.0, 7.0, snout);
    // Nose
    draw_circle(hx, hy + 1.0, 2.5, Color::from_rgba(40, 25, 25, 255));
    // Eyes (beady)
    draw_circle(hx - 5.0, hy - 6.0, 2.2, BLACK);
    draw_circle(hx + 5.0, hy - 6.0, 2.2, BLACK);
    draw_circle(hx - 4.5, hy - 6.5, 0.8, WHITE);
    draw_circle(hx + 5.5, hy - 6.5, 0.8, WHITE);
    // Claws peeking on rim
    draw_rectangle(hx - 10.0, hy + 16.0, 5.0, 3.0, Color::from_rgba(40, 30, 25, 255));
    draw_rectangle(hx + 5.0, hy + 16.0, 5.0, 3.0, Color::from_rgba(40, 30, 25, 255));
}
