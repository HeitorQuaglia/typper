use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, selected: usize) {
    let area = frame.area();

    let card_width = area.width.min(42);
    let card_height = area.height.min(11);
    let card_x = area.x + (area.width.saturating_sub(card_width)) / 2;
    let card_y = area.y + (area.height.saturating_sub(card_height)) / 2;
    let card_area = ratatui::layout::Rect::new(card_x, card_y, card_width, card_height);

    let card = Block::default()
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded)
        .style(Style::default().bg(Color::White).fg(Color::Black));
    frame.render_widget(card, card_area);

    let inner_area = card_area.inner(ratatui::layout::Margin { vertical: 1, horizontal: 2 });
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(3),
        ])
        .split(inner_area);

    let title = Paragraph::new("Typper")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Black).add_modifier(Modifier::BOLD));
    frame.render_widget(title, layout[0]);

    let signin_style = if selected == 0 {
        Style::default()
            .fg(Color::White)
            .bg(Color::Black)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Black)
    };

    let signup_style = if selected == 1 {
        Style::default()
            .fg(Color::White)
            .bg(Color::Black)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Black)
    };

    let signin = Paragraph::new("Sign In")
        .alignment(Alignment::Center)
        .style(signin_style);

    let signup = Paragraph::new("Sign Up")
        .alignment(Alignment::Center)
        .style(signup_style);

    let signin_block = Block::default()
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded);
    let signup_block = Block::default()
        .borders(Borders::ALL)
        .border_type(ratatui::widgets::BorderType::Rounded);

    frame.render_widget(signin_block, layout[2]);
    frame.render_widget(signin, layout[2]);
    frame.render_widget(signup_block, layout[4]);
    frame.render_widget(signup, layout[4]);
}
