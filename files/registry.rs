//! Windows registry read helpers for Output Rev Xl.

pub const APP_KEY: &str = "Software\\Output\\Output Rev Xl";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Output Rev Xl";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Output Rev Xl") },
        RegValue { name: "Version",     value: String::from("v2.9.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Output Rev Xl") },
        RegValue { name: "Publisher",       value: String::from("Output") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Output Rev Xl\\uninstall.exe\"") },
    ]
}
