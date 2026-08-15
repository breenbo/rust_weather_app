// use crate::ui::tui::basic::run;
use crate::ui::tui::counter_app::run;
use color_eyre::Result;

mod basic;
mod counter_app;

pub fn launch_tui() -> Result<()> {
    run()?;

    Ok(())
}
