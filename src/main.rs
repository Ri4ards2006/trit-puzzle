use std::io;

use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Terminal;

use trit_puzzle::{add_9trit, default_levels, format_trits, int_to_9trit, trits_to_int, Word9};

fn main() -> io::Result<()> {
    let levels = default_levels();
    let mut lvl_idx = 0usize;
    let mut current: Word9 = int_to_9trit(levels[0].start);
    let mut operand: Word9 = [0; 9];
    let mut cursor: usize = 0; // 0 = LSB (3^0), 8 = MSB (3^8)
    let mut ops: usize = 0;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    stdout.execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;

    loop {
        let lvl = &levels[lvl_idx];
        let cur_val = trits_to_int(&current);
        let op_val = trits_to_int(&operand);
        let solved = cur_val == lvl.target;

        terminal.draw(|f| {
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
                levels.len(),
                lvl.target,
                format_trits(&int_to_9trit(lvl.target)),
                ops,
                lvl.par_ops
            );
            f.render_widget(
                Paragraph::new(title)
                    .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
                    .block(Block::default().borders(Borders::ALL).title("Base-3 9-Trit ALU")),
                chunks[0],
            );

            let status = if solved {
                "SOLVED! Press [n] for next level."
            } else {
                "Edit operand trits with [←/→] & [↑/↓], press [Enter] to ADD."
            };
            let body = format!(
                "  Current : {:>6}   [{}]\n  Operand : {:>6}   [{}]   (cursor: 3^{})\n  Status  : {}",
                cur_val,
                format_trits(&current),
                op_val,
                format_trits(&operand),
                cursor,
                status
            );
            f.render_widget(
                Paragraph::new(body).block(Block::default().borders(Borders::ALL).title("Registers")),
                chunks[1],
            );

            f.render_widget(
                Paragraph::new("[←/→] Move Trit | [↑/↓] Cycle -/0/+ | [Enter] ADD | [r] Reset | [n] Next | [q] Quit")
                    .block(Block::default().borders(Borders::ALL)),
                chunks[2],
            );
        })?;

        if let Event::Key(k) = event::read()? {
            match k.code {
                KeyCode::Char('q') => break,
                KeyCode::Left if cursor < 8 => cursor += 1,
                KeyCode::Right if cursor > 0 => cursor -= 1,
                KeyCode::Up => {
                    operand[cursor] = match operand[cursor] {
                        -1 => 0,
                        0 => 1,
                        _ => -1,
                    };
                }
                KeyCode::Down => {
                    operand[cursor] = match operand[cursor] {
                        1 => 0,
                        0 => -1,
                        _ => 1,
                    };
                }
                KeyCode::Enter => {
                    current = add_9trit(&current, &operand);
                    operand = [0; 9];
                    ops += 1;
                }
                KeyCode::Char('r') => {
                    current = int_to_9trit(lvl.start);
                    operand = [0; 9];
                    ops = 0;
                }
                KeyCode::Char('n') if solved && lvl_idx + 1 < levels.len() => {
                    lvl_idx += 1;
                    current = int_to_9trit(levels[lvl_idx].start);
                    operand = [0; 9];
                    ops = 0;
                }
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    Ok(())
}
