//! Windows registry read helpers for Phoenix Fd.

pub const APP_KEY: &str = "Software\\Phoenix\\Phoenix Fd";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Phoenix Fd";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Phoenix Fd") },
        RegValue { name: "Version",     value: String::from("v2.9.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Phoenix Fd") },
        RegValue { name: "Publisher",       value: String::from("Phoenix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Phoenix Fd\\uninstall.exe\"") },
    ]
}
