use std::thread;

use anyhow::{Context, Result, anyhow};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, TranslateMessage,
};

use crate::app::{AppHandle, TypingMode};

const ID_SHOW: &str = "show";
const ID_UNICODE: &str = "mode_unicode";
const ID_CLASSIC: &str = "mode_classic";
const ID_ENGLISH: &str = "mode_english";
const ID_EXIT: &str = "exit";

pub fn start(app: AppHandle) -> thread::JoinHandle<Result<()>> {
    thread::Builder::new()
        .name("system-tray".to_owned())
        .spawn(move || run_tray(app))
        .expect("failed to spawn tray thread")
}

fn run_tray(app: AppHandle) -> Result<()> {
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

    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_menu_on_right_click(true)
        .with_tooltip("Bangla Board")
        .with_icon(make_icon()?)
        .build()
        .context("failed to create tray icon")?;

    TrayIconEvent::set_event_handler(Some({
        let app = app.clone();
        move |event| match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => app.show_window(),
            _ => {}
        }
    }));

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
    message_loop()
}

fn message_loop() -> Result<()> {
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

        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

fn make_icon() -> Result<Icon> {
    let width = 32;
    let height = 32;
    let mut rgba = Vec::with_capacity(width * height * 4);

    for y in 0..height {
        for x in 0..width {
            let inside = (4..28).contains(&x) && (4..28).contains(&y);
            let accent = (x > 17 && y > 8 && y < 24) || (x > 9 && x < 22 && y > 18);
            let (r, g, b, a) = if accent {
                (33, 150, 122, 255)
            } else if inside {
                (242, 245, 247, 255)
            } else {
                (0, 0, 0, 0)
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }

    Icon::from_rgba(rgba, width as u32, height as u32).context("failed to build tray icon")
}
