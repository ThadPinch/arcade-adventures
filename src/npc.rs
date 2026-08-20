use crate::minigames::MinigameId;
use crate::world::{world_origin, LocalArcade, DRAW_SCALE, TILE};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy)]
enum NpcState {
    Wander { timer: f32 },
    GoToMachine { target: Vec2, machine: MinigameId },
    Playing { timer: f32, machine: MinigameId },
}

pub struct ArcadeNpc {
    pub name: &'static str,
    pub x: f32,
    pub y: f32,
    pub shirt: Color,
    state: NpcState,
    facing: f32, // -1 left, 1 right
    bob: f32,
    pub comment: Option<(String, f32)>,
}

impl ArcadeNpc {
    pub fn kid_sam(x: f32, y: f32) -> Self {
        Self {
            name: "Sam",
            x,
            y,
            shirt: Color::from_rgba(80, 200, 120, 255),
            state: NpcState::Wander { timer: 1.5 },
            facing: 1.0,
            bob: 0.0,
            comment: None,
        }
    }

    pub fn kid_jade(x: f32, y: f32) -> Self {
        Self {
            name: "Jade",
            x,
            y,
            shirt: Color::from_rgba(220, 100, 180, 255),
            state: NpcState::Wander { timer: 2.2 },
            facing: -1.0,
            bob: 1.0,
            comment: None,
        }
    }

    pub fn kid_theo(x: f32, y: f32) -> Self {
        Self {
            name: "Theo",
            x,
            y,
            shirt: Color::from_rgba(255, 180, 60, 255),
            state: NpcState::Wander { timer: 0.8 },
            facing: 1.0,
            bob: 0.5,
            comment: None,
        }
    }

    pub fn pos(&self) -> Vec2 {
        vec2(self.x, self.y)
    }

    pub fn update(&mut self, arcade: &LocalArcade, notice_stickers: bool) {
        let dt = get_frame_time();
        self.bob += dt * 6.0;

        if let Some((_, t)) = &mut self.comment {
            *t -= dt;
            if *t <= 0.0 {
                self.comment = None;
            }
        }

        if notice_stickers && self.comment.is_none() && gen_range(0, 400) == 0 {
            self.comment = Some(("Nice stickers!".into(), 2.0));
        }

        match self.state {
            NpcState::Wander { timer } => {
                let timer = timer - dt;
                // Idle wander step
                let angle = gen_range(0.0, std::f32::consts::TAU);
                if gen_range(0, 20) == 0 {
                    let nx = self.x + angle.cos() * 28.0 * dt;
                    let ny = self.y + angle.sin() * 28.0 * dt;
                    if !arcade.collides(nx, self.y, 5.0) {
                        self.x = nx;
                        self.facing = angle.cos().signum();
                    }
                    if !arcade.collides(self.x, ny, 5.0) {
                        self.y = ny;
                    }
                }

                if timer <= 0.0 {
                    // Sometimes go play a machine
                    if gen_range(0, 3) != 0 {
                        if let Some((stand, id)) = pick_machine(arcade) {
                            self.state = NpcState::GoToMachine {
                                target: stand,
                                machine: id,
                            };
                        } else {
                            self.state = NpcState::Wander {
                                timer: gen_range(1.5, 3.5),
                            };
                        }
                    } else {
                        self.state = NpcState::Wander {
                            timer: gen_range(1.5, 3.5),
                        };
                    }
                } else {
                    self.state = NpcState::Wander { timer };
                }
            }
            NpcState::GoToMachine { target, machine } => {
                let dx = target.x - self.x;
                let dy = target.y - self.y;
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < 6.0 {
                    self.state = NpcState::Playing {
                        timer: gen_range(3.0, 6.0),
                        machine,
                    };
                    let line = match machine {
                        MinigameId::SkeeBall => "Skee time!",
                        MinigameId::Hoops => "Watch this shot!",
                        MinigameId::ClawCrane => "C'mon claw...",
                        MinigameId::TargetGallery => "Bullseye!",
                        MinigameId::MazeMunch => "Nom nom...",
                        MinigameId::WhackACritter => "Whack!",
                    };
                    self.comment = Some((line.into(), 2.2));
                } else {
                    let speed = 55.0;
                    let nx = self.x + (dx / dist) * speed * dt;
                    let ny = self.y + (dy / dist) * speed * dt;
                    if !arcade.collides(nx, self.y, 5.0) {
                        self.x = nx;
                    }
                    if !arcade.collides(self.x, ny, 5.0) {
                        self.y = ny;
                    }
                    self.facing = dx.signum();
                }
            }
            NpcState::Playing { timer, machine } => {
                let timer = timer - dt;
                // Bounce in place while "playing"
                self.y += (self.bob * 8.0).sin() * 9.0 * dt;
                if timer <= 0.0 {
                    let cheer = match machine {
                        MinigameId::ClawCrane => "Almost had it!",
                        MinigameId::Hoops => "Swish!",
                        _ => "Nice tickets!",
                    };
                    self.comment = Some((cheer.into(), 2.0));
                    self.state = NpcState::Wander {
                        timer: gen_range(2.0, 4.0),
                    };
                } else {
                    self.state = NpcState::Playing { timer, machine };
                }
            }
        }
    }

    pub fn startle(&mut self) {
        self.comment = Some(("Whoa - bouncy!".into(), 1.8));
        self.state = NpcState::Wander { timer: 0.6 };
    }

    pub fn draw(&self) {
        let origin = world_origin();
        let s = DRAW_SCALE;
        let bob_y = (self.bob).sin() * 1.5;
        let sx = origin.x + self.x * s;
        let sy = origin.y + (self.y + bob_y) * s;
        let p = 3.0;

        let px = |ox: f32, oy: f32, c: Color| {
            draw_rectangle((sx + ox * p).floor(), (sy + oy * p).floor(), p, p, c);
        };

        let skin = Color::from_rgba(255, 210, 170, 255);
        let hair = Color::from_rgba(50, 35, 30, 255);
        let pants = Color::from_rgba(45, 50, 70, 255);

        for x in -1..=1 {
            px(x as f32 * self.facing.abs(), -3.0, hair);
        }
        for x in -1..=1 {
            for y in -2..=-1 {
                px(x as f32, y as f32, skin);
            }
        }
        for x in -2..=2 {
            for y in 0..=2 {
                px(x as f32, y as f32, self.shirt);
            }
        }
        for x in -1..=1 {
            for y in 3..=4 {
                px(x as f32, y as f32, pants);
            }
        }

        // Name
        let nw = measure_text(self.name, None, 14, 1.0).width;
        draw_text(
            self.name,
            sx - nw * 0.5,
            sy - 22.0,
            14.0,
            Color::from_rgba(220, 210, 240, 220),
        );

        if let Some((text, _)) = &self.comment {
            let tw = measure_text(text, None, 14, 1.0).width;
            draw_rectangle(
                sx - tw * 0.5 - 4.0,
                sy - 42.0,
                tw + 8.0,
                16.0,
                Color::from_rgba(10, 8, 18, 210),
            );
            draw_text(text, sx - tw * 0.5, sy - 30.0, 14.0, WHITE);
        }

        // Playing indicator
        if matches!(self.state, NpcState::Playing { .. }) {
            draw_text("~", sx + 10.0, sy - 10.0, 16.0, GOLD);
        }
    }
}

fn pick_machine(arcade: &LocalArcade) -> Option<(Vec2, MinigameId)> {
    let spots = arcade.machine_stand_spots();
    if spots.is_empty() {
        return None;
    }
    let i = gen_range(0, spots.len());
    Some(spots[i])
}

pub struct BouncyProjectile {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
}

impl BouncyProjectile {
    pub fn spawn_at(player: Vec2) -> Self {
        let ang = gen_range(0.0, std::f32::consts::TAU);
        Self {
            x: player.x,
            y: player.y - 4.0,
            vx: ang.cos() * 120.0,
            vy: ang.sin() * 120.0 - 40.0,
            life: 4.0,
        }
    }

    pub fn update(&mut self, arcade: &LocalArcade) -> bool {
        let dt = get_frame_time();
        self.life -= dt;
        self.vy += 180.0 * dt; // gravity
        let nx = self.x + self.vx * dt;
        let ny = self.y + self.vy * dt;
        if arcade.collides(nx, self.y, 3.0) {
            self.vx *= -0.85;
        } else {
            self.x = nx;
        }
        if arcade.collides(self.x, ny, 3.0) {
            self.vy *= -0.85;
            self.y -= 1.0;
        } else {
            self.y = ny;
        }
        // Soft bounds via tile map edges
        self.x = self.x.clamp(TILE * 1.5, TILE * 20.5);
        self.y = self.y.clamp(TILE * 1.5, TILE * 12.5);
        self.life > 0.0
    }

    pub fn draw(&self) {
        let origin = world_origin();
        let s = DRAW_SCALE;
        let sx = origin.x + self.x * s;
        let sy = origin.y + self.y * s;
        draw_circle(sx, sy, 6.0, Color::from_rgba(80, 200, 255, 255));
        draw_circle(sx - 2.0, sy - 2.0, 2.0, WHITE);
    }
}
