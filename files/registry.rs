//! Windows registry read helpers for Steinberg Groove Agent 6.

pub const APP_KEY: &str = "Software\\Steinberg\\Steinberg Groove Agent 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steinberg Groove Agent 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Steinberg Groove Agent 6") },
        RegValue { name: "Version",     value: String::from("v3.2.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Steinberg Groove Agent 6") },
        RegValue { name: "Publisher",       value: String::from("Steinberg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Steinberg Groove Agent 6\\uninstall.exe\"") },
    ]
}
