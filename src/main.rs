mod worm;
use worm::Worm;
mod utils;

use line_index::LineIndex;
use rand::{RngExt, rng};

use std::{
    io::{self, Write},
    time::{Duration, Instant},
};
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{
        self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen,
    },
};

const N_WORMS: usize = 2;

fn main() -> io::Result<()> {
    let mut soil: String = "###################################
###################################
###################################
###################################
###################################
###################################
###################################
###################################
###################################
###################################
###################################
"
    .to_string();
    let index = LineIndex::new(&soil);
    let mut rng = rng();

    let text_len: u32 = index.len().into();

    // create worms
    let mut worms = Vec::new();
    for _ in 0..N_WORMS {
        let worm_start = index.line_col(rng.random_range(0..text_len).into());
        let worm = Worm::new(&mut soil, &index, worm_start, 4, &mut rng);
        worms.push(worm)
    }

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let result = (|| -> io::Result<()> {
        terminal::enable_raw_mode()?;

        let mut top = 0usize;
        let mut next_step = Instant::now() + Duration::from_secs(1);

        loop {
            let (width, height) = terminal::size()?;
            let page_height = height.saturating_sub(1) as usize;
            let text = soil.to_string();
            let lines: Vec<_> = text.lines().collect();
            top = top.min(lines.len().saturating_sub(page_height));

            queue!(stdout, Clear(ClearType::All))?;
            for (row, line) in lines.iter().skip(top).take(page_height).enumerate() {
                let visible: String = line.chars().take(width as usize).collect();
                queue!(stdout, MoveTo(0, row as u16), Print(visible))?;
            }

            if height > 0 {
                let status = "Up/Down: scroll | PgUp/PgDn: page | q: quit";
                let visible: String = status.chars()
                    .take(width.saturating_sub(1) as usize)
                    .collect();
                queue!(stdout, MoveTo(0, height - 1), Print(visible))?;
            }
            stdout.flush()?;

            let timeout = next_step.saturating_duration_since(Instant::now());
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
                        match key.code {
                            KeyCode::Char('q') => break,
                            KeyCode::Char('c')
                                if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                            KeyCode::Up => top = top.saturating_sub(1),
                            KeyCode::Down => top = top.saturating_add(1),
                            KeyCode::PageUp => top = top.saturating_sub(page_height),
                            KeyCode::PageDown => top = top.saturating_add(page_height),
                            _ => {}
                        }
                    }
                }
            }

            if Instant::now() >= next_step {
                for worm in &mut worms {
                    worm.step(&mut soil, &index, &mut rng);
                }
                next_step = Instant::now() + Duration::from_secs(1);
            }
        }

        Ok(())
    })();

    // Attempt both cleanup operations even if the loop failed.
    let leave_result = execute!(stdout, LeaveAlternateScreen);
    let raw_result = terminal::disable_raw_mode();
    result.and(leave_result).and(raw_result)?;

    Ok(())
}
