use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

use anyhow::{Context, Result, anyhow};
use crossbeam_channel::Receiver;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, TranslateMessage, PostThreadMessageW, WM_USER,
};

use crate::app::{AppHandle, TypingMode};

const ID_SHOW: &str = "show";
const ID_UNICODE: &str = "mode_unicode";
const ID_CLASSIC: &str = "mode_classic";
const ID_ENGLISH: &str = "mode_english";
const ID_EXIT: &str = "exit";

/// Custom Windows message to update the tray icon from any thread.
const WM_UPDATE_TRAY_ICON: u32 = WM_USER + 1;

// Embedded .ico files — each contains multiple resolutions (16×16, 32×32, 48×48, …)
static CLASSIC_ICO_DATA: &[u8] = include_bytes!("../assets/icons/classic_mode.ico");
static UNICODE_ICO_DATA: &[u8] = include_bytes!("../assets/icons/unicode_mode.ico");
static ENGLISH_ICO_DATA: &[u8] = include_bytes!("../assets/icons/english_mode.ico");

/// Stored by the tray thread so other threads can post it a custom message.
static TRAY_THREAD_ID: AtomicU32 = AtomicU32::new(0);

/// Decode the appropriate embedded .ico file to a `tray_icon::Icon`.
/// Picks the entry closest to 32×32 for best tray rendering across DPI settings.
fn decode_ico_for_tray(mode: TypingMode) -> Result<Icon> {
    let data: &[u8] = match mode {
        TypingMode::Unicode => UNICODE_ICO_DATA,
        TypingMode::Classic => CLASSIC_ICO_DATA,
        TypingMode::English => ENGLISH_ICO_DATA,
    };

    // `ico::IconDir::read` requires `Read + Seek`. Wrap the byte slice in a Cursor.
    let mut cursor = std::io::Cursor::new(data);
    let icon_dir = ico::IconDir::read(&mut cursor).context("failed to read ICO directory")?;

    // Pick the entry closest to 32×32 (standard tray icon size on modern Windows)
    let entry = icon_dir
        .entries()
        .iter()
        .min_by_key(|e| {
            let w = e.width() as i32;
            let h = e.height() as i32;
            (w - 32).abs() + (h - 32).abs()
        })
        .ok_or_else(|| anyhow!("no entries in ICO file"))?;

    let decoded = entry.decode().context("failed to decode ICO entry")?;
    let w = decoded.width() as u32;
    let h = decoded.height() as u32;
    let rgba = decoded.rgba_data().to_vec();

    Icon::from_rgba(rgba, w, h).context("failed to create tray icon from RGBA")
}

/// Called from any thread to request a tray icon update.
/// Posts a custom Windows message to the tray thread which will perform the update.
pub fn set_tray_icon(mode: TypingMode) {
    let thread_id = TRAY_THREAD_ID.load(Ordering::Relaxed);
    if thread_id == 0 {
        return;
    }
    // Encode the mode discriminant in wParam (0, 1, 2).
    unsafe {
        let _ = PostThreadMessageW(
            thread_id,
            WM_UPDATE_TRAY_ICON,
            windows::Win32::Foundation::WPARAM(mode as usize),
            windows::Win32::Foundation::LPARAM(0),
        );
    }
}

pub fn start(app: AppHandle, tray_rx: Receiver<TypingMode>) -> thread::JoinHandle<Result<()>> {
    thread::Builder::new()
        .name("system-tray".to_owned())
        .spawn(move || run_tray(app, tray_rx))
        .expect("failed to spawn tray thread")
}

fn run_tray(app: AppHandle, tray_rx: Receiver<TypingMode>) -> Result<()> {
    // Store this thread's ID so `set_tray_icon` can post messages to us.
    let thread_id = unsafe { windows::Win32::System::Threading::GetCurrentThreadId() };
    TRAY_THREAD_ID.store(thread_id, Ordering::Relaxed);

    let menu = Menu::new();
    menu.append(&MenuItem::with_id(MenuId::new(ID_SHOW), "Open", true, None))
        .context("failed to add tray menu item")?;
    menu.append(&PredefinedMenuItem::separator())
        .context("failed to add tray separator")?;
    menu.append(&MenuItem::with_id(
        MenuId::new(ID_UNICODE),
        "Bijoy 52 Unicode",
        true,
        None,
    ))
    .context("failed to add Unicode tray menu item")?;
    menu.append(&MenuItem::with_id(
        MenuId::new(ID_CLASSIC),
        "Bijoy Classic",
        true,
        None,
    ))
    .context("failed to add Classic tray menu item")?;
    menu.append(&MenuItem::with_id(
        MenuId::new(ID_ENGLISH),
        "English",
        true,
        None,
    ))
    .context("failed to add English tray menu item")?;
    menu.append(&PredefinedMenuItem::separator())
        .context("failed to add tray separator")?;
    menu.append(&MenuItem::with_id(MenuId::new(ID_EXIT), "Exit", true, None))
        .context("failed to add Exit tray menu item")?;

    let icon = decode_ico_for_tray(app.mode()).context("failed to create initial tray icon")?;

    let mut tray = TrayIconBuilder::new()
        .with_id("bangla-board-tray")
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_menu_on_right_click(true)
        .with_tooltip("Bangla Board")
        .with_icon(icon)
        .build()
        .context("failed to create tray icon")?;

    // Listen for mode-change events on a dedicated thread.
    // This channel is exclusive to the tray (not shared with UI), so no races.
    let event_listener = thread::Builder::new()
        .name("tray-mode-listener".to_owned())
        .spawn(move || {
            while let Ok(mode) = tray_rx.recv() {
                set_tray_icon(mode);
            }
        })
        .expect("failed to spawn tray event listener");

    TrayIconEvent::set_event_handler(Some({
        let app = app.clone();
        move |event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let current_mode = app.mode();
                if current_mode == TypingMode::English {
                    let last_mode = app.last_non_english_mode();
                    app.set_mode(last_mode);
                } else {
                    app.set_mode(TypingMode::English);
                }
            }
        }
    }));

    // Menu event handler — just dispatch the action. Icon updates happen via the
    // mode-change event listener above (the menu click triggers set_mode which
    // sends AppEvent::ModeChanged through the channel).
    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let id = event.id.0.as_str();
        match id {
            ID_SHOW => app.show_window(),
            ID_UNICODE => app.set_mode(TypingMode::Unicode),
            ID_CLASSIC => app.set_mode(TypingMode::Classic),
            ID_ENGLISH => app.set_mode(TypingMode::English),
            ID_EXIT => app.exit(),
            _ => {}
        }
    }));

    // Keep the tray object alive and let Windows dispatch tray/menu messages.
    let result = message_loop_with_icon_update(&mut tray);

    // Clean up
    if let Err(e) = event_listener.join() {
        eprintln!("tray event listener exited with error: {e:?}");
    }

    result
}

/// Message loop that also handles our custom `WM_UPDATE_TRAY_ICON` message.
fn message_loop_with_icon_update(tray: &mut tray_icon::TrayIcon) -> Result<()> {
    let mut msg = MSG::default();
    loop {
        let status = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        let value = status.0;

        if value == -1 {
            return Err(anyhow!("GetMessageW failed"));
        }

        if value == 0 {
            return Ok(());
        }

        // Handle our custom tray icon update message.
        if msg.message == WM_UPDATE_TRAY_ICON {
            let mode = TypingMode::from_u8(msg.wParam.0 as u8);
            if let Ok(icon) = decode_ico_for_tray(mode) {
                let _ = tray.set_icon(Some(icon));
            }
            continue;
        }

        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
