#[cfg(target_os = "linux")]
use {
    evdev,
    crate::constants,
};

#[cfg(target_os = "macos")]
use {
    crate::macos_utils,
    crate::globals,
};

#[cfg(target_os = "windows")]
use {
    windows::Win32,
    crate::windows_utils,
};

#[cfg(target_os = "windows")]
use crate::globals;
use crate::key_events;

/// KeyboardProperties contains basic information about a keyboard.
/// 
/// Many functions in this library require it.
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyboardProperties {
    /// keyboard name, for example the name could be "USB Keyboard"
    pub device_name: String,

    /// Identifier or file path to events, for example the path could be "/dev/input/event12" on linux
    pub device_path: String,

    /// supported keys for this keyboard
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub supported_keys: Vec<key_events::KeyProperties>,
}
impl KeyboardProperties {
    /// Returns an id that should be unique
    pub fn get_key(&self) -> String {
        format!("{}-{}", self.device_name, self.device_path)
    }
}

/// Keyboard contains information about a keyboard device and can be used to call methods.
///
/// On linux, has a field device for evdev
#[derive(Debug)]
pub struct Keyboard {
    /// keyboard name, for example the name could be "USB Keyboard"
    pub device_name: String,

    /// file path to events, for example the path could be "/dev/input/event12" on linux
    pub device_path: String,

    /// supported keys for this keyboard
    ///
    /// # Experimental
    ///
    /// This is currently only meaningful for linux.
    pub supported_keys: Vec<key_events::KeyProperties>,

    /// If the struct is created with blocking_mode=true, then the function get_recent_events() becomes blocking.
    pub blocking_mode: bool,

    /// Keyboard device internal state from crate evdev::Device
    #[cfg(target_os = "linux")]
    pub device: Option<evdev::Device>,
}

impl Drop for Keyboard {
    /// When a keyboard is dropped, ungrab the device
    fn drop(&mut self) {
        let _ = self.ungrab();
    }
}

impl Keyboard {
    /// Creates a Keyboard without some initialization. Can be useful when only the data and some functions are needed.
    pub fn new_uninitialized(keyboard_properties: &KeyboardProperties) -> Keyboard {
        Keyboard {
            device_name: keyboard_properties.device_name.clone(),
            device_path: keyboard_properties.device_path.clone(),
            supported_keys: keyboard_properties.supported_keys.clone(),
            blocking_mode: false,

            #[cfg(target_os = "linux")]
            device: None, // No real device
        }
    }

    /// Try to grab the keyboard, to block events sent to the operating system.
    ///
    /// # Errors
    ///
    /// * Failed to grab keyboard: {err}
    /// * Failed to grab keyboard, no device defined for keyboard
    pub fn grab(&mut self) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            let device = match &mut self.device {
            Some(device) => device,
                None => return Err("Failed to grab keyboard, no device defined for keyboard".to_string()), // Early return
            };
            match device.grab() {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to grab keyboard: {}", err)),
            }
        }

        #[cfg(target_os = "macos")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            match xavkeyboardandmousegrabber_handle.lock() {
                Ok(mut handle)  => {
                    let _ = handle.grabbed_keyboards.insert(self.device_path.clone());
                    globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to grab keyboard: {}", err)),
            }
        }

        #[cfg(target_os = "windows")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            let mut lock = xavkeyboardandmousegrabber_handle.lock();
            let result = match &mut lock {
                Ok(handle)  => {
                    let _ = handle.grabbed_keyboards.insert(self.device_path.clone());

                    globals::xavkeyboardandmousegrabber_handle_update(handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to grab keyboard: {}", err)),
            };
            drop(lock);
            result
        }
    }

    /// Check if the keyboard is grabbed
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
                    handle.grabbed_keyboards.contains(&self.device_path)
                },
                Err(_) => false,
            }
        }

        #[cfg(target_os = "windows")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            let lock = xavkeyboardandmousegrabber_handle.lock();
            match lock {
                Ok(handle)  => {
                    handle.grabbed_keyboards.contains(&self.device_path)
                },
                Err(_) => false,
            }
        }
    }

    /// Try to ungrab the keyboard, to reenable events sent by the device after a grab.
    ///
    /// # Errors
    ///
    /// * Failed to ungrab keyboard: {err}
    /// * Failed to ungrab keyboard, no device defined for keyboard
    pub fn ungrab(&mut self) -> Result<(), String> {
        #[cfg(target_os = "linux")] {
            let device = match &mut self.device {
                Some(device) => device,
                None => return Err("Failed to ungrab keyboard, no device defined for keyboard".to_string()), // Early return
            };
            match device.ungrab() {
                Ok(_) => Ok(()),
                Err(err) => Err(format!("Failed to ungrab keyboard: {}", err)),
            }
        }

        #[cfg(target_os = "macos")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            match xavkeyboardandmousegrabber_handle.lock() {
                Ok(mut handle)  => {
                    let _ = handle.grabbed_keyboards.remove(&self.device_path);
                    globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to ungrab keyboard: {}", err)),
            }
        }

        #[cfg(target_os = "windows")] {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            let mut lock = xavkeyboardandmousegrabber_handle.lock();
            let result = match &mut lock {
                Ok(handle)  => {
                    let _ = handle.grabbed_keyboards.remove(&self.device_path);

                    globals::xavkeyboardandmousegrabber_handle_update(handle);
                    Ok(())
                },
                Err(err) => Err(format!("Failed to ungrab keyboard: {}", err)),
            };
            drop(lock);
            result
        }
    }

    /// Returns an id that should be unique
    pub fn get_key(&self) -> String {
        format!("{}-{}", self.device_name, self.device_path)
    }

    /// Returns a KeyboardProperties
    pub fn get_keyboard_properties(&self) -> KeyboardProperties {
        KeyboardProperties {
            device_name: self.device_name.to_string(),
            device_path: self.device_path.to_string(),
            supported_keys: self.supported_keys.clone(),
        }
    }

    /// Returns a KeyboardProperties with empty supported_keys. Faster than get_keyboard_properties.
    pub fn get_keyboard_properties_without_keys(&self) -> KeyboardProperties {
        KeyboardProperties {
            device_name: self.device_name.to_string(),
            device_path: self.device_path.to_string(),
            supported_keys: vec!(),
        }
    }

    /// Returns recent keyboard events.
    ///
    /// If blocking_mode is set to true, this function will block until the next keyboard event occurs.
    /// This is useful to minimize latency and CPU usage.
    ///
    /// On macOS and Windows, if blocking_mode is set to true, no error is thrown when the device
    /// is disconnected or unplugged.
    ///
    /// # Errors
    ///
    /// * Could not fetch keyboard events: {err}
    /// * Failed to get recent events, no device defined for keyboard
    pub fn get_recent_events(&mut self) -> Result<Vec<key_events::KeyEvent>, String> {
        #[cfg(target_os = "linux")] {
            let device = match &mut self.device {
                Some(device)  => device,
                None => return Err("Failed to get recent events, no device defined for keyboard".to_string()), // Early return
            };

            let mut events_to_send = Vec::new();
            // This loop is designed to ensure that in blocking mode, at least one event is returned before yielding.
            loop {
                match device.fetch_events() {
                    Ok(events) => {
                        for event in events {
                            let code = event.code();
                            let name = constants::KeyCode::from(code).code_name();

                            let is_keyboard_event = event.event_type().0 == constants::EVENT_TYPE_KEY;
                            if !is_keyboard_event {
                                continue;
                            }

                            if event.value() == key_events::KeyAction::PRESSED as i32 {
                                events_to_send.push(key_events::KeyEvent::new(
                                    key_events::KeyAction::PRESSED,
                                    code,
                                    name,
                                ));
                            } else if event.value() == key_events::KeyAction::RELEASED as i32 {
                                events_to_send.push(key_events::KeyEvent::new(
                                    key_events::KeyAction::RELEASED,
                                    code,
                                    name,
                                ));
                            } else if event.value() == key_events::KeyAction::REPEATED as i32 {
                                events_to_send.push(key_events::KeyEvent::new(
                                    key_events::KeyAction::REPEATED,
                                    code,
                                    name,
                                ));
                            }
                        }
                    },
                    Err(err) => { return Err(format!("Could not fetch keyboard events: {}", err)); },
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
                    let signal_keyboard_event;
                    {
                        let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                        match xavkeyboardandmousegrabber_handle.lock() {
                            Ok(handle) => {
                                signal_keyboard_event = handle.signal_keyboard_event.clone();
                            },
                            Err(err) => {
                                return Err(format!("Failed to block for keyboard events: {}", err));
                            },
                        };
                    }
                    match signal_keyboard_event.0.lock() {
                        Ok(lock) => {
                            match signal_keyboard_event.1.wait(lock) {
                                Ok(_) => (),
                                Err(err) => {
                                    return Err(format!("Failed to awake for keyboard events: {}", err));
                                },
                            }
                        },
                        Err(err) => {
                            return Err(format!("Failed to block to wait for keyboard events: {}", err));
                        },
                    };
                }

                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        use std::collections::VecDeque;
                        let mut unrelated_key_events: VecDeque<globals::KeyboardDeviceEvent> = VecDeque::new();
                        let events= &mut handle.keyboard_device_events;

                        const DISCARD_EVENTS_AFTER_MS: u64 = 5 * 1000;
                        let now = std::time::SystemTime::now();
                        let since_the_epoch = now
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or(std::time::Duration::new(0, 0));
                        let now_ms = since_the_epoch.as_millis() as u64;

                        while let Some(event) = events.pop_front() {
                            if event.device_id == self.device_path {
                                events_to_send.push(event.keyboard_event);
                            } else if event.timestamp > now_ms - DISCARD_EVENTS_AFTER_MS  {
                                unrelated_key_events.push_front(event);
                            }
                            // Otherwise, discard old events
                        }
                        events.extend(unrelated_key_events);

                        globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    },
                    Err(err) => {
                        return Err(format!("Could not fetch keyboard events: {}", err));
                    },
                }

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
                    let signal_keyboard_event;
                    {
                        let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                        match xavkeyboardandmousegrabber_handle.lock() {
                            Ok(handle) => {
                                signal_keyboard_event = handle.signal_keyboard_event.clone();
                            },
                            Err(err) => {
                                return Err(format!("Failed to block for keyboard events: {}", err));
                            },
                        };
                    }
                    match signal_keyboard_event.0.lock() {
                        Ok(lock) => {
                            match signal_keyboard_event.1.wait(lock) {
                                Ok(_) => (),
                                Err(err) => {
                                    return Err(format!("Failed to awake for keyboard events: {}", err));
                                },
                            }
                        },
                        Err(err) => {
                            return Err(format!("Failed to block to wait for keyboard events: {}", err));
                        },
                    };
                }

                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        use std::collections::VecDeque;
                        let mut unrelated_key_events: VecDeque<globals::KeyboardDeviceEvent> = VecDeque::new();
                        let events= &mut handle.keyboard_device_events;

                        const DISCARD_EVENTS_AFTER_MS: u64 = 5 * 1000;
                        let now = std::time::SystemTime::now();
                        let since_the_epoch = now
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or(std::time::Duration::new(0, 0));
                        let now_ms = since_the_epoch.as_millis() as u64;

                        while let Some(event) = events.pop_front() {
                            if event.device_path == self.device_path {
                                events_to_send.push(event.keyboard_event);
                            } else if event.timestamp > now_ms - DISCARD_EVENTS_AFTER_MS  {
                                unrelated_key_events.push_front(event);
                            }
                            // Otherwise, discard old events
                        }
                        events.extend(unrelated_key_events);

                        globals::xavkeyboardandmousegrabber_handle_update(&mut handle);
                    },
                    Err(err) => {
                        return Err(format!("Could not fetch keyboard events: {}", err));
                    },
                }

                if !self.blocking_mode || !events_to_send.is_empty() {
                    break;
                }
            }

            Ok(events_to_send)
        }
    }

    /// Returns true if the struct Keyboard is linked to a real device.
    ///
    /// On linux, an evdev device is initialized
    ///
    /// On macOS, the device_path is not empty or null ("0")
    ///
    /// On windows, the device_path is not empty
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

/// Returns an array of the available keyboards.
///
/// If the resulting vector is empty, the reason could be one the following:
/// - no keyboard is plugged in
/// - permissions are missing
///   - on linx, libevdev requires user to have some permissions
///   - on macOS, the program might need accessibility permission.
///     Furthermore, a special keyboard "MacOS global other keys" is returned at the end of the list, to have partial support for media keys, which are handled differently and globally by macOS.
///   - on Windows, the program might requires to have elevated permissions. Furthermore,
///     integrated devices, such as a keypad, might not be discovered.
/// - the system is not linux, macOS or Windows
/// - a bug
pub fn list_available_keyboards() -> Vec<KeyboardProperties> {
    #[cfg(target_os = "linux")] {
        let mut available_keyboards = Vec::new();

        let mut devices = evdev::enumerate().collect::<Vec<_>>();
        // Sort by name, so that a device named "usb keyboard" would come before "usb keyboard controller"
        devices.sort_by(|path1, path2|
            path1.1.name().unwrap_or("Unnamed Device").cmp(path2.1.name().unwrap_or("Unnamed Device")) );

        for device in devices.iter() {
            let device_name = device.1.name().unwrap_or("Unnamed Device").to_string();
            let device_path = device.0.as_path();

            if let Some(attribute_set_ref) = device.1.supported_keys() {
                let device_path = device_path.as_os_str().to_str().unwrap_or("").to_string();
                let mut supported_keys = Vec::new();

                let keys = Vec::from_iter(attribute_set_ref.into_iter());
                let mut is_keyboard = false;
                let mut has_key = false;
                for key in keys {
                    let key_name = constants::KeyCode::from(key.code()).code_name();
                    // heuristic to validate that the device is a keyboard
                    if key_name.contains("KEY_ENTER")
                        || key_name.contains("KEY_ESC")
                        || key_name.contains("KEY_MUTE")
                        || key_name.contains("KEY_STOP")
                        || key_name.contains("KEY_VOLUMEDOWN")
                        || key_name.contains("KEY_VOLUMEUP")
                        || key_name.contains("KEY_PREVIOUSSONG")
                        || key_name.contains("KEY_PLAYPAUSE")
                        || key_name.contains("KEY_NEXTSONG")
                        || key_name.contains("KEY_BRIGHTNESSDOWN")
                        || key_name.contains("KEY_BRIGHTNESSUP")
                    {
                        has_key = true;
                    }

                    supported_keys.push(key_events::KeyProperties {
                        code: key.code(),
                        name: key_name,
                    });
                }
                if has_key {
                    is_keyboard = true;
                }

                if is_keyboard && !device_path.is_empty() {
                    available_keyboards.push(KeyboardProperties {
                        device_name,
                        device_path,
                        supported_keys,
                    });
                }
            }
        }

        available_keyboards
    }

    #[cfg(target_os = "macos")] {
        let devices = macos_utils::enumerate_keyboard_devices();
        let mut keyboards = Vec::with_capacity(devices.len() + 1);
        for device in devices {
            keyboards.push(KeyboardProperties {
                device_name: device.name,
                device_path: device.source_id,
                supported_keys: key_events::get_default_supported_keys(),
            });
        }
        // Some keys such as volume up are only fired globally, adding a generic device to capture those keys.
        keyboards.push(KeyboardProperties {
            device_name: "MacOS global other keys".to_string(),
            device_path: "MacOS global other keys".to_string(),
            supported_keys: key_events::get_default_supported_keys(),
        });
        keyboards
    }

    #[cfg(target_os = "windows")] {
        let mut keyboards = Vec::new();
        let default_name = "Unknown keyboard name";
        let raw_device_list = windows_utils::get_raw_input_device_list();
        for device in raw_device_list {
            if device.dwType != Win32::UI::Input::RIM_TYPEKEYBOARD {
                continue;
            }

            let device_path = windows_utils::get_input_device_pathname(&device.hDevice);
            if device_path.is_empty() {
                continue;
            }

            keyboards.push(KeyboardProperties {
                device_name: default_name.to_string(),
                device_path,
                supported_keys: key_events::get_default_supported_keys(),
            })
        }

        let device_info_list = windows_utils::get_device_info_list(& Win32::Devices::DeviceAndDriverInstallation::GUID_DEVCLASS_KEYBOARD, default_name);
        for keyboard in &mut keyboards {
            if let Some(device_info) = windows_utils::find_device_info(&keyboard.device_path, &device_info_list) {
                keyboard.device_name = device_info.name;
            }
        }
        keyboards
    }
}

/// Returns a list a Vector of supported keys from an evdev::Device
#[cfg(target_os = "linux")]
pub fn get_supported_keys_evdev(device: &evdev::Device) -> Vec<key_events::KeyProperties> {
    let mut supported_keys = Vec::new();
    if let Some(attribute_set_ref) = device.supported_keys() {
        let keys = Vec::from_iter(attribute_set_ref);
        for key in keys {
            let key_name = constants::KeyCode::from(key.code()).code_name();
            supported_keys.push(key_events::KeyProperties {
                code: key.code(),
                name: key_name,
            });
        }
    }
    supported_keys
}

/// Returns a Keyboard if successful.
///
/// If blocking_mode is set to true, the function get_recent_events in Keyboard will be blocking until the next keyboard event occurs.
/// This is useful to minimize latency and CPU usage.
/// 
/// # Errors
///
/// * Device error with get_keyboard: {err}
/// * Failed to get keyboard because of nonblocking not working: {err}
pub fn get_keyboard(device_path: String, blocking_mode: bool) -> Result<Keyboard, String> {
    #[cfg(target_os = "linux")] {
        let device_result = evdev::Device::open(&device_path);
        match device_result {
            Ok(device) => {
                let device_name = device.name().unwrap_or("Unnamed Device").to_string();
                match device.set_nonblocking(!blocking_mode) {
                    Ok(_) => {},
                    Err(err) => return Err(format!("Failed to get keyboard because of nonblocking not working: {}", err)),
                }
                let supported_keys = get_supported_keys_evdev(&device);

                Ok(Keyboard {
                    device_name,
                    device_path,
                    supported_keys,
                    blocking_mode,
                    device: Some(device),
                })
            },
            Err(err) => Err(format!("Device error with get_keyboard: {}", err)),
        }
    }

    #[cfg(target_os = "macos")] {
        // Exception when device_id is "MacOS global other keys", to be able to capture some global key events, such as volume up.
        if device_path == "MacOS global other keys" {
            return Ok(Keyboard {
                device_name: "MacOS global other keys".to_string(),
                device_path,
                supported_keys: key_events::get_default_supported_keys(),
                blocking_mode,
            });
        }

        let mut device_name = "Unknown keyboard name".to_string();
        if let Some(name) = macos_utils::get_device_name(&device_path) {
            device_name = name;
        }
        Ok(Keyboard {
            device_name,
            device_path,
            supported_keys: key_events::get_default_supported_keys(),
            blocking_mode,
        })
    }

    #[cfg(target_os = "windows")] {
        let mut device_name = "Unknown keyboard name".to_string();
        if let Some(name) = windows_utils::get_device_name(&device_path) {
            device_name = name;
        }
        Ok(Keyboard {
            device_name,
            device_path,
            supported_keys: key_events::get_default_supported_keys(),
            blocking_mode,
        })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_properties_and_keyboard_keys_are_consistent() {
        let keyboard_properties = KeyboardProperties {
            device_name: "Usb Keyboard".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
        };
        let keyboard = Keyboard {
            device_name: "Usb Keyboard".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        assert_eq!(keyboard_properties.get_key(), keyboard.get_key());
    }

    #[test]
    fn keyboard_get_key_is_unique() {
        let keyboard_1 = Keyboard {
            device_name: "Usb Keyboard".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        let keyboard_2 = Keyboard {
            device_name: "Usb Keyboard".to_string(),
            device_path: "/dev/input/event10".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        let keyboard_3 = Keyboard {
            device_name: "USB Keyboard".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
            blocking_mode: false,
            #[cfg(target_os = "linux")]
            device: None,
        };
        assert_ne!(keyboard_1.get_key(), keyboard_2.get_key());
        assert_ne!(keyboard_2.get_key(), keyboard_3.get_key());
        assert_ne!(keyboard_3.get_key(), keyboard_1.get_key());
    }

    #[test]
    fn keyboard_properties_get_key_is_unique() {
        let keyboard_1 = KeyboardProperties {
            device_name: "Usb Keyboard".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
        };
        let keyboard_2 = KeyboardProperties {
            device_name: "Usb Keyboard".to_string(),
            device_path: "/dev/input/event10".to_string(),
            supported_keys: Vec::new(),
        };
        let keyboard_3 = KeyboardProperties {
            device_name: "USB Keyboard".to_string(),
            device_path: "/dev/input/event9".to_string(),
            supported_keys: Vec::new(),
        };
        assert_ne!(keyboard_1.get_key(), keyboard_2.get_key());
        assert_ne!(keyboard_2.get_key(), keyboard_3.get_key());
        assert_ne!(keyboard_3.get_key(), keyboard_1.get_key());
    }
}