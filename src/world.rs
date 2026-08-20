use crate::minigames::MinigameId;
use macroquad::prelude::*;

pub const TILE: f32 = 16.0;
pub const MAP_W: usize = 22;
pub const MAP_H: usize = 14;
pub const DRAW_SCALE: f32 = 2.75;

pub struct LocalArcade {
    walls: [[bool; MAP_W]; MAP_H],
    interactables: Vec<(Rect, Interactable)>,
    /// World-space position of the prize clerk (for drawing).
    pub clerk_pos: Vec2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Interactable {
    Machine(MinigameId),
    PrizeCounter,
    ExitDoor,
}

impl Interactable {
    pub fn label(self) -> &'static str {
        match self {
            Interactable::PrizeCounter => "Talk to Rita",
            Interactable::ExitDoor => "Leave Arcade",
            Interactable::Machine(MinigameId::SkeeBall) => "Play Skee-Ball ($0.50)",
            Interactable::Machine(MinigameId::Hoops) => "Play Hoops ($0.50)",
            Interactable::Machine(MinigameId::ClawCrane) => "Play Claw Crane ($0.50)",
            Interactable::Machine(MinigameId::TargetGallery) => "Play Target Gallery ($0.50)",
            Interactable::Machine(MinigameId::MazeMunch) => "Play Maze Munch ($0.50)",
            Interactable::Machine(MinigameId::WhackACritter) => "Play Whack-a-Critter ($0.50)",
        }
    }
}

impl LocalArcade {
    pub fn new() -> Self {
        let mut walls = [[false; MAP_W]; MAP_H];
        for x in 0..MAP_W {
            walls[0][x] = true;
            walls[MAP_H - 1][x] = true;
        }
        for y in 0..MAP_H {
            walls[y][0] = true;
            walls[y][MAP_W - 1] = true;
        }

        // Door opening in the south wall (tiles 10-11)
        walls[MAP_H - 1][10] = false;
        walls[MAP_H - 1][11] = false;

        // Cozy interior pillars
        walls[5][7] = true;
        walls[5][14] = true;
        walls[9][11] = true;

        // Prize counter block (desk the player can't walk through)
        for x in 17..=19 {
            walls[3][x] = true;
            walls[4][x] = true;
        }

        let interactables = vec![
            // North wall machines
            (tile_rect(3, 2), Interactable::Machine(MinigameId::SkeeBall)),
            (tile_rect(6, 2), Interactable::Machine(MinigameId::Hoops)),
            (tile_rect(9, 2), Interactable::Machine(MinigameId::ClawCrane)),
            (tile_rect(12, 2), Interactable::Machine(MinigameId::TargetGallery)),
            // West / south machines
            (tile_rect(3, 10), Interactable::Machine(MinigameId::MazeMunch)),
            (tile_rect(6, 10), Interactable::Machine(MinigameId::WhackACritter)),
            // Prize counter - interact from the front of the desk
            (tile_rect(18, 5), Interactable::PrizeCounter),
            // Exit door
            (tile_rect(10, 12), Interactable::ExitDoor),
            (tile_rect(11, 12), Interactable::ExitDoor),
        ];

        // Solid machine cabinets
        for (rect, kind) in &interactables {
            if matches!(kind, Interactable::ExitDoor | Interactable::PrizeCounter) {
                continue;
            }
            let tx = (rect.x / TILE) as usize;
            let ty = (rect.y / TILE) as usize;
            if ty < MAP_H && tx < MAP_W {
                walls[ty][tx] = true;
            }
        }

        Self {
            walls,
            interactables,
            clerk_pos: vec2(18.0 * TILE + TILE * 0.5, 3.0 * TILE + 4.0),
        }
    }

    pub fn spawn_near_door() -> Vec2 {
        vec2(10.5 * TILE, 11.0 * TILE)
    }

    pub fn collides(&self, x: f32, y: f32, radius: f32) -> bool {
        let samples = [
            (x - radius, y - radius),
            (x + radius, y - radius),
            (x - radius, y + radius),
            (x + radius, y + radius),
            (x, y),
        ];
        for (sx, sy) in samples {
            let tx = (sx / TILE) as isize;
            let ty = (sy / TILE) as isize;
            if tx < 0 || ty < 0 || tx >= MAP_W as isize || ty >= MAP_H as isize {
                return true;
            }
            if self.walls[ty as usize][tx as usize] {
                return true;
            }
        }
        false
    }

    pub fn nearby_interactable(&self, pos: Vec2) -> Option<Interactable> {
        const REACH: f32 = 20.0;
        let mut best: Option<(f32, Interactable)> = None;
        for (rect, kind) in &self.interactables {
            let cx = rect.x + rect.w * 0.5;
            let cy = rect.y + rect.h * 0.5;
            let d = (pos.x - cx).hypot(pos.y - cy);
            let reach = if matches!(kind, Interactable::ExitDoor) {
                18.0
            } else if matches!(kind, Interactable::PrizeCounter) {
                24.0
            } else {
                REACH
            };
            if d < reach {
                if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                    best = Some((d, *kind));
                }
            }
        }
        best.map(|(_, k)| k)
    }

    /// Stand spots in front of each machine for NPC "playing".
    pub fn machine_stand_spots(&self) -> Vec<(Vec2, MinigameId)> {
        self.interactables
            .iter()
            .filter_map(|(rect, kind)| {
                if let Interactable::Machine(id) = kind {
                    let stand = vec2(
                        rect.x + rect.w * 0.5,
                        rect.y + rect.h + 10.0,
                    );
                    Some((stand, *id))
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn draw(&self) {
        let origin = world_origin();
        let s = DRAW_SCALE;

        let floor_a = Color::from_rgba(58, 42, 70, 255);
        let floor_b = Color::from_rgba(66, 48, 78, 255);
        let carpet = Color::from_rgba(90, 40, 70, 255);
        let wall = Color::from_rgba(32, 26, 44, 255);
        let trim = Color::from_rgba(255, 120, 170, 255);
        let baseboard = Color::from_rgba(50, 38, 70, 255);

        // Floor
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let mut c = if (x + y) % 2 == 0 { floor_a } else { floor_b };
                // Center aisle carpet
                if (9..=12).contains(&x) && (2..MAP_H - 1).contains(&y) {
                    c = if (x + y) % 2 == 0 {
                        carpet
                    } else {
                        Color::from_rgba(100, 48, 78, 255)
                    };
                }
                draw_rectangle(
                    origin.x + x as f32 * TILE * s,
                    origin.y + y as f32 * TILE * s,
                    TILE * s,
                    TILE * s,
                    c,
                );
            }
        }

        // Walls (skip door gap & machines/counter which have custom art)
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                if !self.walls[y][x] {
                    continue;
                }
                let is_counter = (17..=19).contains(&x) && (3..=4).contains(&y);
                let is_machine = self.interactables.iter().any(|(r, k)| {
                    matches!(k, Interactable::Machine(_))
                        && (r.x / TILE) as usize == x
                        && (r.y / TILE) as usize == y
                });
                if is_counter || is_machine {
                    continue;
                }
                draw_rectangle(
                    origin.x + x as f32 * TILE * s,
                    origin.y + y as f32 * TILE * s,
                    TILE * s,
                    TILE * s,
                    wall,
                );
                draw_rectangle(
                    origin.x + x as f32 * TILE * s,
                    origin.y + y as f32 * TILE * s,
                    TILE * s,
                    4.0,
                    trim,
                );
                draw_rectangle(
                    origin.x + x as f32 * TILE * s,
                    origin.y + (y as f32 + 1.0) * TILE * s - 5.0,
                    TILE * s,
                    5.0,
                    baseboard,
                );
            }
        }

        draw_prize_counter(origin, self.clerk_pos);
        draw_exit_door(origin);

        for (rect, kind) in &self.interactables {
            if let Interactable::Machine(id) = kind {
                draw_machine(origin, *rect, *id);
            }
        }

        // Sign
        let pulse = ((get_time() as f32 * 3.0).sin() * 0.5 + 0.5) * 40.0;
        let sign = "* LOCAL ARCADE *";
        let sign_w = measure_text(sign, None, 22, 1.0).width;
        draw_text(
            sign,
            origin.x + (MAP_W as f32 * TILE * DRAW_SCALE - sign_w) * 0.5,
            origin.y - 8.0,
            22.0,
            Color::from_rgba(255, 120 + pulse as u8, 180, 255),
        );
    }
}

fn tile_rect(tx: usize, ty: usize) -> Rect {
    Rect {
        x: tx as f32 * TILE,
        y: ty as f32 * TILE,
        w: TILE,
        h: TILE,
    }
}

pub fn world_origin() -> Vec2 {
    let map_px_w = MAP_W as f32 * TILE * DRAW_SCALE;
    let map_px_h = MAP_H as f32 * TILE * DRAW_SCALE;
    vec2(
        (screen_width() - map_px_w) * 0.5,
        (screen_height() - map_px_h) * 0.5 + 16.0,
    )
}

fn draw_exit_door(origin: Vec2) {
    let s = DRAW_SCALE;
    let x = origin.x + 10.0 * TILE * s;
    let y = origin.y + (MAP_H as f32 - 1.0) * TILE * s;
    let w = 2.0 * TILE * s;
    let h = TILE * s;

    // Doorframe
    draw_rectangle(x - 4.0, y - 4.0, w + 8.0, h + 4.0, Color::from_rgba(90, 60, 40, 255));
    // Door panels
    draw_rectangle(x + 2.0, y, w * 0.5 - 3.0, h - 2.0, Color::from_rgba(140, 90, 50, 255));
    draw_rectangle(
        x + w * 0.5 + 1.0,
        y,
        w * 0.5 - 3.0,
        h - 2.0,
        Color::from_rgba(130, 80, 45, 255),
    );
    // EXIT mat
    draw_rectangle(
        x + 6.0,
        y - 10.0,
        w - 12.0,
        8.0,
        Color::from_rgba(40, 120, 80, 255),
    );
    draw_text(
        "EXIT",
        x + w * 0.5 - 16.0,
        y - 2.0,
        14.0,
        Color::from_rgba(180, 255, 200, 255),
    );
    // Glow
    let g = ((get_time() as f32 * 2.0).sin() * 0.5 + 0.5) * 80.0;
    draw_rectangle(
        x + 4.0,
        y + 4.0,
        w - 8.0,
        h - 10.0,
        Color::from_rgba(255, 200, 80, 30 + g as u8),
    );
}

fn draw_prize_counter(origin: Vec2, clerk_world: Vec2) {
    let s = DRAW_SCALE;
    let desk_x = origin.x + 17.0 * TILE * s;
    let desk_y = origin.y + 3.0 * TILE * s;
    let desk_w = 3.0 * TILE * s;
    let desk_h = 2.0 * TILE * s;

    // Shelves behind counter (prize wall silhouette)
    draw_rectangle(
        desk_x - 4.0,
        desk_y - TILE * s * 0.8,
        desk_w + 8.0,
        TILE * s,
        Color::from_rgba(50, 40, 70, 255),
    );
    for i in 0..4 {
        let px = desk_x + 8.0 + i as f32 * 18.0;
        let py = desk_y - TILE * s * 0.55;
        let colors = [
            Color::from_rgba(255, 120, 160, 255),
            Color::from_rgba(120, 200, 255, 255),
            Color::from_rgba(255, 210, 90, 255),
            Color::from_rgba(160, 255, 140, 255),
        ];
        draw_rectangle(px, py, 12.0, 14.0, colors[i]);
    }

    // Counter top
    draw_rectangle(desk_x, desk_y, desk_w, desk_h, Color::from_rgba(160, 110, 60, 255));
    draw_rectangle(
        desk_x,
        desk_y,
        desk_w,
        8.0,
        Color::from_rgba(210, 170, 100, 255),
    );
    draw_rectangle_lines(desk_x, desk_y, desk_w, desk_h, 2.0, Color::from_rgba(40, 25, 15, 255));

    // Ticket bowl
    draw_circle(
        desk_x + desk_w * 0.75,
        desk_y + 18.0,
        10.0,
        Color::from_rgba(255, 220, 80, 255),
    );

    // Sign
    draw_rectangle(
        desk_x + 6.0,
        desk_y - 18.0,
        desk_w - 12.0,
        16.0,
        Color::from_rgba(255, 200, 60, 255),
    );
    draw_text(
        "PRIZES",
        desk_x + desk_w * 0.5 - 28.0,
        desk_y - 5.0,
        16.0,
        Color::from_rgba(60, 30, 10, 255),
    );

    // Clerk NPC (Rita)
    let cx = origin.x + clerk_world.x * s;
    let cy = origin.y + clerk_world.y * s;
    draw_npc(cx, cy);

    // Name tag bob
    let bob = (get_time() as f32 * 2.5).sin() * 2.0;
    draw_text(
        "Rita",
        cx - 14.0,
        cy - 28.0 + bob,
        14.0,
        Color::from_rgba(255, 230, 180, 255),
    );
}

fn draw_npc(sx: f32, sy: f32) {
    let p = 3.0;
    let px = |ox: f32, oy: f32, c: Color| {
        draw_rectangle(
            (sx + ox * p).floor(),
            (sy + oy * p).floor(),
            p,
            p,
            c,
        );
    };
    let skin = Color::from_rgba(210, 160, 120, 255);
    let hair = Color::from_rgba(40, 30, 30, 255);
    let shirt = Color::from_rgba(220, 80, 100, 255);
    let apron = Color::from_rgba(240, 230, 210, 255);

    for x in -2..=2 {
        px(x as f32, -4.0, hair);
    }
    for x in -1..=1 {
        for y in -3..=-1 {
            px(x as f32, y as f32, skin);
        }
    }
    for x in -2..=2 {
        for y in 0..=2 {
            px(x as f32, y as f32, shirt);
        }
    }
    for x in -1..=1 {
        for y in 1..=3 {
            px(x as f32, y as f32, apron);
        }
    }
}

fn draw_machine(origin: Vec2, rect: Rect, id: MinigameId) {
    let s = DRAW_SCALE;
    let x = origin.x + rect.x * s;
    let y = origin.y + rect.y * s;
    let w = rect.w * s;
    let h = rect.h * s;

    let (body, screen, accent) = match id {
        MinigameId::SkeeBall => (
            Color::from_rgba(190, 70, 65, 255),
            Color::from_rgba(40, 20, 20, 255),
            Color::from_rgba(255, 200, 80, 255),
        ),
        MinigameId::Hoops => (
            Color::from_rgba(210, 110, 35, 255),
            Color::from_rgba(30, 40, 60, 255),
            Color::from_rgba(255, 180, 60, 255),
        ),
        MinigameId::ClawCrane => (
            Color::from_rgba(70, 150, 190, 255),
            Color::from_rgba(180, 230, 255, 200),
            Color::from_rgba(255, 255, 255, 255),
        ),
        MinigameId::TargetGallery => (
            Color::from_rgba(70, 70, 90, 255),
            Color::from_rgba(20, 20, 30, 255),
            Color::from_rgba(255, 70, 70, 255),
        ),
        MinigameId::MazeMunch => (
            Color::from_rgba(35, 35, 95, 255),
            Color::from_rgba(10, 10, 40, 255),
            Color::from_rgba(255, 220, 50, 255),
        ),
        MinigameId::WhackACritter => (
            Color::from_rgba(50, 110, 65, 255),
            Color::from_rgba(30, 60, 35, 255),
            Color::from_rgba(140, 230, 100, 255),
        ),
    };

    // Cabinet
    draw_rectangle(x, y, w, h, body);
    // Screen / playfield
    draw_rectangle(x + 5.0, y + 5.0, w - 10.0, h * 0.45, screen);
    // Marquee blink
    let blink = ((get_time() as f32 * 4.0 + x * 0.01).sin() > 0.0) as i32;
    let marquee = if blink == 1 {
        accent
    } else {
        Color::from_rgba(
            (accent.r * 255.0) as u8,
            (accent.g * 255.0) as u8,
            (accent.b * 255.0) as u8,
            160,
        )
    };
    draw_rectangle(x + 3.0, y - 6.0, w - 6.0, 10.0, marquee);
    draw_rectangle_lines(x, y, w, h, 2.0, Color::from_rgba(15, 12, 22, 255));

    // Control panel dots
    draw_circle(x + w * 0.3, y + h * 0.75, 3.0, accent);
    draw_circle(x + w * 0.7, y + h * 0.75, 3.0, Color::from_rgba(80, 80, 90, 255));

    draw_text(id.short_name(), x + 4.0, y + h - 5.0, 11.0, WHITE);
}
