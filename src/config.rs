use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result};
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APP_NAME: &str = "BanglaBoard";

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
        let exe = current_exe_quoted()?;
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
