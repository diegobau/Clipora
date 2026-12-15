use std::path::Path;
use crate::PlatformError;

/// Builds the value stored under `HKCU\...\Run\Clipora`. Paths containing spaces
/// are wrapped in double quotes so Windows can launch the executable.
pub fn run_key_value(exe_path: &Path) -> String {
    let value = exe_path.display().to_string();
    if value.contains(char::is_whitespace) {
        format!("\"{value}\"")
    } else {
        value
    }
}

const RUN_KEY_PATH: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "Clipora";

/// Returns true when Clipora is registered to start with Windows.
#[cfg(windows)]
pub fn is_autostart_enabled() -> Result<bool, PlatformError> {
    let exe = std::env::current_exe().map_err(|e| PlatformError::Native(format!("cannot read current exe: {e}")))?;
    let expected = run_key_value(&exe);
    let output = std::process::Command::new("reg")
        .args(["query", RUN_KEY_PATH, "/v", VALUE_NAME])
        .output()
        .map_err(|e| PlatformError::Native(format!("cannot query Run key: {e}")))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout.contains(&expected))
}

/// Registers (enable=true) or removes (enable=false) Clipora from the Windows Run key.
#[cfg(windows)]
pub fn set_autostart(enable: bool) -> Result<(), PlatformError> {
    if enable && cfg!(debug_assertions) {
        return Err(PlatformError::Unavailable("Cannot enable autostart from a debug build; use the installed or release build instead."));
    }
    let exe = std::env::current_exe().map_err(|e| PlatformError::Native(format!("cannot read current exe: {e}")))?;
    if enable {
        let value = run_key_value(&exe);
        let output = std::process::Command::new("reg")
            .args(["add", RUN_KEY_PATH, "/v", VALUE_NAME, "/t", "REG_SZ", "/d", &value, "/f"])
            .output()
            .map_err(|e| PlatformError::Native(format!("cannot add Run value: {e}")))?;
        if !output.status.success() {
            return Err(PlatformError::Native(format!("reg add failed: {}", String::from_utf8_lossy(&output.stderr))));
        }
    } else {
        let output = std::process::Command::new("reg")
            .args(["delete", RUN_KEY_PATH, "/v", VALUE_NAME, "/f"])
            .output()
            .map_err(|e| PlatformError::Native(format!("cannot delete Run value: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            // "The system was unable to find the specified registry key or value" means already absent.
            if stderr.contains("Unable to find") { return Ok(()); }
            return Err(PlatformError::Native(format!("reg delete failed: {stderr}")));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> Result<bool, PlatformError> {
    Err(PlatformError::Unavailable("autostart is only available on Windows".into()))
}

#[cfg(not(windows))]
pub fn set_autostart(_: bool) -> Result<(), PlatformError> {
    Err(PlatformError::Unavailable("autostart is only available on Windows".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(windows, debug_assertions))]
    #[test]
    fn debug_build_rejects_enabling_autostart() {
        let error = set_autostart(true).unwrap_err();
        assert_eq!(error.to_string(), "Cannot enable autostart from a debug build; use the installed or release build instead.");
    }

    #[test]
    fn quotes_executable_path_with_spaces() {
        assert_eq!(run_key_value(Path::new(r"C:\Program Files\Clipora\clipora.exe")), r#""C:\Program Files\Clipora\clipora.exe""#);
    }

    #[test]
    fn leaves_path_without_spaces_untouched() {
        assert_eq!(run_key_value(Path::new(r"C:\Clipora\clipora.exe")), r"C:\Clipora\clipora.exe");
    }
}
