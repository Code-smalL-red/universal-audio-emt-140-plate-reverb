//! Windows registry read helpers for Universal Audio Emt 140 Plate Reverb.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Emt 140 Plate Reverb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Emt 140 Plate Reverb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Emt 140 Plate Reverb") },
        RegValue { name: "Version",     value: String::from("v4.3.12") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Emt 140 Plate Reverb") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Emt 140 Plate Reverb\\uninstall.exe\"") },
    ]
}
