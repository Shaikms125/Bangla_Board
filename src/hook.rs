use std::mem::size_of;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use unicode_segmentation::UnicodeSegmentation;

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
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT,
    LLKHF_INJECTED, MSG, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL,
    WM_KEYDOWN, WM_SYSKEYDOWN, GetWindowThreadProcessId, HHOOK,
    EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT
};
use windows::Win32::UI::Accessibility::{
    SetWinEventHook, HWINEVENTHOOK
};
use windows::Win32::System::ProcessStatus::GetModuleFileNameExW;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ};
use windows::Win32::Foundation::HWND;

use crate::app::{AppHandle, SharedMode, TypingMode};
use crate::mapping::{self, KeyStroke};

static HOOK_CONTEXT: OnceCell<HookContext> = OnceCell::new();

struct BufferedEvent {
    event: KBDLLHOOKSTRUCT,
}

static INJECTING_REF: AtomicBool = AtomicBool::new(false);
static KEY_BUFFER: Mutex<Vec<BufferedEvent>> = Mutex::new(Vec::new());

/// Virtual-key codes for navigation keys
const VK_LEFT: u32 = 0x25;
const VK_RIGHT: u32 = 0x27;
const VK_UP: u32 = 0x26;
const VK_DOWN: u32 = 0x28;
const VK_HOME: u32 = 0x24;
const VK_END: u32 = 0x23;
const VK_PRIOR: u32 = 0x21; // PageUp
const VK_NEXT: u32 = 0x22;  // PageDown
const VK_DELETE: u32 = 0x2E;
const VK_SPACE: u32 = 0x20;
const VK_RETURN: u32 = 0x0D;
const VK_TAB: u32 = 0x09;

struct JuktoState {
    /// Stores the currently typed word. Buffer clears on space or moving out of bounds.
    last_sent: String,
    /// How many characters the cursor is left of the buffer end (0 = at end).
    cursor_offset: usize,
    last_window: isize,
    pending_hasanta: bool,
}

impl JuktoState {
    /// Clear the buffer and all pending state. Called on window/mode changes.
    fn reset_buffer(&mut self) {
        self.last_sent.clear();
        self.cursor_offset = 0;
        self.pending_hasanta = false;
    }



    /// Handle Backspace accounting for cursor offset.
    /// Returns true if the key should be consumed.
    fn handle_backspace(&mut self) -> bool {
        if self.cursor_offset > 0 {
            // Cursor is somewhere inside the buffer — delete grapheme before cursor
            let byte_idx = self.cursor_byte_index();
            let graphemes: Vec<(usize, &str)> = self.last_sent[..byte_idx].grapheme_indices(true).collect();
            if let Some((prev_idx, _)) = graphemes.last() {
                self.last_sent.replace_range(*prev_idx..byte_idx, "");
            }
            // Pass through to system for actual backspace
            return false;
        }

        // At end — normal pop grapheme
        let len = self.last_sent.len();
        if let Some((last_idx, _)) = self.last_sent.grapheme_indices(true).last() {
            self.last_sent.replace_range(last_idx..len, "");
        }
        false
    }

    /// Handle Left Arrow: move cursor left in buffer.
    fn handle_left(&mut self) {
        let grapheme_count = self.last_sent.graphemes(true).count();
        if self.cursor_offset < grapheme_count {
            self.cursor_offset += 1;
        } else {
            self.reset_buffer();
        }
    }

    /// Handle Right Arrow: move cursor right in buffer.
    fn handle_right(&mut self) {
        if self.cursor_offset > 0 {
            self.cursor_offset -= 1;
        } else {
            self.reset_buffer();
        }
    }

    /// Get the byte index in the buffer where the cursor currently sits.
    fn cursor_byte_index(&self) -> usize {
        let graphemes: Vec<(usize, &str)> = self.last_sent.grapheme_indices(true).collect();
        let target_idx = graphemes.len().saturating_sub(self.cursor_offset);
        graphemes
            .get(target_idx)
            .map(|(i, _)| *i)
            .unwrap_or(self.last_sent.len())
    }

    /// Check if cursor is at the end of the buffer.
    fn is_at_end(&self) -> bool {
        self.cursor_offset == 0
    }
}

struct HookContext {
    mode: Arc<SharedMode>,
    app: AppHandle,
    jukto: Mutex<JuktoState>,
    hook_handle: Mutex<Option<isize>>,
    hinstance: isize,
}

pub fn start(mode: Arc<SharedMode>, app: AppHandle) -> thread::JoinHandle<Result<()>> {
    thread::Builder::new()
        .name("keyboard-hook".to_owned())
        .spawn(move || run_hook_thread(mode, app))
        .expect("failed to spawn keyboard hook thread")
}

fn run_hook_thread(mode: Arc<SharedMode>, app: AppHandle) -> Result<()> {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        ).ok();
    }

    let module = unsafe { GetModuleHandleW(None).context("GetModuleHandleW failed")? };

    let _ = HOOK_CONTEXT.set(HookContext {
        mode,
        app,
        jukto: Mutex::new(JuktoState {
            last_sent: String::new(),
            cursor_offset: 0,
            last_window: 0,
            pending_hasanta: false,
        }),
        hook_handle: Mutex::new(None),
        hinstance: module.0 as isize,
    });

    let hook = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(keyboard_proc),
            Some(HINSTANCE(module.0)),
            0,
        )
    }
    .context("SetWindowsHookExW(WH_KEYBOARD_LL) failed")?;

    if let Some(context) = HOOK_CONTEXT.get() {
        if let Ok(mut handle) = context.hook_handle.try_lock() {
            *handle = Some(hook.0 as isize);
        }
    }

    let _event_hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };

    // Background thread to poll mouse clicks — reset buffer for both modes
    thread::spawn(|| {
        loop {
            if let Some(context) = HOOK_CONTEXT.get() {
                let mode = context.mode.get();
                if mode == TypingMode::Classic || mode == TypingMode::Unicode {
                    let l_btn = unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) };
                    let r_btn = unsafe { GetAsyncKeyState(VK_RBUTTON.0 as i32) };
                    let m_btn = unsafe { GetAsyncKeyState(VK_MBUTTON.0 as i32) };

                    if (l_btn as u16 & 0x8000) != 0
                        || (r_btn as u16 & 0x8000) != 0
                        || (m_btn as u16 & 0x8000) != 0
                    {
                        if let Ok(mut jukto) = context.jukto.try_lock() {
                            jukto.reset_buffer();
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

unsafe extern "system" fn win_event_proc(
    _h_win_event_hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _id_event_thread: u32,
    _dwms_event_time: u32,
) {
    if event != EVENT_SYSTEM_FOREGROUND {
        return;
    }

    if let Some(context) = HOOK_CONTEXT.get() {
        if let Ok(mut jukto) = context.jukto.try_lock() {
            let current_window = hwnd.0 as isize;
            if current_window != jukto.last_window {
                jukto.last_window = current_window;
                jukto.reset_buffer();
            }
        }

        let mut blacklisted = false;
        let mut pid: u32 = 0;
        let _ = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid != 0 {
            if let Ok(h_process) = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid) } {
                let mut buf = [0u16; 1024];
                let len = unsafe { GetModuleFileNameExW(Some(h_process), None, &mut buf) };
                if len > 0 {
                    let path = String::from_utf16_lossy(&buf[..len as usize]);
                    if let Some(filename) = std::path::Path::new(&path).file_name().and_then(|n| n.to_str()) {
                        let filename_lower = filename.to_lowercase();
                        if let Ok(blacklist) = context.app.blacklist().try_lock() {
                            for entry in blacklist.iter() {
                                if entry.to_lowercase() == filename_lower {
                                    blacklisted = true;
                                    break;
                                }
                            }
                        }
                    }
                }
                let _ = unsafe { windows::Win32::Foundation::CloseHandle(h_process) };
            }
        }

        if let Ok(mut hook_handle) = context.hook_handle.try_lock() {
            if blacklisted {
                if let Some(hook_isize) = hook_handle.take() {
                    let _ = unsafe { UnhookWindowsHookEx(HHOOK(hook_isize as *mut _)) };
                }
            } else {
                if hook_handle.is_none() {
                    if let Ok(hook) = unsafe {
                        SetWindowsHookExW(
                            WH_KEYBOARD_LL,
                            Some(keyboard_proc),
                            Some(windows::Win32::Foundation::HINSTANCE(context.hinstance as *mut _)),
                            0,
                        )
                    } {
                        *hook_handle = Some(hook.0 as isize);
                    }
                }
            }
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
    }

    let event = unsafe { *(l_param.0 as *const KBDLLHOOKSTRUCT) };

    // 1. If it's our hook's final output (marked with 0xBEEF), bypass completely.
    if event.dwExtraInfo == 0xBEEF {
        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
    }

    // 2. If it is a replayed event (marked with 0x1234), we do NOT buffer it,
    //    and we let it pass through to the rest of the hook.
    let is_replayed = event.dwExtraInfo == 0x1234;

    // 3. If we are currently injecting a Ref sequence:
    //    If it's NOT a replayed event, we must swallow and buffer it.
    if INJECTING_REF.load(Ordering::SeqCst) && !is_replayed {
        if let Ok(mut buffer) = KEY_BUFFER.lock() {
            buffer.push(BufferedEvent {
                event,
            });
        }
        return LRESULT(1);
    }

    // 4. If it's another injected event (not ours and not replayed), bypass.
    if event.flags.contains(LLKHF_INJECTED) && !is_replayed {
        return unsafe { CallNextHookEx(None, code, w_param, l_param) };
    }

    // 5. Bypass key release (keyup) events for normal translation (only handle keydown)
    let is_key_down = w_param.0 as u32 == WM_KEYDOWN || w_param.0 as u32 == WM_SYSKEYDOWN;
    if !is_key_down {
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

        // ------ Global key tracking (arrow keys, cursor movement) ------
        if mode == TypingMode::Classic || mode == TypingMode::Unicode {
            let mut jukto = context.jukto.lock().unwrap();

            // Handle cursor movement keys
            match event.vkCode {
                VK_LEFT | VK_RIGHT => {
                    let is_left = event.vkCode == VK_LEFT;
                    if jukto.pending_hasanta {
                        jukto.pending_hasanta = false;
                        inject_text("্");
                        jukto.last_sent.push_str("্");
                        inject_raw_event(&event);
                        if is_left { jukto.handle_left(); } else { jukto.handle_right(); }
                        return LRESULT(1);
                    }
                    if is_left { jukto.handle_left(); } else { jukto.handle_right(); }
                    return unsafe { CallNextHookEx(None, code, w_param, l_param) };
                }
                VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_DELETE => {
                    if jukto.pending_hasanta {
                        jukto.pending_hasanta = false;
                        inject_text("্");
                        inject_raw_event(&event);
                        jukto.reset_buffer();
                        return LRESULT(1);
                    }
                    jukto.reset_buffer();
                    return unsafe { CallNextHookEx(None, code, w_param, l_param) };
                }
                VK_RETURN | VK_TAB | VK_SPACE => {
                    if jukto.pending_hasanta {
                        jukto.pending_hasanta = false;
                        inject_text("্");
                        jukto.last_sent.push_str("্");
                        inject_raw_event(&event);
                        jukto.reset_buffer();
                        return LRESULT(1);
                    }
                    jukto.reset_buffer();
                    return unsafe { CallNextHookEx(None, code, w_param, l_param) };
                }
                _ if event.vkCode == VK_BACK.0 as u32 => {
                    if jukto.pending_hasanta {
                        jukto.pending_hasanta = false;
                        return LRESULT(1);
                    }
                    let consumed = jukto.handle_backspace();
                    if consumed {
                        return LRESULT(1);
                    }
                    return unsafe { CallNextHookEx(None, code, w_param, l_param) };
                }
                _ => {}
            }

            // For non-Bangla keys (like letters in English), reset cursor tracking
            // but keep buffer for context. Only full reset on non-printable non-mode keys.
            if mode != TypingMode::English {
                // Don't reset for Bangla-mode keys — they'll be handled below
            }
        }

        // ------ Mode-specific processing ------
        if mode == TypingMode::Classic {
            let mut jukto = context.jukto.lock().unwrap();

            // Normal key processing
            if let Some(text) = mapping::translate(mode, key) {
                let cursor_idx = jukto.cursor_byte_index();
                if cursor_idx == 0 {
                    if let Some(ctx) = crate::context::get_context(5) {
                        jukto.last_sent.insert_str(0, &ctx);
                    }
                }

                if text == "&" {
                    // Hasanta — just insert it
                    inject_text("&");
                    let cursor_idx = jukto.cursor_byte_index();
                    jukto.last_sent.insert(cursor_idx, '&');
                } else {
                    let cursor_idx = jukto.cursor_byte_index();
                    let prefix = &jukto.last_sent[..cursor_idx];
                    
                    // Check if we can compose a jukto borno or hasanta vowel
                    if prefix.ends_with('&') {
                        if let Some(independent_vowel) = mapping::bijoy_classic_hasanta_vowel(key) {
                            inject_backspace();
                            inject_text(independent_vowel);
                            let hasanta_pos = cursor_idx.saturating_sub(1);
                            jukto.last_sent.replace_range(hasanta_pos..cursor_idx, independent_vowel);
                            return LRESULT(1);
                        }

                        let hasanta_len = "&".len();
                        let prefix_end = cursor_idx.saturating_sub(hasanta_len);
                        let consonant_prefix = &jukto.last_sent[..prefix_end];
                        
                        if let Some(consonant) = mapping::get_suffix_consonant(consonant_prefix) {
                            let test_current = text.strip_prefix('&').unwrap_or(text);
                            let replacement =
                                mapping::bijoy_classic_jukto(consonant, test_current)
                                    .map(str::to_owned)
                                    .or_else(|| {
                                        mapping::bijoy_classic_fola(consonant, test_current)
                                    });

                            if let Some(replacement) = replacement {
                                let consonant_chars = consonant.chars().count();
                                for _ in 0..=consonant_chars {
                                    inject_backspace();
                                }
                                inject_text(&replacement);
                                let start_idx = cursor_idx.saturating_sub(hasanta_len + consonant.len());
                                jukto.last_sent.replace_range(start_idx..cursor_idx, &replacement);
                                return LRESULT(1);
                            }
                        }
                    }

                    // Fallback to normal composition
                    if let Some((suffix_len, suffix_chars, replacement)) =
                        compose_classic_kar(prefix, text)
                    {
                        replace_classic_suffix(
                            &mut jukto,
                            cursor_idx,
                            suffix_len,
                            suffix_chars,
                            replacement.as_str(),
                        );
                    } else if let Some((suffix_len, suffix_chars, fola)) = text
                        .strip_prefix('&')
                        .and_then(|fola_key| compose_classic_fola(prefix, fola_key))
                    {
                        replace_classic_suffix(&mut jukto, cursor_idx, suffix_len, suffix_chars, &fola);
                    } else {
                        inject_and_record_classic(&mut jukto, text);
                    }
                }
                return LRESULT(1);
            } else {
                // Non-mapped key — reset buffer
                jukto.reset_buffer();
            }
        } else if let Some(mut text) = mapping::translate(mode, key) {
            // Unicode mode with hasanta → vowel support
            let mut jukto = context.jukto.lock().unwrap();

            let mut prefix_hasanta = false;
            if jukto.pending_hasanta {
                jukto.pending_hasanta = false;
                if let Some(independent_vowel) = mapping::bijoy_unicode_hasanta_vowel(key) {
                    text = independent_vowel;
                } else {
                    prefix_hasanta = true;
                }
            }

            // Ref Logic (Shift + A -> র্)
            if text == "র্" && context.mode.is_unicode_ref_after() {
                if prefix_hasanta {
                    inject_text("্");
                    let cursor_idx = jukto.cursor_byte_index();
                    if jukto.is_at_end() {
                        jukto.last_sent.push_str("্");
                    } else {
                        jukto.last_sent.insert_str(cursor_idx, "্");
                    }
                }

                let lshift_down = is_down(VK_LSHIFT.0);
                let rshift_down = is_down(VK_RSHIFT.0);
                let text_val = text.to_string();

                let cursor_idx = jukto.cursor_byte_index();
                if let Some((prev_char_idx, _)) = jukto.last_sent[..cursor_idx]
                    .grapheme_indices(true)
                    .last()
                {
                    jukto.last_sent.insert_str(prev_char_idx, text);
                } else {
                    jukto.last_sent.insert_str(0, text);
                }

                let run_injection = move |lshift: bool, rshift: bool, t: String| {
                    let mut inputs = Vec::new();
                    let push_key = |inputs: &mut Vec<INPUT>, vk: u16, key_up: bool| {
                        let mut flags = 0;
                        if key_up {
                            flags |= KEYEVENTF_KEYUP.0;
                        }
                        let is_extended = matches!(
                            vk as u32,
                            0x25 | 0x27 | 0x26 | 0x28 | 0x24 | 0x23 | 0x21 | 0x22 | 0x2E
                        );
                        if is_extended {
                            flags |= windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY.0;
                        }
                        let scan_code = unsafe {
                            windows::Win32::UI::Input::KeyboardAndMouse::MapVirtualKeyW(
                                vk as u32,
                                windows::Win32::UI::Input::KeyboardAndMouse::MAPVK_VK_TO_VSC,
                            ) as u16
                        };
                        inputs.push(INPUT {
                            r#type: INPUT_KEYBOARD,
                            Anonymous: INPUT_0 {
                                ki: KEYBDINPUT {
                                    wVk: VIRTUAL_KEY(vk),
                                    wScan: scan_code,
                                    dwFlags: KEYBD_EVENT_FLAGS(flags),
                                    time: 0,
                                    dwExtraInfo: 0xBEEF,
                                },
                            },
                        });
                    };

                    if lshift { push_key(&mut inputs, VK_LSHIFT.0, true); }
                    if rshift { push_key(&mut inputs, VK_RSHIFT.0, true); }

                    push_key(&mut inputs, VK_LEFT as u16, false);
                    push_key(&mut inputs, VK_LEFT as u16, true);

                    unsafe {
                        let _ = SendInput(&inputs, size_of::<INPUT>() as i32);
                    }

                    thread::sleep(std::time::Duration::from_millis(25));

                    let mut text_inputs = Vec::new();
                    let push_unicode = |inputs: &mut Vec<INPUT>, unit: u16, key_up: bool| {
                        let mut flags = KEYEVENTF_UNICODE.0;
                        if key_up {
                            flags |= KEYEVENTF_KEYUP.0;
                        }
                        inputs.push(INPUT {
                            r#type: INPUT_KEYBOARD,
                            Anonymous: INPUT_0 {
                                ki: KEYBDINPUT {
                                    wVk: VIRTUAL_KEY(0),
                                    wScan: unit,
                                    dwFlags: KEYBD_EVENT_FLAGS(flags),
                                    time: 0,
                                    dwExtraInfo: 0xBEEF,
                                },
                            },
                        });
                    };

                    for unit in t.encode_utf16() {
                        push_unicode(&mut text_inputs, unit, false);
                        push_unicode(&mut text_inputs, unit, true);
                    }

                    unsafe {
                        let _ = SendInput(&text_inputs, size_of::<INPUT>() as i32);
                    }

                    thread::sleep(std::time::Duration::from_millis(25));

                    let mut end_inputs = Vec::new();
                    push_key(&mut end_inputs, VK_RIGHT as u16, false);
                    push_key(&mut end_inputs, VK_RIGHT as u16, true);

                    if lshift { push_key(&mut end_inputs, VK_LSHIFT.0, false); }
                    if rshift { push_key(&mut end_inputs, VK_RSHIFT.0, false); }

                    unsafe {
                        let _ = SendInput(&end_inputs, size_of::<INPUT>() as i32);
                    }
                };

                if is_replayed {
                    run_injection(lshift_down, rshift_down, text_val);
                } else {
                    INJECTING_REF.store(true, Ordering::SeqCst);
                    if let Ok(mut buffer) = KEY_BUFFER.lock() {
                        buffer.clear();
                    }

                    thread::spawn(move || {
                        run_injection(lshift_down, rshift_down, text_val);

                        loop {
                            let mut next_batch = Vec::new();
                            if let Ok(mut buffer) = KEY_BUFFER.lock() {
                                if buffer.is_empty() {
                                    INJECTING_REF.store(false, Ordering::SeqCst);
                                    break;
                                }
                                next_batch = std::mem::take(&mut *buffer);
                            }

                            for buffered in next_batch {
                                replay_raw_event(&buffered.event);
                            }
                        }
                    });
                }

                return LRESULT(1);
            }

            if text == "্" {
                if prefix_hasanta {
                    inject_text("্");
                    let cursor_idx = jukto.cursor_byte_index();
                    if jukto.is_at_end() {
                        jukto.last_sent.push_str("্");
                    } else {
                        jukto.last_sent.insert_str(cursor_idx, "্");
                    }
                }
                jukto.pending_hasanta = true;
                return LRESULT(1);
            }

            if prefix_hasanta {
                inject_text("্");
                let cursor_idx = jukto.cursor_byte_index();
                if jukto.is_at_end() {
                    jukto.last_sent.push_str("্");
                } else {
                    jukto.last_sent.insert_str(cursor_idx, "্");
                }
            }

            // Normal text append/insert
            let cursor_idx = jukto.cursor_byte_index();
            if jukto.is_at_end() {
                inject_text(text);
                jukto.last_sent.push_str(text);
            } else {
                inject_text(text);
                jukto.last_sent.insert_str(cursor_idx, text);
            }
            return LRESULT(1);
        } else if mode == TypingMode::Unicode {
            let mut jukto = context.jukto.lock().unwrap();
            if jukto.pending_hasanta {
                jukto.pending_hasanta = false;
                inject_text("্");
                let cursor_idx = jukto.cursor_byte_index();
                if jukto.is_at_end() {
                    jukto.last_sent.push_str("্");
                } else {
                    jukto.last_sent.insert_str(cursor_idx, "্");
                }
                inject_raw_event(&event);
                jukto.reset_buffer();
                return LRESULT(1);
            }
            jukto.reset_buffer();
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
    cursor_idx: usize,
    suffix_len: usize,
    suffix_chars: usize,
    replacement: &str,
) {
    for _ in 0..suffix_chars {
        inject_backspace();
    }

    inject_text(replacement);
    let start_idx = cursor_idx.saturating_sub(suffix_len);
    jukto.last_sent.replace_range(start_idx..cursor_idx, replacement);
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
    let cursor_idx = jukto.cursor_byte_index();
    jukto.last_sent.insert_str(cursor_idx, final_text);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModeShortcut {
    ToggleEnglishUnicode,
    ToggleClassic,
}

fn next_mode_for_shortcut(current: TypingMode, shortcut: ModeShortcut) -> TypingMode {
    match shortcut {
        ModeShortcut::ToggleEnglishUnicode => match current {
            TypingMode::English => TypingMode::Unicode,
            TypingMode::Unicode => TypingMode::English,
            TypingMode::Classic => TypingMode::English,
        },
        ModeShortcut::ToggleClassic => match current {
            TypingMode::Classic => TypingMode::English,
            TypingMode::English | TypingMode::Unicode => TypingMode::Classic,
        },
    }
}

fn handle_mode_hotkey(context: &HookContext, vk: u32) -> bool {
    let ctrl = is_down(VK_CONTROL.0) || is_down(VK_LCONTROL.0) || is_down(VK_RCONTROL.0);
    let alt = is_down(VK_MENU.0) || is_down(VK_LMENU.0) || is_down(VK_RMENU.0);

    let shortcut = if ctrl && alt {
        match vk {
            0x56 => Some(ModeShortcut::ToggleEnglishUnicode),
            0x42 => Some(ModeShortcut::ToggleClassic),
            _ => None,
        }
    } else {
        None
    };

    if let Some(shortcut) = shortcut {
        context
            .app
            .set_mode(next_mode_for_shortcut(context.mode.get(), shortcut));
        return true;
    }

    false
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
    let lshift_down = is_down(VK_LSHIFT.0);
    let rshift_down = is_down(VK_RSHIFT.0);

    let mut inputs = Vec::new();

    let mut push_key = |vk: u16, key_up: bool| {
        let mut flags = 0;
        if key_up {
            flags |= KEYEVENTF_KEYUP.0;
        }
        let scan_code = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::MapVirtualKeyW(vk as u32, windows::Win32::UI::Input::KeyboardAndMouse::MAPVK_VK_TO_VSC) as u16 };
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(vk),
                    wScan: scan_code,
                    dwFlags: KEYBD_EVENT_FLAGS(flags),
                    time: 0,
                    dwExtraInfo: 0xBEEF,
                },
            },
        });
    };

    // 1. Lift Shift
    if lshift_down {
        push_key(VK_LSHIFT.0, true);
    }
    if rshift_down {
        push_key(VK_RSHIFT.0, true);
    }

    // 2. Backspace down and up
    push_key(VK_BACK.0, false);
    push_key(VK_BACK.0, true);

    // 3. Restore Shift
    if lshift_down {
        push_key(VK_LSHIFT.0, false);
    }
    if rshift_down {
        push_key(VK_RSHIFT.0, false);
    }

    unsafe {
        let _ = SendInput(&inputs, size_of::<INPUT>() as i32);
    }
}

#[allow(dead_code)]
fn inject_vk(vk: VIRTUAL_KEY) {
    let is_extended = matches!(
        vk.0 as u32,
        0x25 | 0x27 | 0x26 | 0x28 | 0x24 | 0x23 | 0x21 | 0x22 | 0x2E // Left, Right, Up, Down, Home, End, Prior, Next, Delete
    );
    let mut ext_flag = 0;
    if is_extended {
        ext_flag |= windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY.0;
    }

    let scan_code = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::MapVirtualKeyW(vk.0 as u32, windows::Win32::UI::Input::KeyboardAndMouse::MAPVK_VK_TO_VSC) as u16 };

    let down = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan_code,
                dwFlags: KEYBD_EVENT_FLAGS(ext_flag),
                time: 0,
                dwExtraInfo: 0xBEEF,
            },
        },
    };

    let up = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan_code,
                dwFlags: KEYBD_EVENT_FLAGS(ext_flag | KEYEVENTF_KEYUP.0),
                time: 0,
                dwExtraInfo: 0xBEEF,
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
                dwExtraInfo: 0xBEEF,
            },
        },
    };

    unsafe {
        let _ = SendInput(&[input], size_of::<INPUT>() as i32);
    }
}

#[allow(dead_code)]
fn inject_modifier(vk: u16, key_up: bool) {
    let flags = if key_up { windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_KEYUP.0 } else { 0 };
    let scan_code = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::MapVirtualKeyW(vk as u32, windows::Win32::UI::Input::KeyboardAndMouse::MAPVK_VK_TO_VSC) as u16 };
    let input = INPUT {
        r#type: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_KEYBOARD,
        Anonymous: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
            ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(vk),
                wScan: scan_code,
                dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::KEYBD_EVENT_FLAGS(flags),
                time: 0,
                dwExtraInfo: 0xBEEF,
            },
        },
    };
    unsafe {
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::SendInput(&[input], size_of::<INPUT>() as i32);
    }
}

fn inject_raw_event(event: &KBDLLHOOKSTRUCT) {
    let mut flags = 0;
    if event.flags.contains(windows::Win32::UI::WindowsAndMessaging::LLKHF_EXTENDED) {
        flags |= windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY.0;
    }
    if event.flags.contains(windows::Win32::UI::WindowsAndMessaging::LLKHF_UP) {
        flags |= windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_KEYUP.0;
    }
    let input = INPUT {
        r#type: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_KEYBOARD,
        Anonymous: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
            ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(event.vkCode as u16),
                wScan: event.scanCode as u16,
                dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::KEYBD_EVENT_FLAGS(flags),
                time: 0,
                dwExtraInfo: 0xBEEF,
            },
        },
    };
    unsafe {
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::SendInput(
            &[input],
            size_of::<INPUT>() as i32,
        );
    }
}

fn replay_raw_event(event: &KBDLLHOOKSTRUCT) {
    let mut flags = 0;
    if event.flags.contains(windows::Win32::UI::WindowsAndMessaging::LLKHF_EXTENDED) {
        flags |= windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY.0;
    }
    if event.flags.contains(windows::Win32::UI::WindowsAndMessaging::LLKHF_UP) {
        flags |= windows::Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_KEYUP.0;
    }
    let input = INPUT {
        r#type: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_KEYBOARD,
        Anonymous: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
            ki: windows::Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(event.vkCode as u16),
                wScan: event.scanCode as u16,
                dwFlags: windows::Win32::UI::Input::KeyboardAndMouse::KEYBD_EVENT_FLAGS(flags),
                time: 0,
                dwExtraInfo: 0x1234,
            },
        },
    };
    unsafe {
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::SendInput(
            &[input],
            size_of::<INPUT>() as i32,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::{ModeShortcut, next_mode_for_shortcut};
    use crate::app::TypingMode;

    #[test]
    fn ctrl_alt_v_cycles_english_and_unicode() {
        assert_eq!(
            next_mode_for_shortcut(TypingMode::English, ModeShortcut::ToggleEnglishUnicode),
            TypingMode::Unicode
        );
        assert_eq!(
            next_mode_for_shortcut(TypingMode::Unicode, ModeShortcut::ToggleEnglishUnicode),
            TypingMode::English
        );
    }

    #[test]
    fn ctrl_alt_v_exits_classic_to_english() {
        assert_eq!(
            next_mode_for_shortcut(TypingMode::Classic, ModeShortcut::ToggleEnglishUnicode),
            TypingMode::English
        );
    }

    #[test]
    fn ctrl_alt_b_toggles_classic_and_english() {
        assert_eq!(
            next_mode_for_shortcut(TypingMode::English, ModeShortcut::ToggleClassic),
            TypingMode::Classic
        );
        assert_eq!(
            next_mode_for_shortcut(TypingMode::Unicode, ModeShortcut::ToggleClassic),
            TypingMode::Classic
        );
        assert_eq!(
            next_mode_for_shortcut(TypingMode::Classic, ModeShortcut::ToggleClassic),
            TypingMode::English
        );
    }
}
