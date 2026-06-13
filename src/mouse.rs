#[cfg(target_os = "linux")]
use {
    evdev,
    crate::constants,
    crate::keyboard,
};

#[cfg(target_os = "macos")]
use {
    crate::macos_utils,
    crate::globals,
};

#[cfg(target_os = "windows")]
use {
    windows::Win32,
    crate::globals,
    crate::windows_utils,
};

use crate::key_events;
use crate::mouse_events;

/// MouseProperties contains basic information about a mouse.
/// 
/// Many functions in this library require it.
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MouseProperties {
    /// mouse name, for example the name could be "USB Mouse"
    pub device_name: String,

    /// file path to events, for example the path could be "/dev/input/event11" on linux
    pub device_path: String,

    /// supported keys for this mouse
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub supported_keys: Vec<key_events::KeyProperties>,
}
impl MouseProperties {
    /// Returns an id that should be unique
    pub fn get_key(&self) -> String {
        format!("{}-{}", self.device_name, self.device_path)
    }
}

/// Mouse contains information about a mouse device and can be used to call methods.
///
/// On linux, has a field device for evdev
#[derive(Debug)]
pub struct Mouse {
    /// mouse name, for example the name could be "USB Mouse"
    pub device_name: String,

    /// Identifier or file path to events, for example the path could be "/dev/input/event11" on linux
    pub device_path: String,

    /// supported keys for this mouse
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub supported_keys: Vec<key_events::KeyProperties>,

    /// If the struct is created with blocking_mode=true, then the function get_recent_events() becomes blocking.
    pub blocking_mode: bool,

    /// Mouse device internal state from crate evdev::Device
    #[cfg(target_os = "linux")]
    pub device: Option<evdev::Device>,
}

impl Drop for Mouse {
    /// When a mouse is dropped, ungrab the device
    fn drop(&mut self) {
        let _ = self.ungrab();
    }
}

impl Mouse {
    /// Creates a Mouse without some initialization. Can be useful when only the data and some functions are needed.
    pub fn new_uninitialized(mouse_properties: &MouseProperties) -> Mouse {
        Mouse {
            device_name: mouse_properties.device_name.clone(),
            device_path: mouse_properties.device_path.clone(),
            supported_keys: mouse_properties.supported_keys.clone(),
            blocking_mode: false,

            #[cfg(target_os = "linux")]
            device: None, // No real device
        }
    }

    /// Try to grab the mouse, to block events sent to the operating system.
    /// 
    /// # Errors
    /// 
    /// * Failed to grab mouse: {err}
    /// * Failed to grab mouse, no device defined for mouse
    pub fn grab(&mut self) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            let device = match &mut self.device {
                Some(device) => device,
                None => return Err("Failed to grab mouse, no device defined for mouse".to_string()), // Early return
            };
            match device.grab() {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to grab mouse: {}", err)),
            }
        }

        #[cfg(target_os = "macos")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            match xavkeyboardandmousegrabber_handle.lock() {
                Ok(mut handle)  => {
                    let _ = handle.grabbed_mouses.insert(self.device_path.clone());
                    globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to grab mouse: {}", err)),
            }
        }

        #[cfg(target_os = "windows")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            let mut lock = xavkeyboardandmousegrabber_handle.lock();
            let result = match &mut lock {
                Ok(handle)  => {
                    let _ = handle.grabbed_mouses.insert(self.device_path.clone());

                    globals::xavkeyboardandmousegrabber_handle_update(handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to grab mouse: {}", err)),
            };
            drop(lock);
            result
        }
    }

    /// Check if the mouse is grabbed
    pub fn is_grabbed(&mut self) -> bool {
        #[cfg(target_os = "linux")] {
            let device = match &mut self.device {
                Some(device) => device,
                None => return false,
            };
            device.is_grabbed()
        }

        #[cfg(target_os = "macos")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            match xavkeyboardandmousegrabber_handle.lock() {
                Ok(handle)  => {
                    handle.grabbed_mouses.contains(&self.device_path)
                },
                Err(_) => false,
            }
        }

        #[cfg(target_os = "windows")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            let lock = xavkeyboardandmousegrabber_handle.lock();
            match lock {
                Ok(handle)  => {
                    handle.grabbed_mouses.contains(&self.device_path)
                },
                Err(_) => false,
            }
        }
    }

    /// Try to ungrab the mouse, to reenable events sent by the device after a grab.
    /// 
    /// # Errors
    /// 
    /// * Failed to ungrab mouse: {err}
    /// * Failed to ungrab mouse, no device defined for mouse
    pub fn ungrab(&mut self) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            let device = match &mut self.device {
                Some(device) => device,
                None => return Err("Failed to ungrab mouse, no device defined for mouse".to_string()), // Early return
            };
            match device.ungrab() {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to ungrab mouse: {}", err)),
            }
        }

        #[cfg(target_os = "macos")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            match xavkeyboardandmousegrabber_handle.lock() {
                Ok(mut handle)  => {
                    let _ = handle.grabbed_mouses.remove(&self.device_path);
                    globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to ungrab mouse: {}", err)),
            }
        }

        #[cfg(target_os = "windows")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            let mut lock = xavkeyboardandmousegrabber_handle.lock();
            let result = match &mut lock {
                Ok(handle)  => {
                    let _ = handle.grabbed_mouses.remove(&self.device_path);

                    globals::xavkeyboardandmousegrabber_handle_update(handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to ungrab mouse: {}", err)),
            };
            drop(lock);
            result
        }
    }

    /// Returns an id that should be unique
    pub fn get_key(&self) -> String {
        format!("{}-{}", self.device_name, self.device_path)
    }

    /// Returns a MouseProperties
    pub fn get_mouse_properties(&self) -> MouseProperties {
        MouseProperties {
            device_name: self.device_name.to_string(),
            device_path: self.device_path.to_string(),
            supported_keys: self.supported_keys.clone(),
        }
    }

    /// Returns a MouseProperties with empty supported_keys. Faster than get_mouse_properties.
    pub fn get_mouse_properties_without_keys(&self) -> MouseProperties {
        MouseProperties {
            device_name: self.device_name.to_string(),
            device_path: self.device_path.to_string(),
            supported_keys: vec!(),
        }
    }

    /// Returns recent mouse events.
    ///
    /// If blocking_mode is set to true, this function will block until the next mouse event occurs.
    /// This is useful to minimize latency and CPU usage.
    ///
    /// On macOS and Windows, if blocking_mode is set to true, no error is thrown when the device
    /// is disconnected or unplugged.
    ///
    /// # Errors
    ///
    /// * Could not fetch mouse events: {err}
    /// * Failed to get recent events, no device defined for mouse
    pub fn get_recent_events(&mut self) -> Result<Vec<mouse_events::MouseEvent>, String> {
        #[cfg(target_os = "linux")] {
            let device = match &mut self.device {
                Some(device)  => device,
                None => return Err("Failed to get recent events, no device defined for mouse".to_string()), // Early return
            };

            let mut events_to_send = Vec::new();
            // This loop is designed to ensure that in blocking mode, at least one event is returned before yielding.
            loop {
                match device.fetch_events() {
                    Ok(events) => {
                        for event in events {
                            let code = event.code();
                            let value = event.value();

                            let event_type = event.event_type();
                            match event_type {
                                evdev::EventType::KEY => {
                                    let name = constants::KeyCode::from(code).code_name();
                                    if event.value() == mouse_events::MouseAction::PRESSED as i32 {
                                        let mouse_key_event = mouse_events::MouseKeyEvent::new(
                                            mouse_events::MouseAction::PRESSED,
                                            code,
                                            name.clone(),
                                        );
                                        events_to_send.push(mouse_events::MouseEvent::KeyEvent(mouse_key_event));
                                    } else if event.value() == mouse_events::MouseAction::RELEASED as i32 {
                                        let mouse_key_event = mouse_events::MouseKeyEvent::new(
                                            mouse_events::MouseAction::RELEASED,
                                            code,
                                            name.clone(),
                                        );
                                        events_to_send.push(mouse_events::MouseEvent::KeyEvent(mouse_key_event));
                                    }
                                },
                                evdev::EventType::ABSOLUTE => {
                                    if code == evdev::AbsoluteAxisCode::ABS_X.0 || code == evdev::AbsoluteAxisCode::ABS_Y.0 {
                                        let position_x = if code == evdev::AbsoluteAxisCode::ABS_X.0 {value} else {0};
                                        let position_y = if code == evdev::AbsoluteAxisCode::ABS_Y.0 {value} else {0};
                                        let mouse_movement_event = mouse_events::MouseMovementEvent::new(
                                            code,
                                            constants::MOUSE_ABSOLUTE_STR.to_string(),
                                            position_x,
                                            position_y,
                                            mouse_events::MouseMovementType::ABSOLUTE as u16,
                                        );
                                        events_to_send.push(mouse_events::MouseEvent::MovementEvent(mouse_movement_event));
                                    }
                                },
                                evdev::EventType::RELATIVE => {
                                    if code == evdev::RelativeAxisCode::REL_X.0 || code == evdev::RelativeAxisCode::REL_Y.0 {
                                        let translation_x = if code == evdev::RelativeAxisCode::REL_X.0 {value} else {0};
                                        let translation_y = if code == evdev::RelativeAxisCode::REL_Y.0 {value} else {0};
                                        let mouse_movement_event = mouse_events::MouseMovementEvent::new(
                                            code,
                                            constants::MOUSE_RELATIVE_STR.to_string(),
                                            translation_x,
                                            translation_y,
                                            mouse_events::MouseMovementType::RELATIVE as u16,
                                        );
                                        events_to_send.push(mouse_events::MouseEvent::MovementEvent(mouse_movement_event));
                                    } else if code == evdev::RelativeAxisCode::REL_WHEEL.0 || code == evdev::RelativeAxisCode::REL_WHEEL_HI_RES.0 {
                                        let is_high_resolution = code == evdev::RelativeAxisCode::REL_WHEEL_HI_RES.0;
                                        let wheel_event = mouse_events::WheelEvent::new(
                                            code,
                                            constants::MOUSE_WHEEL_STR.to_string(),
                                            0,
                                            value,
                                            is_high_resolution,
                                        );
                                        events_to_send.push(mouse_events::MouseEvent::WheelEvent(wheel_event));
                                    } else if code == evdev::RelativeAxisCode::REL_HWHEEL.0 || code == evdev::RelativeAxisCode::REL_HWHEEL_HI_RES.0 {
                                        let is_high_resolution = code == evdev::RelativeAxisCode::REL_HWHEEL_HI_RES.0;
                                        let wheel_event = mouse_events::WheelEvent::new(
                                            code,
                                            constants::MOUSE_HWHEEL_STR.to_string(),
                                            value,
                                            0,
                                            is_high_resolution,
                                        );
                                        events_to_send.push(mouse_events::MouseEvent::WheelEvent(wheel_event));
                                    }
                                },
                                _ => {
                                    /*
                                    println!("Unknown: {:?}", event);
                                    println!("Value: {}", event.value());
                                    println!("Code: {}", event.code());
                                    */
                                }
                            }
                        }
                    },
                    Err(err) => { return Err(format!("Could not fetch mouse events: {}", err)); },
                };

                if !self.blocking_mode || !events_to_send.is_empty() {
                    break;
                }
            }

            Ok(events_to_send)
        }

        #[cfg(target_os = "macos")] {
            let mut events_to_send = Vec::new();
            // This loop is designed to ensure that in blocking mode, at least one event is returned before yielding.
            loop {
                if self.blocking_mode {
                    let signal_mouse_event;
                    {
                        let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                        match xavkeyboardandmousegrabber_handle.lock() {
                            Ok(handle) => {
                                signal_mouse_event = handle.signal_mouse_event.clone();
                            },
                            Err(err) => {
                                return Err(format!("Failed to block for mouse events: {}", err));
                            },
                        };
                    }
                    match signal_mouse_event.0.lock() {
                        Ok(lock) => {
                            match signal_mouse_event.1.wait(lock) {
                                Ok(_) => (),
                                Err(err) => {
                                    return Err(format!("Failed to awake for mouse events: {}", err));
                                },
                            }
                        },
                        Err(err) => {
                            return Err(format!("Failed to block to wait for mouse events: {}", err));
                        },
                    };
                }

                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        use std::collections::VecDeque;
                        let mut unrelated_mouse_events: VecDeque<globals::MouseDeviceEvent> = VecDeque::new();
                        let events= &mut handle.mouse_device_events;

                        const DISCARD_EVENTS_AFTER_MS: u64 = 5 * 1000;
                        let now = std::time::SystemTime::now();
                        let since_the_epoch = now
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or(std::time::Duration::new(0, 0));
                        let now_ms = since_the_epoch.as_millis() as u64;

                        while let Some(event) = events.pop_front() {
                            if event.device_id == self.device_path {
                                events_to_send.push(event.mouse_event);
                            } else if event.timestamp > now_ms - DISCARD_EVENTS_AFTER_MS  {
                                unrelated_mouse_events.push_front(event);
                            }
                            // Otherwise, discard old events
                        }
                        events.extend(unrelated_mouse_events);

                        globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    },
                    Err(err) => {
                        return Err(format!("Could not fetch mouse events: {}", err));
                    },
                };

                if !self.blocking_mode || !events_to_send.is_empty() {
                    break;
                }
            }

            Ok(events_to_send)
        }

        #[cfg(target_os = "windows")] {
            let mut events_to_send = Vec::new();
            // This loop is designed to ensure that in blocking mode, at least one event is returned before yielding.
            loop {
                if self.blocking_mode {
                    let signal_mouse_event;
                    {
                        let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                        match xavkeyboardandmousegrabber_handle.lock() {
                            Ok(handle) => {
                                signal_mouse_event = handle.signal_mouse_event.clone();
                            },
                            Err(err) => {
                                return Err(format!("Failed to block for mouse events: {}", err));
                            },
                        };
                    }
                    match signal_mouse_event.0.lock() {
                        Ok(lock) => {
                            match signal_mouse_event.1.wait(lock) {
                                Ok(_) => (),
                                Err(err) => {
                                    return Err(format!("Failed to awake for mouse events: {}", err));
                                },
                            }
                        },
                        Err(err) => {
                            return Err(format!("Failed to block to wait for mouse events: {}", err));
                        },
                    };
                }

                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        use std::collections::VecDeque;
                        let mut unrelated_mouse_events: VecDeque<globals::MouseDeviceEvent> = VecDeque::new();
                        let events= &mut handle.mouse_device_events;

                        const DISCARD_EVENTS_AFTER_MS: u64 = 5 * 1000;
                        let now = std::time::SystemTime::now();
                        let since_the_epoch = now
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or(std::time::Duration::new(0, 0));
                        let now_ms = since_the_epoch.as_millis() as u64;

                        while let Some(event) = events.pop_front() {
                            if event.device_path == self.device_path {
                                events_to_send.push(event.mouse_event);
                            } else if event.timestamp > now_ms - DISCARD_EVENTS_AFTER_MS  {
                                unrelated_mouse_events.push_front(event);
                            }
                            // Otherwise, discard old events
                        }
                        events.extend(unrelated_mouse_events);

                        globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    },
                    Err(err) => {
                        return Err(format!("Could not fetch mouse events: {}", err));
                    },
                };

                if !self.blocking_mode || !events_to_send.is_empty() {
                    break;
                }
            }

            Ok(events_to_send)
        }
    }

    /// Returns true if the struct Mouse is linked to a real device.
    ///
    /// On linux, an evdev device is initialized
    ///
    /// On macOS, the device_path is not empty or null ("0")
    ///
    /// On windows, the device_path is not empty. Some devices like an integrated touchpad could have an empty path,
    /// but list_available_mouses() would not enumerate it.
    pub fn is_real_device(&self) -> bool {
        #[cfg(target_os = "linux")] {
            self.device.is_some()
        }

        #[cfg(target_os = "macos")] {
            !self.device_path.is_empty() && self.device_path != "0"
        }

        #[cfg(target_os = "windows")] {
            !self.device_path.is_empty()
        }
    }
}

/// Returns an array of the available mouses.
///
/// If the resulting vector is empty, the reason could be one the following:
/// - no mouse is plugged in
/// - permissions are missing
///   - on linux, libevdev requires user to have some permissions
///   - on macOS, the program might need accessibility permission
///   - on Windows, the program might requires to have elevated permissions. Furthermore,
///     integrated devices, such as a touchpad, might not be discovered.
/// - the system is not linux, macOS or Windows
/// - a bug
pub fn list_available_mouses() -> Vec<MouseProperties> {
    #[cfg(target_os = "linux")] {
        let mut available_mouses = Vec::new();

        let mut devices = evdev::enumerate().collect::<Vec<_>>();
        // Sort by name, so that a device named "usb mouse" would come before "usb mouse controller"
        devices.sort_by(|path1, path2|
            path1.1.name().unwrap_or("Unnamed Device").cmp(path2.1.name().unwrap_or("Unnamed Device")) );

        for device in devices.iter() {
            let device_name = device.1.name().unwrap_or("Unnamed Device").to_string();
            let device_path = device.0.as_path();

            let mut has_rel_x = false;
            let mut has_rel_y = false;
            if let Some(attribute_set_ref) = device.1.supported_relative_axes() {
                let relative_axes = Vec::from_iter(attribute_set_ref.into_iter());
                for relative_axe in relative_axes {
                    let name = format!("{:?}", relative_axe);
                    // heuristic to validate that the device is a mouse
                    if name.contains("REL_X") {
                        has_rel_x = true;
                    }
                    if name.contains("REL_Y") {
                        has_rel_y = true;
                    }
                }
            }

            if let Some(attribute_set_ref) = device.1.supported_keys() {
                let device_path = device_path.as_os_str().to_str().unwrap_or("").to_string();
                let mut supported_keys = Vec::new();

                let keys = Vec::from_iter(attribute_set_ref.into_iter());
                let mut is_mouse = false;
                let mut has_btn = false;
                for key in keys {
                    let key_name = format!("{:?}", key);
                    // heuristic to validate that the device is a mouse
                    if key_name.contains("BTN_") {
                        has_btn = true;
                    }

                    supported_keys.push(key_events::KeyProperties {
                        code: key.code(),
                        name: key_name,
                    });
                }
                if has_btn && has_rel_x && has_rel_y {
                    is_mouse = true;
                }

                if is_mouse && !device_path.is_empty() {
                    available_mouses.push(MouseProperties {
                        device_name,
                        device_path,
                        supported_keys,
                    });
                }
            }
        }

        available_mouses
    }

    #[cfg(target_os = "macos")] {
        let devices = macos_utils::enumerate_mouse_devices();
        let mut mouses = Vec::with_capacity(devices.len());
        for device in devices {
            mouses.push(MouseProperties {
                device_name: device.name,
                device_path: device.source_id,
                supported_keys: mouse_events::get_default_supported_mouse_buttons(),
            });
        }
        mouses
    }

    #[cfg(target_os = "windows")] {
        let mut mouses = Vec::new();
        let default_name = "Unknown mouse name";
        let raw_device_list = windows_utils::get_raw_input_device_list();
        for device in raw_device_list {
            if device.dwType != Win32::UI::Input::RIM_TYPEMOUSE {
                continue;
            }

            let device_path = windows_utils::get_input_device_pathname(&device.hDevice);
            if device_path.is_empty() {
                continue;
            }

            mouses.push(MouseProperties {
                device_name: default_name.to_string(),
                device_path,
                supported_keys: mouse_events::get_default_supported_mouse_buttons(),
            })
        }

        let device_info_list = windows_utils::get_device_info_list(& Win32::Devices::DeviceAndDriverInstallation::GUID_DEVCLASS_MOUSE, default_name);
        for mouse in &mut mouses {
            if let Some(device_info) = windows_utils::find_device_info(&mouse.device_path, &device_info_list) {
                mouse.device_name = device_info.name;
            }
        }
        mouses
    }
}

/// Returns a Mouse if successful.
///
/// If blocking_mode is set to true, the function get_recent_events in Mouse will be blocking until the next mouse event occurs.
/// This is useful to minimize latency and CPU usage.
///
/// # Errors
///
/// * Device error with get_mouse: {err}
/// * Failed to get mouse because of nonblocking not working: {err}
pub fn get_mouse(device_path: String, blocking_mode: bool) -> Result<Mouse, String> {
    #[cfg(target_os = "linux")] {
        let device_result = evdev::Device::open(&device_path);
        match device_result {
            Ok(device) => {
                let device_name = device.name().unwrap_or("Unnamed Device").to_string();
                match device.set_nonblocking(!blocking_mode) {
                    Ok(_) => {},
                    Err(err) => return Err(format!("Failed to get mouse because of nonblocking not working: {}", err)),
                }
                let supported_keys = keyboard::get_supported_keys_evdev(&device);

                Ok(Mouse {
                    device_name,
                    device_path,
                    supported_keys,
                    blocking_mode,
                    device: Some(device),
                })
            },
            Err(err) => Err(format!("Device error with get_mouse: {}", err)),
        }
    }

    #[cfg(target_os = "macos")] {
        let mut device_name = "Unknown mouse name".to_string();
        if let Some(name) = macos_utils::get_device_name(&device_path) {
            device_name = name;
        }
        Ok(Mouse {
            device_name,
            device_path,
            supported_keys: mouse_events::get_default_supported_mouse_buttons(),
            blocking_mode,
        })
    }

    #[cfg(target_os = "windows")] {
        let mut device_name = "Unknown mouse name".to_string();
        if let Some(name) = windows_utils::get_device_name(&device_path) {
            device_name = name;
        }
        Ok(Mouse {
            device_name,
            device_path,
            supported_keys: mouse_events::get_default_supported_mouse_buttons(),
            blocking_mode,
        })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mouse_properties_and_mouse_keys_are_consistent() {
        let mouse_properties = MouseProperties {
            device_name: "Usb Mouse".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
        };
        let mouse = Mouse{
            device_name: "Usb Mouse".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        assert_eq!(mouse_properties.get_key(), mouse.get_key());
    }

    #[test]
    fn mouse_get_key_is_unique() {
        let mouse_1 = Mouse {
            device_name: "Usb Mouse".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        let mouse_2 = Mouse {
            device_name: "Usb Mouse".to_string(),
            device_path: "/dev/input/event10".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        let mouse_3 = Mouse {
            device_name: "USB Mouse".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        assert_ne!(mouse_1.get_key(), mouse_2.get_key());
        assert_ne!(mouse_2.get_key(), mouse_3.get_key());
        assert_ne!(mouse_3.get_key(), mouse_1.get_key());
    }

    #[test]
    fn mouse_properties_get_key_is_unique() {
        let mouse_1 = MouseProperties {
            device_name: "Usb Mouse".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
        };
        let mouse_2 = MouseProperties {
            device_name: "Usb Mouse".to_string(),
            device_path: "/dev/input/event10".to_string(),
            supported_keys: Vec::new(),
        };
        let mouse_3 = MouseProperties {
            device_name: "USB Mouse".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
        };
        assert_ne!(mouse_1.get_key(), mouse_2.get_key());
        assert_ne!(mouse_2.get_key(), mouse_3.get_key());
        assert_ne!(mouse_3.get_key(), mouse_1.get_key());
    }
}