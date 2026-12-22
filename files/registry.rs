//! Windows registry read helpers for Klanghelm Dc1A.

pub const APP_KEY: &str = "Software\\Klanghelm\\Klanghelm Dc1A";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Klanghelm Dc1A";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Klanghelm Dc1A") },
        RegValue { name: "Version",     value: String::from("v3.1.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Klanghelm Dc1A") },
        RegValue { name: "Publisher",       value: String::from("Klanghelm") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Klanghelm Dc1A\\uninstall.exe\"") },
    ]
}
