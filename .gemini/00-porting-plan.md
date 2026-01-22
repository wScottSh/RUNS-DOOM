# RUNS Doom Porting Plan  
**Faithful Implementation of Doom (1993) using the RUNS Standard**  

**Author:** Senior Architect  
**Date:** January 21, 2026  
**Objective:** Provide a complete, actionable hand-off document for porting the classic Doom (1993) engine to the **RUNS** (Record Update Network Processor) architecture defined by the Decentralized Game Standard (DGS). The result will be an exact-behavior reproduction of the original game — a canonical "Doomlike" ruleset — with clean separation between immutable logic (processors) and data (WAD assets).  

This port treats the open-source Doom logic as the neutral "rules of play" and WAD files as the interchangeable "content pack," mirroring the DGS vision of genres as enduring, open sports rather than proprietary products.

## 1. Key References & Links

### Decentralized Game Standard (Core)
- Main Organization: https://github.com/decentralized-game-standard

### RUNS Standard (Primary Target)
- RUNS Specification: https://github.com/decentralized-game-standard/runs-standard  
  (Core protocol for data-flow game engines using Records, stateless Processors, and directed Networks)
- RUNS Standard Library: https://github.com/decentralized-game-standard/runs-standard-library  
  (Reference implementations and utilities to accelerate development)

### AEMS Standard (Contextual Reference)
- AEMS Specification: https://github.com/decentralized-game-standard/aems-standard  
  (Asset-Entity-Manifestation-State protocol; used here as conceptual analog for WAD asset handling)

### Doom Source Code (Base for Porting)
- Original id Software Release (1997 Linux Doom): https://github.com/id-Software/DOOM  
  (Canonical GPL-licensed C source; the legal and historical baseline)
- Recommended Starting Port (for modern tooling and fidelity):
  - Crispy Doom: https://github.com/fabiangreffrath/crispy-doom  
    (Highly faithful, well-maintained, with clean code and bug-for-bug compatibility options)
  - Alternative: Chocolate Doom: https://github.com/chocolate-doom/chocolate-doom  
    (Strict pixel-/tic-perfect reproduction; excellent for validation)

### Additional Resources
- Doom Wiki (structure, tics, quirks): https://doomwiki.org  
- Existing WAD parsers (reference): libdoomwad, DoomGeneric, etc.

## 2. Project Goals & Principles

- **Exact Fidelity**: Gameplay, physics, rendering, and quirks must match the original 35 Hz fixed-tic behavior (including known bugs like blockmap overflows unless explicitly opted out).
- **RUNS Conformance**: Refactor all game logic into stateless Processors operating on Records. No side effects; pure data flow.
- **Separation of Concerns**:
  - "How" = Immutable RUNS Processors (open ruleset).
  - "What" = WAD files (maps, textures, sprites, sounds) loaded as initial Records.
- **Primary Target**: Web/WASM runtime for immediate playability and distribution.
- **Future Targets**: Native platforms (N64 homebrew, modern consoles, embedded) by swapping runtime and renderer Processor only.
- **Non-Goals (Phase 1)**: Multiplayer netcode, mods beyond vanilla, AEMS/Nostr integration (can be layered later).

## 3. High-Level Architectural Mapping

Doom's original code already has excellent modularity and data/logic separation, making it ideal for RUNS.

| Doom Concept               | RUNS Equivalent                              | Notes                                                                 |
|----------------------------|----------------------------------------------|-----------------------------------------------------------------------|
| Global structs (mobj_t, sector_t, player_t, etc.) | Records with namespaced fields (e.g., `doom:health`, `runs:transform`) | Use RUNS standard library types where possible (vec2, fixed-point).   |
| Thinkers / function pointers | Stateless Processors                          | Each Doom function (P_MovePlayer, A_Chase, etc.) becomes a Processor. |
| Main tic loop (G_Ticker → subsystems) | Directed Network of Processors scheduled per tic | Enforce original phase order (player → movement → AI → projectiles → world). |
| Fixed-point math (28.4)    | RUNS fixed-point or i32 fields                | Preserve determinism.                                                 |
| Blockmap, reject, visplanes | Records + algorithmic Processors             | No change to algorithms.                                              |
| Software renderer          | Renderer Processor (column → visplane → framebuffer) | Swappable for hardware-accelerated variants later.                    |
| Input / timing / audio     | Runtime-provided abstractions                | `runs:input`, `runs:time`, `runs:audio`.                              |

## 4. Phased Porting Process

### Phase 1: Setup & Analysis (2–4 weeks)
1. Clone recommended base (Crispy/Chocolate Doom).
2. Build and run vanilla Doom with shareware WAD to establish baseline.
3. Perform full code audit:
   - Identify all global state → candidate Records.
   - Map every subsystem (P_*, A_*, R_*, S_*, etc.) to potential Processors.
   - Document tic execution order.
4. Set up RUNS development environment (Rust or C→WASM toolchain; use runs-standard-library).

### Phase 2: Core Refactor – Records & Processors (6–10 weeks)
1. Define root Record hierarchy:
   - `World` (contains arrays of mobjs, sectors, lines, players, etc.).
   - Use RUNS collections (VecRecord, etc.).
2. Implement Processors in order of dependency:
   - InputProcessor → PlayerIntentProcessor
   - Movement & Collision (P_Move, PIT_*)
   - AI (A_* actions)
   - Projectile & Weapon
   - Sector specials & lighting
   - Renderer (software raycaster → framebuffer)
   - Sound mixer
3. Build Network graph matching Doom's update phases.
4. Preserve fixed-tic determinism; all randomness via seeded PRNG Record.

### Phase 3: Runtime Implementation – WASM Target (4–6 weeks)
1. Create minimal RUNS runtime in Rust/JS:
   - Tic scheduler (35 Hz via requestAnimationFrame).
   - Input handling (keyboard, mouse, gamepad).
   - Framebuffer → Canvas/WebGL blit.
   - Audio via WebAudio API.
2. Compile Processors to WASM.
3. Load initial state from WAD parser (see Phase 4).
4. Achieve playable demo (E1M1).

### Phase 4: Asset Pipeline – WAD as Data Source (3–4 weeks)
1. Port or reuse existing WAD loader (e.g., from DoomGeneric or libwad).
2. Parse lumps → populate Records:
   - THINGS → mobj Records
   - LINEDEFS/SIDEDEFS/SECTORS → map geometry
   - PATCHES/TEXTURES/FLATS/SPRITES → renderer textures
   - SND/MUSIC lumps → audio buffers
3. Support hot-swapping WADs (Freedoom, custom megawads) without recompiling Processors.

### Phase 5: Validation & Polish (4 weeks)
1. Run side-by-side with Chocolate Doom:
   - Demo compatibility (record/playback).
   - TAS/replay verification.
   - Known bug reproduction (e.g., tutti-frutti, blockmap).
2. Performance profiling (WASM target ≥ 35 Hz on modern browsers).
3. Basic UI (menu, HUD via additional UI Processors).

### Phase 6: Extension Targets (Post-MVP)
- **N64 Homebrew**:
  - Use libdragon or modern-n64 toolchain.
  - Swap renderer Processor (RSP/RDP hybrid possible).
  - Create constrained WAD (reduced textures, smaller maps).
  - Logic unchanged.
- **Other Platforms**:
  - Mobile (via WASM or native runtime).
  - Embedded/consoles via same Processor compilation.

## 5. Risks & Mitigations

| Risk                              | Mitigation                                                   |
|-----------------------------------|--------------------------------------------------------------|
| Determinism loss in WASM/JS       | Use integer/fixed-point only; rigorous tic-by-tic testing.   |
| Performance (software renderer)   | Optimize column drawing; optional WebGL acceleration later.   |
| WAD IP concerns                   | Default to Freedoom assets; clear documentation.             |
| Complexity of full refactor       | Incremental: port one subsystem at a time, validate early.   |

## 6. Next Steps for Team

1. Assign lead for Phase 1 (source audit).
2. Schedule kickoff review of RUNS spec and Doom source.
3. Establish repo structure (monorepo with `/processors`, `/records`, `/runtime-wasm`, `/wad-parser`).
4. Target MVP playable build in ~4 months.

This port has enormous potential: it establishes Doom as the first fully realized "open sport" under DGS — immutable rules, interchangeable content, and permissionless runtimes across decades of hardware.

Let's build the reference implementation the genre deserves.  

— Senior Architect
