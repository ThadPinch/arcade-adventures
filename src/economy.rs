#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrizeId {
    GummyPack,
    BouncyBall,
    StickerSheet,
    MiniFigure,
    PixelPlush,
    LuckySockPlush,
}

#[derive(Clone, Copy)]
pub struct Prize {
    pub id: PrizeId,
    pub name: &'static str,
    pub cost: i32,
    pub effect_hint: &'static str,
}

impl Prize {
    pub fn catalog() -> &'static [Prize] {
        &[
            Prize {
                id: PrizeId::GummyPack,
                name: "Gummy Pack",
                cost: 5,
                effect_hint: "Use: sugar rush — move faster",
            },
            Prize {
                id: PrizeId::BouncyBall,
                name: "Bouncy Ball",
                cost: 8,
                effect_hint: "Use: throw it around the arcade",
            },
            Prize {
                id: PrizeId::StickerSheet,
                name: "Sticker Sheet",
                cost: 10,
                effect_hint: "Use: stickers — NPCs notice you",
            },
            Prize {
                id: PrizeId::MiniFigure,
                name: "Mini Figure",
                cost: 20,
                effect_hint: "Use: free next game play",
            },
            Prize {
                id: PrizeId::PixelPlush,
                name: "Pixel Plush",
                cost: 35,
                effect_hint: "Hold: +25% tickets from games",
            },
            Prize {
                id: PrizeId::LuckySockPlush,
                name: "Lucky Sock Plush",
                cost: 50,
                effect_hint: "Hold: +50% tickets from games",
            },
        ]
    }
}

#[derive(Clone, Debug)]
pub struct InventoryItem {
    pub id: PrizeId,
    pub name: &'static str,
}

#[derive(Clone, Debug)]
pub struct ActiveBuffs {
    pub speed_timer: f32,
    pub sticker_timer: f32,
    pub free_play: bool,
}

impl ActiveBuffs {
    pub fn new() -> Self {
        Self {
            speed_timer: 0.0,
            sticker_timer: 0.0,
            free_play: false,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.speed_timer = (self.speed_timer - dt).max(0.0);
        self.sticker_timer = (self.sticker_timer - dt).max(0.0);
    }

    pub fn speed_mult(&self) -> f32 {
        if self.speed_timer > 0.0 {
            1.4
        } else {
            1.0
        }
    }
}

pub enum UseResult {
    Message(String),
    ThrowBall,
}

pub struct Economy {
    pub cash_cents: i32,
    pub tickets: i32,
    pub inventory: Vec<InventoryItem>,
    pub buffs: ActiveBuffs,
}

impl Economy {
    pub fn new(dollars: i32) -> Self {
        Self {
            cash_cents: dollars * 100,
            tickets: 0,
            inventory: Vec::new(),
            buffs: ActiveBuffs::new(),
        }
    }

    pub fn cash_dollars_display(&self) -> String {
        format!("${}.{:02}", self.cash_cents / 100, self.cash_cents % 100)
    }

    pub fn try_spend_cents(&mut self, cents: i32) -> bool {
        if self.buffs.free_play {
            self.buffs.free_play = false;
            return true;
        }
        if self.cash_cents >= cents {
            self.cash_cents -= cents;
            true
        } else {
            false
        }
    }

    pub fn ticket_mult(&self) -> f32 {
        let mut m = 1.0;
        if self.has(PrizeId::PixelPlush) {
            m += 0.25;
        }
        if self.has(PrizeId::LuckySockPlush) {
            m += 0.50;
        }
        m
    }

    pub fn has(&self, id: PrizeId) -> bool {
        self.inventory.iter().any(|i| i.id == id)
    }

    pub fn add_tickets(&mut self, n: i32) {
        let gained = ((n as f32) * self.ticket_mult()).round() as i32;
        self.tickets += gained.max(0);
    }

    pub fn try_buy(&mut self, prize: Prize) -> Result<(), String> {
        if self.tickets < prize.cost {
            return Err(format!("Need {} tickets for {}.", prize.cost, prize.name));
        }
        self.tickets -= prize.cost;
        self.inventory.push(InventoryItem {
            id: prize.id,
            name: prize.name,
        });
        Ok(())
    }

    /// Use inventory slot (consumables only). Holdables stay.
    pub fn use_slot(&mut self, idx: usize) -> Result<UseResult, String> {
        let item = self
            .inventory
            .get(idx)
            .ok_or_else(|| "No item in that slot.".to_string())?
            .clone();

        match item.id {
            PrizeId::GummyPack => {
                self.inventory.remove(idx);
                self.buffs.speed_timer = 15.0;
                Ok(UseResult::Message(
                    "Sugar rush! You're zooming for 15s.".into(),
                ))
            }
            PrizeId::BouncyBall => {
                self.inventory.remove(idx);
                Ok(UseResult::ThrowBall)
            }
            PrizeId::StickerSheet => {
                self.inventory.remove(idx);
                self.buffs.sticker_timer = 45.0;
                Ok(UseResult::Message(
                    "Stickers applied! Other kids notice you.".into(),
                ))
            }
            PrizeId::MiniFigure => {
                self.inventory.remove(idx);
                self.buffs.free_play = true;
                Ok(UseResult::Message(
                    "Mini Figure power — next game is free!".into(),
                ))
            }
            PrizeId::PixelPlush | PrizeId::LuckySockPlush => Ok(UseResult::Message(format!(
                "{} works while you hold it — keep it in your bag!",
                item.name
            ))),
        }
    }
}
