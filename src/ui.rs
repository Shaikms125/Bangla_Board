use crossbeam_channel::Receiver;
use iced::alignment::Horizontal;
use iced::futures::SinkExt;
use iced::widget::{button, checkbox, column, container, radio, row, rule, text};
use iced::{Element, Length, Subscription, Task, window};
use once_cell::sync::OnceCell;

use crate::app::{AppEvent, AppHandle, TypingMode};
use crate::config;

static APP_EVENTS: OnceCell<Receiver<AppEvent>> = OnceCell::new();

#[derive(Debug, Clone)]
pub enum Message {
    SetMode(TypingMode),
    ToggleMenu,
    Navigate(Page),
    ToggleStartup(bool),
    External(AppEvent),
    Opened(window::Id),
    CloseWindow(window::Id),
    Exit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Main,
    Settings,
}

pub struct BanglaBoard {
    app: AppHandle,
    events: Receiver<AppEvent>,
    mode: TypingMode,
    page: Page,
    menu_open: bool,
    startup_enabled: bool,
    window: Option<window::Id>,
}

impl BanglaBoard {
    pub fn boot((app, events): (AppHandle, Receiver<AppEvent>)) -> (Self, Task<Message>) {
        let _ = APP_EVENTS.set(events.clone());
        let startup_enabled = config::is_startup_enabled().unwrap_or(false);
        let state = Self {
            mode: app.mode(),
            app,
            events,
            page: Page::Main,
            menu_open: false,
            startup_enabled,
            window: None,
        };

        (state, open_window())
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetMode(mode) => {
                self.mode = mode;
                self.app.set_mode(mode);
                Task::none()
            }
            Message::ToggleMenu => {
                self.menu_open = !self.menu_open;
                Task::none()
            }
            Message::Navigate(page) => {
                self.page = page;
                self.menu_open = false;
                Task::none()
            }
            Message::ToggleStartup(enabled) => {
                if config::set_startup_enabled(enabled).is_ok() {
                    self.startup_enabled = enabled;
                }
                Task::none()
            }
            Message::External(AppEvent::ModeChanged(mode)) => {
                self.mode = mode;
                Task::none()
            }
            Message::External(AppEvent::ShowWindow) => {
                if self.window.is_some() {
                    Task::none()
                } else {
                    open_window()
                }
            }
            Message::External(AppEvent::Exit) | Message::Exit => iced::exit(),
            Message::Opened(id) => {
                self.window = Some(id);
                Task::none()
            }
            Message::CloseWindow(id) => {
                if self.window == Some(id) {
                    self.window = None;
                }
                window::close(id)
            }
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let _keep_receiver_alive = &self.events;
        let app_events = Subscription::run(app_event_stream);
        let close_events = window::close_events().map(Message::CloseWindow);

        Subscription::batch([app_events, close_events])
    }

    pub fn view(&self, _id: window::Id) -> Element<'_, Message> {
        let header = row![
            button(text("Menu").size(16)).on_press(Message::ToggleMenu),
            text("Bangla Board").size(24).width(Length::Fill),
            button("Exit").on_press(Message::Exit),
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center);

        let menu = if self.menu_open {
            column![
                button("Main")
                    .width(Length::Fill)
                    .on_press(Message::Navigate(Page::Main)),
                button("Settings")
                    .width(Length::Fill)
                    .on_press(Message::Navigate(Page::Settings)),
            ]
            .spacing(8)
            .width(Length::Fixed(160.0))
        } else {
            column![].width(Length::Shrink)
        };

        let body = match self.page {
            Page::Main => self.main_page(),
            Page::Settings => self.settings_page(),
        };

        let content = column![header, rule::horizontal(1), row![menu, body].spacing(18)]
            .padding(20)
            .spacing(16);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn main_page(&self) -> Element<'_, Message> {
        let mode_picker = column![
            radio(
                TypingMode::Unicode.label(),
                TypingMode::Unicode,
                Some(self.mode),
                Message::SetMode,
            ),
            radio(
                TypingMode::Classic.label(),
                TypingMode::Classic,
                Some(self.mode),
                Message::SetMode,
            ),
            radio(
                TypingMode::English.label(),
                TypingMode::English,
                Some(self.mode),
                Message::SetMode,
            ),
        ]
        .spacing(10);

        let quick_buttons = row![
            button("Unicode").on_press(Message::SetMode(TypingMode::Unicode)),
            button("Classic").on_press(Message::SetMode(TypingMode::Classic)),
            button("English").on_press(Message::SetMode(TypingMode::English)),
        ]
        .spacing(10);

        container(
            column![
                text("Current mode").size(16),
                text(self.mode.label()).size(36).align_x(Horizontal::Left),
                text("Ctrl + Alt + V / B / E switch modes globally.").size(14),
                rule::horizontal(1),
                mode_picker,
                quick_buttons,
            ]
            .spacing(16),
        )
        .width(Length::Fill)
        .into()
    }

    fn settings_page(&self) -> Element<'_, Message> {
        container(
            column![
                text("Settings").size(30),
                checkbox(self.startup_enabled)
                    .label("Run at Windows Startup")
                    .on_toggle(Message::ToggleStartup),
            ]
            .spacing(18),
        )
        .width(Length::Fill)
        .into()
    }
}

pub fn title(_state: &BanglaBoard, _id: window::Id) -> String {
    String::from("Bangla Board")
}

pub fn theme(_state: &BanglaBoard, _id: window::Id) -> iced::Theme {
    iced::Theme::Light
}

fn open_window() -> Task<Message> {
    let settings = window::Settings {
        size: iced::Size::new(560.0, 360.0),
        resizable: false,
        decorations: true,
        ..window::Settings::default()
    };

    let (id, task) = window::open(settings);
    task.map(move |_| Message::Opened(id))
}

fn app_event_stream() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(100, async |mut output| {
        if let Some(events) = APP_EVENTS.get().cloned() {
            while let Ok(event) = events.recv() {
                let _ = output.send(Message::External(event)).await;
            }
        }
    })
}
