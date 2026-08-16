use color_eyre::eyre::{Context, Result};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};

use crate::ui::tui::counter_app::App;

pub fn handle_event(app: &mut App) -> Result<()> {
    match event::read()? {
        Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
            handle_key_event(app, key_event)
                .wrap_err_with(|| format!("handling key event failed:\n{key_event:#?}"))
        }
        _ => Ok(()),
    }
}

fn handle_key_event(app: &mut App, key_event: KeyEvent) -> Result<()> {
    match key_event.code {
        KeyCode::Char('q') => app.exit(),
        KeyCode::Left => app.decrement_counter()?,
        KeyCode::Right => app.increment_counter()?,
        _ => {}
    }

    Ok(())
}
