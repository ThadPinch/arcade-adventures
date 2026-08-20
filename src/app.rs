use crate::economy::{Economy, Prize, UseResult};
use crate::minigames::{Minigame, MinigameResult};
use crate::npc::{ArcadeNpc, BouncyProjectile};
use crate::player::Player;
use crate::ui;
use crate::world::{Interactable, LocalArcade};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    Title,
    Arcade,
    Minigame,
    PrizeWall,
}

pub struct App {
    pub scene: Scene,
    pub budget: i32,
    pub economy: Economy,
    pub player: Player,
    pub arcade: LocalArcade,
    pub npcs: Vec<ArcadeNpc>,
    pub balls: Vec<BouncyProjectile>,
    pub active_game: Option<Minigame>,
    pub last_result: Option<MinigameResult>,
    pub message: Option<(String, f32)>,
    pub prize_cursor: usize,
    pub clerk_line: usize,
    /// Cents to hand back if the player walks out of the current minigame (0 for a free play).
    pub play_refund_cents: i32,
}

impl App {
    pub fn new() -> Self {
        Self {
            scene: Scene::Title,
            budget: 20,
            economy: Economy::new(0),
            player: Player::new(160.0, 120.0),
            arcade: LocalArcade::new(),
            npcs: Vec::new(),
            balls: Vec::new(),
            active_game: None,
            last_result: None,
            message: None,
            prize_cursor: 0,
            clerk_line: 0,
            play_refund_cents: 0,
        }
    }

    fn spawn_npcs(&mut self) {
        use crate::world::TILE;
        self.npcs = vec![
            ArcadeNpc::kid_sam(8.0 * TILE, 6.0 * TILE),
            ArcadeNpc::kid_jade(14.0 * TILE, 7.0 * TILE),
            ArcadeNpc::kid_theo(5.0 * TILE, 8.0 * TILE),
        ];
    }

    pub fn update(&mut self) {
        self.tick_message();
        self.economy.buffs.tick(get_frame_time());

        match self.scene {
            Scene::Title => self.update_title(),
            Scene::Arcade => self.update_arcade(),
            Scene::Minigame => self.update_minigame(),
            Scene::PrizeWall => self.update_prize_wall(),
        }
    }

    pub fn draw(&mut self) {
        match self.scene {
            Scene::Title => ui::draw_title(self.budget),
            Scene::Arcade => {
                self.arcade.draw();
                for npc in &self.npcs {
                    npc.draw();
                }
                for ball in &self.balls {
                    ball.draw();
                }
                self.player
                    .draw(self.economy.buffs.sticker_timer > 0.0);
                ui::draw_hud(&self.economy);
                ui::draw_inventory_bar(&self.economy);
                if let Some(kind) = self.arcade.nearby_interactable(self.player.pos()) {
                    ui::draw_interact_prompt(kind.label());
                }
                if let Some((text, _)) = &self.message {
                    ui::draw_toast(text);
                }
            }
            Scene::Minigame => {
                if let Some(game) = &self.active_game {
                    game.draw();
                }
                ui::draw_hud(&self.economy);
            }
            Scene::PrizeWall => {
                ui::draw_prize_shop(&self.economy, self.prize_cursor, self.clerk_line);
                if let Some((text, _)) = &self.message {
                    ui::draw_toast(text);
                }
            }
        }
    }

    fn update_title(&mut self) {
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.budget = (self.budget - 1).max(1);
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.budget = (self.budget + 1).min(100);
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            self.economy = Economy::new(self.budget);
            let spawn = LocalArcade::spawn_near_door();
            self.player = Player::new(spawn.x, spawn.y);
            self.arcade = LocalArcade::new();
            self.balls.clear();
            self.spawn_npcs();
            self.scene = Scene::Arcade;
            self.set_message(
                "You're in! Talk to Rita, play games, press 1-9 to use prizes.".into(),
            );
        }
    }

    fn update_arcade(&mut self) {
        let speed = self.economy.buffs.speed_mult();
        self.player.update(&self.arcade, speed);

        let stickers = self.economy.buffs.sticker_timer > 0.0;
        for npc in &mut self.npcs {
            npc.update(&self.arcade, stickers);
        }

        // Bouncy balls
        let mut i = 0;
        while i < self.balls.len() {
            let alive = self.balls[i].update(&self.arcade);
            if !alive {
                self.balls.remove(i);
                continue;
            }
            // Startle nearby NPCs
            let bx = self.balls[i].x;
            let by = self.balls[i].y;
            for npc in &mut self.npcs {
                if (npc.x - bx).hypot(npc.y - by) < 14.0 {
                    npc.startle();
                }
            }
            i += 1;
        }

        // Use inventory 1-9
        for (slot, key) in [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ]
        .iter()
        .enumerate()
        {
            if is_key_pressed(*key) {
                match self.economy.use_slot(slot) {
                    Ok(UseResult::Message(msg)) => self.set_message(msg),
                    Ok(UseResult::ThrowBall) => {
                        self.balls
                            .push(BouncyProjectile::spawn_at(self.player.pos()));
                        self.set_message("You chucked a bouncy ball!".into());
                    }
                    Err(e) => self.set_message(e),
                }
            }
        }

        if is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Space) {
            if let Some(kind) = self.arcade.nearby_interactable(self.player.pos()) {
                self.handle_interact(kind);
            }
        }
    }

    fn handle_interact(&mut self, kind: Interactable) {
        match kind {
            Interactable::ExitDoor => {
                self.scene = Scene::Title;
                self.set_message("See you next time!".into());
            }
            Interactable::PrizeCounter => {
                self.prize_cursor = 0;
                self.clerk_line = (self.clerk_line + 1) % ui::CLERK_GREETINGS.len();
                self.scene = Scene::PrizeWall;
            }
            Interactable::Machine(id) => {
                const PLAY_COST_CENTS: i32 = 50;
                let free = self.economy.buffs.free_play;
                if !self.economy.try_spend_cents(PLAY_COST_CENTS) {
                    self.set_message("Not enough cash - try the prize counter or leave.".into());
                    return;
                }
                if free {
                    self.set_message("Mini Figure - this one's on the house!".into());
                }
                self.active_game = Some(Minigame::new(id));
                self.play_refund_cents = if free { 0 } else { PLAY_COST_CENTS };
                self.scene = Scene::Minigame;
                self.last_result = None;
            }
        }
    }

    fn update_minigame(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            let refund = self.play_refund_cents;
            self.economy.cash_cents += refund;
            self.play_refund_cents = 0;
            self.active_game = None;
            self.scene = Scene::Arcade;
            self.set_message(if refund > 0 {
                "Walked away - coin returned.".into()
            } else {
                "Walked away - free play used up.".into()
            });
            return;
        }

        if let Some(game) = &mut self.active_game {
            if let Some(result) = game.update() {
                let base = result.tickets;
                let msg = if base > 0 {
                    let before = self.economy.tickets;
                    self.economy.add_tickets(base);
                    let actual = self.economy.tickets - before;
                    if actual > base {
                        format!("{}  (+{} tickets, plush bonus!)", result.summary, actual)
                    } else {
                        format!("{}  (+{} tickets)", result.summary, actual)
                    }
                } else {
                    format!("{}  (no tickets)", result.summary)
                };
                self.set_message(msg);
                self.last_result = Some(result);
                self.active_game = None;
                self.scene = Scene::Arcade;
            }
        }
    }

    fn update_prize_wall(&mut self) {
        let prizes = Prize::catalog();
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Q) {
            self.scene = Scene::Arcade;
            self.set_message("Rita: Come back when you've got more tickets!".into());
            return;
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            if self.prize_cursor > 0 {
                self.prize_cursor -= 1;
            }
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            if self.prize_cursor + 1 < prizes.len() {
                self.prize_cursor += 1;
            }
        }
        if is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::E)
        {
            let prize = prizes[self.prize_cursor];
            match self.economy.try_buy(prize) {
                Ok(()) => {
                    self.set_message(format!(
                        "Rita: \"Enjoy the {}! {}\"",
                        prize.name, prize.effect_hint
                    ));
                }
                Err(_) => {
                    self.set_message(format!(
                        "Rita: \"That one's {} tickets, kid.\"",
                        prize.cost
                    ));
                }
            }
        }
    }

    fn set_message(&mut self, text: String) {
        self.message = Some((text, 2.8));
    }

    fn tick_message(&mut self) {
        if let Some((_, t)) = &mut self.message {
            *t -= get_frame_time();
            if *t <= 0.0 {
                self.message = None;
            }
        }
    }
}
