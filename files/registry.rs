//! Windows registry read helpers for Arturia Chorus Jun 6.

pub const APP_KEY: &str = "Software\\Arturia\\Arturia Chorus Jun 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arturia Chorus Jun 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arturia Chorus Jun 6") },
        RegValue { name: "Version",     value: String::from("v1.8.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arturia Chorus Jun 6") },
        RegValue { name: "Publisher",       value: String::from("Arturia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arturia Chorus Jun 6\\uninstall.exe\"") },
    ]
}
