//! Windows registry read helpers for Amber.

pub const APP_KEY: &str = "Software\\Amber\\Amber";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Amber";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Amber") },
        RegValue { name: "Version",     value: String::from("v3.3.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Amber") },
        RegValue { name: "Publisher",       value: String::from("Amber") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Amber\\uninstall.exe\"") },
    ]
}
