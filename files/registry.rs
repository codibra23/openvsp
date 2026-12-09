//! Windows registry read helpers for Openvsp.

pub const APP_KEY: &str = "Software\\Openvsp\\Openvsp";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Openvsp";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Openvsp") },
        RegValue { name: "Version",     value: String::from("v4.4.25") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Openvsp") },
        RegValue { name: "Publisher",       value: String::from("Openvsp") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Openvsp\\uninstall.exe\"") },
    ]
}
