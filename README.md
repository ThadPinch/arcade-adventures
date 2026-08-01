# Arcade Adventures

Top-down pixel-art arcade adventure. MVP: **Chill Mode** + **Local Arcade** with 6 minigames.

See [GDD.md](GDD.md) for the full design and roadmap.

## Run

```bash
cargo run
```

## Controls

| Key | Action |
| --- | --- |
| WASD / Arrows | Move |
| E / Space | Interact / confirm |
| Esc | Leave minigame (refund) / leave prize shop |
| Enter | Confirm menus |
| Left / Right | Adjust Chill budget on title |

## MVP loop

1. Pick a starting budget ($1–$100)
2. Walk in through the entrance (you spawn by the **EXIT** door)
3. Play machines ($0.50 each)
4. Earn tickets
5. Talk to **Rita** at the prize counter
6. Use the **EXIT** door anytime to return to the menu
