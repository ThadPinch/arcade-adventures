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
        window_width: 960,
        window_height: 540,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();
    loop {
        clear_background(Color::from_rgba(18, 16, 28, 255));
        app.update();
        app.draw();
        next_frame().await;
    }
}
