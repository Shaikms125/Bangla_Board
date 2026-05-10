use std::mem::size_of;
use std::sync::{Arc, Mutex};
use std::thread;

use anyhow::{Context, Result, anyhow};
use once_cell::sync::OnceCell;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT,
    VK_BACK, VK_MENU, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_SYSKEYDOWN,
};

use crate::app::{AppHandle, SharedMode, TypingMode};
use crate::mapping::{self, KeyStroke};

static HOOK_CONTEXT: OnceCell<HookContext> = OnceCell::new();

struct JuktoState {
    pending: Option<&'static str>,
    last_sent: &'static str,
}

struct HookContext {
    mode: Arc<SharedMode>,
    app: AppHandle,
    jukto: Mutex<JuktoState>,
}

pub fn start(mode: Arc<SharedMode>, app: AppHandle) -> thread::JoinHandle<Result<()>> {
    thread::Builder::new()
        .name("keyboard-hook".to_owned())
        .spawn(move || run_hook_thread(mode, app))
        .expect("failed to spawn keyboard hook thread")
}

fn run_hook_thread(mode: Arc<SharedMode>, app: AppHandle) -> Result<()> {
    let _ = HOOK_CONTEXT.set(HookContext {
        mode,
        app,
        jukto: Mutex::new(JuktoState {
            pending: None,
            last_sent: "",
        }),
    });

    let module = unsafe { GetModuleHandleW(None).context("GetModuleHandleW failed")? };
    let hook = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            Some(HINSTANCE(module.0)),
            0,
        )
    }
    .context("SetWindowsHookExW(WH_KEYBOARD_LL) failed")?;

    let result = message_loop();

    unsafe {
        let _ = UnhookWindowsHookEx(hook);
    }

    result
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

unsafe extern "system" fn keyboard_proc(code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
    }

    let is_key_down = w_param.0 as u32 == WM_KEYDOWN || w_param.0 as u32 == WM_SYSKEYDOWN;
    if !is_key_down {
        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
    }

    let event = unsafe { *(l_param.0 as *const KBDLLHOOKSTRUCT) };
    if event.flags.contains(LLKHF_INJECTED) {
        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
    }

    if let Some(context) = HOOK_CONTEXT.get() {
        if handle_mode_hotkey(context, event.vkCode) {
            return LRESULT(1);
        }

        let mode = context.mode.get();
        let key = KeyStroke {
            vk: event.vkCode,
            shift: is_down(VK_SHIFT.0) || is_down(VK_LSHIFT.0) || is_down(VK_RSHIFT.0),
            ctrl: is_down(VK_CONTROL.0) || is_down(VK_LCONTROL.0) || is_down(VK_RCONTROL.0),
            alt: is_down(VK_MENU.0) || is_down(VK_LMENU.0) || is_down(VK_RMENU.0),
        };

        if mode == TypingMode::Classic {
            let mut jukto = context.jukto.lock().unwrap();

            // Resolve pending jukto state
            if let Some(previous) = jukto.pending {
                if let Some(current) = mapping::translate(mode, key) {
                    if let Some(conjunct) = mapping::bijoy_classic_jukto(previous, current) {
                        for _ in 0..previous.chars().count() {
                            inject_backspace();
                        }
                        inject_text(conjunct);
                        jukto.last_sent = conjunct;
                    } else {
                        inject_text("&");
                        inject_text(current);
                        jukto.last_sent = current;
                    }
                } else {
                    jukto.pending = None;
                    if !key.ctrl && !key.alt {
                        inject_text("&");
                    }
                    return unsafe { CallNextHookEx(None, code, w_param, l_param) };
                }
                jukto.pending = None;
                return LRESULT(1);
            }

            // Normal key processing
            if let Some(text) = mapping::translate(mode, key) {
                if text == "&" && mapping::is_bijoy_consonant(jukto.last_sent) {
                    jukto.pending = Some(jukto.last_sent);
                } else {
                    inject_text(text);
                    jukto.last_sent = text;
                }
                return LRESULT(1);
            }
        } else if let Some(text) = mapping::translate(mode, key) {
            inject_text(text);
            return LRESULT(1);
        }
    }

    unsafe { CallNextHookEx(None, code, w_param, l_param) }
}

fn handle_mode_hotkey(context: &HookContext, vk: u32) -> bool {
    let ctrl = is_down(VK_CONTROL.0) || is_down(VK_LCONTROL.0) || is_down(VK_RCONTROL.0);
    let alt = is_down(VK_MENU.0) || is_down(VK_LMENU.0) || is_down(VK_RMENU.0);

    if !(ctrl && alt) {
        return false;
    }

    match vk {
        0x56 => context.app.set_mode(TypingMode::Unicode),
        0x42 => context.app.set_mode(TypingMode::Classic),
        0x45 => context.app.set_mode(TypingMode::English),
        _ => return false,
    }

    true
}

fn is_down(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(i32::from(vk)) & 0x8000u16 as i16 != 0 }
}

fn inject_text(text: &str) {
    for unit in text.encode_utf16() {
        send_unicode_unit(unit, false);
        send_unicode_unit(unit, true);
    }
}

fn inject_backspace() {
    let down = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_BACK,
                wScan: 0,
                dwFlags: KEYBD_EVENT_FLAGS(0),
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let up = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_BACK,
                wScan: 0,
                dwFlags: KEYEVENTF_KEYUP,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        let _ = SendInput(&[down, up], size_of::<INPUT>() as i32);
    }
}

fn send_unicode_unit(unit: u16, key_up: bool) {
    let mut flags = KEYEVENTF_UNICODE;
    if key_up {
        flags |= KEYEVENTF_KEYUP;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        let _ = SendInput(&[input], size_of::<INPUT>() as i32);
    }
}
