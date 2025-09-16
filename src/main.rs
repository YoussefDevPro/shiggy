use ansi_to_tui::IntoText;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Alignment, Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

const FRAMES: [&str; 10] = [
    include_str!("../frames/1.trans"), // universal ansi extension file :3c
    include_str!("../frames/2.trans"),
    include_str!("../frames/3.trans"),
    include_str!("../frames/4.trans"),
    include_str!("../frames/5.trans"),
    include_str!("../frames/6.trans"),
    include_str!("../frames/7.trans"),
    include_str!("../frames/8.trans"),
    include_str!("../frames/9.trans"),
    include_str!("../frames/10.trans"),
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
    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(20);
    let mut frame_index = 0;

    loop {
        terminal.draw(|f| {
            let text = FRAMES[frame_index].into_text().unwrap();
            let frame_height = text.height() as u16;
            let term_height = f.area().height;
            let v_padding = (term_height.saturating_sub(frame_height)) / 2;

            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(v_padding),
                    Constraint::Length(frame_height),
                    Constraint::Min(0),
                ])
                .split(f.area());

            let paragraph = Paragraph::new(text)
                .block(Block::default().borders(Borders::NONE))
                .alignment(Alignment::Center);
            f.render_widget(paragraph, chunks[1]);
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
