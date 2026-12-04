//! The OS: Windows 11 (25H2) unless macOS is asked for. Windows 10 left support in 2025 and is modelled only when
//! a constraint asks for it (later); macOS needs catalogue data from a real Mac (stage E).

use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

/// The OS part of the model.
pub fn os(name: OsName) -> Value {
    match name {
        OsName::Windows => {
            json!({"name": "windows", "version": "11", "build": "26200", "arch": "x86_64", "bitness": 64})
        }
        OsName::Macos => {
            json!({"name": "macos", "version": "15", "build": "15.7.0", "arch": "arm64", "bitness": 64})
        }
    }
}

/// Catalogue id prefix of the OS (`windows-11`).
pub fn prefix(name: OsName) -> &'static str {
    match name {
        OsName::Windows => "windows-11",
        OsName::Macos => "macos-15",
    }
}

/// The catalogue's OS key for statistics (`windows`).
pub fn key(name: OsName) -> &'static str {
    match name {
        OsName::Windows => "windows",
        OsName::Macos => "macos",
    }
}
