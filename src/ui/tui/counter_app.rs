use color_eyre::Result;

use crate::ui::tui::counter_app::app::App;

mod app;
mod display;
mod events;

pub fn run() -> Result<()> {
    color_eyre::install()?; // for error management: display error to user
    let mut terminal = ratatui::init();
    let app_result = App::default().run(&mut terminal);
    ratatui::restore();

    app_result
}
