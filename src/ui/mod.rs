use crossbeam_channel::Receiver;
use iced::widget::{column, container, row};
use iced::{Background, Border, Element, Length, Subscription, Task, window};

use crate::app::{AppEvent, AppHandle, TypingMode};
use crate::config;

pub mod icons;
pub mod layout;
pub mod pages;
pub mod styles;
pub mod theme;
pub mod window_manager;

pub use theme::*;

#[derive(Debug, Clone)]
pub enum Message {
    SetMode(TypingMode),
    Navigate(Page),
    ToggleStartup(bool),
    ToggleStartupFailed(bool),
    ToggleUnicodeRef(bool),
    ToggleUnicodeRefFailed(bool),
    StartupConfigLoaded(bool, bool),
    AddBlacklistEntry,
    FileSelected(Option<std::path::PathBuf>),
    RemoveBlacklistEntry(usize),
    Exit,
    MinimizeWindow(window::Id),
    DragWindow(window::Id),
    External(AppEvent),
    Opened(window::Id),
    CloseWindow(window::Id),
    NoOp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Main,
    Settings,
    Blacklist,
}

pub struct BanglaBoard {
    pub(crate) app: AppHandle,
    pub(crate) events: Receiver<AppEvent>,
    pub(crate) mode: TypingMode,
    pub(crate) page: Page,
    pub(crate) startup_enabled: bool,
    pub(crate) unicode_ref_after: bool,
    pub(crate) blacklist_cache: Vec<String>,
    pub(crate) window: Option<window::Id>,
}

impl BanglaBoard {
    pub fn boot((app, events, start_in_tray): (AppHandle, Receiver<AppEvent>, bool)) -> (Self, Task<Message>) {
        window_manager::init_app_events(events.clone());
        let blacklist_cache = app.blacklist().lock().unwrap().clone();
        let state = Self {
            mode: app.mode(),
            app,
            events,
            page: Page::Main,
            startup_enabled: false,
            unicode_ref_after: false,
            blacklist_cache,
            window: None,
        };

        let fonts = window_manager::load_fonts();
        let load_config = Task::perform(
            async { 
                let startup = config::is_startup_enabled().unwrap_or(false);
                let unicode_ref = config::is_unicode_ref_after_enabled().unwrap_or(false);
                (startup, unicode_ref)
            },
            |(startup, unicode_ref)| Message::StartupConfigLoaded(startup, unicode_ref),
        );
        let startup_tasks = if start_in_tray {
            vec![fonts, load_config]
        } else {
            vec![window_manager::open_window(), fonts, load_config]
        };

        (state, Task::batch(startup_tasks))
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SetMode(mode) => {
                self.mode = mode;
                self.app.set_mode(mode);
                Task::none()
            }
            Message::Navigate(page) => {
                self.page = page;
                Task::none()
            }
            Message::ToggleStartup(enabled) => {
                self.startup_enabled = enabled;
                Task::perform(
                    async move { config::set_startup_enabled(enabled).is_ok() },
                    move |success| {
                        if success {
                            Message::NoOp
                        } else {
                            Message::ToggleStartupFailed(!enabled)
                        }
                    },
                )
            }
            Message::ToggleStartupFailed(revert_to) => {
                self.startup_enabled = revert_to;
                Task::none()
            }
            Message::ToggleUnicodeRef(enabled) => {
                self.unicode_ref_after = enabled;
                self.app.set_unicode_ref_after(enabled);
                Task::perform(
                    async move { config::set_unicode_ref_after_enabled(enabled).is_ok() },
                    move |success| {
                        if success {
                            Message::NoOp
                        } else {
                            Message::ToggleUnicodeRefFailed(!enabled)
                        }
                    },
                )
            }
            Message::ToggleUnicodeRefFailed(revert_to) => {
                self.unicode_ref_after = revert_to;
                self.app.set_unicode_ref_after(revert_to);
                Task::none()
            }
            Message::StartupConfigLoaded(startup, unicode_ref) => {
                self.startup_enabled = startup;
                self.unicode_ref_after = unicode_ref;
                self.app.set_unicode_ref_after(unicode_ref);
                Task::none()
            }
            Message::AddBlacklistEntry => {
                Task::perform(
                    async { rfd::AsyncFileDialog::new().add_filter("Executable", &["exe"]).pick_file().await.map(|f| f.path().to_path_buf()) },
                    Message::FileSelected,
                )
            }
            Message::FileSelected(Some(path)) => {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    let name = name.to_string();
                    if !self.blacklist_cache.contains(&name) {
                        self.blacklist_cache.push(name);
                        *self.app.blacklist().lock().unwrap() = self.blacklist_cache.clone();
                        let _ = config::set_blacklist(&self.blacklist_cache);
                    }
                }
                Task::none()
            }
            Message::FileSelected(None) => Task::none(),
            Message::RemoveBlacklistEntry(index) => {
                if index < self.blacklist_cache.len() {
                    self.blacklist_cache.remove(index);
                    *self.app.blacklist().lock().unwrap() = self.blacklist_cache.clone();
                    let _ = config::set_blacklist(&self.blacklist_cache);
                }
                Task::none()
            }
            Message::Exit => {
                self.app.exit();
                iced::exit()
            }
            Message::MinimizeWindow(_id) => {
                unsafe {
                    use windows::Win32::UI::WindowsAndMessaging::{
                        GetForegroundWindow, SW_MINIMIZE, ShowWindow,
                    };
                    let hwnd = GetForegroundWindow();
                    if !hwnd.is_invalid() {
                        let _ = ShowWindow(hwnd, SW_MINIMIZE);
                    }
                }
                Task::none()
            }
            Message::DragWindow(id) => iced::window::drag(id),
            Message::External(AppEvent::ModeChanged(mode)) => {
                self.mode = mode;
                Task::none()
            }
            Message::External(AppEvent::ShowWindow) => {
                if self.window.is_some() {
                    Task::none()
                } else {
                    window_manager::open_window()
                }
            }
            Message::External(AppEvent::Exit) => iced::exit(),
            Message::Opened(id) => {
                self.window = Some(id);
                Task::none()
            }
            Message::CloseWindow(id) => {
                if self.window == Some(id) {
                    self.window = None;
                }
                iced::window::close(id)
            }
            Message::NoOp => Task::none(),
        }
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let _keep_receiver_alive = &self.events;
        let app_events = Subscription::run(window_manager::app_event_stream);
        let close_events = iced::window::close_events().map(Message::CloseWindow);

        Subscription::batch([app_events, close_events])
    }

    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        let content = row![
            layout::side_nav(self.page, id),
            layout::vertical_divider(),
            column![layout::title_bar(id), self.main_area()]
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_: &iced::Theme| iced::widget::container::Style {
                text_color: None,
                background: Some(Background::Color(WINDOW_BG)),
                border: Border {
                    color: BORDER_STANDARD,
                    width: 1.0,
                    radius: RADIUS_BASE.into(),
                },
                shadow: Default::default(),
                snap: false,
            })
            .into()
    }

    fn main_area(&self) -> Element<'_, Message> {
        match self.page {
            Page::Main => pages::typing::view(self.mode),
            Page::Settings => pages::settings::view(self.startup_enabled, self.unicode_ref_after),
            Page::Blacklist => pages::blacklist::view(&self.blacklist_cache)
        }
    }
}

pub fn title(_state: &BanglaBoard, _id: window::Id) -> String {
    String::from("BanglaType Utility")
}

pub fn theme(_state: &BanglaBoard, _id: window::Id) -> iced::Theme {
    iced::Theme::Dark
}
