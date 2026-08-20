use crate::minigames::{draw_frame, MinigameResult};
use macroquad::prelude::*;

const W: usize = 13;
const H: usize = 11;

enum Phase {
    Playing { remaining: i32, time: f32 },
    Done { tickets: i32, collected: i32 },
}

pub struct MazeMunch {
    grid: [[u8; W]; H],
    px: f32,
    py: f32,
    facing: (f32, f32),
    initial_pellets: i32,
    phase: Phase,
    ghost_x: f32,
    ghost_y: f32,
    caught: bool,
}

impl MazeMunch {
    pub fn new() -> Self {
        let layout = [
            "#############",
            "#...........#",
            "#.###.#.###.#",
            "#.#.......#.#",
            "#.#.##.##.#.#",
            "#.....#.....#",
            "###.#.#.#.###",
            "#...........#",
            "#.###.#.###.#",
            "#...........#",
            "#############",
        ];
        let mut grid = [[0u8; W]; H];
        let mut pellets = 0;
        for (y, row) in layout.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                grid[y][x] = match ch {
                    '#' => 1,
                    '.' => {
                        pellets += 1;
                        2
                    }
                    _ => 0,
                };
            }
        }
        Self {
            grid,
            px: 1.5,
            py: 1.5,
            facing: (1.0, 0.0),
            initial_pellets: pellets,
            phase: Phase::Playing {
                remaining: pellets,
                time: 25.0,
            },
            ghost_x: 11.0,
            ghost_y: 9.0,
            caught: false,
        }
    }

    fn try_move(&mut self, dx: f32, dy: f32, speed: f32) {
        let dt = get_frame_time();
        let nx = self.px + dx * speed * dt;
        let ny = self.py + dy * speed * dt;
        if self.walkable(nx, self.py) {
            self.px = nx;
            self.facing = (dx, 0.0);
        }
        if self.walkable(self.px, ny) {
            self.py = ny;
            if dy != 0.0 {
                self.facing = (0.0, dy);
            }
        }
    }

    fn walkable(&self, x: f32, y: f32) -> bool {
        let samples = [(0.0, 0.0), (-0.3, 0.0), (0.3, 0.0), (0.0, -0.3), (0.0, 0.3)];
        for (ox, oy) in samples {
            let tx = (x + ox) as isize;
            let ty = (y + oy) as isize;
            if tx < 0 || ty < 0 || tx >= W as isize || ty >= H as isize {
                return false;
            }
            if self.grid[ty as usize][tx as usize] == 1 {
                return false;
            }
        }
        true
    }

    pub fn update(&mut self) -> Option<MinigameResult> {
        // Handle Done first without long borrows
        if let Phase::Done { tickets, collected } = &self.phase {
            if is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::E)
                || is_key_pressed(KeyCode::Enter)
            {
                let summary = if self.caught {
                    format!("Maze: caught! ({collected} pellets)")
                } else if *collected >= self.initial_pellets {
                    format!("Maze: CLEARED! ({collected})")
                } else {
                    format!("Maze Munch: {collected} pellets")
                };
                return Some(MinigameResult {
                    tickets: *tickets,
                    summary,
                });
            }
            return None;
        }

        let (mut remaining, mut time) = match &self.phase {
            Phase::Playing { remaining, time } => (*remaining, *time),
            Phase::Done { .. } => unreachable!(),
        };

        time -= get_frame_time();

        let mut dx: f32 = 0.0;
        let mut dy: f32 = 0.0;
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            dx -= 1.0;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            dx += 1.0;
        }
        if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
            dy -= 1.0;
        }
        if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
            dy += 1.0;
        }
        if dx != 0.0 || dy != 0.0 {
            let len = (dx * dx + dy * dy).sqrt();
            self.try_move(dx / len, dy / len, 3.6);
        }

        let cx = self.px as usize;
        let cy = self.py as usize;
        if cx < W && cy < H && self.grid[cy][cx] == 2 {
            self.grid[cy][cx] = 0;
            remaining -= 1;
        }

        let gdx = (self.px - self.ghost_x).signum() * 0.7;
        let gdy = (self.py - self.ghost_y).signum() * 0.7;
        let gs = 2.2 * get_frame_time();
        let ngx = self.ghost_x + gdx * gs;
        let ngy = self.ghost_y + gdy * gs;
        if self.walkable(ngx, self.ghost_y) {
            self.ghost_x = ngx;
        }
        if self.walkable(self.ghost_x, ngy) {
            self.ghost_y = ngy;
        }

        if (self.px - self.ghost_x).hypot(self.py - self.ghost_y) < 0.55 {
            self.caught = true;
            time = 0.0;
        }

        if remaining <= 0 || time <= 0.0 {
            let collected = self.initial_pellets - remaining;
            let tickets = if remaining == 0 && !self.caught {
                12
            } else if self.caught {
                (collected / 8).max(1)
            } else {
                (collected / 6).max(1)
            };
            self.phase = Phase::Done { tickets, collected };
        } else {
            self.phase = Phase::Playing { remaining, time };
        }
        None
    }

    pub fn draw(&self) {
        draw_frame(
            "Maze Munch",
            "WASD move · eat dots · dodge the ghost · 25s",
        );
        let cell = 26.0;
        let ox = screen_width() * 0.5 - (W as f32 * cell) * 0.5;
        let oy = 100.0;

        for y in 0..H {
            for x in 0..W {
                let px = ox + x as f32 * cell;
                let py = oy + y as f32 * cell;
                match self.grid[y][x] {
                    1 => draw_rectangle(
                        px,
                        py,
                        cell - 1.0,
                        cell - 1.0,
                        Color::from_rgba(45, 70, 180, 255),
                    ),
                    2 => {
                        draw_rectangle(px, py, cell - 1.0, cell - 1.0, Color::from_rgba(8, 8, 28, 255));
                        draw_circle(
                            px + cell * 0.5,
                            py + cell * 0.5,
                            2.5,
                            Color::from_rgba(255, 220, 100, 255),
                        );
                    }
                    _ => draw_rectangle(px, py, cell - 1.0, cell - 1.0, Color::from_rgba(8, 8, 28, 255)),
                }
            }
        }

        let ppx = ox + self.px * cell;
        let ppy = oy + self.py * cell;
        draw_circle(ppx, ppy, 9.0, Color::from_rgba(255, 220, 50, 255));
        let mouth = Color::from_rgba(8, 8, 28, 255);
        draw_triangle(
            vec2(ppx, ppy),
            vec2(
                ppx + self.facing.0 * 10.0 - self.facing.1 * 6.0,
                ppy + self.facing.1 * 10.0 + self.facing.0 * 6.0,
            ),
            vec2(
                ppx + self.facing.0 * 10.0 + self.facing.1 * 6.0,
                ppy + self.facing.1 * 10.0 - self.facing.0 * 6.0,
            ),
            mouth,
        );

        let gx = ox + self.ghost_x * cell;
        let gy = oy + self.ghost_y * cell;
        draw_circle(gx, gy, 9.0, Color::from_rgba(255, 90, 160, 255));
        draw_rectangle(gx - 9.0, gy, 18.0, 8.0, Color::from_rgba(255, 90, 160, 255));
        draw_circle(gx - 3.0, gy - 2.0, 2.0, WHITE);
        draw_circle(gx + 3.0, gy - 2.0, 2.0, WHITE);

        match &self.phase {
            Phase::Playing { remaining, time } => {
                draw_text(
                    &format!("Dots {remaining}   Time {:.0}s", time),
                    ox,
                    oy - 10.0,
                    20.0,
                    LIGHTGRAY,
                );
            }
            Phase::Done { tickets, collected } => {
                draw_text(
                    &format!("{collected} pellets -> +{tickets} tickets · Space"),
                    ox,
                    oy + H as f32 * cell + 22.0,
                    22.0,
                    GOLD,
                );
            }
        }
    }
}
