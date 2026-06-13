#[cfg(target_os = "linux")]
use {
    evdev,
    evdev::uinput,
    crate::constants,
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
use crate::mouse_events;

/// Virtual mouse, which can be used to send emulated keystokes or move mouse
///
/// On linux, has a field virtual_device for evdev
#[derive(Debug)]
pub struct VirtualMouse {
    /// Mouse device name
    pub device_name: String,

    /// File path to events, for example the path could be "/dev/input/event11" on linux.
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
    pub supported_buttons: Vec<key_events::KeyProperties>,

    /// Virtual mouse device internal state from crate evdev::uinput
    #[cfg(target_os = "linux")]
    pub virtual_device: uinput::VirtualDevice,
}
impl VirtualMouse {
    /// Send a event from the virtual mouse
    ///
    /// # Errors
    ///
    /// Failed to send button code ...
    pub fn send_button_event(&mut self, key_code: u16, key_action: mouse_events::MouseAction) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            let key_event = evdev::InputEvent::new(evdev::EventType::KEY.0, key_code, key_action.clone() as i32);
            match self.virtual_device.emit(&[key_event]) {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to send button code {} {:?}: {}", key_code, key_action, err)),
            }
        }

        #[cfg(target_os = "macos")] {
            // Ensures that cursor latest position is up to date
            macos_utils::update_cursor_position_without_event();

            match macos_utils::send_input_mouse_button_event(key_code, key_action.clone()) {
                true => Ok(()),
                false => Err(format!("Failed to send button code {} {:?}", key_code, key_action))
            }
        }

        #[cfg(target_os = "windows")] {
            match windows_utils::send_input_mouse_button_event(key_code, key_action.clone()) {
                true => Ok(()),
                false => {
                    // Retry by attempting to use the active desktop
                    windows_utils::update_thread_to_active_desktop()?; // Early return on error

                    match windows_utils::send_input_mouse_button_event(key_code, key_action.clone()) {
                        true => Ok(()),
                        false => {
                            Err(format!("Failed to send button code {} {:?}, or failed to use SendInput", key_code, key_action))
                        },
                    }
                },
            }
        }
    }

    /// Move the cursor relatively
    ///
    /// # Errors
    ///
    /// Failed to move cursor by ...
    pub fn move_cursor(&mut self, translation: mouse_events::MouseMovement) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            let horizontal_translation = evdev::InputEvent::new(
                evdev::EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_X.0, translation.x);
            let vertical_translation = evdev::InputEvent::new(
                evdev::EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_Y.0, translation.y);
            match self.virtual_device.emit(&[horizontal_translation, vertical_translation]) {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to move cursor by (x:{}, y:{}): {}", translation.x, translation.y, err)),
            }
        }

        #[cfg(target_os = "macos")] {
            // Ensures that cursor latest position is up to date
            macos_utils::update_cursor_position_without_event();

            match macos_utils::send_input_mouse_movement_event(&translation, mouse_events::MouseMovementType::RELATIVE) {
                true => Ok(()),
                false => Err(format!("Failed to move cursor by (x:{}, y:{})", translation.x, translation.y)),
            }
        }

        #[cfg(target_os = "windows")] {
            match windows_utils::send_input_mouse_movement_event(&translation, mouse_events::MouseMovementType::RELATIVE) {
                true => Ok(()),
                false => {
                    // Retry by attempting to use the active desktop
                    windows_utils::update_thread_to_active_desktop()?; // Early return on error

                    match windows_utils::send_input_mouse_movement_event(&translation, mouse_events::MouseMovementType::RELATIVE) {
                        true => Ok(()),
                        false => {
                            Err(format!("Failed to move cursor by (x:{}, y:{}), or failed to use SendInput", translation.x, translation.y))
                        },
                    }
                },
            }
        }
    }

    /// Move the cursor absolutely
    ///
    /// On linux, the event key BTN_TOUCH is used to make it work, like a touchscreen. The x and y positions should be between 0 and 1048576.
    ///
    /// # Errors
    ///
    /// Failed to move cursor to position ...
    pub fn move_cursor_absolute(&mut self, position: mouse_events::MouseMovement) -> Result<(), String>  {
        #[cfg(target_os = "linux")] {
            let touch_pressed = evdev::InputEvent::new(
                evdev::EventType::KEY.0,
                constants::BTN_TOUCH,
                mouse_events::MouseAction::PRESSED as i32
            );

            let horizontal_position: evdev::AbsoluteAxisEvent = evdev::AbsoluteAxisEvent::new(
                evdev::AbsoluteAxisCode::ABS_X, position.x);
            let vertical_position = evdev::AbsoluteAxisEvent::new(
                evdev::AbsoluteAxisCode::ABS_Y, position.y);

            let touch_released = evdev::InputEvent::new(
                evdev::EventType::KEY.0,
                constants::BTN_TOUCH,
                mouse_events::MouseAction::RELEASED as i32
            );

            // Using synchronization like a touchpad does not seem necessary
            // let touchpad_synchronization = evdev::SynchronizationEvent::new(
            //     evdev::SynchronizationCode::SYN_MT_REPORT, 0);

            match self.virtual_device.emit(&[touch_pressed, *horizontal_position, *vertical_position, touch_released]) {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to move cursor to position (x: {}. y: {}): {}", position.x, position.y, err)),
            }
        }

        #[cfg(target_os = "macos")] {
            match macos_utils::send_input_mouse_movement_event(&position, mouse_events::MouseMovementType::ABSOLUTE) {
                true => Ok(()),
                false => Err(format!("Failed to move cursor to position (x:{}, y:{})", position.x, position.y)),
            }
        }

        #[cfg(target_os = "windows")] {
            match windows_utils::send_input_mouse_movement_event(&position, mouse_events::MouseMovementType::ABSOLUTE) {
                true => Ok(()),
                false => {
                    // Retry by attempting to use the active desktop
                    windows_utils::update_thread_to_active_desktop()?; // Early return on error

                    match windows_utils::send_input_mouse_movement_event(&position, mouse_events::MouseMovementType::ABSOLUTE) {
                        true => Ok(()),
                        false => {
                            Err(format!("Failed to move cursor to position (x:{}, y:{}), or failed to use SendInput", position.x, position.y))
                        },
                    }
                },
            }
        }
    }

    /// Move any of the horizontal wheel or vertical wheel
    ///
    /// # Errors
    ///
    /// Failed to move wheel ...
    pub fn move_wheel(&mut self, movement: mouse_events::WheelMovement) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            if movement.is_high_resolution {
                let horizontal_translation = evdev::InputEvent::new(
                    evdev::EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_HWHEEL_HI_RES.0, movement.horizontal);
                let vertical_translation = evdev::InputEvent::new(
                    evdev::EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_WHEEL_HI_RES.0, movement.vertical);
                match self.virtual_device.emit(&[horizontal_translation, vertical_translation]) {
                    Ok(_) => Ok(()),
                    Err(err) => Err(format!("Failed to move wheel (high resolution) by (horizontal:{}, vertical:{}): {}", movement.horizontal, movement.vertical, err)),
                }
            } else {
                let horizontal_translation = evdev::InputEvent::new(
                    evdev::EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_HWHEEL.0, movement.horizontal);
                let vertical_translation = evdev::InputEvent::new(
                    evdev::EventType::RELATIVE.0, evdev::RelativeAxisCode::REL_WHEEL.0, movement.vertical);
                match self.virtual_device.emit(&[horizontal_translation, vertical_translation]) {
                    Ok(_) => Ok(()),
                    Err(err) => Err(format!("Failed to move wheel by (horizontal:{}, vertical:{}): {}", movement.horizontal, movement.vertical, err)),
                }
            }
        }

        #[cfg(target_os = "macos")] {
            match macos_utils::send_input_mouse_wheel_event(&movement) {
                true => Ok(()),
                false => Err(format!("Failed to move wheel by (horizontal:{}, vertical:{}): or failed to use SendInput", movement.horizontal, movement.vertical)),
            }
        }

        #[cfg(target_os = "windows")] {
            match windows_utils::send_input_mouse_wheel_event(&movement) {
                true => Ok(()),
                false => {
                    // Retry by attempting to use the active desktop
                    windows_utils::update_thread_to_active_desktop()?; // Early return on error

                    match windows_utils::send_input_mouse_wheel_event(&movement) {
                        true => Ok(()),
                        false => {
                            Err(format!("Failed to move wheel by (horizontal:{}, vertical:{}): or failed to use SendInput", movement.horizontal, movement.vertical))
                        },
                    }
                },
            }
        }
    }
}

/// Virtual mouse builder, which is used to create a VirtualMouse
#[derive(Clone, Debug)]
pub struct VirtualMouseBuilder {
    /// Sleep delay after VirtualMouse creation. The default value is 1000. The purpose is to avoid unwanted behavior.
    ///
    /// On macOS and Windows, can be set safely to 0.
    pub delay_ms: u64,

    /// Mouse device name, which can be customized. Default value is "Virtual Mouse".
    pub device_name: String,

    /// Vector of supported keys, which can be customized. Default value is empty.
    ///
    /// The function `get_default_supported_mouse_buttons` can be used to supply this value.
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub supported_keys: Vec<key_events::KeyProperties>,
}
impl Default for VirtualMouseBuilder {
    /// Creates the VirtualMouseBuilder builder, identical to new()
    fn default() -> Self {
        Self::new()
    }
}
impl VirtualMouseBuilder {
    /// Creates the VirtualMouseBuilder builder
    pub fn new() -> VirtualMouseBuilder {
        VirtualMouseBuilder {
            delay_ms: 1000,
            device_name: "Virtual Mouse".to_string(),
            supported_keys: Vec::new(),
        }
    }

    /// Changes the sleep delay after successful VirtualMouse creation
    ///
    /// On macOS and Windows, can be set safely to 0.
    pub fn delay_ms(mut self, delay_ms: u64) -> VirtualMouseBuilder {
        self.delay_ms = delay_ms;
        self
    }

    /// Changes the device name
    pub fn name(mut self, device_name: String) -> VirtualMouseBuilder {
        self.device_name = device_name;
        self
    }

    /// Configures the supported keys on the virtual mouse
    ///
    /// The function `get_default_supported_mouse_buttons` can be used to supply this value.
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub fn set_supported_keys(mut self: VirtualMouseBuilder, keys: &[key_events::KeyProperties]) -> VirtualMouseBuilder {
        self.supported_keys = Vec::from(keys);
        self
    }

    /// Returns a constructed VirtualMouse
    /// 
    /// When successful, VirtualMouse.device_path could be empty on linux, although unlikely.
    ///
    /// On macOS, the device_path is null ("0"), because no virtual device is created.
    ///
    /// On Windows, the device_path is empty, because no virtual device is created.
    /// 
    /// # Errors
    /// 
    /// * Failed to initialize VirtualMouseBuilder: {err}
    /// * Failed to set supported keys in VirtualMouseBuilder: {err}
    /// * Failed to build VirtualMouseBuilder: {err}
    pub fn build(self) -> Result<VirtualMouse, String> {
        #[cfg(target_os = "linux")] {
            match uinput::VirtualDevice::builder() {
                Ok(virtual_device_builder) => {
                    let virtual_device_builder = virtual_device_builder.name(&self.device_name);
                    let virtual_device_builder = set_keys_evdev(virtual_device_builder, self.supported_keys.clone())?;
                    let virtual_device_builder = set_relative_axes_evdev(virtual_device_builder)?;
                    let virtual_device_builder = set_absolute_x_axes_evdev(virtual_device_builder)?;
                    let virtual_device_builder = set_absolute_y_axes_evdev(virtual_device_builder)?;
                    match virtual_device_builder.build() {
                        Ok(virtual_device) => {
                            let mut virtual_mouse = VirtualMouse {
                                device_name: self.device_name,
                                device_path: "".to_string(),
                                supported_buttons: self.supported_keys,
                                virtual_device,
                            };

                            // Sleep for some delay. The purpose is to avoid unwanted behavior.
                            std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));

                            // Try to set device_path
                            if let Ok(dev_nodes_blocking) = virtual_mouse.virtual_device.enumerate_dev_nodes_blocking() {
                                for path in dev_nodes_blocking.flatten() {
                                    let path = path.display().to_string();
                                    if !path.is_empty() {
                                        virtual_mouse.device_path = path;
                                        break;
                                    }
                                }
                            } // If path cannot be found, do nothing. Error is unlikely and not critical.

                            Ok(virtual_mouse)
                        },
                        Err(err) => Err(format!("Failed to initialize VirtualMouseBuilder: {}", err)),
                    }
                },
                Err(err) => Err(format!("Failed to build VirtualMouseBuilder: {}", err)),
            }
        }

        #[cfg(target_os = "macos")] {
            // Sleep for some delay. Not necessary for macos, but defined for consistency
            std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
            let virtual_mouse = VirtualMouse {
                device_name: self.device_name,
                device_path: "0".to_string(), // No virtual device is created on macos, source_id is null (0)
                supported_buttons: self.supported_keys,
            };

            Ok(virtual_mouse)
        }

        #[cfg(target_os = "windows")] {
            // Sleep for some delay. Not necessary for windows, but defined for consistency
            std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
            let virtual_mouse = VirtualMouse {
                device_name: self.device_name,
                device_path: "".to_string(), // Empty path, no virtual device is created on windows
                supported_buttons: self.supported_keys,
            };

            Ok(virtual_mouse)
        }
    }
}

// Utility functions to build a virtual mouse
#[cfg(target_os = "linux")]
fn set_keys_evdev(virtual_mouse_builder: uinput::VirtualDeviceBuilder, supported_keys: Vec<key_events::KeyProperties>) -> Result<uinput::VirtualDeviceBuilder, String> {
    let mut set_keys = evdev::AttributeSet::<evdev::KeyCode>::new();
    for key in &supported_keys {
        set_keys.insert(evdev::KeyCode(key.code));
    }
    match virtual_mouse_builder.with_keys(&set_keys) {
        Ok(virtual_mouse_builder) => {
            Ok(virtual_mouse_builder)
        },
        Err(err) => Err(format!("Failed to set supported keys in VirtualMouseBuilder: {}", err)),
    }
}
#[cfg(target_os = "linux")]
fn set_relative_axes_evdev(virtual_mouse_builder: uinput::VirtualDeviceBuilder) -> Result<uinput::VirtualDeviceBuilder, String> {
    match virtual_mouse_builder.with_relative_axes(&evdev::AttributeSet::from_iter([
        evdev::RelativeAxisCode::REL_X,
        evdev::RelativeAxisCode::REL_Y,
        evdev::RelativeAxisCode::REL_WHEEL,
        evdev::RelativeAxisCode::REL_HWHEEL,
        evdev::RelativeAxisCode::REL_WHEEL_HI_RES,
        evdev::RelativeAxisCode::REL_HWHEEL_HI_RES,
    ])) {
        Ok(virtual_device_builder) => {
            Ok(virtual_device_builder)
        },
        Err(err) => Err(format!("Failed to enable movement or scrolling in VirtualMouseBuilder: {}", err)),
    }
}
#[cfg(target_os = "linux")]
fn set_absolute_x_axes_evdev(virtual_mouse_builder: uinput::VirtualDeviceBuilder) -> Result<uinput::VirtualDeviceBuilder, String> {
    // Minimum and maximum are important. Fuzz, flat and resolution matter only for sensitive movements.
    let abs_setup = evdev::AbsInfo::new(0, 0 , 1048576  , 1, 1, 1);
    let abs_x = evdev::UinputAbsSetup::new(evdev::AbsoluteAxisCode::ABS_X, abs_setup);
    match virtual_mouse_builder.with_absolute_axis(&abs_x) {
        Ok(virtual_device_builder) => {
            Ok(virtual_device_builder)
        },
        Err(err) => Err(format!("Failed to enable absolute horizontal movement in VirtualMouseBuilder: {}", err)),
    }
}
#[cfg(target_os = "linux")]
fn set_absolute_y_axes_evdev(virtual_mouse_builder: uinput::VirtualDeviceBuilder) -> Result<uinput::VirtualDeviceBuilder, String> {
    // Minimum and maximum are important. Fuzz, flat and resolution matter only for sensitive movements.
    let abs_setup = evdev::AbsInfo::new(0, 0 , 1048576  , 1, 1, 1);
    let abs_y = evdev::UinputAbsSetup::new(evdev::AbsoluteAxisCode::ABS_Y, abs_setup);
    match virtual_mouse_builder.with_absolute_axis(&abs_y) {
        Ok(virtual_device_builder) => {
            Ok(virtual_device_builder)
        },
        Err(err) => Err(format!("Failed to enable absolute vertical movement in VirtualMouseBuilder: {}", err)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_mouse_builder_basics_works() {
        let virtual_mouse_builder = VirtualMouseBuilder::new()
            .delay_ms(0)
            .name("Test Virtual Mouse Device".to_string())
            .set_supported_keys(&[key_events::KeyProperties {
                name: "BTN_0".to_string(),
                code: 256,
            }]);
        assert_eq!(virtual_mouse_builder.delay_ms, 0);
        assert_eq!(virtual_mouse_builder.device_name, "Test Virtual Mouse Device");
        assert_eq!(virtual_mouse_builder.supported_keys[0].code, 256);
        assert_eq!(virtual_mouse_builder.supported_keys[0].name, "BTN_0");
    }
}