# Arcade Adventures — Game Design Document

**Working title:** Arcade Adventures  
**Status:** Pre-production / MVP scaffolding  
**Engine:** Rust + Macroquad (2D pixel art, local-first; multiplayer later)

---

## 1. Elevator Pitch

A top-down multiplayer pixel-art game about being a kid at the arcade: spend carefully, chase tickets, collect prizes, trade, and climb from a cozy neighborhood spot to the legendary Mega Arcade.

Every run is a story of choices — games vs snacks, keep vs sell, safe play vs big risks.

---

## 2. Design Pillars

1. **Kid-at-the-arcade fantasy** — money, tokens, tickets, prizes, showing off.
2. **Meaningful scarcity** — limited cash makes every play count (except Chill’s softer budget).
3. **Collection identity** — plushies, cosmetics, and titles show who you are.
4. **Social playground** — hang out, compete, trade, haggle (multiplayer phase 2+).
5. **Arcades as worlds** — each venue has its own mood, machines, and prize tier.

---

## 3. MVP Lock (v0.1)

### In scope

| Feature | Detail |
| --- | --- |
| Mode | **Chill Mode only** — pick starting budget ($1–$100) |
| Arcade | **Arcade 1: The Local Arcade** only |
| Machines | **6 playable minigames** (see §5) |
| Economy | Cash → tokens/plays → tickets → prize wall |
| Movement | Top-down walk, interact with machines / counter |
| Prizes | Small starter prize catalog (candy, toys, 1–2 plushies) |
| UI | Cash, tickets, inventory; interact prompts |

### Out of scope for MVP

- Average Arcade / Mega Arcade
- Classic / Challenge / Impossible modes
- Online multiplayer & trading
- Snack bar effects
- Secret rooms
- Full cosmetics wardrobe
- Haggling NPCs
- Permanent progression unlocks

### Success criteria for MVP

A player can: pick a budget → walk the Local Arcade → play all 6 games → earn tickets → buy at least one prize → feel the “one more game” loop.

---

## 4. Arcades (Full Vision)

### Arcade 1 — The Local Arcade *(MVP)*

Family-run, small floor, cozy lighting, cheap prizes, forgiving games. Tutorial vibe without a tutorial wall of text.

### Arcade 2 — The Average Arcade *(later)*

Bigger floor, more machines, better prizes, more competition. Unlocked via Classic/Challenge progression (post-MVP).

### Arcade 3 — The Mega Arcade *(later)*

Huge destination venue: rare machines, exclusive collectibles, hardest challenges, status playground.

---

## 5. MVP Minigames (Local Arcade)

| # | Machine | Feel | Skill | Tickets (rough) |
| --- | --- | --- | --- | --- |
| 1 | **Skee-Ball** | Rolling skill + scoring rings | Timing / aim | Low–mid |
| 2 | **Hoops** | Basketball shot timing | Rhythm / aim | Low–mid |
| 3 | **Claw Crane** | Risk/reward grab | Timing + luck | Variable (jackpot rare) |
| 4 | **Target Gallery** | Light-gun / shooting gallery | Reflexes | Mid |
| 5 | **Maze Munch** | Pac-Man–inspired maze | Pathing / risk | Mid–high |
| 6 | **Whack-a-Critter** | Whack-a-mole | Reflexes | Low–mid |

Each play costs **1 token** (or $0.25 cash converted at the token booth — MVP may treat cash as direct play cost for simplicity; see §7).

---

## 6. Game Modes (Full Vision)

| Mode | Budget | Failure | Purpose |
| --- | --- | --- | --- |
| **Chill** *(MVP)* | Player picks $1–$100 | Soft / none | Hang out & collect |
| **Classic** | Fixed starter cash + objectives | Restart current arcade | Balanced challenge |
| **Challenge** | Tight resources | Restart from Arcade 1 | Serious climb |
| **Impossible** | Near-nothing (e.g. $5) | Full restart | Legendary runs |

---

## 7. Economy (MVP)

### Currencies

- **Cash ($)** — spent on tokens / snacks (snacks later).
- **Tickets** — earned from machines; spent at prize wall.
- **Inventory items** — candy, toys, plushies (plush bonuses later).

### MVP conversion (simple)

- Starting cash = Chill budget selection.
- Play cost: **$0.50 per game** (tokens abstracted away for v0.1).
- Ticket payouts: game-specific; average ~2–8 tickets per play if competent.
- Prize wall: costs from ~5 (candy) to ~40 (small plush).

### Design note

Later: explicit **token booth**, variable machine prices, snack opportunity cost, trade values.

---

## 8. Prize Wall (MVP Starter Catalog)

| Prize | Cost (tickets) | Type | Notes |
| --- | --- | --- | --- |
| Gummy Pack | 5 | Candy | Flavor only (MVP) |
| Bouncy Ball | 8 | Fun item | Flavor only (MVP) |
| Sticker Sheet | 10 | Collectible | Flavor only (MVP) |
| Mini Figure | 20 | Toy | Show-off inventory |
| Pixel Plush (Common) | 35 | Plush | First collectible |
| Lucky Sock Plush (Uncommon) | 50 | Plush | Placeholder for future buff |

Post-MVP: temporary candy buffs, display shelves, titles, trading value.

---

## 9. Systems Roadmap

### Phase A — MVP (now)

- Chill budget select
- Local Arcade map + player
- 6 minigames (playable loops)
- Cash / tickets / inventory
- Prize counter

### Phase B — Depth

- Token booth + snack bar
- Plush passive buffs
- Cosmetics (hat / shirt)
- NPC kids + simple trades
- Secret room tease

### Phase C — Progression

- Classic / Challenge / Impossible
- Unlock Arcade 2 & 3
- Harder economies & rare prizes

### Phase D — Multiplayer

- Co-op explore
- Competitive high scores
- Player trading / haggling
- Collection show-off spaces

---

## 10. Technical Direction

| Choice | Decision |
| --- | --- |
| Language | Rust |
| Engine | Macroquad 0.4 |
| Art | Procedural / code pixel art first; swap to sprites later |
| Architecture | Local single-player loop first; keep world/state serializable for net sync later |
| Networking (later) | TBD (e.g. message-based authoritative host) |

### Module map

```
src/
  main.rs           — entry, scene loop
  app.rs            — scenes: Title, ChillBudget, Arcade, Minigame, PrizeWall
  player.rs         — movement, interact
  world.rs          — Local Arcade layout, machines, walls
  economy.rs        — cash, tickets, inventory
  ui.rs             — HUD, prompts, menus
  minigames/        — one module per machine
```

---

## 11. Controls (MVP)

| Input | Action |
| --- | --- |
| WASD / Arrows | Move |
| E / Space | Interact / confirm |
| Esc | Back / pause / exit minigame |
| Enter | Confirm menus |

---

## 12. Open Questions

- Exact ticket curve balance per machine
- Whether MVP needs a token booth or keeps cash-per-play
- Pixel resolution / camera zoom target (suggested: 320×180 logical, scaled up)
- First multiplayer scope: shared lobby vs same-arcade instances

---

## 13. North Star

From a tiny family arcade to the Mega Arcade, every run asks: *do I spend, save, keep, sell, or risk it all?*  
MVP proves the loop. Later phases prove the dream.
