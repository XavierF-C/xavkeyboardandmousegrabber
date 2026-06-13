//! Module windows_utils.rs is for Windows only
//!
//! For most users, this module should not be used, because it is not cross-platform.

#[cfg(target_os = "windows")]
use {
    windows::Win32,
};

use crate::constants;
use crate::globals;
#[cfg(target_os = "windows")]
use crate::key_events;
use crate::mouse_events;

#[cfg(target_os = "windows")]
pub fn get_raw_input_device_list() -> Vec<Win32::UI::Input::RAWINPUTDEVICELIST> {
    let mut number_of_devices = 0;
    let number_of_devices_ptr = &mut number_of_devices;
    // First call to get number of devices
    unsafe {
        let _ = Win32::UI::Input::GetRawInputDeviceList(
            Some(std::ptr::null_mut()),
            number_of_devices_ptr,
            size_of::<Win32::UI::Input::RAWINPUTDEVICELIST>() as u32
        );
    }

    let mut devices_list_buffer = Vec::<Win32::UI::Input::RAWINPUTDEVICELIST>::with_capacity(*number_of_devices_ptr as usize);
    let devices_list_ptr = devices_list_buffer.as_mut_ptr();
    unsafe {
        let list_result = Win32::UI::Input::GetRawInputDeviceList(
            Some(devices_list_ptr),
            number_of_devices_ptr,
            size_of::<Win32::UI::Input::RAWINPUTDEVICELIST>() as u32
        );
        if (list_result as i32) == -1 {
            return vec!();
        }
        devices_list_buffer.set_len(*number_of_devices_ptr as usize);
    }
    devices_list_buffer
}

/// Returns an empty string if no pathname is found
#[cfg(target_os = "windows")]
pub fn get_input_device_pathname(hdevice: &Win32::Foundation::HANDLE) -> String {
    let mut pathname_buffer: Vec<u16> = Vec::<u16>::with_capacity(256); // Could be optimized, how big can a device path with GUID be?
    let pathname_ptr = pathname_buffer.as_mut_ptr();
    let mut pathname_size = pathname_buffer.capacity() as u32;
    let pathname_size_ptr = &mut pathname_size;
    let device_path;
    unsafe {
        let size_result = Win32::UI::Input::GetRawInputDeviceInfoW(Some(*hdevice), Win32::UI::Input::RIDI_DEVICENAME, Some(pathname_ptr as *mut std::ffi::c_void), pathname_size_ptr);
        if (size_result as i32) == -1 {
            device_path = "".to_string();
        } else {
            pathname_buffer.set_len(size_result as usize);
            let device_path_result = std::string::String::from_utf16(&pathname_buffer);
            device_path = match device_path_result {
                Ok(path) => {
                    // Remove null terminator from string
                    path.trim_matches(char::from(0)).to_string()
                },
                Err(_) => "".to_string(),
            };
        }
    }
    device_path
}

/// pathname should be something like "\\?\ACPI#LEN0307#4&deccb78&0#{378de44c-56ef-11d1-bc8c-00a0c91405dd}"
#[cfg(target_os = "windows")]
pub fn get_device_name(pathname: &str) -> Option<String> {
    // Not the most optimized function, but used for convenience
    let device_info_list = get_device_info_list(& Win32::Devices::DeviceAndDriverInstallation::GUID_DEVCLASS_MOUSE, "");
    if let Some(device_info) = find_device_info(pathname, &device_info_list) {
        return Some(device_info.name);
    }
    let device_info_list = get_device_info_list(& Win32::Devices::DeviceAndDriverInstallation::GUID_DEVCLASS_KEYBOARD, "");
    if let Some(device_info) = find_device_info(pathname, &device_info_list) {
        return Some(device_info.name);
    }
    None
}

#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DeviceInfo {
    /// Used to associate with a device path. Could be something like "ACPI\LEN0307\4&DECCB78&0"
    pub instance_id: String,

    /// Name associated with the device. Could be something like "HID-compliant mouse"
    pub name: String,
}

/// Returns an empty string if no pathname is found
/// 
/// default_name is used when a device name was not found
#[cfg(target_os = "windows")]
pub fn get_device_info_list(device_type_filter: &windows::core::GUID, default_name: &str) -> Vec<DeviceInfo> {
    let mut device_info_list = vec!();
    let hdevinfo_handle;
    unsafe {
        hdevinfo_handle = Win32::Devices::DeviceAndDriverInstallation::SetupDiGetClassDevsW(
            Some(device_type_filter),
            None,
            None,
            Win32::Devices::DeviceAndDriverInstallation::DIGCF_PRESENT,
        );
    }
    if let Ok(hdevinfo_handle) = hdevinfo_handle {
        let mut device_info_data = Win32::Devices::DeviceAndDriverInstallation::SP_DEVINFO_DATA {
            cbSize: size_of::<Win32::Devices::DeviceAndDriverInstallation::SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        let mut dev_proptype = Win32::Devices::Properties::DEVPROPTYPE::default();

        let mut i = 0;
        loop {
            let enum_device_info;
            unsafe {
                enum_device_info = Win32::Devices::DeviceAndDriverInstallation::SetupDiEnumDeviceInfo(
                    hdevinfo_handle,
                    i,
                    &mut device_info_data,
                );
                i += 1;
                let last_error = Win32::Foundation::GetLastError();
                if last_error == Win32::Foundation::ERROR_NO_MORE_ITEMS {
                    break;
                }
            }

            if enum_device_info.is_err() {
                continue;
            }

            let mut device_info = DeviceInfo {
                instance_id: "".to_string(),
                name: "".to_string(),
            };

            let mut required_size: u32 = 0;
            let required_size_ptr = &mut required_size;
            unsafe {
                // First call to get required buffer size
                let _ = Win32::Devices::DeviceAndDriverInstallation::SetupDiGetDevicePropertyW(
                    hdevinfo_handle,
                    & device_info_data,
                    & Win32::Devices::Properties::DEVPKEY_Device_InstanceId,
                    &mut dev_proptype,
                    None,
                    Some(required_size_ptr),
                    0,
                );

                let mut property_buffer: Vec::<u8> = vec![0; *required_size_ptr as usize];
                let mut property_buffer_ref: &mut [u8]  = &mut property_buffer;
                let device_property = Win32::Devices::DeviceAndDriverInstallation::SetupDiGetDevicePropertyW(
                    hdevinfo_handle,
                    & device_info_data,
                    & Win32::Devices::Properties::DEVPKEY_Device_InstanceId,
                    &mut dev_proptype,
                    Some(&mut property_buffer_ref),
                    None,
                    0,
                );
                if device_property.is_err() {
                    continue;
                } else {
                    let property_string_result = property_buffer.chunks_exact(2)
                        .map(|chunk| u16::from_ne_bytes([chunk[0], chunk[1]]))
                        .collect::<Vec<u16>>();
                    let property_string_result = String::from_utf16(&property_string_result);
                    device_info.instance_id = match property_string_result {
                        Ok(property) => {
                            // Remove null terminator from string
                            property.trim_matches(char::from(0)).to_string()
                        },
                        Err(_) => continue,
                    };
                }

                // First call to get required buffer size
                let _ = Win32::Devices::DeviceAndDriverInstallation::SetupDiGetDevicePropertyW(
                    hdevinfo_handle,
                    & device_info_data,
                    & Win32::Devices::Properties::DEVPKEY_NAME,
                    &mut dev_proptype,
                    None,
                    Some(required_size_ptr),
                    0,
                );
                // Reuse buffer to get device name
                property_buffer.resize(*required_size_ptr as usize, 0);
                let mut property_buffer_ref: &mut [u8]  = &mut property_buffer;
                let device_property = Win32::Devices::DeviceAndDriverInstallation::SetupDiGetDevicePropertyW(
                    hdevinfo_handle,
                    & device_info_data,
                    & Win32::Devices::Properties::DEVPKEY_NAME,
                    &mut dev_proptype,
                    Some(&mut property_buffer_ref),
                    None,
                    0,
                );
                if device_property.is_err() {
                    device_info.name = default_name.to_string();
                } else {
                    let property_string_result = property_buffer.chunks_exact(2)
                        .map(|chunk| u16::from_ne_bytes([chunk[0], chunk[1]]))
                        .collect::<Vec<u16>>();
                    let property_string_result = String::from_utf16(&property_string_result);
                    device_info.name = match property_string_result {
                        Ok(property) => {
                            // Remove null terminator from string
                            property.trim_matches(char::from(0)).to_string()
                        },
                        Err(_) => default_name.to_string(),
                    };
                }
            }

            device_info_list.push(device_info);
        }

        // Free memory for Windows
        unsafe {
            let _ = Win32::Devices::DeviceAndDriverInstallation::SetupDiDestroyDeviceInfoList(hdevinfo_handle);
        }
    }
    device_info_list
}

/// pathname should be something like "\\?\ACPI#LEN0307#4&deccb78&0#{378de44c-56ef-11d1-bc8c-00a0c91405dd}"
#[cfg(target_os = "windows")]
pub fn find_device_info(pathname: &str, device_info_list: &Vec<DeviceInfo>) -> Option<DeviceInfo> {
    'outer: for device_info in device_info_list {
        // Should always work to match a pathname to an instanceId (e.g. "ACPI\LEN0307\4&DECCB78&0")
        let instance_id_parts: Vec<&str> = device_info.instance_id.split('\\').collect();
        for part in instance_id_parts {
            if !pathname.to_ascii_lowercase().contains(&part.to_ascii_lowercase()) {
                continue 'outer;
            }
        }
        return Some(DeviceInfo {
            instance_id: device_info.instance_id.clone(),
            name: device_info.name.clone(),
        });
    }
    None
}

/// Update the struct XavKeyboardAndMouseGrabberHandle with received raw keyboard input events
///
/// # Safety
///
/// The parameter hrawinput should be generated by Windows API calls.
#[cfg(target_os = "windows")]
pub unsafe fn process_raw_keyboard_events(hrawinput: Win32::UI::Input::HRAWINPUT, pathname: String) {
    let mut size: u32 = 0;
    let size_ptr: *mut u32 = &mut size;
    // First call to get buffer size
    let _ = Win32::UI::Input::GetRawInputData(
        hrawinput,
        Win32::UI::Input::RID_INPUT,
        None,
        size_ptr,
        std::mem::size_of::<Win32::UI::Input::RAWINPUTHEADER>() as u32,
    );
    let mut pdata_buffer = Vec::with_capacity(*size_ptr as usize);
    let pdata: *mut Win32::UI::Input::RAWINPUT = pdata_buffer.as_mut_ptr();
    let _ = Win32::UI::Input::GetRawInputData(
        hrawinput,
        Win32::UI::Input::RID_INPUT,
        Some(pdata as *mut std::ffi::c_void),
        size_ptr,
        std::mem::size_of::<Win32::UI::Input::RAWINPUTHEADER>() as u32,
    );

    if Win32::UI::Input::RID_DEVICE_INFO_TYPE((*pdata).header.dwType) == Win32::UI::Input::RIM_TYPEKEYBOARD {
        let mut received_events_to_send: Vec<globals::KeyboardDeviceEvent> = Vec::new();

        let now = std::time::SystemTime::now();
        let since_the_epoch = now
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or(std::time::Duration::new(0, 0));
        let timestamp_ms = since_the_epoch.as_millis() as u64;

        let mut make_code = (*pdata).data.keyboard.MakeCode;
        let flags = (*pdata).data.keyboard.Flags;

        // Take into account extended key codes
        if flags & Win32::UI::WindowsAndMessaging::RI_KEY_E0 as u16 != 0 {
            make_code |= 0xe000;
        }
        if flags & Win32::UI::WindowsAndMessaging::RI_KEY_E1 as u16 != 0 {
            make_code |= 0xe100;
        }
        let linux_scan_code = constants::windows_to_linux_scan_code(make_code);

        // TODO, should there be some exclusions, e.g. make_code == Win32::Devices::HumanInterfaceDevice::KEYBOARD_OVERRUN_MAKE_CODE
        if flags & 0x1 == Win32::UI::WindowsAndMessaging::RI_KEY_MAKE as u16 {
            let state = if globals::LAST_PRESSED_KEY_CODE.load(std::sync::atomic::Ordering::SeqCst) == linux_scan_code
                { key_events::KeyAction::REPEATED }
                else { key_events::KeyAction::PRESSED };

            let key_pressed_event = key_events::KeyEvent {
                state,
                code: linux_scan_code,
                name: constants::KeyCode::from(linux_scan_code).code_name(),
            };
            received_events_to_send.push(globals::KeyboardDeviceEvent {
                keyboard_event: key_pressed_event,
                timestamp: timestamp_ms,
                device_path: pathname.clone(),
            });
        } else if flags & 0x1 == Win32::UI::WindowsAndMessaging::RI_KEY_BREAK as u16 {
            let key_released_event = key_events::KeyEvent {
                state: key_events::KeyAction::RELEASED,
                code: linux_scan_code,
                name: constants::KeyCode::from(linux_scan_code).code_name(),
            };
            received_events_to_send.push(globals::KeyboardDeviceEvent {
                keyboard_event: key_released_event,
                timestamp: timestamp_ms,
                device_path: pathname.clone(),
            });
        }

        let xavkeyboardandmousegrabber_handle: &std::sync::Mutex<globals::XavKeyboardAndMouseGrabberHandle> = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
        let is_grabbed;
        let mut guess_valid_non_synthetic_event = false;
        let replicate_blocked_event = globals::SHOULD_BLOCK_KEYBOARDS.load(std::sync::atomic::Ordering::SeqCst);
        let mut should_send_event: bool = false;
        let mut received_events = vec!();
        let mut lock = xavkeyboardandmousegrabber_handle.lock();
        let _ = match &mut lock {
            Ok(handle)  => {
                is_grabbed = handle.grabbed_keyboards.contains(&pathname);
                for event in received_events_to_send.iter() {
                    guess_valid_non_synthetic_event = guess_valid_non_synthetic_event || handle.guess_valid_non_synthetic_keyboard_event(event);

                    // Update information about repeated key events
                    if !handle.pressed_key_codes.contains(&event.keyboard_event.code)
                        && event.keyboard_event.state == key_events::KeyAction::PRESSED {
                        handle.pressed_key_codes.insert(event.keyboard_event.code);
                        globals::LAST_PRESSED_KEY_CODE.store(event.keyboard_event.code, std::sync::atomic::Ordering::SeqCst);
                    } else if event.keyboard_event.state == key_events::KeyAction::RELEASED {
                        handle.pressed_key_codes.remove(&event.keyboard_event.code);
                        if globals::LAST_PRESSED_KEY_CODE.load(std::sync::atomic::Ordering::SeqCst) == event.keyboard_event.code {
                            globals::LAST_PRESSED_KEY_CODE.store(0, std::sync::atomic::Ordering::SeqCst);
                        }
                    }
                }
                received_events = received_events_to_send.clone();

                should_send_event = replicate_blocked_event && !is_grabbed && (!pathname.is_empty() || guess_valid_non_synthetic_event);

                let keyboard_device_events: &mut std::collections::VecDeque<globals::KeyboardDeviceEvent> = &mut handle.keyboard_device_events;
                keyboard_device_events.extend(received_events_to_send);
                globals::xavkeyboardandmousegrabber_handle_update(handle);
                handle.signal_keyboard_event.1.notify_all();
                Ok(())
            },
            Err(_) => Err(()),
        };
        drop(lock);

        // Send non synthetic, non grabbed events with SendInput, after XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE lock is released
        if should_send_event {
            for device_event in received_events {
                let _ = send_input_key_event(&device_event.keyboard_event);
            }
        }
    }
}

/// Update the struct XavKeyboardAndMouseGrabberHandle with received raw mouse input events
///
/// # Safety
///
/// The parameter hrawinput should be generated by Windows API calls.
#[cfg(target_os = "windows")]
pub unsafe fn process_raw_mouse_events(hrawinput: Win32::UI::Input::HRAWINPUT, pathname: String) {
    let mut size: u32 = 0;
    let size_ptr: *mut u32 = &mut size;
    // First call to get buffer size
    let _ = Win32::UI::Input::GetRawInputData(
        hrawinput,
        Win32::UI::Input::RID_INPUT,
        None,
        size_ptr,
        std::mem::size_of::<Win32::UI::Input::RAWINPUTHEADER>() as u32,
    );
    let mut pdata_buffer = Vec::with_capacity(*size_ptr as usize);
    let pdata: *mut Win32::UI::Input::RAWINPUT = pdata_buffer.as_mut_ptr();
    let _ = Win32::UI::Input::GetRawInputData(
        hrawinput,
        Win32::UI::Input::RID_INPUT,
        Some(pdata as *mut std::ffi::c_void),
        size_ptr,
        std::mem::size_of::<Win32::UI::Input::RAWINPUTHEADER>() as u32,
    );

    if Win32::UI::Input::RID_DEVICE_INFO_TYPE((*pdata).header.dwType) == Win32::UI::Input::RIM_TYPEMOUSE {
        let mut received_events_to_send: Vec<globals::MouseDeviceEvent> = Vec::new();

        let x = (*pdata).data.mouse.lLastX;
        let y = (*pdata).data.mouse.lLastY;
        let is_mouse_move_relative = ((*pdata).data.mouse.usFlags.0 & 0x1) == Win32::UI::Input::MOUSE_MOVE_RELATIVE.0;
        let is_mouse_move_absolute = ((*pdata).data.mouse.usFlags.0 & 0x1) == Win32::UI::Input::MOUSE_MOVE_ABSOLUTE.0;

        let now = std::time::SystemTime::now();
        let since_the_epoch = now
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or(std::time::Duration::new(0, 0));
        let timestamp_ms = since_the_epoch.as_millis() as u64;

        if (x != 0 || y != 0) && is_mouse_move_relative {
            let mouse_movement = mouse_events::MouseMovementEvent {
                code: 0, // unused on Windows
                name: "".to_string(), // unused on Windows
                movement_type: mouse_events::MouseMovementType::RELATIVE as u16,
                x,
                y,
            };
            received_events_to_send.push(globals::MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::MovementEvent(mouse_movement),
                timestamp: timestamp_ms,
                device_path: pathname.clone(),
            });
        }
        if is_mouse_move_absolute {
            let mouse_movement = mouse_events::MouseMovementEvent {
                code: 0, // unused on Windows
                name: "".to_string(), // unused on Windows
                movement_type: mouse_events::MouseMovementType::ABSOLUTE as u16,
                x,
                y,
            };
            received_events_to_send.push(globals::MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::MovementEvent(mouse_movement),
                timestamp: timestamp_ms,
                device_path: pathname.clone(),
            });
        }

        match (*pdata).data.mouse.Anonymous.Anonymous.usButtonFlags as u32 {
            Win32::UI::WindowsAndMessaging::RI_MOUSE_LEFT_BUTTON_DOWN => {
                let mouse_key_event = mouse_events::MouseKeyEvent {
                    state:  mouse_events::MouseAction::PRESSED,
                    code: constants::BTN_LEFT,
                    name: constants::BTN_LEFT_STR.to_string(),
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            Win32::UI::WindowsAndMessaging::RI_MOUSE_LEFT_BUTTON_UP => {
                let mouse_key_event = mouse_events::MouseKeyEvent {
                    state:  mouse_events::MouseAction::RELEASED,
                    code: constants::BTN_LEFT,
                    name: constants::BTN_LEFT_STR.to_string(),
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            Win32::UI::WindowsAndMessaging::RI_MOUSE_MIDDLE_BUTTON_DOWN => {
                let mouse_key_event = mouse_events::MouseKeyEvent {
                    state:  mouse_events::MouseAction::PRESSED,
                    code: constants::BTN_MIDDLE,
                    name: constants::BTN_MIDDLE_STR.to_string(),
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            Win32::UI::WindowsAndMessaging::RI_MOUSE_MIDDLE_BUTTON_UP => {
                let mouse_key_event = mouse_events::MouseKeyEvent {
                    state:  mouse_events::MouseAction::RELEASED,
                    code: constants::BTN_MIDDLE,
                    name: constants::BTN_MIDDLE_STR.to_string(),
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            Win32::UI::WindowsAndMessaging::RI_MOUSE_RIGHT_BUTTON_DOWN => {
                let mouse_key_event = mouse_events::MouseKeyEvent {
                    state:  mouse_events::MouseAction::PRESSED,
                    code: constants::BTN_RIGHT,
                    name: constants::BTN_RIGHT_STR.to_string(),
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            Win32::UI::WindowsAndMessaging::RI_MOUSE_RIGHT_BUTTON_UP => {
                let mouse_key_event = mouse_events::MouseKeyEvent {
                    state:  mouse_events::MouseAction::RELEASED,
                    code: constants::BTN_RIGHT,
                    name: constants::BTN_RIGHT_STR.to_string(),
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            Win32::UI::WindowsAndMessaging::RI_MOUSE_HWHEEL => {
                let mouse_wheel_event = mouse_events::WheelEvent {
                    code: constants::MOUSE_WHEEL_TYPE_HWHEEL,
                    name: "HWHEEL".to_string(),
                    horizontal: (*pdata).data.mouse.Anonymous.Anonymous.usButtonData as i16 as i32, // Double casting to include negative values
                    vertical: 0,
                    is_high_resolution: true,
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::WheelEvent(mouse_wheel_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            Win32::UI::WindowsAndMessaging::RI_MOUSE_WHEEL => {
                let mouse_wheel_event = mouse_events::WheelEvent {
                    code: constants::MOUSE_WHEEL_TYPE_WHEEL,
                    name: "WHEEL".to_string(),
                    horizontal: 0,
                    vertical: (*pdata).data.mouse.Anonymous.Anonymous.usButtonData as i16 as i32, // Double casting to include negative values
                    is_high_resolution: true,
                };
                received_events_to_send.push(globals::MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::WheelEvent(mouse_wheel_event),
                    timestamp: timestamp_ms,
                    device_path: pathname.clone(),
                });
            },
            _ => (),
        }

        let xavkeyboardandmousegrabber_handle: &std::sync::Mutex<globals::XavKeyboardAndMouseGrabberHandle> = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
        let is_grabbed;
        let mut guess_valid_non_synthetic_event = false;
        let replicate_blocked_event = globals::SHOULD_BLOCK_MOUSES.load(std::sync::atomic::Ordering::SeqCst);
        let mut should_send_event: bool = false;
        let mut received_events = vec!();
        let mut lock = xavkeyboardandmousegrabber_handle.lock();
        let _ = match &mut lock {
            Ok(handle)  => {
                is_grabbed = handle.grabbed_mouses.contains(&pathname);
                for event in received_events_to_send.iter() {
                    guess_valid_non_synthetic_event = guess_valid_non_synthetic_event || handle.guess_valid_non_synthetic_mouse_event(event);
                }
                received_events = received_events_to_send.clone();

                should_send_event = replicate_blocked_event && !is_grabbed && (!pathname.is_empty() || guess_valid_non_synthetic_event);

                let mouse_device_events: &mut std::collections::VecDeque<globals::MouseDeviceEvent> = &mut handle.mouse_device_events;
                mouse_device_events.extend(received_events_to_send);

                globals::xavkeyboardandmousegrabber_handle_update(handle);
                handle.signal_mouse_event.1.notify_all();
                Ok(())
            },
            Err(_) => Err(()),
        };
        drop(lock);

        // Send non synthetic, non grabbed events with SendInput, after XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE lock is released
        if should_send_event {
            for device_event in received_events {
                let _ = send_input_mouse_event(&device_event.mouse_event);
            }
        }
    }
}


/// If the program has a sufficiently high UIPI, e.g. the level of Local System, this allows to
/// switch to the active desktop, such as default or winlogon.
/// If successful, this allows to send inputs in the login screen or UAC prompts.
#[cfg(target_os = "windows")]
pub fn update_thread_to_active_desktop() -> Result<(), String> {
    const MAXIMUM_ALLOWED: u32 = 33554432u32; // Same as windows_sys::Win32::System::SystemServices::MAXIMUM_ALLOWED
    unsafe {
        let window_station =
            match Win32::System::StationsAndDesktops::GetProcessWindowStation() {
                Ok(window_station) => window_station,
                Err(err) => {
                    return Err(format!("Failed to get window station: {}", err)); // Early return
                }
            };
        match Win32::System::StationsAndDesktops::SetProcessWindowStation(window_station) {
            Ok(_) => (),
            Err(err) => {
                return Err(format!("Failed to set window station: {}", err)); // Early return
            }
        };

        let hdesk_result = windows::Win32::System::StationsAndDesktops::OpenInputDesktop(
            Win32::System::StationsAndDesktops::DF_ALLOWOTHERACCOUNTHOOK,
            true,
            Win32::System::StationsAndDesktops::DESKTOP_ACCESS_FLAGS(
                MAXIMUM_ALLOWED
            )
        );
        match hdesk_result {
            Ok(hdesk) => {
                let result = Win32::System::StationsAndDesktops::SetThreadDesktop(hdesk);
                if let Err(err) = result {
                    return Err(format!("Failed to set thread to active desktop: {}", err)); // Early return
                }

                let _ = windows::Win32::System::StationsAndDesktops::CloseDesktop(hdesk);
                // error is ignored, because it can occur in normal circumstances and it is not critical
            }
            Err(err) => {
                return Err(format!("Failed to get active desktop: {}", err)); // Early return
            }
        };
    }
    Ok(())
}

/// Returns true if the event could be sent
///
/// Assumes the event code is a linux code
#[cfg(target_os = "windows")]
pub fn send_input_key_event(key_event: &key_events::KeyEvent) -> bool {
    send_input_key(key_event.code, key_event.state.clone())
}

/// Returns true if an event could be sent
///
/// Assumes the key_code is a linux code
#[cfg(target_os = "windows")]
pub fn send_input_key(key_code: u16, key_action: key_events::KeyAction) -> bool {
    let mut event_sent = true;

    let windows_scan_code = constants::linux_to_windows_scan_code(key_code);

    let mut pressed_dw_flag = Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_SCANCODE;
    let mut released_dw_flags = Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_KEYUP | Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_SCANCODE;

    // If the key_code is an extended key (0xE___), use an additional flag:
    if windows_scan_code >= 0xE000 {
        pressed_dw_flag |= Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY;
        released_dw_flags |= Win32::UI::Input::KeyboardAndMouse::KEYEVENTF_EXTENDEDKEY;
    }

    let mut virtual_keyboard_inputs = Vec::with_capacity(1);
    // Send pressed key event for PRESSED and REPEATED
    if key_action != key_events::KeyAction::RELEASED {
        let pressed_input = Win32::UI::Input::KeyboardAndMouse::INPUT {
            r#type: Win32::UI::Input::KeyboardAndMouse::INPUT_KEYBOARD,
            Anonymous: Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
                ki: Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                    wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(0), // Unused
                    wScan: windows_scan_code,
                    dwFlags: pressed_dw_flag,
                    time: 0,
                    dwExtraInfo: 0, // Unused
                },
            },
        };
        virtual_keyboard_inputs.push(pressed_input);
    }
    if key_action == key_events::KeyAction::RELEASED {
        let released_input = Win32::UI::Input::KeyboardAndMouse::INPUT {
            r#type: Win32::UI::Input::KeyboardAndMouse::INPUT_KEYBOARD,
            Anonymous: Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
                ki: Win32::UI::Input::KeyboardAndMouse::KEYBDINPUT {
                    wVk: windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY(0), // Unused
                    wScan: windows_scan_code,
                    dwFlags: released_dw_flags,
                    time: 0,
                    dwExtraInfo: 0, // Unused
                },
            },
        };
        virtual_keyboard_inputs.push(released_input);
    }
    unsafe {
        let result = Win32::UI::Input::KeyboardAndMouse::SendInput(
            virtual_keyboard_inputs.as_slice(),
            size_of::<Win32::UI::Input::KeyboardAndMouse::INPUT>() as i32
        );
        if result == 0 {
            event_sent = false;
        }
    }
    event_sent
}

/// Returns true the event could be sent
#[cfg(target_os = "windows")]
pub fn send_input_mouse_event(mouse_event: &mouse_events::MouseEvent) -> bool {
    match mouse_event {
        mouse_events::MouseEvent::KeyEvent(event) => {
            send_input_mouse_button_event(event.code, event.state.clone())
        },
        mouse_events::MouseEvent::MovementEvent(event) => {
            let translation = mouse_events::MouseMovement {
                x: event.x,
                y: event.y,
            };
            send_input_mouse_movement_event(&translation , mouse_events::MouseMovementType::from(event.movement_type))
        },
        mouse_events::MouseEvent::WheelEvent(event) => {
            let wheel_movement = mouse_events::WheelMovement {
                horizontal: event.horizontal,
                vertical: event.vertical,
                is_high_resolution: event.is_high_resolution,
            };
            send_input_mouse_wheel_event(&wheel_movement)
        },
    }
}

/// Returns true if an event could be sent
#[cfg(target_os = "windows")]
pub fn send_input_mouse_button_event(key_code: u16, key_action: mouse_events::MouseAction) -> bool {
    let mut event_sent = true;
    let mut mouse_event_type = 0;

    if key_code == constants::BTN_LEFT {
        mouse_event_type = match key_action {
            mouse_events::MouseAction::PRESSED => Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_LEFTDOWN.0,
            mouse_events::MouseAction::RELEASED =>  Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_LEFTUP.0,
        };
    } else if key_code == constants::BTN_RIGHT {
        mouse_event_type = match key_action {
            mouse_events::MouseAction::PRESSED => Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_RIGHTDOWN.0,
            mouse_events::MouseAction::RELEASED =>  Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_RIGHTUP.0,
        };
    } else if key_code == constants::BTN_MIDDLE {
        mouse_event_type = match key_action {
            mouse_events::MouseAction::PRESSED => Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_MIDDLEDOWN.0,
            mouse_events::MouseAction::RELEASED =>  Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_MIDDLEUP.0,
        };
    } else {
        event_sent = false;
    }

    if event_sent {
        let input = Win32::UI::Input::KeyboardAndMouse::INPUT {
            r#type: Win32::UI::Input::KeyboardAndMouse::INPUT_MOUSE,
            Anonymous: Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
                mi: Win32::UI::Input::KeyboardAndMouse::MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: Win32::UI::Input::KeyboardAndMouse::MOUSE_EVENT_FLAGS(mouse_event_type),
                    time: 0,
                    dwExtraInfo: 0, // Unused
                },
            },
        };
        let virtual_mouse_inputs = vec!(
            input
        );
        unsafe {
            let result = Win32::UI::Input::KeyboardAndMouse::SendInput(
                virtual_mouse_inputs.as_slice(),
                size_of::<Win32::UI::Input::KeyboardAndMouse::INPUT>() as i32
            );
            if result == 0 {
                event_sent = false;
            }
        }
    }
    event_sent
}

/// Returns true if an event could be sent
#[cfg(target_os = "windows")]
pub fn send_input_mouse_movement_event(translation: &mouse_events::MouseMovement, movement_type: mouse_events::MouseMovementType) -> bool {
    let mut event_sent = true;

    let mouse_event_type = match movement_type {
        mouse_events::MouseMovementType::ABSOLUTE => Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_ABSOLUTE | Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_MOVE,
        mouse_events::MouseMovementType::RELATIVE => Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_MOVE,
    };

    let input = Win32::UI::Input::KeyboardAndMouse::INPUT {
        r#type: Win32::UI::Input::KeyboardAndMouse::INPUT_MOUSE,
        Anonymous: Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
            mi: Win32::UI::Input::KeyboardAndMouse::MOUSEINPUT {
                dx: translation.x,
                dy: translation.y,
                mouseData: 0,
                dwFlags: mouse_event_type,
                time: 0,
                dwExtraInfo: 0, // Unused
            },
        },
    };
    let virtual_mouse_inputs = vec!(
        input
    );
    unsafe {
        let result = Win32::UI::Input::KeyboardAndMouse::SendInput(
            virtual_mouse_inputs.as_slice(),
            size_of::<Win32::UI::Input::KeyboardAndMouse::INPUT>() as i32
        );
        if result == 0 {
            event_sent = false;
        }
    }
    event_sent
}

/// Returns true if an event could be sent
#[cfg(target_os = "windows")]
pub fn send_input_mouse_wheel_event(movement: &mouse_events::WheelMovement) -> bool {
    let mut event_sent = true;

    let to_high_resolution = if movement.is_high_resolution
        { 1 }
        else { Win32::UI::WindowsAndMessaging::WHEEL_DELTA as i32 };

    let mut virtual_mouse_inputs = vec!();
    if movement.horizontal != 0 {
        let horizontal_wheel_input = Win32::UI::Input::KeyboardAndMouse::INPUT {
            r#type: Win32::UI::Input::KeyboardAndMouse::INPUT_MOUSE,
            Anonymous: Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
                mi: Win32::UI::Input::KeyboardAndMouse::MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: (to_high_resolution * movement.horizontal) as u32,
                    dwFlags: Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_HWHEEL,
                    time: 0,
                    dwExtraInfo: 0, // Unused
                },
            },
        };
        virtual_mouse_inputs.push(horizontal_wheel_input);
    }
    if movement.vertical != 0 {
        let horizontal_wheel_input = Win32::UI::Input::KeyboardAndMouse::INPUT {
            r#type: Win32::UI::Input::KeyboardAndMouse::INPUT_MOUSE,
            Anonymous: Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
                mi: Win32::UI::Input::KeyboardAndMouse::MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: (to_high_resolution * movement.vertical) as u32,
                    dwFlags: Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_WHEEL,
                    time: 0,
                    dwExtraInfo: 0, // Unused
                },
            },
        };
        virtual_mouse_inputs.push(horizontal_wheel_input);
    }
    if !virtual_mouse_inputs.is_empty() {
        unsafe {
            let result = Win32::UI::Input::KeyboardAndMouse::SendInput(
                virtual_mouse_inputs.as_slice(),
                size_of::<Win32::UI::Input::KeyboardAndMouse::INPUT>() as i32
            );
            if result == 0 {
                event_sent = false;
            }
        }
    }
    event_sent
}