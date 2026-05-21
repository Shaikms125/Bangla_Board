use std::mem::size_of;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use anyhow::{Context, Result, anyhow};
use once_cell::sync::OnceCell;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_LBUTTON,
    VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MBUTTON, VK_MENU, VK_RBUTTON, VK_RCONTROL,
    VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW, KBDLLHOOKSTRUCT,
    LLKHF_INJECTED, MSG, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_SYSKEYDOWN,
};

use crate::app::{AppHandle, SharedMode, TypingMode};
use crate::mapping::{self, KeyStroke};

static HOOK_CONTEXT: OnceCell<HookContext> = OnceCell::new();

struct JuktoState {
    pending: Option<Instant>,
    last_sent: String,
    last_window: isize,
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
            last_sent: String::new(),
            last_window: 0,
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

    // Background thread to poll mouse clicks only in Classic mode
    thread::spawn(|| {
        loop {
            if let Some(context) = HOOK_CONTEXT.get() {
                if context.mode.get() == TypingMode::Classic {
                    let l_btn = unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) };
                    let r_btn = unsafe { GetAsyncKeyState(VK_RBUTTON.0 as i32) };
                    let m_btn = unsafe { GetAsyncKeyState(VK_MBUTTON.0 as i32) };

                    if (l_btn as u16 & 0x8000) != 0
                        || (r_btn as u16 & 0x8000) != 0
                        || (m_btn as u16 & 0x8000) != 0
                    {
                        if let Ok(mut jukto) = context.jukto.try_lock() {
                            jukto.last_sent.clear();
                            jukto.pending = None;
                        }
                    }
                }
            }
            thread::sleep(std::time::Duration::from_millis(30));
        }
    });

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

        if is_modifier_key(event.vkCode) {
            return unsafe { CallNextHookEx(None, code, w_param, l_param) };
        }

        let mode = context.mode.get();
        let key = KeyStroke {
            vk: event.vkCode,
            shift: is_down(VK_SHIFT.0) || is_down(VK_LSHIFT.0) || is_down(VK_RSHIFT.0),
            ctrl: is_down(VK_CONTROL.0) || is_down(VK_LCONTROL.0) || is_down(VK_RCONTROL.0),
            alt: is_down(VK_MENU.0) || is_down(VK_LMENU.0) || is_down(VK_RMENU.0),
        };
        let win = is_down(VK_LWIN.0) || is_down(VK_RWIN.0);
        if win {
            return unsafe { CallNextHookEx(None, code, w_param, l_param) };
        }

        if mode == TypingMode::Classic {
            let mut jukto = context.jukto.lock().unwrap();

            let current_window = unsafe { GetForegroundWindow().0 as isize };
            if current_window != jukto.last_window {
                jukto.last_window = current_window;
                jukto.last_sent.clear();
                jukto.pending = None;
            }

            if event.vkCode == VK_BACK.0 as u32 {
                jukto.last_sent.pop();

                if jukto.last_sent.ends_with('&') {
                    jukto.pending = Some(Instant::now());
                } else {
                    jukto.pending = None;
                }
                return unsafe { CallNextHookEx(None, code, w_param, l_param) };
            }

            let mut handled = false;

            // Resolve pending jukto state
            if let Some(time) = jukto.pending {
                if time.elapsed().as_millis() > 900 {
                    jukto.pending = None;
                } else if jukto.last_sent.ends_with('&') {
                    if key.ctrl || key.alt || win {
                        jukto.last_sent.clear();
                        jukto.pending = None;
                        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
                    }

                    if let Some(independent_vowel) = mapping::bijoy_classic_hasanta_vowel(key) {
                        inject_backspace();
                        inject_text(independent_vowel);
                        jukto.last_sent.pop();
                        jukto.last_sent.push_str(independent_vowel);
                        jukto.pending = None;
                        return LRESULT(1);
                    } else if let Some(current) = mapping::translate(mode, key) {
                        let prefix = &jukto.last_sent[..jukto.last_sent.len() - 1];
                        let composition =
                            mapping::get_suffix_consonant(prefix).and_then(|consonant| {
                                let test_current = current.strip_prefix('&').unwrap_or(current);
                                let replacement =
                                    mapping::bijoy_classic_jukto(consonant, test_current)
                                        .map(str::to_owned)
                                        .or_else(|| {
                                            mapping::bijoy_classic_fola(consonant, test_current)
                                        })?;

                                Some((consonant.len(), consonant.chars().count(), replacement))
                            });

                        if let Some((consonant_len, consonant_chars, replacement)) = composition {
                            for _ in 0..=consonant_chars {
                                inject_backspace();
                            }
                            inject_text(&replacement);
                            let new_len = jukto.last_sent.len() - 1 - consonant_len;
                            jukto.last_sent.truncate(new_len);
                            jukto.last_sent.push_str(&replacement);
                            handled = true;
                        }

                        if !handled {
                            inject_and_record_classic(&mut jukto, current);
                        }
                        jukto.pending = None;
                        return LRESULT(1);
                    } else {
                        jukto.last_sent.clear();
                        jukto.pending = None;
                        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
                    }
                }
            }

            if !handled {
                // Normal key processing
                if let Some(text) = mapping::translate(mode, key) {
                    if text == "&" {
                        inject_text("&");
                        jukto.last_sent.push_str("&");
                        jukto.pending = Some(Instant::now());
                    } else if let Some((suffix_len, suffix_chars, replacement)) =
                        compose_classic_kar(&jukto.last_sent, text)
                    {
                        replace_classic_suffix(
                            &mut jukto,
                            suffix_len,
                            suffix_chars,
                            replacement.as_str(),
                        );
                    } else if let Some((suffix_len, suffix_chars, fola)) = text
                        .strip_prefix('&')
                        .and_then(|fola_key| compose_classic_fola(&jukto.last_sent, fola_key))
                    {
                        replace_classic_suffix(&mut jukto, suffix_len, suffix_chars, &fola);
                    } else {
                        inject_and_record_classic(&mut jukto, text);
                    }
                    return LRESULT(1);
                } else {
                    jukto.last_sent.clear();
                    jukto.pending = None;
                }
            }
        } else if let Some(text) = mapping::translate(mode, key) {
            inject_text(text);
            return LRESULT(1);
        }
    }

    unsafe { CallNextHookEx(None, code, w_param, l_param) }
}

fn compose_classic_kar(
    buffer: &str,
    kar: &str,
) -> Option<(usize, usize, mapping::ClassicKarReplacement)> {
    mapping::get_suffix_consonant(buffer).and_then(|consonant| {
        let replacement = mapping::bijoy_classic_contextual_kar(consonant, kar)?;
        Some((consonant.len(), consonant.chars().count(), replacement))
    })
}

fn compose_classic_fola(buffer: &str, current: &str) -> Option<(usize, usize, String)> {
    mapping::get_suffix_consonant(buffer).and_then(|consonant| {
        let replacement = mapping::bijoy_classic_jukto(consonant, current)
            .map(str::to_owned)
            .or_else(|| mapping::bijoy_classic_fola(consonant, current))?;
        Some((consonant.len(), consonant.chars().count(), replacement))
    })
}

fn replace_classic_suffix(
    jukto: &mut JuktoState,
    suffix_len: usize,
    suffix_chars: usize,
    replacement: &str,
) {
    for _ in 0..suffix_chars {
        inject_backspace();
    }

    inject_text(replacement);
    let new_len = jukto.last_sent.len() - suffix_len;
    jukto.last_sent.truncate(new_len);
    jukto.last_sent.push_str(replacement);
}

fn inject_and_record_classic(jukto: &mut JuktoState, text: &str) {
    let final_text = if jukto.last_sent.is_empty() {
        text
    } else {
        match text {
            "†" => "‡",
            "ˆ" => "‰",
            _ => text,
        }
    };
    inject_text(final_text);
    jukto.last_sent.push_str(final_text);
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

fn is_modifier_key(vk: u32) -> bool {
    matches!(
        vk,
        0x10 | 0x11 | 0x12 | 0x5B | 0x5C | 0xA0 | 0xA1 | 0xA2 | 0xA3 | 0xA4 | 0xA5
    )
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
