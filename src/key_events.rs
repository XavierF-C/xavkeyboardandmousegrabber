use crate::constants;

/// KeyAction is a key action associated with a keyboard event
#[repr(u16)]
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KeyAction {
    PRESSED = constants::KEY_ACTION_PRESSED,
    RELEASED = constants::KEY_ACTION_RELEASED,
    REPEATED = constants::KEY_ACTION_REPEATED,
}

/// KeyProperties contains minimal information about a keyboard key
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyProperties {
    /// key code matching evdev crate, for example the code could be 1 for escape key
    pub code: u16,

    /// key name matching evdev crate Key enum, for example the name could be "KEY_ESC" for escape key
    pub name: String,
}

/// KeyEvent contains information about a keyboard event
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyEvent {
    /// Key state
    pub state: KeyAction,

    /// Key scan code, equivalent to KeyProperties.code
    pub code: u16,

    /// Key name, equivalent to KeyProperties.name
    pub name: String,
}
impl KeyEvent {
    /// Constructs a KeyEvent from parameters
    pub fn new(state: KeyAction, code: u16, name: String) -> KeyEvent {
        KeyEvent {
            state,
            code,
            name,
        }
    }
}

/// Returns a list of basic keys supported by many keyboards
pub fn get_default_supported_keys() -> Vec<KeyProperties> {
    let key_codes: Vec<crate::KeyCode> = constants::get_basic_keyboard_key_codes();
    let mut result = Vec::with_capacity(key_codes.len());
    for key_code in key_codes {
        let name = key_code.code_name();
        result.push(KeyProperties {
            code: key_code as u16,
            name,
        });
    }
    result
}