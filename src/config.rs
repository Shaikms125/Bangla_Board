use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{Context, Result};
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const SETTINGS_KEY: &str = r"Software\BanglaBoard";
const APP_NAME: &str = "BanglaBoard";
const UNICODE_REF_KEY: &str = "UnicodeRefAfter";
const BLACKLIST_KEY: &str = "Blacklist";

static FILE_LOCK: Mutex<()> = Mutex::new(());

#[derive(serde::Serialize, serde::Deserialize, Default, Debug, Clone)]
struct AppSettings {
    unicode_ref_after: bool,
    blacklist: Vec<String>,
    #[serde(default = "default_last_non_english_mode")]
    last_non_english_mode: u8,
}

fn default_last_non_english_mode() -> u8 {
    0 // TypingMode::Unicode
}

pub fn is_startup_enabled() -> Result<bool> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let run = hkcu
        .open_subkey(RUN_KEY)
        .context("failed to open HKCU Run registry key")?;

    Ok(run.get_value::<String, _>(APP_NAME).is_ok())
}

pub fn set_startup_enabled(enabled: bool) -> Result<()> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run, _) = hkcu
        .create_subkey(RUN_KEY)
        .context("failed to create/open HKCU Run registry key")?;

    if enabled {
        let exe = startup_command()?;
        run.set_value(APP_NAME, &exe)
            .context("failed to write startup registry value")?;
    } else {
        let _ = run.delete_value(APP_NAME);
    }

    Ok(())
}

fn current_exe_quoted() -> Result<String> {
    let exe: PathBuf = env::current_exe().context("failed to locate current executable")?;
    Ok(format!("\"{}\"", exe.display()))
}

fn startup_command() -> Result<String> {
    Ok(format!("{} --start-in-tray", current_exe_quoted()?))
}

fn config_path() -> Result<PathBuf> {
    let appdata = env::var("APPDATA").context("APPDATA environment variable not set")?;
    let dir = PathBuf::from(appdata).join("BanglaBoard");
    Ok(dir.join("config.json"))
}

fn load_settings() -> Result<AppSettings> {
    let _lock = FILE_LOCK.lock().unwrap();
    let path = config_path()?;

    if path.exists() {
        let data = fs::read_to_string(&path)
            .context("failed to read settings file")?;
        let settings = serde_json::from_str(&data)
            .context("failed to deserialize settings JSON")?;
        Ok(settings)
    } else {
        // Safe, direct registry read (no recursion)
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let mut unicode_ref_after = false;
        let mut blacklist = Vec::new();

        if let Ok(settings_key) = hkcu.open_subkey(SETTINGS_KEY) {
            let val: u32 = settings_key.get_value(UNICODE_REF_KEY).unwrap_or(0);
            unicode_ref_after = val != 0;

            let val_str: String = settings_key.get_value(BLACKLIST_KEY).unwrap_or_default();
            if !val_str.is_empty() {
                blacklist = val_str.split(',').map(|s| s.to_string()).collect();
            }
        }

        let settings = AppSettings {
            unicode_ref_after,
            blacklist,
            last_non_english_mode: 0,
        };

        // Create directory and save initial settings file
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .context("failed to create config directory")?;
        }
        let data = serde_json::to_string_pretty(&settings)
            .context("failed to serialize default settings to JSON")?;
        fs::write(&path, data)
            .context("failed to write initial settings file")?;

        // Clean up old registry key
        let _ = hkcu.delete_subkey_all(SETTINGS_KEY);

        Ok(settings)
    }
}

fn save_settings(settings: &AppSettings) -> Result<()> {
    let _lock = FILE_LOCK.lock().unwrap();
    let path = config_path()?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .context("failed to create config directory")?;
    }

    let data = serde_json::to_string_pretty(settings)
        .context("failed to serialize settings to JSON")?;
    fs::write(&path, data)
        .context("failed to write settings file")?;

    Ok(())
}

pub fn is_unicode_ref_after_enabled() -> Result<bool> {
    let settings = load_settings()?;
    Ok(settings.unicode_ref_after)
}

pub fn set_unicode_ref_after_enabled(enabled: bool) -> Result<()> {
    let mut settings = load_settings()?;
    settings.unicode_ref_after = enabled;
    save_settings(&settings)
}

pub fn get_blacklist() -> Result<Vec<String>> {
    let settings = load_settings()?;
    Ok(settings.blacklist)
}

pub fn set_blacklist(blacklist: &[String]) -> Result<()> {
    let mut settings = load_settings()?;
    settings.blacklist = blacklist.to_vec();
    save_settings(&settings)
}

pub fn get_last_non_english_mode() -> Result<crate::app::TypingMode> {
    let settings = load_settings()?;
    Ok(crate::app::TypingMode::from_u8(settings.last_non_english_mode))
}

pub fn set_last_non_english_mode(mode: crate::app::TypingMode) -> Result<()> {
    let mut settings = load_settings()?;
    settings.last_non_english_mode = mode as u8;
    save_settings(&settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::TypingMode;

    #[test]
    fn test_last_non_english_mode_persistence() {
        let original_mode = get_last_non_english_mode().unwrap_or(TypingMode::Unicode);

        // Set to Classic
        set_last_non_english_mode(TypingMode::Classic).unwrap();
        assert_eq!(get_last_non_english_mode().unwrap(), TypingMode::Classic);

        // Set to Unicode
        set_last_non_english_mode(TypingMode::Unicode).unwrap();
        assert_eq!(get_last_non_english_mode().unwrap(), TypingMode::Unicode);

        // Restore original mode to prevent messing up the user's config
        let _ = set_last_non_english_mode(original_mode);
    }
}
