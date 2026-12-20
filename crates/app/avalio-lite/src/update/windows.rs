/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/07 20:25:34.960717
+ Revised: 	2026/12/21 00:42:26.086262
*/

//! What updating needs from Windows: the installer's uninstall entries, this user's under `HKCU`
//! (read and written for `registration`) and an all-users one under `HKLM` (read; written by the
//! helper with administrator rights, `elevated`). The registry calls are `avalio-lite-windows`'.

use avalio_lite_windows::registry::{self, Hive, RegistryValue};

use super::registration::{Record, Value, uninstall_key};

/// An uninstall entry: by default this user's installation (`HKCU`, the installer installs per
/// user).
pub struct UninstallEntry {
    hive: Hive,
    key: String,
}

impl Default for UninstallEntry {
    fn default() -> Self {
        Self { hive: Hive::CurrentUser, key: uninstall_key() }
    }
}

impl UninstallEntry {
    /// Another key under `HKCU`, for the tests.
    pub fn at(key: &str) -> Self {
        Self { hive: Hive::CurrentUser, key: key.to_owned() }
    }

    /// The entry of an installation for all users (`HKLM`): anyone reads it, and writing it needs
    /// administrator rights.
    pub fn all_users() -> Self {
        Self { hive: Hive::LocalMachine, key: uninstall_key() }
    }

    /// A value read with `read`; `None` when the key or the value isn't there, or (logged) when it
    /// can't be read.
    fn logged<T>(&self, name: &str, read: impl FnOnce(Hive, &str, &str) -> std::io::Result<Option<T>>) -> Option<T> {
        read(self.hive, &self.key, name).unwrap_or_else(|error| {
            log::warn!(target: "avalio_lite::update", "couldn't read {name} of {}: {error}", self.key);
            None
        })
    }
}

impl Record for UninstallEntry {
    fn text(&self, name: &str) -> Option<String> {
        self.logged(name, registry::read_text)
    }

    fn number(&self, name: &str) -> Option<u32> {
        self.logged(name, registry::read_number)
    }

    fn write(&mut self, name: &str, value: &Value) -> std::io::Result<()> {
        let value = match value {
            Value::Text(text) => RegistryValue::Text(text.clone()),
            Value::Number(number) => RegistryValue::Number(*number),
        };
        registry::write(self.hive, &self.key, name, &value)
    }
}
