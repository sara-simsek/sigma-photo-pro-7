//! Windows registry read helpers for Sigma Photo Pro 7.

pub const APP_KEY: &str = "Software\\Sigma\\Sigma Photo Pro 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sigma Photo Pro 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sigma Photo Pro 7") },
        RegValue { name: "Version",     value: String::from("v3.0.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sigma Photo Pro 7") },
        RegValue { name: "Publisher",       value: String::from("Sigma") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sigma Photo Pro 7\\uninstall.exe\"") },
    ]
}
