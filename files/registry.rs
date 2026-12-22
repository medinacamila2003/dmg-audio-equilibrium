//! Windows registry read helpers for Dmg Audio Equilibrium.

pub const APP_KEY: &str = "Software\\Dmg\\Dmg Audio Equilibrium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dmg Audio Equilibrium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dmg Audio Equilibrium") },
        RegValue { name: "Version",     value: String::from("v4.9.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dmg Audio Equilibrium") },
        RegValue { name: "Publisher",       value: String::from("Dmg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dmg Audio Equilibrium\\uninstall.exe\"") },
    ]
}
