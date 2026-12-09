//! Windows registry read helpers for Sweetscape 010 Editor.

pub const APP_KEY: &str = "Software\\Sweetscape\\Sweetscape 010 Editor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sweetscape 010 Editor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sweetscape 010 Editor") },
        RegValue { name: "Version",     value: String::from("v1.6.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sweetscape 010 Editor") },
        RegValue { name: "Publisher",       value: String::from("Sweetscape") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sweetscape 010 Editor\\uninstall.exe\"") },
    ]
}
