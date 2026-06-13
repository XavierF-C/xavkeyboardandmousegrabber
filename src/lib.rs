#![allow(clippy::needless_doctest_main)]
//! # Low level Keyboard library to control input/output
//!
//! This library currently supports linux, macOS and Windows.
//!
//! ## Linux
//! - On linux, this library depends on libevdev and evdev crate.
//! - Keyboard key codes (or scan codes) used by this library are identical to evdev.
//! - For the library to work, the program running this library need to have additional permissions.
//!   On most Debian based linux distributions, having the program running with the group "input" access should
//!   allow the program to access evdev.
//!   If security is not a concern, running the program as root should work.
//!
//! ## macOS
//! - On macOS, this library depends on objc2 crates for system calls.
//! - The module macos_utils.rs is only used on macOS.
//! - MacOS keyboard key codes are converted to evdev key codes, because this library uses evdev
//!   key codes representation on all supported platforms.
//! - Support for media keys, such as mute and volume up, is limited. MacOS handles these keys separately from regular keys.
//!   For example, volume up key cannot be blocked and can only be detected with the virtual keyboard "MacOS global other keys".
//! - For this library to work, it requires the accessibility permission.
//!
//! ## Windows
//! - On Windows, this library uses Windows API calls.
//! - The module windows_utils.rs is only used on Windows.
//! - Windows keyboard key codes are converted to evdev key codes, because this library uses evdev
//!   key codes representation on all supported platforms.
//! - The grab and ungrab features of this library is a bit limited on Windows. Whenever a device (mouse or keyboard)
//!   is grabbed, all other devices of the same type are blocked. To allow the other devices to emit events "normally",
//!   events from ungrabbed devices are sent with the SendInput Windows API. As such, this library won't work for all use
//!   cases requiring to grab or ungrab mouses and keyboards.
//! - For the library to work, the program might need an elevated access (UIPI on Windows). If necessary, the program
//!   running this library should have an elevated integrity level, because inputs can only be read and sent to a program
//!   having an equal or lesser integrity level.
//!
//! For now, other operating systems are not supported.
//!
//! ## Features
//! - To use this library without any features, in Cargo.toml:
//! ```toml
//! [dependencies]
//! xavkeyboardandmousegrabber = { version = "0.1" }
//! ```
//!
//! - To use this library with Serde (to serialize and deserialize some structs of this library), in Cargo.toml:
//! ```toml
//! [dependencies]
//! xavkeyboardandmousegrabber = { version = "0.1", features = ["serde"] }
//! ```
//!
//!
//! ## Multiple examples are available in the /examples folder.
//!
//! /examples/basic_keyboard_grab.rs (`cargo run --example basic_keyboard_grab`)
//! ```
#![doc = include_str!("../examples/basic_keyboard_grab.rs")]
//! ```
//!
//! /examples/basic_mouse_grab.rs (`cargo run --example basic_mouse_grab`)
//! ```
#![doc = include_str!("../examples/basic_mouse_grab.rs")]
//! ```
//!
//! /examples/keyboard_fetch_events.rs (`cargo run --example keyboard_fetch_events`)
//! ```
#![doc = include_str!("../examples/keyboard_fetch_events.rs")]
//! ```
//!
//! /examples/keyboard_send_events.rs (`cargo run --example keyboard_send_events`)
//! ```
#![doc = include_str!("../examples/keyboard_send_events.rs")]
//! ```
//!
//! /examples/mouse_fetch_events.rs (`cargo run --example mouse_fetch_events`)
//! ```
#![doc = include_str!("../examples/mouse_fetch_events.rs")]
//! ```
//!
//! /examples/mouse_send_events.rs (`cargo run --example mouse_send_events`)
//! ```
#![doc = include_str!("../examples/mouse_send_events.rs")]
//! ```
//!
//! Some other examples can be found in the /examples folder.

pub mod constants;
pub use constants::*;

/// Not re-exported, because it contains non cross-platform code.
pub mod globals;
// pub use globals::*;

pub mod key_events;
pub use key_events::*;

pub mod keyboard;
pub use keyboard::*;

pub mod mouse_events;
pub use mouse_events::*;

pub mod mouse;
pub use mouse::*;

pub mod virtual_keyboard;
pub use virtual_keyboard::*;

pub mod virtual_mouse;
pub use virtual_mouse::*;

/// Not re-exported, because it contains macOS only code.
#[cfg(target_os = "macos")]
pub mod macos_utils;

/// Not re-exported, because it contains Windows only code.
#[cfg(target_os = "windows")]
pub mod windows_utils;