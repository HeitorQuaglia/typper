mod screens;

use crate::client::{ClientPostService, ClientUserService};
use crate::domain::{Email, Post, PostService, User, UserService};
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};
use std::{fs, io, path::PathBuf, process::Command};
use uuid::Uuid;

const DEFAULT_SERVER_ADDR: &str = "http://127.0.0.1:3000";

#[derive(Debug, Clone, Copy)]
enum Screen {
    Welcome,
    Username,
    Email,
    Bio,
    Avatar,
    Title,
    Review,
    Published,
    Error,
}

#[derive(Debug)]
enum Action {
    None,
    OpenEditor {
        post_id: String,
        initial_content: String,
    },
    Quit,
}

#[derive(Debug)]
pub struct App {
    screen: Screen,
    input: String,
    message: String,
    username: String,
    email: String,
    bio: String,
    avatar_url: String,
    title: String,
    user: Option<User>,
    post: Option<Post>,
    running: bool,
}

impl App {
    fn new() -> Self {
        Self {
            screen: Screen::Welcome,
            input: String::new(),
            message: "Press Enter to start, or q to quit.".to_string(),
            username: String::new(),
            email: String::new(),
            bio: String::new(),
            avatar_url: String::new(),
            title: String::new(),
            user: None,
            post: None,
            running: true,
        }
    }

    fn handle_input(
        &mut self,
        code: KeyCode,
        user_service: &ClientUserService,
        post_service: &ClientPostService,
    ) -> Action {
        match code {
            KeyCode::Esc | KeyCode::Char('q')
                if matches!(
                    self.screen,
                    Screen::Welcome | Screen::Published | Screen::Error
                ) =>
            {
                self.running = false;
                Action::Quit
            }
            KeyCode::Esc => {
                self.message =
                    "Use q on the welcome, success, or error screen to quit.".to_string();
                Action::None
            }
            KeyCode::Enter => self.submit(user_service, post_service),
            KeyCode::Backspace => {
                self.input.pop();
                Action::None
            }
            KeyCode::Char(character) => {
                if self.accepts_text() {
                    self.input.push(character);
                }
                Action::None
            }
            _ => Action::None,
        }
    }

    fn accepts_text(&self) -> bool {
        matches!(
            self.screen,
            Screen::Username | Screen::Email | Screen::Bio | Screen::Avatar | Screen::Title
        )
    }

    fn submit(
        &mut self,
        user_service: &ClientUserService,
        post_service: &ClientPostService,
    ) -> Action {
        match self.screen {
            Screen::Welcome => {
                self.screen = Screen::Username;
                self.message = "Choose a username for this local session.".to_string();
                Action::None
            }
            Screen::Username => {
                if self.input.trim().is_empty() {
                    self.message = "Username cannot be empty.".to_string();
                    return Action::None;
                }
                self.username = self.take_input();
                self.screen = Screen::Email;
                self.message = "Enter an email address.".to_string();
                Action::None
            }
            Screen::Email => {
                match Email::new(&self.input) {
                    Ok(_) => {
                        self.email = self.take_input();
                        self.screen = Screen::Bio;
                        self.message = "Write a short bio, or leave it blank.".to_string();
                    }
                    Err(error) => self.message = error.to_string(),
                }
                Action::None
            }
            Screen::Bio => {
                self.bio = self.take_input();
                self.screen = Screen::Avatar;
                self.message = "Avatar URL is optional; press Enter to skip.".to_string();
                Action::None
            }
            Screen::Avatar => {
                self.avatar_url = self.take_input();
                match Email::new(&self.email).and_then(|email| {
                    user_service.create_user(
                        self.username.clone(),
                        email,
                        self.bio.clone(),
                        self.avatar_url.clone(),
                    )
                }) {
                    Ok(user) => {
                        self.user = Some(user);
                        self.screen = Screen::Title;
                        self.message = "Give your draft a title.".to_string();
                    }
                    Err(error) => self.fail(format!("Could not create user: {error}")),
                }
                Action::None
            }
            Screen::Title => {
                if self.input.trim().is_empty() {
                    self.message = "Title cannot be empty.".to_string();
                    return Action::None;
                }

                self.title = self.take_input();
                let Some(user) = &self.user else {
                    self.fail("No local user session is available.".to_string());
                    return Action::None;
                };

                match post_service.create_post(user.id.clone(), self.title.clone(), String::new()) {
                    Ok(post) => {
                        let post_id = post.id.clone();
                        self.post = Some(post);
                        self.message =
                            "Opening your editor. Save and close it to return.".to_string();
                        Action::OpenEditor {
                            post_id,
                            initial_content: String::new(),
                        }
                    }
                    Err(error) => {
                        self.fail(format!("Could not create draft: {error}"));
                        Action::None
                    }
                }
            }
            Screen::Review => {
                let Some(user) = &self.user else {
                    self.fail("No local user session is available.".to_string());
                    return Action::None;
                };
                let Some(post) = &self.post else {
                    self.fail("No draft is available to publish.".to_string());
                    return Action::None;
                };

                match post_service.publish_post(post.id.clone(), user.id.clone()) {
                    Ok(post) => {
                        self.post = Some(post);
                        self.screen = Screen::Published;
                        self.message = "Published. Tiny fireworks, terminal edition.".to_string();
                    }
                    Err(error) => self.fail(format!("Could not publish post: {error}")),
                }
                Action::None
            }
            Screen::Published | Screen::Error => {
                self.running = false;
                Action::Quit
            }
        }
    }

    fn take_input(&mut self) -> String {
        let value = self.input.trim().to_string();
        self.input.clear();
        value
    }

    fn fail(&mut self, message: String) {
        self.screen = Screen::Error;
        self.message = message;
    }

    fn mark_editor_complete(&mut self, post: Post) {
        self.post = Some(post);
        self.screen = Screen::Review;
        self.message = "Review the draft. Press Enter to publish, or q to quit.".to_string();
    }

    fn draw(&self, frame: &mut Frame) {
        match self.screen {
            Screen::Welcome => screens::welcome::draw(frame, 1),
            _ => self.draw_wizard(frame),
        }
    }

    fn draw_wizard(&self, frame: &mut Frame) {
        let area = centered_rect(70, 70, frame.area());
        frame.render_widget(Clear, area);
        let block = Block::default()
            .title("Typper")
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded);
        frame.render_widget(block, area);

        let inner = area.inner(ratatui::layout::Margin {
            vertical: 1,
            horizontal: 2,
        });
        let text = Paragraph::new(self.body_text())
            .wrap(Wrap { trim: false })
            .style(Style::default().fg(Color::White));
        frame.render_widget(text, inner);
    }

    fn body_text(&self) -> String {
        match self.screen {
            Screen::Username => format!("{}\n\nUsername:\n{}", self.message, self.input),
            Screen::Email => format!("{}\n\nEmail:\n{}", self.message, self.input),
            Screen::Bio => format!("{}\n\nBio:\n{}", self.message, self.input),
            Screen::Avatar => format!("{}\n\nAvatar URL:\n{}", self.message, self.input),
            Screen::Title => format!("{}\n\nTitle:\n{}", self.message, self.input),
            Screen::Review => {
                let Some(post) = &self.post else {
                    return self.message.clone();
                };
                format!(
                    "{}\n\nTitle: {}\nSlug: {}\nStatus: {:?}\nExcerpt: {}\n\nContent:\n{}\n\nPress Enter to publish.",
                    self.message,
                    post.title,
                    post.slug,
                    post.status,
                    post.excerpt,
                    post.content_raw
                )
            }
            Screen::Published => {
                let Some(post) = &self.post else {
                    return self.message.clone();
                };
                format!(
                    "{}\n\nTitle: {}\nSlug: {}\nStatus: {:?}\nPublished at: {:?}\n\nPress Enter or q to quit.",
                    self.message, post.title, post.slug, post.status, post.published_at
                )
            }
            Screen::Error => format!("{}\n\nPress Enter or q to quit.", self.message),
            Screen::Welcome => self.message.clone(),
        }
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let server_addr =
        std::env::var("TYPPER_SERVER_ADDR").unwrap_or_else(|_| DEFAULT_SERVER_ADDR.to_string());
    let user_service = ClientUserService::new(server_addr.clone());
    let post_service = ClientPostService::new(server_addr);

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
                match app.handle_input(key.code, &user_service, &post_service) {
                    Action::OpenEditor {
                        post_id,
                        initial_content,
                    } => {
                        match edit_with_external_editor(&mut terminal, &initial_content).and_then(
                            |content| {
                                let Some(user) = &app.user else {
                                    return Err("No local user session is available.".into());
                                };
                                post_service
                                    .update_post(post_id, user.id.clone(), None, Some(content))
                                    .map_err(|error| error.into())
                            },
                        ) {
                            Ok(post) => app.mark_editor_complete(post),
                            Err(error) => app.fail(format!("Editor failed: {error}")),
                        }
                    }
                    Action::Quit | Action::None => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn edit_with_external_editor(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    initial_content: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let path = editor_temp_path();
    fs::write(&path, initial_content)?;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    let editor = resolve_editor();
    let status = Command::new("sh")
        .arg("-c")
        .arg(format!("{editor} \"$1\""))
        .arg("typper-editor")
        .arg(&path)
        .status();

    execute!(terminal.backend_mut(), EnterAlternateScreen)?;
    enable_raw_mode()?;
    terminal.clear()?;

    let status = status?;
    if !status.success() {
        let _ = fs::remove_file(&path);
        return Err(format!("editor exited with status {status}").into());
    }

    let content = fs::read_to_string(&path)?;
    let _ = fs::remove_file(&path);
    Ok(content)
}

fn resolve_editor() -> String {
    std::env::var("EDITOR")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            std::env::var("VISUAL")
                .ok()
                .filter(|value| !value.trim().is_empty())
        })
        .unwrap_or_else(|| "nano".to_string())
}

fn editor_temp_path() -> PathBuf {
    std::env::temp_dir().join(format!("typper-{}.md", Uuid::new_v4()))
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
