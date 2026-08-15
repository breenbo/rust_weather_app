use crossterm::event;
use ratatui::{DefaultTerminal, Frame};

pub fn run() -> std::io::Result<()> {
    ratatui::run(hello_world)?;

    Ok(())
}

fn hello_world(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;

        if event::read()?.is_key_press() {
            break;
        }
    }

    Ok(())
}

fn render(frame: &mut Frame) {
    frame.render_widget("Hello TUI!", frame.area());
}
