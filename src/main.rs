#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod hook;
mod mapping;
mod tray;
mod ui;

use std::sync::Arc;

use app::{AppHandle, SharedMode, TypingMode};
use crossbeam_channel::unbounded;
use ui::BanglaBoard;

fn main() -> iced::Result {
    let shared_mode = Arc::new(SharedMode::new(TypingMode::English));
    let (event_tx, event_rx) = unbounded();
    let handle = AppHandle::new(shared_mode.clone(), event_tx);

    let _hook_thread = hook::start(shared_mode, handle.clone());
    let _tray_thread = tray::start(handle.clone());

    iced::daemon(
        move || BanglaBoard::boot((handle.clone(), event_rx.clone())),
        BanglaBoard::update,
        BanglaBoard::view,
    )
    .title(ui::title)
    .theme(ui::theme)
    .subscription(BanglaBoard::subscription)
    .run()
}
