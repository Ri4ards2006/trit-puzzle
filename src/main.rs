use std::io::{self, Stdout};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Terminal;

use trit_puzzle::{
    add_9trit, default_levels, format_trits, int_to_9trit, trits_to_int, Level, Word9,
};

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(err) = stdout.execute(EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(err);
        }
        match Terminal::new(CrosstermBackend::new(stdout)) {
            Ok(terminal) => Ok(Self { terminal }),
            Err(err) => {
                let mut stdout = io::stdout();
                let _ = stdout.execute(LeaveAlternateScreen);
                let _ = disable_raw_mode();
                Err(err)
            }
        }
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = self.terminal.backend_mut().execute(LeaveAlternateScreen);
    }
}

struct GameState {
    levels: Vec<Level>,
    lvl_idx: usize,
    current: Word9,
    operand: Word9,
    cursor: usize, // 0 = LSB (3^0), 8 = MSB (3^8)
    ops: usize,
}

impl GameState {
    fn new(levels: Vec<Level>) -> Self {
        assert!(!levels.is_empty(), "levels must not be empty");
        let start = int_to_9trit(levels[0].start);
        Self {
            levels,
            lvl_idx: 0,
            current: start,
            operand: [0; 9],
            cursor: 0,
            ops: 0,
        }
    }

    fn current_level(&self) -> &Level {
        &self.levels[self.lvl_idx]
    }

    fn is_solved(&self) -> bool {
        trits_to_int(&self.current) == self.current_level().target
    }

    fn is_final_level(&self) -> bool {
        self.lvl_idx + 1 >= self.levels.len()
    }

    fn status_message(&self) -> &'static str {
        if self.is_solved() {
            if self.is_final_level() {
                "ALL LEVELS SOLVED! Press [r] to replay or [q] to quit."
            } else {
                "SOLVED! Press [n] for next level."
            }
        } else {
            "Edit operand trits with [←/→] & [↑/↓], press [Enter] to ADD."
        }
    }

    /// Applies a key press and returns `true` when the game should exit.
    fn handle_key(&mut self, code: KeyCode, modifiers: KeyModifiers) -> bool {
        match code {
            KeyCode::Char('q') => return true,
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => return true,
            KeyCode::Left if self.cursor < 8 => self.cursor += 1,
            KeyCode::Right if self.cursor > 0 => self.cursor -= 1,
            KeyCode::Up => {
                self.operand[self.cursor] = match self.operand[self.cursor] {
                    -1 => 0,
                    0 => 1,
                    _ => -1,
                };
            }
            KeyCode::Down => {
                self.operand[self.cursor] = match self.operand[self.cursor] {
                    1 => 0,
                    0 => -1,
                    _ => 1,
                };
            }
            KeyCode::Enter => {
                self.current = add_9trit(&self.current, &self.operand);
                self.operand = [0; 9];
                self.ops += 1;
            }
            KeyCode::Char('r') => {
                self.current = int_to_9trit(self.current_level().start);
                self.operand = [0; 9];
                self.cursor = 0;
                self.ops = 0;
            }
            KeyCode::Char('n') if self.is_solved() && !self.is_final_level() => {
                self.lvl_idx += 1;
                self.current = int_to_9trit(self.current_level().start);
                self.operand = [0; 9];
                self.cursor = 0;
                self.ops = 0;
            }
            _ => {}
        }
        false
    }
}

fn main() -> io::Result<()> {
    let mut game = GameState::new(default_levels());
    let mut guard = TerminalGuard::enter()?;

    loop {
        let lvl = game.current_level();
        let cur_val = trits_to_int(&game.current);
        let op_val = trits_to_int(&game.operand);
        let status = game.status_message();

        guard.terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Length(7),
                    Constraint::Length(3),
                ])
                .split(f.area());

            let title = format!(
                "TRIT-PUZZLE | Level {}/{} | Target: {} ({}) | Ops: {} (Par {})",
                lvl.id,
                game.levels.len(),
                lvl.target,
                format_trits(&int_to_9trit(lvl.target)),
                game.ops,
                lvl.par_ops
            );
            f.render_widget(
                Paragraph::new(title)
                    .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .title("Base-3 9-Trit ALU"),
                    ),
                chunks[0],
            );

            let body = format!(
                "  Current : {:>6}   [{}]\n  Operand : {:>6}   [{}]   (cursor: 3^{})\n  Status  : {}",
                cur_val,
                format_trits(&game.current),
                op_val,
                format_trits(&game.operand),
                game.cursor,
                status
            );
            f.render_widget(
                Paragraph::new(body)
                    .block(Block::default().borders(Borders::ALL).title("Registers")),
                chunks[1],
            );

            f.render_widget(
                Paragraph::new(
                    "[←/→] Move Trit | [↑/↓] Cycle -/0/+ | [Enter] ADD | [r] Reset | [n] Next | [q/Ctrl+C] Quit",
                )
                .block(Block::default().borders(Borders::ALL)),
                chunks[2],
            );
        })?;

        if let Event::Key(k) = event::read()? {
            if k.kind != KeyEventKind::Press {
                continue;
            }
            if game.handle_key(k.code, k.modifiers) {
                break;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ctrl_c_and_q_exit_cleanly() {
        let mut game = GameState::new(default_levels());
        assert!(!game.handle_key(KeyCode::Char('c'), KeyModifiers::NONE));
        assert!(game.handle_key(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(game.handle_key(KeyCode::Char('q'), KeyModifiers::NONE));
    }

    #[test]
    fn cursor_respects_9trit_bounds_and_cycles_trits() {
        let mut game = GameState::new(default_levels());
        game.handle_key(KeyCode::Right, KeyModifiers::NONE);
        assert_eq!(game.cursor, 0);

        for _ in 0..12 {
            game.handle_key(KeyCode::Left, KeyModifiers::NONE);
        }
        assert_eq!(game.cursor, 8);

        game.handle_key(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(game.operand[8], 1);
        game.handle_key(KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(game.operand[8], -1);
        game.handle_key(KeyCode::Down, KeyModifiers::NONE);
        assert_eq!(game.operand[8], 1);
    }

    #[test]
    fn solve_advance_and_final_level_status_message() {
        let levels = vec![
            Level {
                id: 1,
                start: 0,
                target: 1,
                par_ops: 1,
            },
            Level {
                id: 2,
                start: 0,
                target: -1,
                par_ops: 1,
            },
        ];
        let mut game = GameState::new(levels);

        // Cannot advance before solving.
        game.handle_key(KeyCode::Char('n'), KeyModifiers::NONE);
        assert_eq!(game.lvl_idx, 0);

        // Solve level 1: set 3^0 to +1 and press Enter.
        game.handle_key(KeyCode::Up, KeyModifiers::NONE);
        game.handle_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(game.is_solved());
        assert_eq!(game.ops, 1);
        assert!(game.status_message().contains("next level"));

        // Advance to level 2.
        game.handle_key(KeyCode::Char('n'), KeyModifiers::NONE);
        assert_eq!(game.lvl_idx, 1);
        assert_eq!(game.ops, 0);
        assert_eq!(game.cursor, 0);

        // Solve final level: set 3^0 to -1 and press Enter.
        game.handle_key(KeyCode::Down, KeyModifiers::NONE);
        game.handle_key(KeyCode::Enter, KeyModifiers::NONE);
        assert!(game.is_solved());
        assert!(game.is_final_level());
        assert!(game.status_message().contains("ALL LEVELS SOLVED"));

        // Reset restores level start and ops.
        game.handle_key(KeyCode::Char('r'), KeyModifiers::NONE);
        assert_eq!(trits_to_int(&game.current), 0);
        assert_eq!(game.ops, 0);
    }
}
