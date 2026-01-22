# RUNS Doom

> **Doom (1993) faithfully ported to the RUNS Standard architecture**

[![License: GPL-3.0](https://img.shields.io/badge/License-GPL%203.0-red.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![RUNS Standard](https://img.shields.io/badge/RUNS-Standard-blue.svg)](https://github.com/decentralized-game-standard/runs-standard)

A complete implementation of the classic Doom engine using **Records**, **Processors**, and **Networks** — the fundamental building blocks of the [RUNS Standard](https://github.com/decentralized-game-standard/runs-standard) for decentralized gaming.

## 🎮 Play Now

1. Download [Freedoom](https://freedoom.github.io/) (GPL-licensed Doom assets)
2. Open `index.html` in a modern browser
3. Load the WAD file
4. Play!

## 🏗️ Architecture

This port demonstrates the RUNS paradigm:

```
┌─────────────────────────────────────────────────────────────┐
│                     RUNS Doom Network                        │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  [Input] → [Player Movement] → [Collision] → [AI] →         │
│            [Projectiles] → [Sectors] → [Render] → Screen    │
│                                                              │
│  Each arrow = stateless Processor reading/writing Records   │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

### Records (Data)
- `WorldRecord` - Root game state container
- `MobjRecord` - Mobile objects (players, monsters, projectiles)
- `SectorRecord` - Map areas with floor/ceiling/lighting
- `LinedefRecord` - Map geometry and triggers
- `PlayerRecord` - Weapons, ammo, keys, view state

### Processors (Logic)
- `InputProcessor` - Raw input → player intent
- `PlayerMovementProcessor` - Physics, friction, bobbing
- `CollisionProcessor` - Blockmap queries, wall clipping
- `AIProcessor` - Monster state machines (look, chase, attack)
- `ProjectileProcessor` - Weapon firing and projectile physics
- `SectorProcessor` - Doors, lifts, crushers, lighting
- `RenderProcessor` - Software raycaster → framebuffer

### Network (Execution Graph)
The `DoomNetwork` schedules processors at 35 Hz, matching the original game's tic rate for perfect determinism.

## 🛠️ Building

### Prerequisites
- [Rust](https://rustup.rs/) (stable)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)
- Node.js (for dev server)

### Build Commands

```bash
# Install Rust and wasm-pack
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cargo install wasm-pack

# Build WASM
npm run build

# Start dev server
npm run dev
```

### Project Structure

```
runs-doom/
├── src/
│   ├── lib.rs              # WASM entry point
│   ├── fixed.rs            # 16.16 fixed-point math
│   ├── records/            # All game state (pure data)
│   │   ├── mobj.rs         # Mobile objects
│   │   ├── sector.rs       # Map sectors
│   │   ├── linedef.rs      # Map geometry
│   │   ├── player.rs       # Player state
│   │   └── world.rs        # Root container
│   ├── processors/         # Stateless logic
│   │   ├── input.rs
│   │   ├── player_movement.rs
│   │   ├── collision.rs
│   │   ├── ai.rs
│   │   ├── projectile.rs
│   │   ├── sector_specials.rs
│   │   └── render/
│   ├── wad/                # WAD file parsing
│   ├── network/            # Processor scheduling
│   └── runtime/            # WASM/browser bindings
├── index.html              # Web frontend
├── Cargo.toml              # Rust dependencies
└── package.json            # npm scripts
```

## 🎯 Goals

- [x] **Exact fidelity** - 35 Hz fixed-tic physics
- [x] **RUNS conformance** - Stateless processors, pure data records
- [x] **Web-first** - WASM + Canvas + WebAudio
- [ ] **Demo compatibility** - Record/playback sync with vanilla Doom
- [ ] **Full E1M1** - Complete first level playable
- [ ] **All episodes** - Ultimate Doom content

## 📜 License

GPL-3.0 — This is a port of the original GPL-licensed Doom source code.

## 🔗 Links

- [RUNS Standard](https://github.com/decentralized-game-standard/runs-standard)
- [Decentralized Game Standard](https://github.com/decentralized-game-standard)
- [Original Doom Source](https://github.com/id-Software/DOOM)
- [Freedoom](https://freedoom.github.io/)

---

*"Now you're playing with Records." — RUNS Doom Team*
