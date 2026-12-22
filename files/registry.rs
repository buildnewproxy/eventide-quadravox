//! Windows registry read helpers for Eventide Quadravox.

pub const APP_KEY: &str = "Software\\Eventide\\Eventide Quadravox";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eventide Quadravox";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eventide Quadravox") },
        RegValue { name: "Version",     value: String::from("v4.5.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eventide Quadravox") },
        RegValue { name: "Publisher",       value: String::from("Eventide") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eventide Quadravox\\uninstall.exe\"") },
    ]
}
