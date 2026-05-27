#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod context;
mod hook;
mod mapping;
mod tray;
mod ui;

use std::sync::Arc;
use std::env;

use app::{AppHandle, SharedMode, TypingMode};
use crossbeam_channel::unbounded;
use std::sync::Mutex;
use ui::BanglaBoard;

fn main() -> iced::Result {
    let start_in_tray = env::args().any(|arg| arg == "--start-in-tray");
    let initial_last_non_english = config::get_last_non_english_mode().unwrap_or(TypingMode::Unicode);
    let shared_mode = Arc::new(SharedMode::new(TypingMode::English, initial_last_non_english));
    let (event_tx, event_rx) = unbounded();
    let (tray_tx, tray_rx) = unbounded();
    
    let initial_blacklist = config::get_blacklist().unwrap_or_default();
    let blacklist_arc = Arc::new(Mutex::new(initial_blacklist));
    
    let handle = AppHandle::new(shared_mode.clone(), event_tx, tray_tx, blacklist_arc);

    let _hook_thread = hook::start(shared_mode, handle.clone());
    let _tray_thread = tray::start(handle.clone(), tray_rx);

    iced::daemon(
        move || BanglaBoard::boot((handle.clone(), event_rx.clone(), start_in_tray)),
        BanglaBoard::update,
        BanglaBoard::view,
    )
    .title(ui::title)
    .theme(ui::theme)
    .subscription(BanglaBoard::subscription)
    .run()
}
