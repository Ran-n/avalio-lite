/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:38.579944
+ Revised: 	2026/12/10 11:31:38.579944
*/

//! Registry values under `HKCU` or `HKLM`: read as text or a number, and written.

use std::io;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_DWORD, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    RegCloseKey, RegGetValueW, RegOpenKeyExW, RegSetValueExW,
};

use crate::wide;

/// The part of the registry a key is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hive {
    /// `HKEY_CURRENT_USER`: this user's own.
    CurrentUser,
    /// `HKEY_LOCAL_MACHINE`: every user's; writing it needs administrator rights.
    LocalMachine,
}

impl Hive {
    fn handle(self) -> HKEY {
        match self {
            Self::CurrentUser => HKEY_CURRENT_USER,
            Self::LocalMachine => HKEY_LOCAL_MACHINE,
        }
    }
}

/// A value to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryValue {
    Text(String),
    Number(u32),
}

/// The text value `name` of `key`; `Ok(None)` when the key or the value isn't there.
pub fn read_text(hive: Hive, key: &str, name: &str) -> io::Result<Option<String>> {
    let mut buffer = vec![0u8; 2048];
    let Some(size) = read_raw((hive, key, name), RRF_RT_REG_SZ, &mut buffer)? else { return Ok(None) };
    let units: Vec<u16> = buffer[..size].as_chunks::<2>().0.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    let length = units.iter().position(|&unit| unit == 0).unwrap_or(units.len());
    Ok(Some(String::from_utf16_lossy(&units[..length])))
}

/// The number (`REG_DWORD`) value `name` of `key`; `Ok(None)` when the key or the value isn't there.
pub fn read_number(hive: Hive, key: &str, name: &str) -> io::Result<Option<u32>> {
    let mut buffer = [0u8; 4];
    Ok(read_raw((hive, key, name), RRF_RT_REG_DWORD, &mut buffer)?.map(|_| u32::from_le_bytes(buffer)))
}

/// The raw value `name` of `key` into `buffer`, giving its size in bytes; `Ok(None)` when the key or
/// the value isn't there.
fn read_raw((hive, key, name): (Hive, &str, &str), kind: u32, buffer: &mut [u8]) -> io::Result<Option<usize>> {
    let (key, value) = (wide(key), wide(name));
    let mut size = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
    // SAFETY: NUL-terminated key and value names, and a buffer whose size in bytes is passed.
    let status = unsafe {
        RegGetValueW(
            hive.handle(),
            key.as_ptr(),
            value.as_ptr(),
            kind,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    match status {
        ERROR_SUCCESS => Ok(Some(size as usize)),
        ERROR_FILE_NOT_FOUND => Ok(None),
        _ => Err(os_error(status)),
    }
}

/// Writes `value` as `name` of the existing `key`.
pub fn write(hive: Hive, key: &str, name: &str, value: &RegistryValue) -> io::Result<()> {
    let key = wide(key);
    let mut handle: HKEY = std::ptr::null_mut();
    // SAFETY: a NUL-terminated key name and a handle to fill in.
    let opened = unsafe { RegOpenKeyExW(hive.handle(), key.as_ptr(), 0, KEY_SET_VALUE, &mut handle) };
    if opened != ERROR_SUCCESS {
        return Err(os_error(opened));
    }
    let name = wide(name);
    let (kind, data): (u32, Vec<u8>) = match value {
        RegistryValue::Text(text) => (REG_SZ, wide(text).iter().flat_map(|unit| unit.to_le_bytes()).collect()),
        RegistryValue::Number(number) => (REG_DWORD, number.to_le_bytes().to_vec()),
    };
    let length = u32::try_from(data.len()).unwrap_or(u32::MAX);
    // SAFETY: an open key, a NUL-terminated value name, and data whose length in bytes is passed.
    let status = unsafe { RegSetValueExW(handle, name.as_ptr(), 0, kind, data.as_ptr(), length) };
    // SAFETY: the key opened above.
    unsafe { RegCloseKey(handle) };
    if status == ERROR_SUCCESS { Ok(()) } else { Err(os_error(status)) }
}

/// A registry function's status code as an I/O error.
fn os_error(status: u32) -> io::Error {
    io::Error::from_raw_os_error(i32::try_from(status).unwrap_or(i32::MAX))
}
