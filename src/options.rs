//! The user's settings, kept as JSON in the registry.

use crate::show::{RESUME, TESTAMENTS};
use crate::win::wide;
use serde::{Deserialize, Serialize};
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::Registry::*;

pub const KEY: &str = r"SOFTWARE\CodeGator\BibleScreenSaver";
const VALUE: &str = "AppOptions";
/// The reference of the event last shown.
const LEFT_OFF: &str = "LeftOff";
/// Far more than any settings need, in bytes.
const LARGEST: usize = 1 << 20;

/// Each quality's name, and the share of the screen's pixels it draws, each way.
pub const QUALITIES: [(&str, f32); 3] = [("Low", 0.5), ("Medium", 0.75), ("High", 1.0)];

/// How long before the screen goes dark, in minutes; 0 for never.
pub const DARK_AFTER: [(&str, u32); 4] = [
    ("15 minutes", 15),
    ("30 minutes", 30),
    ("1 hour", 60),
    ("Never", 0),
];

pub const PACE_STEPS: std::ops::RangeInclusive<i32> = 1..=5;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Options {
    /// One of the names in `QUALITIES`.
    pub quality: String,
    /// From leisurely to brisk.
    pub pace: i32,
    /// "both", "ot" or "nt".
    pub testament: String,
    /// "resume", "random" or the name of a book.
    pub start: String,
    /// One of the times in `DARK_AFTER`.
    pub dark_minutes: u32,
    /// Whether the screen saver is dimmer, and does less work, while the computer runs on its
    /// battery.
    pub battery_saver: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            quality: "High".to_string(),
            pace: 3,
            testament: "both".to_string(),
            start: RESUME.to_string(),
            dark_minutes: 30,
            battery_saver: true,
        }
    }
}

impl Options {
    /// Reads JSON, falling back to the default for each setting that is missing or unusable, so
    /// that one bad value does not take the rest with it.
    pub fn from_json(json: &str) -> Self {
        let mut options = Self::default();
        let Ok(serde_json::Value::Object(map)) = serde_json::from_str(json) else {
            return options;
        };
        fn take<T: serde::de::DeserializeOwned>(
            map: &serde_json::Map<String, serde_json::Value>,
            name: &str,
            slot: &mut T,
        ) {
            if let Some(value) = map.get(name).and_then(|v| T::deserialize(v).ok()) {
                *slot = value;
            }
        }
        take(&map, "Quality", &mut options.quality);
        take(&map, "Pace", &mut options.pace);
        take(&map, "Testament", &mut options.testament);
        take(&map, "Start", &mut options.start);
        take(&map, "DarkMinutes", &mut options.dark_minutes);
        take(&map, "BatterySaver", &mut options.battery_saver);
        options.pace = options.pace.clamp(*PACE_STEPS.start(), *PACE_STEPS.end());
        if !TESTAMENTS.iter().any(|t| t.1 == options.testament) {
            options.testament = Self::default().testament;
        }
        if !DARK_AFTER.iter().any(|&(_, m)| m == options.dark_minutes) {
            options.dark_minutes = Self::default().dark_minutes;
        }
        options
    }

    /// The share of the screen's pixels to draw, each way.
    pub fn detail(&self) -> f32 {
        QUALITIES
            .iter()
            .find(|q| q.0 == self.quality)
            .map_or(1.0, |q| q.1)
    }

    /// How long the screen saver shows before going dark, in seconds.
    pub fn dark_after(&self) -> Option<f32> {
        (self.dark_minutes > 0).then_some(self.dark_minutes as f32 * 60.0)
    }

    pub fn dark_name(&self) -> &'static str {
        DARK_AFTER
            .iter()
            .find(|d| d.1 == self.dark_minutes)
            .map_or(DARK_AFTER[1].0, |d| d.0)
    }

    pub fn load() -> Self {
        Self::stored(KEY).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        write_value(VALUE, &serde_json::to_string(self)?)
    }

    /// The event last shown, or nothing.
    pub fn left_off() -> String {
        read_value(KEY, LEFT_OFF).unwrap_or_default()
    }

    pub fn leave_off(reference: &str) {
        // Losing the place is no reason to trouble anyone.
        let _ = write_value(LEFT_OFF, reference);
    }

    /// What is saved under a registry key of the user's, if anything.
    pub fn stored(key: &str) -> Option<Self> {
        read_value(key, VALUE).map(|json| Self::from_json(&json))
    }
}

/// A string under a registry key of the user's, if there is one.
fn read_value(key: &str, name: &str) -> Option<String> {
    let (key, value) = (wide(key), wide(name));
    // Ask how large the value is first, so that none is cut off.
    let mut bytes = 0u32;
    // SAFETY: The strings are NUL terminated. No buffer is given, so only the size is written,
    // to `bytes`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut bytes,
        )
    };
    if status != 0 || bytes as usize > LARGEST {
        return None;
    }
    let mut buffer = vec![0u16; bytes as usize / 2 + 1];
    bytes = (buffer.len() * 2) as u32;
    // SAFETY: The strings are NUL terminated, and `bytes` is the size of `buffer`, so the value
    // cannot overrun it.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if status != 0 {
        return None;
    }
    let text = String::from_utf16_lossy(&buffer[..(bytes as usize / 2).min(buffer.len())]);
    Some(text.trim_end_matches('\0').to_string())
}

fn write_value(name: &str, text: &str) -> std::io::Result<()> {
    let data = wide(text);
    let (key, value) = (wide(KEY), wide(name));
    let mut handle: HKEY = null_mut();
    // SAFETY: The string is NUL terminated, and `handle` is a local for the call to fill.
    let mut status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut handle,
            null_mut(),
        )
    };
    if status == 0 {
        // SAFETY: `handle` was just opened, and the size is that of `data` in bytes.
        status = unsafe {
            RegSetValueExW(
                handle,
                value.as_ptr(),
                0,
                REG_SZ,
                data.as_ptr().cast(),
                size_of_val(data.as_slice()) as u32,
            )
        };
        // SAFETY: `handle` is open, and is not used again.
        unsafe { RegCloseKey(handle) };
    }
    match status {
        0 => Ok(()),
        code => Err(std::io::Error::from_raw_os_error(code as i32)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let json = concat!(
            r#"{"Quality":"Low","Pace":5,"Testament":"nt","Start":"Ruth","#,
            r#""DarkMinutes":0,"BatterySaver":false}"#
        );
        let options = Options::from_json(json);
        assert_eq!((options.detail(), options.pace), (0.5, 5));
        assert_eq!(options.dark_after(), None);
        assert_eq!(serde_json::to_string(&options).unwrap(), json);
    }

    #[test]
    fn survives_bad_values() {
        assert_eq!(Options::from_json(""), Options::default());
        assert_eq!(Options::from_json("not json"), Options::default());
        let options = Options::from_json(r#"{"Pace":99,"Testament":"x","DarkMinutes":1}"#);
        assert_eq!((options.pace, options.testament.as_str()), (5, "both"));
        assert_eq!(options.dark_after(), Some(1800.0));
    }
}
