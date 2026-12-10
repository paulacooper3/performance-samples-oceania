//! Windows registry read helpers for Performance Samples Oceania.

pub const APP_KEY: &str = "Software\\Performance\\Performance Samples Oceania";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Performance Samples Oceania";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Performance Samples Oceania") },
        RegValue { name: "Version",     value: String::from("v3.1.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Performance Samples Oceania") },
        RegValue { name: "Publisher",       value: String::from("Performance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Performance Samples Oceania\\uninstall.exe\"") },
    ]
}
