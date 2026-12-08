English | [简体中文](README.zh-CN.md)

# trit-puzzle

[![Rust CI](https://github.com/Ri4ards2006/trit-puzzle/actions/workflows/ci.yml/badge.svg)](https://github.com/Ri4ards2006/trit-puzzle/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

Interactive `ratatui` TUI puzzle game powered by **TRICH-1 Balanced Ternary (`{-1, 0, +1}`) 9-Trit ALU** logic. Construct 9-trit operands and add them to the current register to reach each level's target decimal value within the par operation count.

> **GIF Demo:** Record locally with `vhs` once installed (`sudo pacman -S --needed vhs`).

## Overview & Balanced Ternary Model

Each register holds a 9-trit balanced ternary word (`Word9 = [i8; 9]`), where each trit takes a value in `{-1, 0, +1}` (displayed MSB-first as `-`, `0`, `+`):

- **Representable range:** `-(3^9 - 1)/2` to `+(3^9 - 1)/2`, i.e. **`-9841` to `+9841`**
- **Addition semantics:** 9-trit ripple-carry addition via `trit_full_add` (carry out of `3^8` wraps modulo `3^9 = 19683`)
- **Project layout:**
  - [src/lib.rs](src/lib.rs) — Balanced ternary 9-trit ALU core (`trit_full_add`, `int_to_9trit`, `trits_to_int`, `add_9trit`, `format_trits`, `default_levels`) and unit tests
  - [src/main.rs](src/main.rs) — Interactive `ratatui` + `crossterm` terminal UI and game state loop

## Prerequisites

- Rust toolchain **1.80+** (`rust-version = "1.80"` in [Cargo.toml](Cargo.toml))
- An interactive terminal supporting raw mode and alternate screen (Linux, macOS, or Windows Terminal)

## Build, Run & Test

```bash
# Run unit tests
cargo test

# Run formatting and lint checks
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# Build and launch the TUI in release mode
cargo run --release
```

## Controls

| Key | Action |
| :--- | :--- |
| `←` / `→` | Move cursor left (`3^0` → `3^8`) or right (`3^8` → `3^0`) |
| `↑` / `↓` | Cycle the selected operand trit (`-` / `0` / `+`) |
| `Enter` | Execute 9-trit `ADD` (`Current = Current + Operand`), clear operand, increment `Ops` |
| `r` | Reset current level to its starting value and `Ops = 0` |
| `n` | Advance to the next level once the current level is solved |
| `q` / `Ctrl+C` | Quit and restore terminal state |

## Built-in Levels

| Level | Start | Target | Par Ops |
| :---: | :---: | :---: | :---: |
| 1 | `0` | `13` | `3` |
| 2 | `10` | `-17` | `4` |
| 3 | `-42` | `121` | `5` |
| 4 | `81` | `-200` | `6` |
