//! Windows registry read helpers for Mremoteng.

pub const APP_KEY: &str = "Software\\Mremoteng\\Mremoteng";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mremoteng";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mremoteng") },
        RegValue { name: "Version",     value: String::from("v1.7.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mremoteng") },
        RegValue { name: "Publisher",       value: String::from("Mremoteng") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mremoteng\\uninstall.exe\"") },
    ]
}
