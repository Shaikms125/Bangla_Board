use crossbeam_channel::Receiver;
use iced::futures::SinkExt;
use iced::{font, Task, window};
use once_cell::sync::OnceCell;

use crate::app::AppEvent;
use crate::ui::Message;

static APP_EVENTS: OnceCell<Receiver<AppEvent>> = OnceCell::new();

pub fn init_app_events(events: Receiver<AppEvent>) {
    let _ = APP_EVENTS.set(events);
}

pub fn open_window() -> Task<Message> {
    let settings = window::Settings {
        size: iced::Size::new(640.0, 480.0),
        resizable: false,
        decorations: false,
        ..window::Settings::default()
    };

    let (id, task) = window::open(settings);
    task.map(move |_| Message::Opened(id))
}

pub fn load_fonts() -> Task<Message> {
    Task::batch([
        font::load(include_bytes!("../../assets/fonts/JetBrainsMono-Regular.ttf").as_slice())
            .map(|_| Message::NoOp),
        font::load(include_bytes!("../../assets/fonts/JetBrainsMono-Medium.ttf").as_slice())
            .map(|_| Message::NoOp),
    ])
}

pub fn app_event_stream() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(100, async |output| {
        if let Some(events) = APP_EVENTS.get().cloned() {
            std::thread::spawn(move || {
                let mut output = output;
                while let Ok(event) = events.recv() {
                    let sent =
                        iced::futures::executor::block_on(output.send(Message::External(event)));

                    if sent.is_err() {
                        break;
                    }
                }
            });
        }

        iced::futures::future::pending::<()>().await;
    })
}
