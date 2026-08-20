# Beta TODO — Arcade Adventures

State as of 2026-08-20: the MVP loop in GDD §3 is **complete and playable** (budget → arcade →
6 minigames → tickets → Rita's prize wall → exit). This list is what stands between "works"
and "ready for strangers". Ordered by how fast a tester would notice.

## Fixed in the deploy mirror (already done — pull these into your branch)

- [x] RNG seeded at startup (`main.rs`) — claw prize, targets, moles and NPC paths were identical every session.
- [x] Free-play + Esc refund exploit (`app.rs`) — Mini Figure → machine → Esc printed $0.50 from nothing.
- [x] NPC "playing" bounce was per-frame, not per-second (`npc.rs:156`).
- [x] Window grown to 1040×680 (`main.rs`) — the 968×616 map didn't fit 960×540, so the EXIT door art drew off-screen.
- [x] Emoji/arrow glyphs (🎫 🎟️ ⚡ ★ ♫ ▶ ← → ↑↓) swapped for ASCII — the built-in font draws them as blanks.
- [x] Web build + Docker + DigitalOcean deploy (`web/`, `Dockerfile`, `.do/app.yaml`, `scripts/`).

## P1 — testers will hit these in the first session

- [ ] **No pause / no Esc in the arcade.** GDD §11 says Esc = back/pause. Add a tiny pause overlay (resume / quit to title).
- [ ] **No ending.** At $0.00 the player just gets a toast. Add an end-of-run card (tickets earned, prizes bought, "play again") — also the natural place for a "share your score" hook later.
- [ ] **Exit door silently wipes the run.** Confirm before returning to title, or show the run summary there.
- [ ] **Free-play toast never shows** (`app.rs` sets it, then switches to the minigame scene which doesn't draw toasts). Show it after the game ends instead.
- [ ] **Budget picker is ±$1 per keypress** (80 presses to reach $100). Hold-to-repeat, or ±$5 / ±$10 steps with Shift.

## P2 — rough edges

- [ ] HUD box (top-left) is drawn over every minigame's title ("Whack-a-Critter" etc.) — `app.rs` draws `ui::draw_hud` after `game.draw()`; move the HUD or the title.
- [ ] Prize wall footer hint ("Up / Down choose ...") is drawn under the counter desk at the bottom (`ui.rs:317` vs desk at `screen_height()-120`).
- [ ] Prize wall rows 5–6 overlap the counter desk art (`ui.rs:235` rows vs `ui.rs:188` desk at `screen_height()-120`). Also the inventory panel (`ui.rs:274`).
- [ ] The "* LOCAL ARCADE *" sign sits under the HUD box at the new window size — move the sign to the right or center it over the map.
- [ ] Remaining non-ASCII glyphs in minigame strings (`→`, `·`) — check they render; `·` and `—` probably do, `→` probably doesn't.
- [ ] `App::last_result` and `ArcadeNpc::pos()` are unused (compiler warnings).
- [ ] Browser console repeats `glBindTexture called with an already deleted texture ID` on scene changes — a macroquad font-atlas warning, harmless; ignore unless rendering breaks.
- [ ] `features = ["audio"]` in `Cargo.toml` pulls the whole audio stack into the wasm for a silent game. Either add sounds (the web bundle already supports them) or set `default-features = false`.
- [ ] $0.50 play cost is hard-coded in `app.rs` *and* in six label strings in `world.rs:28-33`.

## P3 — bigger items (pick what beta needs)

- [ ] **Mobile/touch.** The game is keyboard-only past the title screen — on a phone you can't even start. Options: explicit "desktop only" message on small screens (cheap), or tap-to-start + on-screen d-pad (real work).
- [ ] Save/restore (localStorage on web via `quad-storage`, file on desktop) so a refresh doesn't lose the run.
- [ ] Tests for the pure logic: `Economy::try_buy / try_spend_cents / add_tickets / use_slot`, `LocalArcade::collides`, each minigame's ticket formula.
- [ ] Simple analytics for beta (how far do testers get?) — even a `console.log` per scene change that we can read in the browser.

## Notes for Everett

- Build for the browser: `scripts/build-web.sh && scripts/serve-web.sh` → http://localhost:8765
- Anything you push to `main` on **EP12355/Arcade-game** gets pulled into the deploy mirror with
  `scripts/sync-upstream.sh` and goes live a few minutes later. Ask Thaddeus for write access to the mirror
  if you'd rather push straight to the live beta.
- `rust-toolchain.toml` pins stable + the wasm target, so `cargo build` just works after `rustup` is installed.
