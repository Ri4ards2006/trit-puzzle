[English](README.md) | 简体中文

# trit-puzzle

[![Rust CI](https://github.com/Ri4ards2006/trit-puzzle/actions/workflows/ci.yml/badge.svg)](https://github.com/Ri4ards2006/trit-puzzle/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)

基于 **TRICH-1 平衡三进制（Balanced Ternary，`{-1, 0, +1}`）9-Trit ALU** 逻辑构建的交互式 `ratatui` 终端（TUI）益智游戏。玩家需要手动构造 9-trit 操作数并执行三进制加法，以尽可能少的操作步数将当前寄存器值调整至关卡目标十进制值。

> **GIF 演示：** 安装 `vhs` 后可在本地录制终端演示（例如在 Arch Linux 上执行 `sudo pacman -S --needed vhs`）。

## 架构设计与编码模型

每个寄存器保存一个 9-trit 平衡三进制字（`Word9 = [i8; 9]`），每个 trit 取值为 `{-1, 0, +1}`，界面按高位优先（MSB-first）分别渲染为 `-`、`0`、`+`：

- **数值表示范围：** `-(3^9 - 1)/2` 至 `+(3^9 - 1)/2`，即 **`-9841` 到 `+9841`**
- **加法语义：** 通过 `trit_full_add` 实现 9 位行波进位加法（第 `3^8` 位产生的溢出进位按模 `3^9 = 19683` 丢弃）
- **代码结构：**
  - [src/lib.rs](src/lib.rs) — 9-trit 平衡三进制 ALU 核心模块（`trit_full_add`、`int_to_9trit`、`trits_to_int`、`add_9trit`、`format_trits`、`default_levels`）及单元测试
  - [src/main.rs](src/main.rs) — 基于 `ratatui` 与 `crossterm` 的交互式 TUI 渲染与状态循环

## 依赖环境

- Rust 工具链 **1.80 及以上**（参见 [Cargo.toml](Cargo.toml) 中的 `rust-version = "1.80"`）
- 支持原始模式（raw mode）与备用屏幕（alternate screen）的交互式终端（Linux、macOS 或 Windows Terminal）

> **国内开发者提示：** 如果拉取 `crates.io` 依赖较慢，可在 `~/.cargo/config.toml` 中配置国内 sparse 镜像源（例如字节跳动 `rsproxy.cn` 或中科大 USTC 镜像），或在完成首次依赖缓存后使用 `cargo build --offline` / `cargo test --offline` 进行离线构建。

## 快速开始

```bash
# 运行单元测试
cargo test

# 运行代码格式与静态检查
cargo fmt --check
cargo clippy --all-targets -- -D warnings

# 以 release 模式编译并启动游戏
cargo run --release
```

## 操作说明

| 按键 | 功能 |
| :--- | :--- |
| `←` / `→` | 左移或右移操作数光标（在低位 `3^0` 与高位 `3^8` 之间切换） |
| `↑` / `↓` | 循环切换当前光标位置的 trit 值（`-` / `0` / `+`） |
| `Enter` | 执行 9-trit `ADD` 运算（`Current = Current + Operand`），清零操作数并累加步数 `Ops` |
| `r` | 重置当前关卡至初始值，并将 `Ops` 归零 |
| `n` | 当前关卡求解完成后，进入下一关 |
| `q` / `Ctrl+C` | 退出游戏并自动恢复终端状态 |

## 内置关卡

| 关卡 | 初始值（Start） | 目标值（Target） | 标准步数（Par Ops） |
| :---: | :---: | :---: | :---: |
| 1 | `0` | `13` | `3` |
| 2 | `10` | `-17` | `4` |
| 3 | `-42` | `121` | `5` |
| 4 | `81` | `-200` | `6` |

## 常见问题排查

- **非交互式终端报错退出：** 在管道、CI 容器或非 TTY 环境下启动 `trit-puzzle` 时，`enable_raw_mode()` 会返回 I/O 错误，这是预期行为；请在真实终端会话中运行。
- **终端异常退出后显示错乱：** 程序通过 RAII 守卫在正常退出、错误返回及 panic 展开时自动恢复终端状态；如遇 `SIGKILL` 强制终止，可在终端执行 `reset` 恢复。
