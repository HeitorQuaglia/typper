mod screens;

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;
use std::io;

#[derive(Debug, Clone, Copy)]
pub enum Screen {
    Welcome,
}

#[derive(Debug)]
pub struct App {
    screen: Screen,
    selected: usize,
    running: bool,
}

impl App {
    fn new() -> Self {
        Self {
            screen: Screen::Welcome,
            selected: 0,
            running: true,
        }
    }

    fn handle_input(&mut self, code: KeyCode) {
        match code {
            KeyCode::Tab | KeyCode::Right => {
                self.selected = (self.selected + 1) % 2;
            }
            KeyCode::Left => {
                self.selected = if self.selected == 0 { 1 } else { 0 };
            }
            KeyCode::Enter => {
                let action = if self.selected == 0 { "Sign In" } else { "Sign Up" };
                println!("Selected: {}", action);
                self.running = false;
            }
            KeyCode::Char('q') | KeyCode::Esc => {
                self.running = false;
            }
            _ => {}
        }
    }

    fn draw(&self, frame: &mut Frame) {
        match self.screen {
            Screen::Welcome => screens::welcome::draw(frame, self.selected),
        }
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();

    loop {
        terminal.draw(|f| app.draw(f))?;

        if !app.running {
            break;
        }

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                app.handle_input(key.code);
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
