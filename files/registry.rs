//! Windows registry read helpers for Brainworx Bx Console Ssl 4000 E.

pub const APP_KEY: &str = "Software\\Brainworx\\Brainworx Bx Console Ssl 4000 E";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Brainworx Bx Console Ssl 4000 E";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Brainworx Bx Console Ssl 4000 E") },
        RegValue { name: "Version",     value: String::from("v3.8.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Brainworx Bx Console Ssl 4000 E") },
        RegValue { name: "Publisher",       value: String::from("Brainworx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Brainworx Bx Console Ssl 4000 E\\uninstall.exe\"") },
    ]
}
