//! Windows registry read helpers for On1 Hdr 2026.

pub const APP_KEY: &str = "Software\\On1\\On1 Hdr 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\On1 Hdr 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\On1 Hdr 2026") },
        RegValue { name: "Version",     value: String::from("v2.7.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("On1 Hdr 2026") },
        RegValue { name: "Publisher",       value: String::from("On1") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\On1 Hdr 2026\\uninstall.exe\"") },
    ]
}
