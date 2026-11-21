use std::io::Write;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Color, ResetColor, SetForegroundColor};
use crossterm::terminal::{self, ClearType};
use crossterm::{cursor, queue};

use crate::error::{Error, Result};
use crate::menu::{self, Key, Line, Menu, Step, ToolChoice};

/// Raw mode for as long as this lives; dropping it restores the terminal on every exit path.
pub(super) struct RawMode;

impl RawMode {
    fn enable() -> Result<Self> {
        terminal::enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let mut err = std::io::stderr();
        if let Err(error) = queue!(err, cursor::Show)
            .and_then(|()| err.flush())
            .and_then(|()| terminal::disable_raw_mode())
        {
            tracing::warn!(error = %error, "could not restore the terminal");
        }
    }
}

/// Run the menu on stderr until the user saves (`Some`) or quits (`None`).
pub(super) fn choose(start: Menu, title: &str, colorize: bool) -> Result<Option<Vec<ToolChoice>>> {
    let mut err = std::io::stderr();
    let _raw = RawMode::enable()?;
    queue!(err, cursor::Hide)?;

    let mut current = start;
    let mut drawn = 0;
    loop {
        drawn = draw(&mut err, title, &menu::render(&current), drawn, colorize)?;

        let key = match read_key() {
            Ok(key) => key,
            Err(error) => {
                erase(&mut err, drawn)?;
                return Err(error);
            }
        };

        match menu::press(current, key) {
            Step::Open(next) => current = next,
            Step::Save(chosen) => {
                erase(&mut err, drawn)?;
                return Ok(Some(chosen));
            }
            Step::Quit => {
                erase(&mut err, drawn)?;
                return Ok(None);
            }
        }
    }
}

/// Block until a key the menu understands is pressed; raw mode delivers Ctrl+C as a key.
pub(super) fn read_key() -> Result<Key> {
    loop {
        // Windows reports releases as well as presses; only presses count.
        let Event::Key(KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            ..
        }) = event::read()?
        else {
            continue;
        };

        let key = match code {
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => {
                return Err(Error::Interrupted);
            }
            KeyCode::Up | KeyCode::Char('k') => Key::Up,
            KeyCode::Down | KeyCode::Char('j') => Key::Down,
            KeyCode::Enter | KeyCode::Right => Key::Enter,
            KeyCode::Esc | KeyCode::Left | KeyCode::Backspace => Key::Back,
            KeyCode::Char('s') => Key::Save,
            KeyCode::Char('q') => Key::Quit,
            _ => continue,
        };
        return Ok(key);
    }
}

/// Redraw the menu over the `previous` lines drawn last time; returns the new line count.
pub(super) fn draw(
    out: &mut impl Write,
    title: &str,
    lines: &[Line],
    previous: usize,
    colorize: bool,
) -> Result<usize> {
    erase(out, previous)?;

    write!(out, "{title}\r\n")?;
    for line in lines {
        let color = if line.selected {
            Some(Color::Cyan)
        } else if line.dimmed {
            Some(Color::DarkGrey)
        } else {
            None
        };
        match color.filter(|_| colorize) {
            Some(color) => {
                queue!(out, SetForegroundColor(color))?;
                write!(out, "{}", line.text)?;
                queue!(out, ResetColor)?;
            }
            None => write!(out, "{}", line.text)?,
        }
        // Raw mode does not turn `\n` into a carriage return as well.
        write!(out, "\r\n")?;
    }
    out.flush()?;

    Ok(lines.len() + 1)
}

/// Remove the `lines` most recently drawn, leaving the cursor where they began.
pub(super) fn erase(out: &mut impl Write, lines: usize) -> Result<()> {
    if lines > 0 {
        let up = u16::try_from(lines).unwrap_or(u16::MAX);
        queue!(out, cursor::MoveUp(up))?;
    }
    queue!(
        out,
        cursor::MoveToColumn(0),
        terminal::Clear(ClearType::FromCursorDown)
    )?;
    out.flush()?;
    Ok(())
}
