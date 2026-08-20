use crate::economy::Economy;
use macroquad::prelude::*;

pub const CLERK_GREETINGS: &[&str] = &[
    "Hey kid! Tickets get you prizes - what looks good?",
    "Nice haul today. Don't spend it all in one place... or do!",
    "The plushies are going fast. Just saying.",
    "Welcome back! Need anything from the wall?",
];

pub fn draw_title(budget: i32) {
    // Soft vignette background accents
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(16, 12, 28, 255),
    );
    for i in 0..8 {
        let y = 80.0 + i as f32 * 50.0;
        draw_rectangle(
            0.0,
            y,
            screen_width(),
            2.0,
            Color::from_rgba(255, 80, 160, 18),
        );
    }

    let cx = screen_width() * 0.5;
    let pulse = ((get_time() as f32 * 2.0).sin() * 0.5 + 0.5) * 30.0;
    draw_text(
        "ARCADE ADVENTURES",
        cx - 190.0,
        110.0,
        44.0,
        Color::from_rgba(255, 100 + pulse as u8, 170, 255),
    );
    draw_text(
        "Chill Mode  ·  The Local Arcade",
        cx - 140.0,
        150.0,
        22.0,
        Color::from_rgba(200, 190, 220, 255),
    );

    draw_rectangle(
        cx - 160.0,
        200.0,
        320.0,
        100.0,
        Color::from_rgba(30, 24, 48, 230),
    );
    draw_rectangle_lines(
        cx - 160.0,
        200.0,
        320.0,
        100.0,
        2.0,
        Color::from_rgba(255, 120, 180, 255),
    );
    draw_text(
        &format!("Starting budget:  ${}", budget),
        cx - 110.0,
        245.0,
        28.0,
        Color::from_rgba(255, 220, 100, 255),
    );
    draw_text(
        "< > adjust     Enter to walk in",
        cx - 120.0,
        280.0,
        18.0,
        GRAY,
    );

    draw_text(
        "Spend cash · Earn tickets · Trade them with Rita for prizes",
        cx - 230.0,
        360.0,
        18.0,
        Color::from_rgba(160, 150, 180, 255),
    );
    draw_text(
        "Use the EXIT door anytime to return here",
        cx - 150.0,
        390.0,
        16.0,
        Color::from_rgba(120, 160, 140, 255),
    );
}

pub fn draw_hud(economy: &Economy) {
    draw_rectangle(8.0, 8.0, 260.0, 92.0, Color::from_rgba(10, 8, 18, 200));
    draw_rectangle_lines(8.0, 8.0, 260.0, 92.0, 1.5, Color::from_rgba(255, 120, 180, 100));
    draw_text(
        &format!("Cash  {}", economy.cash_dollars_display()),
        18.0,
        32.0,
        22.0,
        Color::from_rgba(120, 255, 140, 255),
    );
    draw_text(
        &format!("Tickets  {}", economy.tickets),
        18.0,
        56.0,
        22.0,
        Color::from_rgba(255, 220, 100, 255),
    );

    let buff_y = 78.0;
    let mut buffs = String::new();
    if economy.buffs.speed_timer > 0.0 {
        buffs.push_str(&format!("FAST {:.0}s ", economy.buffs.speed_timer));
    }
    if economy.buffs.sticker_timer > 0.0 {
        buffs.push_str(&format!("STICKERS {:.0}s ", economy.buffs.sticker_timer));
    }
    if economy.buffs.free_play {
        buffs.push_str("FREE PLAY ");
    }
    let mult = economy.ticket_mult();
    if mult > 1.01 {
        buffs.push_str(&format!("TICKETS x{:.2}", mult));
    }
    if !buffs.is_empty() {
        draw_text(&buffs, 18.0, buff_y, 16.0, Color::from_rgba(180, 220, 255, 255));
    }
}

pub fn draw_inventory_bar(economy: &Economy) {
    let y = screen_height() - 78.0;
    draw_rectangle(8.0, y, 420.0, 66.0, Color::from_rgba(10, 8, 18, 200));
    draw_text("Bag (1-9 use)", 16.0, y + 18.0, 16.0, GRAY);
    if economy.inventory.is_empty() {
        draw_text("Empty - win prizes from Rita", 16.0, y + 42.0, 16.0, Color::from_rgba(120, 110, 140, 255));
        return;
    }
    for (i, item) in economy.inventory.iter().enumerate().take(9) {
        let x = 16.0 + (i % 3) as f32 * 135.0;
        let row = (i / 3) as f32;
        draw_text(
            &format!("[{}] {}", i + 1, item.name),
            x,
            y + 38.0 + row * 16.0,
            14.0,
            Color::from_rgba(210, 200, 230, 255),
        );
    }
}

pub fn draw_interact_prompt(label: &str) {
    let text = format!("[E]  {}", label);
    let w = measure_text(&text, None, 22, 1.0).width;
    let x = screen_width() * 0.5 - w * 0.5;
    let y = screen_height() - 44.0;
    draw_rectangle(x - 12.0, y - 22.0, w + 24.0, 34.0, Color::from_rgba(10, 8, 18, 210));
    draw_rectangle_lines(
        x - 12.0,
        y - 22.0,
        w + 24.0,
        34.0,
        1.5,
        Color::from_rgba(255, 200, 100, 160),
    );
    draw_text(&text, x, y, 22.0, WHITE);
}

pub fn draw_toast(text: &str) {
    let w = measure_text(text, None, 20, 1.0).width.min(screen_width() - 40.0);
    let x = screen_width() * 0.5 - w * 0.5;
    draw_rectangle(x - 14.0, 86.0, w + 28.0, 40.0, Color::from_rgba(10, 8, 18, 220));
    draw_text(text, x, 112.0, 20.0, Color::from_rgba(255, 240, 200, 255));
}

pub fn draw_prize_shop(economy: &Economy, cursor: usize, clerk_line: usize) {
    // Dim backdrop
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(12, 10, 22, 255),
    );

    // Counter desk visual
    draw_rectangle(
        40.0,
        screen_height() - 120.0,
        screen_width() - 80.0,
        80.0,
        Color::from_rgba(150, 100, 55, 255),
    );
    draw_rectangle(
        40.0,
        screen_height() - 120.0,
        screen_width() - 80.0,
        14.0,
        Color::from_rgba(200, 160, 90, 255),
    );

    // Clerk portrait box
    draw_rectangle(50.0, 40.0, 130.0, 150.0, Color::from_rgba(40, 32, 58, 255));
    draw_rectangle_lines(50.0, 40.0, 130.0, 150.0, 2.0, Color::from_rgba(255, 180, 100, 255));
    draw_clerk_portrait(115.0, 120.0);
    draw_text("RITA", 85.0, 175.0, 20.0, Color::from_rgba(255, 210, 140, 255));

    // Dialogue bubble
    let greeting = CLERK_GREETINGS[clerk_line % CLERK_GREETINGS.len()];
    draw_rectangle(200.0, 50.0, screen_width() - 260.0, 70.0, Color::from_rgba(35, 28, 55, 255));
    draw_rectangle_lines(
        200.0,
        50.0,
        screen_width() - 260.0,
        70.0,
        2.0,
        Color::from_rgba(255, 120, 180, 180),
    );
    draw_text(greeting, 220.0, 90.0, 20.0, Color::from_rgba(255, 240, 220, 255));

    draw_text(
        &format!("Your tickets: {}", economy.tickets),
        200.0,
        145.0,
        22.0,
        Color::from_rgba(255, 220, 100, 255),
    );

    // Prize list
    let prizes = crate::economy::Prize::catalog();
    draw_text("Prize Wall", 60.0, 220.0, 26.0, Color::from_rgba(255, 200, 80, 255));

    for (i, prize) in prizes.iter().enumerate() {
        let y = 248.0 + i as f32 * 42.0;
        let selected = i == cursor;
        if selected {
            draw_rectangle(
                50.0,
                y - 18.0,
                460.0,
                40.0,
                Color::from_rgba(70, 45, 100, 255),
            );
            draw_text(">", 58.0, y, 22.0, Color::from_rgba(255, 200, 80, 255));
        }
        let can_afford = economy.tickets >= prize.cost;
        let color = if selected {
            WHITE
        } else if can_afford {
            Color::from_rgba(200, 190, 220, 255)
        } else {
            Color::from_rgba(110, 100, 120, 255)
        };
        draw_text(
            &format!("{}  -  {}t", prize.name, prize.cost),
            80.0,
            y,
            20.0,
            color,
        );
        if selected {
            draw_text(
                prize.effect_hint,
                80.0,
                y + 16.0,
                14.0,
                Color::from_rgba(180, 220, 160, 255),
            );
        }
    }

    // Inventory panel
    draw_rectangle(
        screen_width() - 280.0,
        200.0,
        240.0,
        260.0,
        Color::from_rgba(25, 20, 40, 255),
    );
    draw_rectangle_lines(
        screen_width() - 280.0,
        200.0,
        240.0,
        260.0,
        1.5,
        Color::from_rgba(120, 100, 160, 200),
    );
    draw_text(
        "Your haul",
        screen_width() - 260.0,
        230.0,
        22.0,
        Color::from_rgba(180, 220, 255, 255),
    );
    if economy.inventory.is_empty() {
        draw_text(
            "(empty pockets)",
            screen_width() - 260.0,
            270.0,
            16.0,
            GRAY,
        );
    } else {
        for (i, item) in economy.inventory.iter().enumerate().take(10) {
            draw_text(
                item.name,
                screen_width() - 260.0,
                265.0 + i as f32 * 22.0,
                18.0,
                Color::from_rgba(210, 200, 230, 255),
            );
        }
    }

    draw_text(
        "Up / Down choose    E / Enter buy    Esc leave",
        60.0,
        screen_height() - 40.0,
        18.0,
        GRAY,
    );
}

fn draw_clerk_portrait(sx: f32, sy: f32) {
    let p = 5.0;
    let px = |ox: f32, oy: f32, c: Color| {
        draw_rectangle(sx + ox * p, sy + oy * p, p, p, c);
    };
    let skin = Color::from_rgba(210, 160, 120, 255);
    let hair = Color::from_rgba(35, 25, 25, 255);
    let shirt = Color::from_rgba(220, 80, 100, 255);
    let apron = Color::from_rgba(245, 235, 215, 255);

    for x in -3..=3 {
        px(x as f32, -5.0, hair);
        px(x as f32, -4.0, hair);
    }
    for x in -2..=2 {
        for y in -3..=0 {
            px(x as f32, y as f32, skin);
        }
    }
    // eyes
    px(-1.0, -2.0, Color::from_rgba(40, 30, 30, 255));
    px(1.0, -2.0, Color::from_rgba(40, 30, 30, 255));
    // smile
    px(0.0, -0.5, Color::from_rgba(180, 80, 80, 255));

    for x in -3..=3 {
        for y in 1..=3 {
            px(x as f32, y as f32, shirt);
        }
    }
    for x in -2..=2 {
        for y in 2..=5 {
            px(x as f32, y as f32, apron);
        }
    }
}
