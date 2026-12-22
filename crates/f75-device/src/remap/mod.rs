//! Key remapping done by the operating system for this keyboard only; the keyboard's own
//! keymap is never touched. Only macOS is supported (through `hidutil`).

use thiserror::Error;

use crate::discovery;

#[cfg(target_os = "macos")]
mod macos;

/// Whether this system can remap keys; elsewhere [`apply`] does nothing.
pub const SUPPORTED: bool = cfg!(target_os = "macos");

/// Usage page 7 (keyboard) in the form `hidutil` expects: page in the upper 32 bits.
const KEYBOARD_PAGE: u64 = 0x7_0000_0000;

/// Keys that can be remapped. Names follow the Mac keyboard; on the F75 the Alt key is
/// Option and the Win key is Command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    LeftControl,
    LeftShift,
    LeftOption,
    LeftCommand,
    RightControl,
    RightShift,
    RightOption,
    RightCommand,
    CapsLock,
    Menu,
}

impl Key {
    pub const ALL: [Self; 10] = [
        Self::LeftControl,
        Self::LeftShift,
        Self::LeftOption,
        Self::LeftCommand,
        Self::RightControl,
        Self::RightShift,
        Self::RightOption,
        Self::RightCommand,
        Self::CapsLock,
        Self::Menu,
    ];

    /// HID keyboard usage ID.
    const fn usage(self) -> u64 {
        match self {
            Self::CapsLock => 0x39,
            Self::Menu => 0x65,
            Self::LeftControl => 0xe0,
            Self::LeftShift => 0xe1,
            Self::LeftOption => 0xe2,
            Self::LeftCommand => 0xe3,
            Self::RightControl => 0xe4,
            Self::RightShift => 0xe5,
            Self::RightOption => 0xe6,
            Self::RightCommand => 0xe7,
        }
    }

    const fn code(self) -> u64 {
        KEYBOARD_PAGE | self.usage()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RemapError {
    #[error("a key cannot be mapped to itself")]
    SameKey,
    #[error("hidutil failed: {0}")]
    Hidutil(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyMapping {
    from: Key,
    to: Key,
}

impl KeyMapping {
    /// On the F75 the key right of Fn is Right Control; on a Mac it is wanted as Option.
    pub const DEFAULT: Self = Self {
        from: Key::RightControl,
        to: Key::RightOption,
    };

    pub const fn new(from: Key, to: Key) -> Result<Self, RemapError> {
        if from as u8 == to as u8 {
            return Err(RemapError::SameKey);
        }
        Ok(Self { from, to })
    }

    #[must_use]
    pub const fn from(&self) -> Key {
        self.from
    }

    #[must_use]
    pub const fn to(&self) -> Key {
        self.to
    }
}

/// Sets the mapping on every link of the keyboard that is connected now; `None` clears
/// it. macOS forgets the mapping when the keyboard reconnects, so call this again on
/// every arrival.
pub fn apply(mapping: Option<&KeyMapping>) -> Result<(), RemapError> {
    #[cfg(target_os = "macos")]
    return macos::run(&hidutil_args(mapping));
    #[cfg(not(target_os = "macos"))]
    {
        let _ = mapping;
        Ok(())
    }
}

/// One `hidutil` argument list per USB ID of the keyboard; `None` clears the mapping.
/// Every value is a number we produce, so no input reaches the command line.
#[cfg_attr(
    all(not(target_os = "macos"), not(test)),
    expect(dead_code, reason = "only macOS runs hidutil")
)]
fn hidutil_args(mapping: Option<&KeyMapping>) -> Vec<Vec<String>> {
    let entries = mapping.map_or_else(String::new, |m| {
        format!(
            r#"{{"HIDKeyboardModifierMappingSrc":{},"HIDKeyboardModifierMappingDst":{}}}"#,
            m.from.code(),
            m.to.code()
        )
    });
    let set = format!(r#"{{"UserKeyMapping":[{entries}]}}"#);
    discovery::keyboard_ids()
        .map(|(vendor, product)| {
            vec![
                "property".to_owned(),
                "--matching".to_owned(),
                format!(r#"{{"VendorID":{vendor},"ProductID":{product}}}"#),
                "--set".to_owned(),
                set.clone(),
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_maps_right_control_to_right_option() {
        let args = hidutil_args(Some(&KeyMapping::DEFAULT));
        let first = args.first().expect("at least one keyboard id");
        assert_eq!(
            first.get(4).map(String::as_str),
            Some(
                r#"{"UserKeyMapping":[{"HIDKeyboardModifierMappingSrc":30064771300,"HIDKeyboardModifierMappingDst":30064771302}]}"#
            )
        );
    }

    #[test]
    fn covers_every_link_of_the_keyboard() {
        let matching: Vec<String> = hidutil_args(None)
            .into_iter()
            .filter_map(|a| a.get(2).cloned())
            .collect();
        assert_eq!(
            matching,
            [
                r#"{"VendorID":13652,"ProductID":64009}"#,
                r#"{"VendorID":13652,"ProductID":64007}"#,
                r#"{"VendorID":9610,"ProductID":268}"#,
            ]
        );
    }

    #[test]
    fn clearing_sets_an_empty_list() {
        for args in hidutil_args(None) {
            assert_eq!(
                args.get(4).map(String::as_str),
                Some(r#"{"UserKeyMapping":[]}"#)
            );
        }
    }

    #[test]
    fn a_key_cannot_map_to_itself() {
        for key in Key::ALL {
            assert_eq!(KeyMapping::new(key, key), Err(RemapError::SameKey));
        }
        assert_eq!(
            KeyMapping::new(Key::RightControl, Key::RightOption),
            Ok(KeyMapping::DEFAULT)
        );
    }
}
