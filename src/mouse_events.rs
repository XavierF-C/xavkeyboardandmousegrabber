use crate::constants;
use crate::key_events;

/// MouseAction is a mouse action associated with a mouse event
#[repr(u16)]
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MouseAction {
    PRESSED = constants::MOUSE_ACTION_PRESSED,
    RELEASED = constants::MOUSE_ACTION_RELEASED,
}

/// MouseKeyEvent contains information about a mouse key event such as a button click
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MouseKeyEvent {
    /// Key state
    pub state: MouseAction,

    /// Key scan code, equivalent to KeyProperties.code
    pub code: u16,

    /// Key name, equivalent to KeyProperties.name
    pub name: String,
}
impl MouseKeyEvent {
    /// Constructs a KeyEvent from parameters
    pub fn new(state: MouseAction, code: u16, name: String) -> MouseKeyEvent {
        MouseKeyEvent {
            state,
            code,
            name,
        }
    }
}

/// MouseMovement represents a mouse translation
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MouseMovement {
    /// X represents a mouse horizontal translation, and a positive value is a movement toward the right direction
    pub x: i32,

    /// Y represents a mouse vertical translation, and a positive value is a movement toward the bottom direction
    pub y: i32,
}

/// MouseMovementType represents whether a mouse movement is absolute or relative
#[repr(u16)]
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MouseMovementType {
    RELATIVE = constants::MOUSE_MOVEMENT_TYPE_RELATIVE,
    ABSOLUTE = constants::MOUSE_MOVEMENT_TYPE_ABSOLUTE,
}
impl From<u16> for MouseMovementType {
    /// Converts an u16 into a KeyCode. If the u16 is unknown, returns MouseMovementType::RELATIVE
    fn from(code: u16) -> Self {
        match code {
            val if val == constants::MOUSE_MOVEMENT_TYPE_RELATIVE => MouseMovementType::RELATIVE,
            val if val == constants::MOUSE_MOVEMENT_TYPE_ABSOLUTE => MouseMovementType::ABSOLUTE,
            _ => MouseMovementType::RELATIVE,
        }
    }
}


/// MouseMovementEvent contains information about a mouse movement like a translation
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MouseMovementEvent {
    /// Key scan code, equivalent to KeyProperties.code
    pub code: u16,

    /// Key name, equivalent to KeyProperties.name
    pub name: String,

    /// X represents a mouse horizontal translation, and a positive value is a movement toward the right direction
    pub x: i32,

    /// Y represents a mouse vertical translation, and a positive value is a movement toward the bottom direction
    pub y: i32,

    /// Movement type, which can be relative or absolute. Check the enum MouseMovementType for the possible values.
    pub movement_type: u16,
}
impl MouseMovementEvent {
    /// Constructs a KeyEvent from parameters
    pub fn new(code: u16, name: String, x: i32, y: i32, movement_type: u16) -> MouseMovementEvent {
        MouseMovementEvent {
            code,
            name,
            x,
            y,
            movement_type,
        }
    }
}

/// WheelMovement contains information about a mouse wheel movement
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WheelMovement {
    /// A positive value is a movement toward the right direction
    pub horizontal: i32,

    /// A positive value is a movement toward the up direction
    pub vertical: i32,

    /// If true, the event is REL_WHEEL_HI_RES or REL_HWHEEL_HI_RES event. When false, horizontal and vertical values are usually -1, 0 or 1.
    pub is_high_resolution: bool,
}

/// WheelEvent contains information about a mouse wheel event
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct WheelEvent {
    /// Key scan code, equivalent to KeyProperties.code
    pub code: u16,

    /// Key name, equivalent to KeyProperties.name
    pub name: String,

    /// A positive value is a movement toward the right direction
    pub horizontal: i32,

    /// A positive value is a movement toward the up direction
    pub vertical: i32,

    /// If true, the event is REL_WHEEL_HI_RES or REL_HWHEEL_HI_RES event. When false, horizontal and vertical values are usually -1, 0 or 1.
    pub is_high_resolution: bool,
}
impl WheelEvent {
    /// Constructs a KeyEvent from parameters
    pub fn new(code: u16, name: String, horizontal: i32, vertical: i32, is_high_resolution: bool) -> WheelEvent {
        WheelEvent {
            code,
            name,
            horizontal,
            vertical,
            is_high_resolution,
        }
    }
}

/// MouseEvent can contain one the following mouse events:
/// - MouseKeyEvent
/// - MouseMovementEvent
/// - WheelEvent
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum MouseEvent {
    KeyEvent(MouseKeyEvent),
    MovementEvent(MouseMovementEvent),
    WheelEvent(WheelEvent),
}

/// Returns a list of basic keys supported by many mouses
pub fn get_default_supported_mouse_buttons() -> Vec<key_events::KeyProperties> {
    vec!(
        key_events::KeyProperties {
            name: constants::BTN_LEFT_STR.to_string(),
            code: constants::BTN_LEFT,
        },
        key_events::KeyProperties {
            name: constants::BTN_MIDDLE_STR.to_string(),
            code: constants::BTN_MIDDLE,
        },
        key_events::KeyProperties {
            name: constants::BTN_RIGHT_STR.to_string(),
            code: constants::BTN_RIGHT,
        },
        key_events::KeyProperties {
            name: constants::BTN_TOUCH_STR.to_string(),
            code: constants::BTN_TOUCH,
        },
    )
}