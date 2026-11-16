//! Windows registry read helpers for Fusion 360 Manufacturing.

pub const APP_KEY: &str = "Software\\Fusion\\Fusion 360 Manufacturing";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fusion 360 Manufacturing";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fusion 360 Manufacturing") },
        RegValue { name: "Version",     value: String::from("v4.8.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fusion 360 Manufacturing") },
        RegValue { name: "Publisher",       value: String::from("Fusion") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fusion 360 Manufacturing\\uninstall.exe\"") },
    ]
}
