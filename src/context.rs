use windows::core::Interface;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Com::{
    CoCreateInstance, CLSCTX_INPROC_SERVER,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationTextPattern, TextPatternRangeEndpoint_Start,
    TextPatternRangeEndpoint_End, TextUnit_Character, UIA_TextPatternId,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetGUIThreadInfo, GetWindowThreadProcessId, SendMessageW, GUITHREADINFO,
    WM_GETTEXT, WM_GETTEXTLENGTH,
};

const EM_GETSEL: u32 = 0x00B0;

pub trait ContextProvider {
    fn get_context(&self, length: usize) -> Option<String>;
}

pub struct Win32EditContextProvider;

impl ContextProvider for Win32EditContextProvider {
    fn get_context(&self, length: usize) -> Option<String> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_invalid() {
                return None;
            }

            let thread_id = GetWindowThreadProcessId(hwnd, None);
            let mut gti = GUITHREADINFO::default();
            gti.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;

            if GetGUIThreadInfo(thread_id, &mut gti).is_err() || gti.hwndFocus.is_invalid() {
                return None;
            }

            let focus = gti.hwndFocus;

            // Try EM_GETSEL. Returns (start, end) in low and high word of LRESULT.
            // Note: This only works for standard edit controls, and limits indices to 16-bit.
            let sel = SendMessageW(focus, EM_GETSEL, Some(WPARAM(0)), Some(LPARAM(0)));
            let start_pos = (sel.0 & 0xFFFF) as i32;
            
            if start_pos == 0 {
                return None; // Cannot get text before index 0, or not supported.
            }

            let text_len = SendMessageW(focus, WM_GETTEXTLENGTH, Some(WPARAM(0)), Some(LPARAM(0))).0 as i32;
            if text_len <= 0 || start_pos > text_len {
                return None;
            }

            let fetch_start = std::cmp::max(0, start_pos - length as i32);
            let fetch_len = start_pos - fetch_start;

            if fetch_len <= 0 {
                return None;
            }

            let mut buffer: Vec<u16> = vec![0; (text_len + 1) as usize];
            let copied = SendMessageW(
                focus,
                WM_GETTEXT,
                Some(WPARAM((text_len + 1) as usize)),
                Some(LPARAM(buffer.as_mut_ptr() as isize)),
            )
            .0 as i32;

            if copied <= 0 {
                return None;
            }

            let slice = &buffer[fetch_start as usize..start_pos as usize];
            String::from_utf16(slice).ok()
        }
    }
}

pub struct UiaContextProvider;

impl ContextProvider for UiaContextProvider {
    fn get_context(&self, length: usize) -> Option<String> {
        unsafe {
            // Assume COM is already initialized in the calling thread (e.g. at hook startup).
            let uia: IUIAutomation =
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
            
            let element = uia.GetFocusedElement().ok()?;
            
            let pattern_obj = element.GetCurrentPattern(UIA_TextPatternId).ok()?;
            let text_pattern: IUIAutomationTextPattern = pattern_obj.cast().ok()?;
            
            let selection_array = text_pattern.GetSelection().ok()?;
            let selection_count = selection_array.Length().ok()?;
            if selection_count == 0 {
                return None;
            }
            
            let selection_range = selection_array.GetElement(0).ok()?;
            
            // Clone the range so we don't modify the actual selection
            let range = selection_range.Clone().ok()?;
            
            // Move End to Start to collapse it
            range.MoveEndpointByRange(TextPatternRangeEndpoint_End, &range, TextPatternRangeEndpoint_Start).ok()?;
            
            // Move start backward by `length` characters to cover preceding text
            let moved = range
                .MoveEndpointByUnit(
                    TextPatternRangeEndpoint_Start,
                    TextUnit_Character,
                    -(length as i32),
                )
                .ok()?;
                
            if moved == 0 {
                return None; // Already at the beginning of the text
            }
            
            let text = range.GetText(length as i32).ok()?;
            Some(text.to_string())
        }
    }
}

pub struct FallbackContextProvider;

impl ContextProvider for FallbackContextProvider {
    fn get_context(&self, length: usize) -> Option<String> {
        let win32 = Win32EditContextProvider;
        if let Some(ctx) = win32.get_context(length) {
            if !ctx.trim().is_empty() {
                return Some(ctx);
            }
        }

        let uia = UiaContextProvider;
        if let Some(ctx) = uia.get_context(length) {
            return Some(ctx);
        }

        None
    }
}

pub fn get_context(length: usize) -> Option<String> {
    FallbackContextProvider.get_context(length)
}
