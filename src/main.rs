mod app;
mod economy;
mod minigames;
mod npc;
mod player;
mod ui;
mod world;

use app::App;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Arcade Adventures".to_owned(),
        window_width: 1040,
        window_height: 680,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // Seed the RNG so claw prizes, targets, moles and NPC paths differ per session.
    macroquad::rand::srand(macroquad::miniquad::date::now() as u64);
    let mut app = App::new();
    loop {
        clear_background(Color::from_rgba(18, 16, 28, 255));
        app.update();
        app.draw();
        next_frame().await;
    }
}
