mod claw;
mod hoops;
mod maze;
mod skee;
mod target;
mod whack;

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MinigameId {
    SkeeBall,
    Hoops,
    ClawCrane,
    TargetGallery,
    MazeMunch,
    WhackACritter,
}

impl MinigameId {
    pub fn short_name(self) -> &'static str {
        match self {
            MinigameId::SkeeBall => "SKEE",
            MinigameId::Hoops => "HOOPS",
            MinigameId::ClawCrane => "CLAW",
            MinigameId::TargetGallery => "GUN",
            MinigameId::MazeMunch => "MAZE",
            MinigameId::WhackACritter => "WHACK",
        }
    }
}

pub struct MinigameResult {
    pub tickets: i32,
    pub summary: String,
}

pub enum Minigame {
    Skee(skee::SkeeBall),
    Hoops(hoops::Hoops),
    Claw(claw::ClawCrane),
    Target(target::TargetGallery),
    Maze(maze::MazeMunch),
    Whack(whack::WhackACritter),
}

impl Minigame {
    pub fn new(id: MinigameId) -> Self {
        match id {
            MinigameId::SkeeBall => Minigame::Skee(skee::SkeeBall::new()),
            MinigameId::Hoops => Minigame::Hoops(hoops::Hoops::new()),
            MinigameId::ClawCrane => Minigame::Claw(claw::ClawCrane::new()),
            MinigameId::TargetGallery => Minigame::Target(target::TargetGallery::new()),
            MinigameId::MazeMunch => Minigame::Maze(maze::MazeMunch::new()),
            MinigameId::WhackACritter => Minigame::Whack(whack::WhackACritter::new()),
        }
    }

    pub fn update(&mut self) -> Option<MinigameResult> {
        match self {
            Minigame::Skee(g) => g.update(),
            Minigame::Hoops(g) => g.update(),
            Minigame::Claw(g) => g.update(),
            Minigame::Target(g) => g.update(),
            Minigame::Maze(g) => g.update(),
            Minigame::Whack(g) => g.update(),
        }
    }

    pub fn draw(&self) {
        match self {
            Minigame::Skee(g) => g.draw(),
            Minigame::Hoops(g) => g.draw(),
            Minigame::Claw(g) => g.draw(),
            Minigame::Target(g) => g.draw(),
            Minigame::Maze(g) => g.draw(),
            Minigame::Whack(g) => g.draw(),
        }
    }
}

pub fn draw_frame(title: &str, hint: &str) {
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(14, 12, 24, 255),
    );
    draw_rectangle(
        36.0,
        36.0,
        screen_width() - 72.0,
        screen_height() - 72.0,
        Color::from_rgba(28, 24, 42, 255),
    );
    draw_rectangle_lines(
        36.0,
        36.0,
        screen_width() - 72.0,
        screen_height() - 72.0,
        3.0,
        Color::from_rgba(255, 110, 170, 255),
    );
    draw_text(title, 56.0, 72.0, 30.0, WHITE);
    draw_text(hint, 56.0, screen_height() - 52.0, 17.0, GRAY);
    draw_text(
        "Esc: leave (coin refunded)",
        screen_width() - 260.0,
        70.0,
        16.0,
        Color::from_rgba(140, 130, 160, 255),
    );
}
