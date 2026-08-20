# Arcade Adventures

Top-down pixel-art arcade adventure. MVP: **Chill Mode** + **Local Arcade** with 6 minigames.

See [GDD.md](GDD.md) for the full design and roadmap.

## Play the beta

**Live build:** https://arcade-adventures-iyxpf.ondigitalocean.app — desktop browser + keyboard.

## Run locally

```bash
cargo run                      # native window
scripts/build-web.sh           # browser build -> dist/
scripts/serve-web.sh           # serve dist/ on http://localhost:8765
```

`rust-toolchain.toml` pins a recent stable Rust and the `wasm32-unknown-unknown` target, so
`rustup` installs everything needed on first build.

## Deploying

The beta is a DigitalOcean App Platform service (app id `0fe62b7e-1dfa-4826-90e1-1af3a9bbcbb8`, see `.do/app.yaml`;
change the spec with `doctl apps update <id> --spec .do/app.yaml`) that builds the `Dockerfile`
(Rust → wasm → nginx) on every push to `main` of the deploy mirror **ThadPinch/arcade-adventures**.

- Everett's repo (`EP12355/Arcade-game`) is the `upstream` remote; `scripts/sync-upstream.sh`
  merges it into the mirror and pushes, which triggers a deploy.
- Open items before/after beta are tracked in [BETA_TODO.md](BETA_TODO.md).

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
