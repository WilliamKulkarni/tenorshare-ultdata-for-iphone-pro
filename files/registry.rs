//! Windows registry read helpers for Tenorshare Ultdata For Iphone Pro.

pub const APP_KEY: &str = "Software\\Tenorshare\\Tenorshare Ultdata For Iphone Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tenorshare Ultdata For Iphone Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tenorshare Ultdata For Iphone Pro") },
        RegValue { name: "Version",     value: String::from("v3.4.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tenorshare Ultdata For Iphone Pro") },
        RegValue { name: "Publisher",       value: String::from("Tenorshare") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tenorshare Ultdata For Iphone Pro\\uninstall.exe\"") },
    ]
}
