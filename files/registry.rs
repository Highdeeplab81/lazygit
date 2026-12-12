//! Windows registry read helpers for Lazygit.

pub const APP_KEY: &str = "Software\\Lazygit\\Lazygit";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lazygit";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lazygit") },
        RegValue { name: "Version",     value: String::from("v3.2.9") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lazygit") },
        RegValue { name: "Publisher",       value: String::from("Lazygit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lazygit\\uninstall.exe\"") },
    ]
}
