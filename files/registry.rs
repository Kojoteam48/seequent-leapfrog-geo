//! Windows registry read helpers for Seequent Leapfrog Geo.

pub const APP_KEY: &str = "Software\\Seequent\\Seequent Leapfrog Geo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Seequent Leapfrog Geo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Seequent Leapfrog Geo") },
        RegValue { name: "Version",     value: String::from("v1.3.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Seequent Leapfrog Geo") },
        RegValue { name: "Publisher",       value: String::from("Seequent") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Seequent Leapfrog Geo\\uninstall.exe\"") },
    ]
}
