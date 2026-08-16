use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

use crate::ui::tui::counter_app::app::App;

pub fn display(app: &App, area: Rect, buf: &mut Buffer) {
    let title = Line::from("Counter App".bold());
    let instruction = Line::from(vec![
        " Decrement ".into(),
        "<left>".blue().bold(),
        " Increment ".into(),
        "<right>".blue().bold(),
        " Quit ".into(),
        "<Q>".blue().bold(),
    ]);

    let block = Block::bordered()
        .title(title.centered())
        .title_bottom(instruction.centered())
        .border_set(border::THICK);

    let counter_text = Text::from(vec![Line::from(vec![
        "Value ".into(),
        app.counter.to_string().yellow(),
    ])]);

    Paragraph::new(counter_text)
        .centered()
        .block(block)
        .render(area, buf);
}
