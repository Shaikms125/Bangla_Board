use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering};

use crossbeam_channel::Sender;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TypingMode {
    Unicode = 0,
    Classic = 1,
    English = 2,
}

impl TypingMode {
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Unicode,
            1 => Self::Classic,
            _ => Self::English,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unicode => "Bijoy 52 Unicode",
            Self::Classic => "Bijoy Classic",
            Self::English => "English",
        }
    }
}

impl fmt::Display for TypingMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug)]
pub struct SharedMode(AtomicU8);

impl SharedMode {
    pub fn new(mode: TypingMode) -> Self {
        Self(AtomicU8::new(mode as u8))
    }

    pub fn get(&self) -> TypingMode {
        TypingMode::from_u8(self.0.load(Ordering::Relaxed))
    }

    pub fn set(&self, mode: TypingMode) {
        self.0.store(mode as u8, Ordering::Relaxed);
    }
}

#[derive(Debug, Clone)]
pub enum AppEvent {
    ModeChanged(TypingMode),
    ShowWindow,
    Exit,
}

#[derive(Clone)]
pub struct AppHandle {
    mode: std::sync::Arc<SharedMode>,
    events: Sender<AppEvent>,
}

impl AppHandle {
    pub fn new(mode: std::sync::Arc<SharedMode>, events: Sender<AppEvent>) -> Self {
        Self { mode, events }
    }

    pub fn mode(&self) -> TypingMode {
        self.mode.get()
    }

    pub fn set_mode(&self, mode: TypingMode) {
        self.mode.set(mode);
        let _ = self.events.send(AppEvent::ModeChanged(mode));
    }

    pub fn show_window(&self) {
        let _ = self.events.send(AppEvent::ShowWindow);
    }

    pub fn exit(&self) {
        let _ = self.events.send(AppEvent::Exit);
    }
}
