# Rhythm Drop

A minimalist precision rhythm game built in Rust using [macroquad](https://macroquad.rs/).

Stack blocks by dropping an oscillating bar onto a growing tower. Perfect alignment widens your platform. Misses shrink it. The block moves faster the higher you climb — survive as long as you can.

---

## Gameplay

| Action | Result |
|---|---|
| Drop the block flush | **Perfect** — platform widens, chord plays |
| Drop with overhang | **Hit** — overhang sliced off, platform shrinks |
| Miss the platform | **Game Over** |

Speed increases at block 10 (Standard) and block 30 (Frenetic).

---

## Controls

| Key / Click | Action |
|---|---|
| `Space` or `Click` | Drop block |
| `Esc` or Pause button | Pause / Resume |
| `S` | Open Settings |
| `D` | Cycle Difficulty (in Settings) |
| `V` | Cycle Volume (in Settings) |
| `G` | Toggle align guide (in Settings) |

---

## Settings

- **Difficulty** — Easy / Normal / Hard (affects block speed, perfect tolerance, and recovery width)
- **Volume** — Off / Low / High
- **Align Guide** — shows vertical guide lines at the tower edges

---

## Building

### Prerequisites

- [Rust](https://rustup.rs/) (stable, edition 2021)

### Run locally

```bash
git clone https://github.com/yourusername/rhythm-drop
cd rhythm-drop
cargo run --release
```

### Package as a macOS `.app`

```bash
cargo install cargo-bundle
cargo bundle --release
# Output: target/release/bundle/osx/Rhythm Drop.app
# A .dmg installer is also created alongside it
```

### Install to `/Applications`

```bash
cp -r "target/release/bundle/osx/Rhythm Drop.app" /Applications/
```

---

## Project Structure

```
src/
├── main.rs        # Entry point, window config, icon embedding
├── game.rs        # State machine (Menu → Playing → Paused → GameOver)
├── block.rs       # MovingBlock oscillation, drop evaluation, Debris physics
├── tower.rs       # Block stack, smooth camera scroll, colour gradient
├── audio.rs       # Procedural PCM audio — no asset files required
├── ui.rs          # All rendering: HUD, menus, overlays, buttons
└── constants.rs   # All tuning values, GameSettings, shared button regions
```

All sounds are generated procedurally at startup (sine-wave synthesis) — no audio assets are bundled.

---

## Dependencies

| Crate | Purpose |
|---|---|
| [`macroquad`](https://crates.io/crates/macroquad) | Window, 2D rendering, audio |
| [`image`](https://crates.io/crates/image) | Decode embedded app icon at startup |

---

## License

MIT — see [LICENSE](LICENSE).
