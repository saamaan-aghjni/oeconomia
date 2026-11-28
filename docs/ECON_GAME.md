# Economy Audiogame: Project Overview

## Goal

A real-time, **audio-first** game in which the player leads a fictional country. The game simulates economic concepts and explains them as they appear in play, so the player learns micro- and macroeconomics by managing a country.

### Gameplay

- Manage the national economy: set economic factors and make trade decisions.
- Trade with neighboring countries or states.
- Optional war element.
- Optional infoboxes that explain economic definitions, with in-game examples drawn from the current situation.
- The simulation runs in real time, driven by a fixed tick.

### Learning approach

- The author is learning economics from scratch alongside building the game, using OpenStax *Principles of Economics* (and its microeconomics book).
- Learning is incremental: concepts are added to the game as they are understood, not by reading the books cover to cover.

## Requirements

| Area | Requirement |
|---|---|
| Language | Rust |
| Platforms | Windows, Linux, Android |
| Accessibility | Must work with NVDA/JAWS (Windows), Orca (Linux) and TalkBack (Android) |
| Timing | Real time, deterministic fixed-timestep ticks |
| Architecture | Modular, with separable frontends (text/console and GUI) |

## Architecture

The game is split into a headless core and thin frontends. The core has no I/O.

```
workspace/
  core/           # simulation: ECS, fixed-timestep tick, no I/O
  audio/          # sound engine behind a trait
  speech/         # speech trait + per-platform backends
  frontend-cli/   # first frontend: plain line-based text in/out
  frontend-sdl/   # desktop + Android: input, window, menus
```

### Core contract

```rust
fn tick(&mut self, input: &[InputEvent]) -> Vec<OutputEvent>;
```

- `InputEvent`: player commands (keys, touch, gamepad) translated by a frontend.
- `OutputEvent`: for example `Speak(text)`, `PlaySound { id, position }`, `StateChanged`.
- The core is deterministic, so sessions can be recorded and replayed for testing.
- Game logic runs on its own tick. Audio callbacks never drive the simulation. Events reach the audio thread through a lock-free channel.

### Why not a full TUI first

- Full-screen TUIs (for example ratatui) often work badly with screen readers because redrawn screens produce noisy or missing output.
- There is no TUI on Android, so it would not validate the hardest platform.
- The first frontend is therefore a plain line-based console (stdin/stdout, text plus speech). It is accessible, easy to test and exercises the game loop immediately.

## Tech stack

| Purpose | Choice | Notes |
|---|---|---|
| Game loop | Custom fixed timestep | Accumulator pattern, for example 30 or 60 Hz |
| ECS (inside core) | `hecs` or `bevy_ecs` (standalone) | Works headless |
| Audio | `kira` | Game-oriented, clock-based timing, spatial sound. Alternatives: `rodio`, `cpal` (low level) |
| 3D/HRTF audio (optional) | `audionimbus` (Steam Audio) or an OpenAL binding | Adds build complexity, especially on Android |
| Speech (cross-platform) | `tts` crate | Uses the system TTS engine, not the user's screen reader voice |
| Speech (Windows, direct) | Tolk / NVDA controller client bindings | Sends text to NVDA/JAWS. Check binding maintenance |
| Speech (Android) | JNI to the accessibility API | For TalkBack announcements |
| Windowing/input | SDL (`sdl2` or `sdl3` crate) | Mature on Android, easy JNI access. No accessibility tree |
| Alternative base | `winit` + `android-activity` + `accesskit` | Pure Rust, AccessKit menus on desktop. More Android work |
| Gamepad | `gilrs` (with winit) or SDL's own | |
| Thread communication | `crossbeam` or `rtrb` | Lock-free event channels |

### Decision still open: SDL vs. winit

- **SDL**: pragmatic for an audiogame, with a proven Android path. No accessibility tree, so menus would rely on speech output.
- **winit + AccessKit**: real screen-reader-navigable menus on Windows and Linux. The AccessKit README lists Android as a planned adapter, so verify its current state first.
- Keep either choice behind a thin platform layer so it can be swapped.

## Plan

1. Prototype the headless core with the fixed-timestep loop and a minimal economy model.
2. Add the line-based CLI frontend with speech output, and test with NVDA and Orca early.
3. Add the audio layer (`kira`) behind a trait.
4. Put speech behind a trait with a TTS backend and per-platform direct backends.
5. Prototype Android early, since it is the riskiest platform. TalkBack touch exploration intercepts gestures and some JNI work is likely.
6. Add the SDL (or winit) frontend, then the infoboxes and optional war mechanics.

## Notes

- Library versions and platform support change. Check each crate's docs.rs page and recent commits before committing to it.
