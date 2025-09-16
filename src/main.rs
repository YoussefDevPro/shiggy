use ansi_to_tui::IntoText;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

const FRAMES: [&str; 10] = [
    include_str!("../frames/1_optimized.trans"), // universal ansi extension file :3c
    include_str!("../frames/2_optimized.trans"),
    include_str!("../frames/3_optimized.trans"),
    include_str!("../frames/4_optimized.trans"),
    include_str!("../frames/5_optimized.trans"),
    include_str!("../frames/6_optimized.trans"),
    include_str!("../frames/7_optimized.trans"),
    include_str!("../frames/8_optimized.trans"),
    include_str!("../frames/9_optimized.trans"),
    include_str!("../frames/10_optimized.trans"),
];

fn main() -> Result<(), Box<dyn Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let res = run_app(&mut terminal);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{err:?}");
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>) -> io::Result<()> {
    let mut max_width = 0;
    let mut max_height = 0;

    for frame_str in FRAMES.iter() {
        let text = frame_str.into_text().unwrap();
        max_width = max_width.max(text.width());
        max_height = max_height.max(text.height());
    }

    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(25);
    let mut frame_index = 0;

    loop {
        terminal.draw(|f| {
            let text = FRAMES[frame_index].into_text().unwrap();

            let term_height = f.area().height;
            let v_padding = (term_height.saturating_sub(max_height as u16)) / 2;
            let v_chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(v_padding),
                    Constraint::Length(max_height as u16),
                    Constraint::Min(0),
                ])
                .split(f.area());

            // Horizontal centering
            let term_width = f.area().width;
            let h_padding = (term_width.saturating_sub(max_width as u16)) / 2;
            let h_chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([
                    Constraint::Length(h_padding),
                    Constraint::Length(max_width as u16),
                    Constraint::Min(0),
                ])
                .split(v_chunks[1]);

            let paragraph = Paragraph::new(text).block(Block::default().borders(Borders::NONE));
            f.render_widget(paragraph, h_chunks[1]);
        })?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    return Ok(());
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();
            frame_index = (frame_index + 1) % FRAMES.len();
        }
    }
}
