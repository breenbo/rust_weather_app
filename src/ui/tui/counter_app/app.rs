use color_eyre::Result;
use ratatui::{DefaultTerminal, Frame, buffer::Buffer, layout::Rect, widgets::Widget};

use crate::ui::tui::counter_app::{display, events::handle_event};

// struct to contain app data
#[derive(Default)]
pub struct App {
    pub counter: u8,
    exit: bool,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            handle_event(self)?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area()); // render from Widget impl
    }

    pub fn exit(&mut self) {
        self.exit = true;
    }
    pub fn decrement_counter(&mut self) -> Result<()> {
        self.counter -= 1;

        Ok(())
    }
    pub fn increment_counter(&mut self) -> Result<()> {
        self.counter += 1;

        Ok(())
    }
}

impl Widget for &App {
    // to the &App because no mutation at all
    fn render(self, area: Rect, buf: &mut Buffer) {
        display::display(self, area, buf);
    }
}
