// src/ui.rs
use anyhow::Result;
use crate::aggregator::Snapshot;
use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use std::io;
use std::time::{Duration, Instant};
use tui::backend::CrosstermBackend;
use tui::layout::{Constraint, Direction, Layout};
use tui::style::{Color, Modifier, Style};
use tui::widgets::{Block, Borders, Cell, Row, Table};
use tui::Terminal;

pub fn render_live<F>(interval: Duration, mut collect: F) -> Result<()>
where
    F: FnMut() -> Snapshot,
{
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    crossterm::execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut next_tick = Instant::now();

    loop {
        if Instant::now() >= next_tick {
            let snapshot = collect();
            terminal.draw(|f| {
                let size = f.size();
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .margin(1)
                    .constraints(
                        [
                            Constraint::Length(3),
                            Constraint::Length(9),
                            Constraint::Min(0),
                        ]
                        .as_ref(),
                    )
                    .split(size);

                let header = Block::default()
                    .title("rymon – AMD Ryzen AI Monitoring (q to quit)")
                    .borders(Borders::ALL);
                f.render_widget(header, chunks[0]);

                let mut rows = Vec::new();
                if let Some(cpu) = &snapshot.cpu {
                    rows.push(Row::new(vec![
                        Cell::from("CPU Overall"),
                        Cell::from(format!("{:.1}%", cpu.overall)),
                    ]));
                    rows.push(Row::new(vec![
                        Cell::from("CPU Memory"),
                        Cell::from(format!("{:.1}%", cpu.memory_percent)),
                    ]));
                }
                if let Some(igpu) = &snapshot.igpu {
                    rows.push(Row::new(vec![
                        Cell::from("iGPU Util"),
                        Cell::from(format!("{}%", igpu.utilization)),
                    ]));
                    rows.push(Row::new(vec![
                        Cell::from("iGPU VRAM"),
                        Cell::from(format!(
                            "{}/{} MB",
                            igpu.vram_used / 1024 / 1024,
                            igpu.vram_total / 1024 / 1024
                        )),
                    ]));
                }
                if let Some(npu) = &snapshot.npu {
                    rows.push(Row::new(vec![
                        Cell::from("NPU Power Mode"),
                        Cell::from(npu.power_mode.clone().unwrap_or_else(|| "N/A".to_string())),
                    ]));
                    rows.push(Row::new(vec![
                        Cell::from("NPU Columns"),
                        Cell::from(
                            npu.total_columns
                                .map(|v| v.to_string())
                                .unwrap_or_else(|| "N/A".to_string()),
                        ),
                    ]));
                }

                let metrics = Table::new(rows)
                    .header(
                        Row::new(vec![Cell::from("Metric"), Cell::from("Value")]).style(
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        ),
                    )
                    .block(Block::default().borders(Borders::ALL).title("Metrics"))
                    .widths(&[Constraint::Percentage(50), Constraint::Percentage(50)])
                    .column_spacing(2);
                f.render_widget(metrics, chunks[1]);

                let mut proc_rows = Vec::new();
                if let Some(pm) = &snapshot.process_map {
                    for p in pm.processes.iter().take(10) {
                        proc_rows.push(Row::new(vec![
                            Cell::from(p.pid.to_string()),
                            Cell::from(p.command.clone()),
                            Cell::from(if p.uses_igpu { "Y" } else { "" }),
                            Cell::from(if p.uses_npu { "Y" } else { "" }),
                        ]));
                    }
                }

                let procs = Table::new(proc_rows)
                    .header(
                        Row::new(vec![
                            Cell::from("PID"),
                            Cell::from("Command"),
                            Cell::from("iGPU"),
                            Cell::from("NPU"),
                        ])
                        .style(
                            Style::default()
                                .fg(Color::Yellow)
                                .add_modifier(Modifier::BOLD),
                        ),
                    )
                    .block(Block::default().borders(Borders::ALL).title("Processes (FD holders)"))
                    .widths(&[
                        Constraint::Length(8),
                        Constraint::Percentage(70),
                        Constraint::Length(6),
                        Constraint::Length(6),
                    ])
                    .column_spacing(1);
                f.render_widget(procs, chunks[2]);
            })?;

            next_tick = Instant::now() + interval;
        }

        let timeout = next_tick.saturating_duration_since(Instant::now()).min(Duration::from_millis(200));
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                    break;
                }
            }
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    crossterm::execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

/// Render a simple live UI showing the collected metrics.
/// If the user requested JSON output, the caller will handle that separately.
#[allow(dead_code)]
pub fn render(snapshot: &Snapshot) -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    crossterm::execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Main loop – render once and wait for 'q' to quit
    loop {
        terminal.draw(|f| {
            let size = f.size();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints([
                    Constraint::Length(3), // header
                    Constraint::Min(0),    // table
                ].as_ref())
                .split(size);

            // Header block
            let header = Block::default()
                .title("rymon – AMD Ryzen AI Monitoring")
                .borders(Borders::ALL);
            f.render_widget(header, chunks[0]);

            // Build rows for the table
            let mut rows = Vec::new();
            if let Some(cpu) = &snapshot.cpu {
                rows.push(Row::new(vec![
                    Cell::from("CPU Overall"),
                    Cell::from(format!("{:.1}%", cpu.overall)),
                ]));
                rows.push(Row::new(vec![
                    Cell::from("CPU Memory"),
                    Cell::from(format!("{:.1}%", cpu.memory_percent)),
                ]));
            }
            if let Some(igpu) = &snapshot.igpu {
                rows.push(Row::new(vec![
                    Cell::from("iGPU Util"),
                    Cell::from(format!("{}%", igpu.utilization)),
                ]));
                rows.push(Row::new(vec![
                    Cell::from("VRAM Used"),
                    Cell::from(format!("{}/{} MB", igpu.vram_used / 1024 / 1024, igpu.vram_total / 1024 / 1024)),
                ]));
            }
            if let Some(npu) = &snapshot.npu {
                // Show a simple count of top‑level keys in telemetry JSON
                let count = npu.telemetry.as_object().map(|o| o.len()).unwrap_or(0);
                rows.push(Row::new(vec![
                    Cell::from("NPU Telemetry Keys"),
                    Cell::from(count.to_string()),
                ]));
            }

            let table = Table::new(rows)
                .header(Row::new(vec![Cell::from("Metric"), Cell::from("Value")]).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)))
                .block(Block::default().borders(Borders::ALL).title("Metrics"))
                .widths(&[Constraint::Percentage(50), Constraint::Percentage(50)])
                .column_spacing(2);
            f.render_widget(table, chunks[1]);
        })?;

        // Simple input handling – quit on 'q' or Ctrl‑C
        if event::poll(std::time::Duration::from_millis(200))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                    break;
                }
            }
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    crossterm::execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}
