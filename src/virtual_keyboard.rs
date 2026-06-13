#[cfg(target_os = "linux")]
use {
    evdev,
    evdev::uinput,
};

#[cfg(target_os = "macos")]
use {
    crate::macos_utils,
};

#[cfg(target_os = "windows")]
use {
    crate::windows_utils,
};

use crate::key_events;

/// Virtual keyboard, which can be used to send emulated keystokes
///
/// On linux, has a field virtual_device for evdev
#[derive(Debug)]
pub struct VirtualKeyboard {
    /// Keyboard device name
    pub device_name: String,

    /// File path to events, for example the path could be "/dev/input/event12" on linux.
    ///
    /// On macOS, the path is "0" because no device is created.
    ///
    /// On Windows, the path is empty because no device is created.
    pub device_path: String,

    /// Vector of supported keys
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub supported_keys: Vec<key_events::KeyProperties>,

    /// Virtual keyboard device internal state from crate evdev::uinput
    #[cfg(target_os = "linux")]
    pub virtual_device: uinput::VirtualDevice,
}
impl VirtualKeyboard {
    /// Send a key event from the virtual keyboard
    ///
    /// # Errors
    ///
    /// Failed to send key code ...
    pub fn send_key_event(&mut self, key_code: u16, key_action: key_events::KeyAction) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            let key_event = evdev::InputEvent::new(evdev::EventType::KEY.0, key_code, key_action.clone() as i32);
            match self.virtual_device.emit(&[key_event]) {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to send key code {} {:?}: {}", key_code, key_action, err)),
            }
        }

        #[cfg(target_os = "macos")] {
            match macos_utils::send_input_key(key_code, key_action.clone()) {
                true => Ok(()),
                false => Err(format!("Failed to send key code {} {:?}", key_code, key_action)),
            }
        }

        #[cfg(target_os = "windows")] {
            match windows_utils::send_input_key(key_code, key_action.clone()) {
                true => Ok(()),
                false => {
                    // Retry by attempting to use the active desktop
                    windows_utils::update_thread_to_active_desktop()?; // Early return on error

                    match windows_utils::send_input_key(key_code, key_action.clone()) {
                        true => Ok(()),
                        false => {
                            Err(format!("Failed to send key code {} {:?}, or failed to use SendInput", key_code, key_action))
                        },
                    }
                },
            }
        }
    }
}

/// Virtual keyboard builder, which is used to create a VirtualKeyboard
#[derive(Clone, Debug)]
pub struct VirtualKeyboardBuilder {
    /// Sleep delay after VirtualKeyboard creation. The default value is 1000. The purpose is to avoid unwanted behavior.
    ///
    /// On Windows, can be set safely to 0.
    pub delay_ms: u64,

    /// Keyboard device name, which can be customized. Default value is "Virtual Keyboard".
    pub device_name: String,

    /// Vector of supported keys, which can be customized. Default value is empty.
    ///
    /// The function `get_default_supported_keys` can be used to supply this value.
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub supported_keys: Vec<key_events::KeyProperties>,
}
impl Default for VirtualKeyboardBuilder {
    /// Creates the VirtualKeyboardBuilder builder, identical to new()
    fn default() -> Self {
        Self::new()
    }
}
impl VirtualKeyboardBuilder {
    /// Creates the VirtualKeyboardBuilder builder
    pub fn new() -> VirtualKeyboardBuilder {
        VirtualKeyboardBuilder {
            delay_ms: 1000,
            device_name: "Virtual Keyboard".to_string(),
            supported_keys: Vec::new(),
        }
    }

    /// Changes the sleep delay after successful VirtualKeyboard creation
    ///
    /// On Windows, can be set safely to 0.
    pub fn delay_ms(mut self, delay_ms: u64) -> VirtualKeyboardBuilder {
        self.delay_ms = delay_ms;
        self
    }

    /// Changes the device name
    pub fn name(mut self, device_name: String) -> VirtualKeyboardBuilder {
        self.device_name = device_name;
        self
    }

    /// Configures the supported keys on the virtual keyboard
    ///
    /// The function `get_default_supported_keys` can be used to supply this value.
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub fn set_supported_keys(mut self: VirtualKeyboardBuilder, keys: &[key_events::KeyProperties]) -> VirtualKeyboardBuilder {
        self.supported_keys = Vec::from(keys);
        self
    }

    /// Returns a constructed VirtualKeyboard
    /// 
    /// When successful, VirtualKeyboard.device_path could be empty on linux, although unlikely.
    ///
    /// On macOS, the device_path is null ("0"), because no virtual device is created.
    ///
    /// On Windows, the device_path is empty, because no virtual device is created.
    ///
    /// # Errors
    /// 
    /// * Failed to initialize VirtualKeyboardBuilder: {err}
    /// * Failed to set supported keys in VirtualKeyboardBuilder: {err}
    /// * Failed to build VirtualKeyboardBuilder: {err}
    pub fn build(self) -> Result<VirtualKeyboard, String> {
        #[cfg(target_os = "linux")] {
            match uinput::VirtualDevice::builder() {
                Ok(virtual_device_builder) => {
                    let mut set_keys = evdev::AttributeSet::<evdev::KeyCode>::new();
                    for key in &self.supported_keys {
                        set_keys.insert(evdev::KeyCode(key.code));
                    }
                    match virtual_device_builder.name(&self.device_name)
                        .with_keys(&set_keys) {
                        Ok(virtual_device_builder) => {
                            match virtual_device_builder.build() {
                                Ok(virtual_device) => {
                                    let mut virtual_keyboard = VirtualKeyboard {
                                        device_name: self.device_name,
                                        device_path: "".to_string(),
                                        supported_keys: self.supported_keys,
                                        virtual_device,
                                    };

                                    // Sleep for some delay. The purpose is to avoid unwanted behavior.
                                    std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));

                                    // Try to set device_path
                                    if let Ok(dev_nodes_blocking) = virtual_keyboard.virtual_device.enumerate_dev_nodes_blocking() {
                                        for path in dev_nodes_blocking.flatten() {
                                            let path = path.display().to_string();
                                            if !path.is_empty() {
                                                virtual_keyboard.device_path = path;
                                                break;
                                            }
                                        }
                                    } // If path cannot be found, do nothing. Error is unlikely and not critical.

                                    Ok(virtual_keyboard)
                                },
                                Err(err) => Err(format!("Failed to initialize VirtualKeyboardBuilder: {}", err)),
                            }
                        },
                        Err(err) => Err(format!("Failed to set supported keys in VirtualKeyboardBuilder: {}", err)),
                    }
                },
                Err(err) => Err(format!("Failed to build VirtualKeyboardBuilder: {}", err)),
            }
        }

        #[cfg(target_os = "macos")] {
            // Sleep for some delay. Not necessary for macos, but defined for consistency
            std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
            let virtual_keyboard = VirtualKeyboard {
                device_name: self.device_name,
                device_path: "0".to_string(), // No virtual device is created on macos, source_id is null (0)
                supported_keys: self.supported_keys,
            };

            Ok(virtual_keyboard)
        }

        #[cfg(target_os = "windows")] {
            // Sleep for some delay. Not necessary for windows, but defined for consistency
            std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
            let virtual_keyboard = VirtualKeyboard {
                device_name: self.device_name,
                device_path: "".to_string(), // Empty path, no virtual device is created on windows
                supported_keys: self.supported_keys,
            };

            Ok(virtual_keyboard)
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants;

    #[test]
    fn virtual_keyboard_builder_basics_works() {
        let virtual_keyboard_builder = VirtualKeyboardBuilder::new()
            .delay_ms(0)
            .name("Test Virtual Device".to_string())
            .set_supported_keys(&[key_events::KeyProperties {
                name: constants::KEY_A_STR.to_string(),
                code: constants::KeyCode::KeyA as u16,
            }]);
        assert_eq!(virtual_keyboard_builder.delay_ms, 0);
        assert_eq!(virtual_keyboard_builder.device_name, "Test Virtual Device");
        assert_eq!(virtual_keyboard_builder.supported_keys[0].code, 30);
        assert_eq!(virtual_keyboard_builder.supported_keys[0].name, "KEY_A");
    }
}