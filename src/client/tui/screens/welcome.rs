use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, selected: usize) {
    let area = frame.area();

    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(20),
            Constraint::Percentage(20),
            Constraint::Percentage(30),
        ])
        .split(area);

    let title = Paragraph::new("Typper")
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_type(ratatui::widgets::BorderType::Rounded));

    frame.render_widget(title, main_layout[1]);

    let button_area = main_layout[2];
    let button_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(button_area);

    let signin_style = if selected == 0 {
        Style::default()
            .fg(Color::Black)
            .bg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };

    let signup_style = if selected == 1 {
        Style::default()
            .fg(Color::Black)
            .bg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };

    let signin = Paragraph::new("[ Sign In ]")
        .alignment(Alignment::Center)
        .style(signin_style);

    let signup = Paragraph::new("[ Sign Up ]")
        .alignment(Alignment::Center)
        .style(signup_style);

    frame.render_widget(signin, button_layout[1]);
    frame.render_widget(signup, button_layout[3]);
}
