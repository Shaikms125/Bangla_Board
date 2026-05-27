use std::fmt;
use std::sync::atomic::{AtomicU8, AtomicBool, Ordering};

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
pub struct SharedMode {
    mode: AtomicU8,
    unicode_ref_after: AtomicBool,
    last_non_english_mode: AtomicU8,
}

impl SharedMode {
    pub fn new(mode: TypingMode, last_non_english: TypingMode) -> Self {
        Self {
            mode: AtomicU8::new(mode as u8),
            unicode_ref_after: AtomicBool::new(false),
            last_non_english_mode: AtomicU8::new(last_non_english as u8),
        }
    }

    pub fn get(&self) -> TypingMode {
        TypingMode::from_u8(self.mode.load(Ordering::Relaxed))
    }

    pub fn set(&self, mode: TypingMode) {
        self.mode.store(mode as u8, Ordering::Relaxed);
    }

    pub fn is_unicode_ref_after(&self) -> bool {
        self.unicode_ref_after.load(Ordering::Relaxed)
    }

    pub fn set_unicode_ref_after(&self, enabled: bool) {
        self.unicode_ref_after.store(enabled, Ordering::Relaxed);
    }

    pub fn get_last_non_english(&self) -> TypingMode {
        TypingMode::from_u8(self.last_non_english_mode.load(Ordering::Relaxed))
    }

    pub fn set_last_non_english(&self, mode: TypingMode) {
        self.last_non_english_mode.store(mode as u8, Ordering::Relaxed);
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
    tray_tx: Sender<TypingMode>,
    blacklist: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl AppHandle {
    pub fn new(
        mode: std::sync::Arc<SharedMode>,
        events: Sender<AppEvent>,
        tray_tx: Sender<TypingMode>,
        blacklist: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    ) -> Self {
        Self { mode, events, tray_tx, blacklist }
    }

    pub fn blacklist(&self) -> std::sync::Arc<std::sync::Mutex<Vec<String>>> {
        self.blacklist.clone()
    }

    pub fn mode(&self) -> TypingMode {
        self.mode.get()
    }

    pub fn last_non_english_mode(&self) -> TypingMode {
        self.mode.get_last_non_english()
    }

    pub fn set_mode(&self, mode: TypingMode) {
        self.mode.set(mode);
        if mode != TypingMode::English {
            self.mode.set_last_non_english(mode);
            let _ = crate::config::set_last_non_english_mode(mode);
        }
        let _ = self.events.send(AppEvent::ModeChanged(mode));
        let _ = self.tray_tx.send(mode);
    }

    pub fn set_unicode_ref_after(&self, enabled: bool) {
        self.mode.set_unicode_ref_after(enabled);
    }

    pub fn show_window(&self) {
        let _ = self.events.send(AppEvent::ShowWindow);
    }

    pub fn exit(&self) {
        let _ = self.events.send(AppEvent::Exit);
    }
}
