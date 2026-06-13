//! Module macos_utils.rs is for macOS only
//!
//! For most users, this module should not be used, because it is not cross-platform.

#[cfg(target_os = "macos")]
use {
    crate::constants,
    crate::globals,
    crate::key_events,
    crate::mouse_events,
};

/// # Safety
/// 
/// This function should only be used for tap_create.
#[cfg(target_os = "macos")]
pub unsafe extern "C-unwind" fn tap_callback(
    _proxy: objc2_core_graphics::CGEventTapProxy,
    event_type: objc2_core_graphics::CGEventType,
    event: std::ptr::NonNull<objc2_core_graphics::CGEvent>,
    _refcon: *mut std::ffi::c_void,
) -> *mut objc2_core_graphics::CGEvent {
    let registry_source_id = objc2_core_graphics::CGEvent::integer_value_field(
        Some(event.as_ref()),
        objc2_core_graphics::CGEventField(87)
    );
    let mut is_keyboard_related = matches!(event_type, objc2_core_graphics::CGEventType::KeyDown
        | objc2_core_graphics::CGEventType::KeyUp
        | objc2_core_graphics::CGEventType::FlagsChanged);
    let is_mouse_related = matches!(event_type, objc2_core_graphics::CGEventType::LeftMouseDown
        | objc2_core_graphics::CGEventType::LeftMouseUp
        | objc2_core_graphics::CGEventType::RightMouseDown
        | objc2_core_graphics::CGEventType::RightMouseUp
        | objc2_core_graphics::CGEventType::MouseMoved
        | objc2_core_graphics::CGEventType::LeftMouseDragged
        | objc2_core_graphics::CGEventType::RightMouseDragged
        | objc2_core_graphics::CGEventType::OtherMouseDragged
        | objc2_core_graphics::CGEventType::ScrollWheel
        | objc2_core_graphics::CGEventType::OtherMouseDown
        | objc2_core_graphics::CGEventType::OtherMouseUp);
    let source_device = get_source_device(registry_source_id as u64, is_keyboard_related, is_mouse_related);
    let device_id = if let Some(device) = source_device
        { device.source_id.to_string() }
        else { "0".to_string() }; // Otherwise, consider the event to be from a null source

    let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
    let block_event = match xavkeyboardandmousegrabber_handle.lock() {
        Ok(handle) => {
            let mut block = false;
            if is_keyboard_related && handle.grabbed_keyboards.contains(&device_id) {
                block = true;
            }

            if is_mouse_related && handle.grabbed_mouses.contains(&device_id) {
                block = true;
            }

            block
        },
        Err(_err) => false,
    };

    let now = std::time::SystemTime::now();
    let since_the_epoch = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or(std::time::Duration::new(0, 0));
    let timestamp_ms = since_the_epoch.as_millis() as u64;

    unsafe {
        match event_type {
            objc2_core_graphics::CGEventType::Null => {
                // Nothing is done
            },
            objc2_core_graphics::CGEventType::LeftMouseDown => {
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let mouse_key_event = mouse_events::MouseKeyEvent {
                            state: mouse_events::MouseAction::PRESSED,
                            code: constants::BTN_LEFT,
                            name: constants::BTN_LEFT_STR.to_string(),
                        };
                        handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                            mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::LeftMouseUp => {
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let mouse_key_event = mouse_events::MouseKeyEvent {
                            state: mouse_events::MouseAction::RELEASED,
                            code: constants::BTN_LEFT,
                            name: constants::BTN_LEFT_STR.to_string(),
                        };
                        handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                            mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::RightMouseDown => {
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let mouse_key_event = mouse_events::MouseKeyEvent {
                            state: mouse_events::MouseAction::PRESSED,
                            code: constants::BTN_RIGHT,
                            name: constants::BTN_RIGHT_STR.to_string(),
                        };
                        handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                            mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::RightMouseUp => {
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let mouse_key_event = mouse_events::MouseKeyEvent {
                            state: mouse_events::MouseAction::RELEASED,
                            code: constants::BTN_RIGHT,
                            name: constants::BTN_RIGHT_STR.to_string(),
                        };
                        handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                            mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::MouseMoved
            | objc2_core_graphics::CGEventType::LeftMouseDragged
            | objc2_core_graphics::CGEventType::RightMouseDragged
            | objc2_core_graphics::CGEventType::OtherMouseDragged => {
                if block_event {
                    // MouseMoved is not blocked by returning null.
                    // As a work around, simply set the cursor position to its previous position.

                    let previous_cursor_position = get_previous_cursor_position();
                    let _ = objc2_core_graphics::CGWarpMouseCursorPosition(objc2_core_foundation::CGPoint {
                        x: previous_cursor_position.x as f64,
                        y: previous_cursor_position.y as f64,
                    });
                } else {
                    update_cursor_position(event.as_ref());
                }

                let rel_x = objc2_core_graphics::CGEvent::integer_value_field(
                    Some(event.as_ref()),
                    objc2_core_graphics::CGEventField::MouseEventDeltaX
                );
                let rel_y = objc2_core_graphics::CGEvent::integer_value_field(
                    Some(event.as_ref()),
                    objc2_core_graphics::CGEventField::MouseEventDeltaY
                );
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let mut movement_event = mouse_events::MouseMovementEvent {
                            code: 0, // unused on macOS
                            name: "".to_string(), // unused on macOS
                            x: rel_x as i32,
                            y: rel_y as i32,
                            movement_type: mouse_events::MouseMovementType::RELATIVE as u16, 
                        };
                        // Categorize event with no relative movement defined as absolute movement
                        if rel_x == 0 && rel_y == 0 {
                            movement_event.x = handle.cursor_position.x;
                            movement_event.y = handle.cursor_position.y;
                            movement_event.movement_type = mouse_events::MouseMovementType::ABSOLUTE as u16;
                        }
                        handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                            mouse_event: mouse_events::MouseEvent::MovementEvent(movement_event),
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::KeyDown => {
                let scan_code = objc2_core_graphics::CGEvent::integer_value_field(
                    Some(event.as_ref()),
                    objc2_core_graphics::CGEventField::KeyboardEventKeycode
                );
                let linux_scan_code = constants::macos_to_linux_scan_code(scan_code as u16);

                let is_repeat = objc2_core_graphics::CGEvent::integer_value_field(
                    Some(event.as_ref()),
                    objc2_core_graphics::CGEventField::KeyboardEventAutorepeat
                ) > 0;

                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let key_action = if is_repeat
                            { key_events::KeyAction::REPEATED }
                            else { key_events::KeyAction::PRESSED };
                        handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                            keyboard_event: key_events::KeyEvent {
                                state: key_action,
                                code: linux_scan_code,
                                name: constants::KeyCode::from(linux_scan_code).code_name(),
                            },
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::KeyUp => {
                let scan_code = objc2_core_graphics::CGEvent::integer_value_field(
                    Some(event.as_ref()),
                    objc2_core_graphics::CGEventField::KeyboardEventKeycode
                );
                let linux_scan_code = constants::macos_to_linux_scan_code(scan_code as u16);

                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                            keyboard_event: key_events::KeyEvent {
                                state: key_events::KeyAction::RELEASED,
                                code: linux_scan_code,
                                name: constants::KeyCode::from(linux_scan_code).code_name(),
                            },
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::FlagsChanged => {
                let flags = objc2_core_graphics::CGEvent::flags(Some(event.as_ref()));

                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {

                        let capslock = flags.contains(objc2_core_graphics::CGEventFlags::MaskAlphaShift);
                        if !handle.modifier_key_flags.contains_key(&constants::KEY_CAPSLOCK)
                            || handle.modifier_key_flags.get(&constants::KEY_CAPSLOCK).is_some_and(|flag| *flag != capslock)
                        {
                            handle.modifier_key_flags.insert(constants::KEY_CAPSLOCK, capslock);
                            handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                            keyboard_event: key_events::KeyEvent {
                                    state: if capslock { key_events::KeyAction::PRESSED }
                                        else { key_events::KeyAction::RELEASED },
                                    code: constants::KEY_CAPSLOCK,
                                    name: constants::KeyCode::from(constants::KEY_CAPSLOCK).code_name(),
                                },
                                timestamp: timestamp_ms,
                                device_id: device_id.clone(),
                            });
                        }

                        let option = flags.contains(objc2_core_graphics::CGEventFlags::MaskAlternate);
                        let right_option_flag = 0b01000000;
                        let is_right_option = flags.0 & right_option_flag != 0;
                        if !handle.modifier_key_flags.contains_key(&constants::KEY_LEFTALT)
                            || !handle.modifier_key_flags.contains_key(&constants::KEY_RIGHTALT)
                            || handle.modifier_key_flags.get(&constants::KEY_LEFTALT).is_some_and(|flag| *flag != (option && !is_right_option))
                            || handle.modifier_key_flags.get(&constants::KEY_RIGHTALT).is_some_and(|flag| *flag != (option && is_right_option))
                        {
                            if !option {
                                if handle.modifier_key_flags.get(&constants::KEY_LEFTALT).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_LEFTALT,
                                            name: constants::KeyCode::from(constants::KEY_LEFTALT).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                if handle.modifier_key_flags.get(&constants::KEY_RIGHTALT).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_RIGHTALT,
                                            name: constants::KeyCode::from(constants::KEY_RIGHTALT).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                handle.modifier_key_flags.insert(constants::KEY_LEFTALT, option);
                                handle.modifier_key_flags.insert(constants::KEY_RIGHTALT, option);
                            } else {
                                let key = if is_right_option { constants::KEY_RIGHTALT }
                                    else { constants::KEY_LEFTALT };
                                handle.modifier_key_flags.insert(key, option);
                                handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                    keyboard_event: key_events::KeyEvent {
                                        state: key_events::KeyAction::PRESSED,
                                        code: key,
                                        name: constants::KeyCode::from(key).code_name(),
                                    },
                                    timestamp: timestamp_ms,
                                    device_id: device_id.clone(),
                                });
                            }
                        }

                        let command = flags.contains(objc2_core_graphics::CGEventFlags::MaskCommand);
                        let right_command_flag = 0b00010000;
                        let is_right_command = flags.0 & right_command_flag != 0;
                        if !handle.modifier_key_flags.contains_key(&constants::KEY_LEFTMETA)
                            || !handle.modifier_key_flags.contains_key(&constants::KEY_RIGHTMETA)
                            || handle.modifier_key_flags.get(&constants::KEY_LEFTMETA).is_some_and(|flag| *flag != (command && !is_right_command))
                            || handle.modifier_key_flags.get(&constants::KEY_RIGHTMETA).is_some_and(|flag| *flag != (command && is_right_command))
                        {
                            if !command {
                                if handle.modifier_key_flags.get(&constants::KEY_LEFTMETA).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_LEFTMETA,
                                            name: constants::KeyCode::from(constants::KEY_LEFTMETA).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                if handle.modifier_key_flags.get(&constants::KEY_RIGHTMETA).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_RIGHTMETA,
                                            name: constants::KeyCode::from(constants::KEY_RIGHTMETA).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                handle.modifier_key_flags.insert(constants::KEY_LEFTMETA, command);
                                handle.modifier_key_flags.insert(constants::KEY_RIGHTMETA, command);
                            } else {
                                let key = if is_right_command { constants::KEY_RIGHTMETA }
                                    else { constants::KEY_LEFTMETA };
                                handle.modifier_key_flags.insert(key, command);
                                handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                    keyboard_event: key_events::KeyEvent {
                                        state: key_events::KeyAction::PRESSED,
                                        code: key,
                                        name: constants::KeyCode::from(key).code_name(),
                                    },
                                    timestamp: timestamp_ms,
                                    device_id: device_id.clone(),
                                });
                            }
                        }

                        let control = flags.contains(objc2_core_graphics::CGEventFlags::MaskControl);
                        let right_control_flag = 0b00100000_00000000;
                        let is_right_control = flags.0 & right_control_flag != 0;
                        if !handle.modifier_key_flags.contains_key(&constants::KEY_LEFTCTRL)
                            || !handle.modifier_key_flags.contains_key(&constants::KEY_RIGHTCTRL)
                            || handle.modifier_key_flags.get(&constants::KEY_LEFTCTRL).is_some_and(|flag| *flag != (control && !is_right_control))
                            || handle.modifier_key_flags.get(&constants::KEY_RIGHTCTRL).is_some_and(|flag| *flag != (control && is_right_control))
                        {
                            if !control {
                                if handle.modifier_key_flags.get(&constants::KEY_LEFTCTRL).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_LEFTCTRL,
                                            name: constants::KeyCode::from(constants::KEY_LEFTCTRL).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                if handle.modifier_key_flags.get(&constants::KEY_RIGHTCTRL).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_RIGHTCTRL,
                                            name: constants::KeyCode::from(constants::KEY_RIGHTCTRL).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                handle.modifier_key_flags.insert(constants::KEY_LEFTCTRL, control);
                                handle.modifier_key_flags.insert(constants::KEY_RIGHTCTRL, control);
                            } else {
                                let key = if is_right_control { constants::KEY_RIGHTCTRL }
                                    else { constants::KEY_LEFTCTRL };
                                handle.modifier_key_flags.insert(key, control);
                                handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                    keyboard_event: key_events::KeyEvent {
                                        state: key_events::KeyAction::PRESSED,
                                        code: key,
                                        name: constants::KeyCode::from(key).code_name(),
                                    },
                                    timestamp: timestamp_ms,
                                    device_id: device_id.clone(),
                                });
                            }
                        }

                        let shift = flags.contains(objc2_core_graphics::CGEventFlags::MaskShift);
                        let right_shift_flag = 0b00000100;
                        let is_right_shift = flags.0 & right_shift_flag != 0;
                        if !handle.modifier_key_flags.contains_key(&constants::KEY_LEFTSHIFT)
                            || !handle.modifier_key_flags.contains_key(&constants::KEY_RIGHTSHIFT)
                            || handle.modifier_key_flags.get(&constants::KEY_LEFTSHIFT).is_some_and(|flag| *flag != (shift && !is_right_shift))
                            || handle.modifier_key_flags.get(&constants::KEY_RIGHTSHIFT).is_some_and(|flag| *flag != (shift && is_right_shift))
                        {
                            if !shift {
                                if handle.modifier_key_flags.get(&constants::KEY_LEFTSHIFT).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_LEFTSHIFT,
                                            name: constants::KeyCode::from(constants::KEY_LEFTSHIFT).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                if handle.modifier_key_flags.get(&constants::KEY_RIGHTSHIFT).is_some_and(|flag| *flag) {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: key_events::KeyAction::RELEASED,
                                            code: constants::KEY_RIGHTSHIFT,
                                            name: constants::KeyCode::from(constants::KEY_RIGHTSHIFT).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: device_id.clone(),
                                    });
                                }
                                handle.modifier_key_flags.insert(constants::KEY_LEFTSHIFT, shift);
                                handle.modifier_key_flags.insert(constants::KEY_RIGHTSHIFT, shift);
                            } else {
                                let key = if is_right_shift { constants::KEY_RIGHTSHIFT }
                                    else { constants::KEY_LEFTSHIFT };
                                handle.modifier_key_flags.insert(key, shift);
                                handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                    keyboard_event: key_events::KeyEvent {
                                        state: key_events::KeyAction::PRESSED,
                                        code: key,
                                        name: constants::KeyCode::from(key).code_name(),
                                    },
                                    timestamp: timestamp_ms,
                                    device_id: device_id.clone(),
                                });
                            }
                        }
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::ScrollWheel => {
                let vertical_scroll = objc2_core_graphics::CGEvent::integer_value_field(
                    Some(event.as_ref()),
                    objc2_core_graphics::CGEventField::ScrollWheelEventPointDeltaAxis1
                );
                let horizontal_scroll = objc2_core_graphics::CGEvent::integer_value_field(
                    Some(event.as_ref()),
                    objc2_core_graphics::CGEventField::ScrollWheelEventPointDeltaAxis2
                );
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        if vertical_scroll != 0 {
                            let vertical_scroll_event = mouse_events::WheelEvent {
                                code: constants::MOUSE_WHEEL_TYPE_WHEEL,
                                name: constants::MOUSE_WHEEL_STR.to_string(),
                                horizontal: 0,
                                vertical: vertical_scroll as i32,
                                is_high_resolution: true,
                            };
                            handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                                mouse_event: mouse_events::MouseEvent::WheelEvent(vertical_scroll_event),
                                timestamp: timestamp_ms,
                                device_id: device_id.clone(),
                            });
                        }
                        if horizontal_scroll != 0 {
                            let horizontal_scroll_event = mouse_events::WheelEvent {
                                code: constants::MOUSE_WHEEL_TYPE_HWHEEL,
                                name: constants::MOUSE_HWHEEL_STR.to_string(),
                                horizontal: horizontal_scroll as i32,
                                vertical: 0,
                                is_high_resolution: true,
                            };
                            handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                                mouse_event: mouse_events::MouseEvent::WheelEvent(horizontal_scroll_event),
                                timestamp: timestamp_ms,
                                device_id,
                            });
                        }
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::TabletPointer => {
                // Nothing is done
            },
            objc2_core_graphics::CGEventType::OtherMouseDown => {
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let mouse_key_event = mouse_events::MouseKeyEvent {
                            state: mouse_events::MouseAction::PRESSED,
                            code: constants::BTN_MIDDLE,
                            name: constants::BTN_MIDDLE_STR.to_string(),
                        };
                        handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                            mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::OtherMouseUp => {
                let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                match xavkeyboardandmousegrabber_handle.lock() {
                    Ok(mut handle) => {
                        let mouse_key_event = mouse_events::MouseKeyEvent {
                            state: mouse_events::MouseAction::RELEASED,
                            code: constants::BTN_MIDDLE,
                            name: constants::BTN_MIDDLE_STR.to_string(),
                        };
                        handle.mouse_device_events.push_back(globals::MouseDeviceEvent {
                            mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                            timestamp: timestamp_ms,
                            device_id,
                        });
                    },
                    Err(_err) => {}, // Nothing is done
                }
            },
            objc2_core_graphics::CGEventType::TapDisabledByTimeout => {

            },
            objc2_core_graphics::CGEventType::TapDisabledByUserInput => {

            },
            _ => {
                if event_type.0 == 14 /* System defined event */ {
                    let subtype = objc2_core_graphics::CGEvent::integer_value_field(
                        Some(event.as_ref()),
                        objc2_core_graphics::CGEventField(0x53)
                    );

                    if subtype == 8 {
                        let data1 = objc2_core_graphics::CGEvent::integer_value_field(
                            Some(event.as_ref()),
                            objc2_core_graphics::CGEventField(0x95)
                        );

                        let code = data1 >> 16;
                        let mut scan_code = 0;

                        let flags = data1 & 0xFFFF;
                        let is_released = (flags & 0x100) != 0;

                        let mut is_key = false;

                        match code {
                            0 => {
                                is_key = true;
                                scan_code = constants::MACOS_KEY_VOLUME_UP;
                            },
                            1 => {
                                is_key = true;
                                scan_code = constants::MACOS_KEY_VOLUME_DOWN;
                            },
                            2 => {
                                is_key = true;
                                scan_code = constants::KEY_BRIGHTNESSUP; // No macos key
                            },
                            3 => {
                                is_key = true;
                                scan_code = constants::KEY_BRIGHTNESSDOWN; // No macos key
                            },
                            7 => {
                                is_key = true;
                                scan_code = constants::MACOS_KEY_MUTE;
                            },
                            16 => {
                                is_key = true;
                                scan_code = constants::KEY_PLAYPAUSE; // No macos key
                            },
                            17 => {
                                is_key = true;
                                scan_code = constants::KEY_NEXTSONG; // No macos key
                            },
                            18 => {
                                is_key = true;
                                scan_code = constants::KEY_PREVIOUSSONG; // No macos key
                            },
                            19 => {
                                is_key = true;
                                scan_code = constants::KEY_FASTFORWARD; // No macos key
                            },
                            20 => {
                                is_key = true;
                                scan_code = constants::KEY_REWIND; // No macos key
                            },
                            _ => {
                                // Nothing to do
                            }

                        }

                        if is_key {
                            is_keyboard_related = true;
                            let linux_scan_code = constants::macos_to_linux_scan_code(scan_code);

                            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
                            match xavkeyboardandmousegrabber_handle.lock() {
                                Ok(mut handle) => {
                                    handle.keyboard_device_events.push_back(globals::KeyboardDeviceEvent {
                                        keyboard_event: key_events::KeyEvent {
                                            state: if is_released { key_events::KeyAction::RELEASED }
                                                else { key_events::KeyAction::PRESSED },
                                            code: linux_scan_code,
                                            name: constants::KeyCode::from(linux_scan_code).code_name(),
                                        },
                                        timestamp: timestamp_ms,
                                        device_id: "MacOS global other keys".to_string(), // System event are sent to a fake device
                                    });
                                },
                                Err(_err) => {}, // Nothing is done
                            }
                        }

                    }
                }
            }
        }

        if is_keyboard_related {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            match xavkeyboardandmousegrabber_handle.lock() {
                Ok(handle) => {
                    handle.signal_keyboard_event.1.notify_all();
                },
                Err(_) => {
                    // Do nothing
                }
            }
        }
        if is_mouse_related {
            let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
            match xavkeyboardandmousegrabber_handle.lock() {
                Ok(handle) => {
                    handle.signal_mouse_event.1.notify_all();
                },
                Err(_) => {
                    // Do nothing
                }
            }
        }

        if block_event {
            objc2_core_graphics::CGEvent::set_type(Some(event.as_ref()), objc2_core_graphics::CGEventType::Null);
            return std::ptr::null_mut();
        }
    };
    event.as_ptr()
}

#[cfg(target_os = "macos")]
pub fn get_previous_cursor_position() -> mouse_events::MouseMovement {
    let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
    match xavkeyboardandmousegrabber_handle.lock() {
        Ok(handle) => {
            mouse_events::MouseMovement {
                x: handle.cursor_position.x,
                y: handle.cursor_position.y,
            }
        },
        Err(_) => {
            mouse_events::MouseMovement {
                x: 0,
                y: 0,
            }
        }
    }
}

/// Allows to fetch and update the current position into the global XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE
#[cfg(target_os = "macos")]
pub fn update_cursor_position(event: &objc2_core_graphics::CGEvent) {
    let cursor_position = objc2_core_graphics::CGEvent::location(Some(event));
    let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
    match xavkeyboardandmousegrabber_handle.lock() {
        Ok(mut handle) => {
            handle.cursor_position.x = cursor_position.x as i32;
            handle.cursor_position.y = cursor_position.y as i32;
        },
        Err(_) => {
            // Do nothing
        }
    }
}

/// Allows to fetch and update the current position into the global XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE
#[cfg(target_os = "macos")]
pub fn update_cursor_position_without_event() {
    let generated_event = objc2_core_graphics::CGEvent::new(None);
    let generated_event = match generated_event {
        Some(generated_event) => generated_event,
        None => { return; }, // Early return
    };
    let cursor_position = objc2_core_graphics::CGEvent::location(Some(&generated_event));
    let xavkeyboardandmousegrabber_handle = globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
    match xavkeyboardandmousegrabber_handle.lock() {
        Ok(mut handle) => {
            handle.cursor_position.x = cursor_position.x as i32;
            handle.cursor_position.y = cursor_position.y as i32;
        },
        Err(_) => {
            // Do nothing
        }
    }
}

/// Name should be something like "AppleHIDTransportHIDDevice"
#[cfg(target_os = "macos")]
pub fn get_device_name(pathname: &str) -> Option<String> {
    // Not the most optimized function, but used for convenience
    let device_info_list = enumerate_keyboard_devices();
    for device in device_info_list {
        if device.source_id == pathname {
            return Some(device.name.clone());
        }
    }
    let device_info_list = enumerate_mouse_devices();
    for device in device_info_list {
        if device.source_id == pathname {
            return Some(device.name.clone());
        }
    }
    None
}

#[derive(Clone, Debug, Hash, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg(target_os = "macos")]
pub struct DeviceInfo {
    /// Name associated with the device. Could be something like "AppleHIDTransportHIDDevice"
    pub name: String,

    /// Used to associate with a device path. Is an integer formatted as string, like "4294969957".
    pub source_id: String,

    /// Used to associate a cgevent source id with a device id. Is an integer like 225.
    pub location_id: i64,
}

/// Returns a list of available keyboard devices.
#[cfg(target_os = "macos")]
pub fn enumerate_keyboard_devices() -> Vec<DeviceInfo> {
    enumerate_devices(objc2_io_kit::kHIDUsage_GD_Keyboard)
}

/// Returns a list of available mouse devices.
#[cfg(target_os = "macos")]
pub fn enumerate_mouse_devices() -> Vec<DeviceInfo> {
    enumerate_devices(objc2_io_kit::kHIDUsage_GD_Mouse)
}

#[cfg(target_os = "macos")]
pub fn get_source_device(registry_source_id: u64, is_keyboard_related: bool, is_mouse_related: bool) -> Option<DeviceInfo> {
    // For optimization
    if !is_keyboard_related && !is_mouse_related {
        return None;
    }
    
    let service_matching;
    unsafe {
        service_matching = objc2_io_kit::IORegistryEntryIDMatching(registry_source_id);
    }

    match get_location_id(service_matching) {
        Some(location_id) => {
            if is_mouse_related {
                let mouses = enumerate_mouse_devices();
                for mouse in mouses {
                    if mouse.location_id == location_id {
                        return Some(mouse);
                    }
                }
            }

            if is_keyboard_related {
                let keyboards = enumerate_keyboard_devices();
                for keyboard in keyboards {
                    if keyboard.location_id == location_id {
                        return Some(keyboard);
                    }
                }
            }

            None
        },
        None => None,
    }
}

/// Allows to find the locatioh_id of the source of a cgevent
#[cfg(target_os = "macos")]
pub fn get_location_id(matching: Option<objc2_core_foundation::CFRetained<objc2_core_foundation::CFMutableDictionary>>) -> Option<i64> {
    let mut iterator: objc2_io_kit::io_iterator_t = 0;

    // Change CFMutableDictionary to CFDictionary
    let matching: Option<objc2_core_foundation::CFRetained<objc2_core_foundation::CFDictionary>> = match matching {
        Some(matching) => {
            objc2_core_foundation::CFDictionary::new_copy(None, Some(&matching))
        },
        None => { return None; }
    };

    let mut found_location_id = None;
    unsafe {
        let result = objc2_io_kit::IOServiceGetMatchingServices(
            objc2_io_kit::kIOMainPortDefault,
            matching,
            &mut iterator
        );

        if result != objc2_io_kit::kIOReturnSuccess {
            return None;
        }

        loop {
            let device = objc2_io_kit::IOIteratorNext(iterator);
            if device == 0 {
                break;
            }
            
            let location_id = match objc2_io_kit::kIOHIDLocationIDKey.to_str() {
                Ok(location_id) => {
                    objc2_core_foundation::CFString::from_str(location_id)
                },
                Err(_err) => {
                    objc2_io_kit::IOObjectRelease(device);
                    return None;
                },
            };
            let result = objc2_io_kit::IORegistryEntryCreateCFProperty(device, Some(&(*location_id)), None, 0);
            found_location_id = match result {
                Some(location_id) => {
                    let location_id = location_id.downcast_ref::<objc2_core_foundation::CFNumber>();
                    match location_id {
                        Some(location_id) => {
                            location_id.as_i64()
                        }
                        None => None,
                    }
                },
                None => None,
            };

            objc2_io_kit::IOObjectRelease(device);

            if found_location_id.is_some() {
                break;
            }
        }

        objc2_io_kit::IOObjectRelease(iterator);
    }

    found_location_id
}

/// Used to enumerate list of devices, such as keyboards or mouses.
#[cfg(target_os = "macos")]
pub fn enumerate_devices(k_hid_usage: u32) -> Vec<DeviceInfo> {
    let mut devices = vec!();

    unsafe {
        let mut iterator: objc2_io_kit::io_iterator_t = 0;
        let matching = objc2_io_kit::IOServiceMatching(objc2_io_kit::kIOHIDDeviceKey.as_ptr());

        let k_hid_page = objc2_io_kit::kHIDPage_GenericDesktop;
        let matching = match matching {
            Some(matching) => {
                let usage_page_key = objc2_core_foundation::CFString::from_str(
                    objc2_io_kit::kIOHIDDeviceUsagePageKey.to_str().expect("kIOHIDDeviceUsagePageKey is a valid str")
                );
                let usage_page_key_reference = &(*usage_page_key);
                
                let usage_page = objc2_core_foundation::CFNumber::new(None, objc2_core_foundation::CFNumberType::IntType, &k_hid_page as *const u32 as *const std::ffi::c_void);
                let usage_page = match usage_page {
                    Some(usage_page ) => usage_page,
                    None => { return vec!(); }, // Early return
                };
                let usage_page_reference = &(*usage_page);
                objc2_core_foundation::CFMutableDictionary::add_value(
                    Some(&matching),
                    usage_page_key_reference as *const objc2_core_foundation::CFString as *const std::ffi::c_void,
                    usage_page_reference as *const objc2_core_foundation::CFNumber as *const std::ffi::c_void,
                );

                let usage_key = objc2_core_foundation::CFString::from_str(
                    objc2_io_kit::kIOHIDDeviceUsageKey.to_str().expect("kIOHIDDeviceUsageKey is a valid str")
                );
                let usage_key_reference = &(*usage_key);

                let usage = objc2_core_foundation::CFNumber::new(None, objc2_core_foundation::CFNumberType::IntType, &k_hid_usage as *const u32 as *const std::ffi::c_void);
                let usage = match usage {
                    Some(usage) => usage,
                    None => { return vec!(); } // Early return
                };
                let usage_reference =  &(*usage);
                objc2_core_foundation::CFMutableDictionary::add_value(
                    Some(&matching),
                    usage_key_reference as *const objc2_core_foundation::CFString as *const std::ffi::c_void,
                    usage_reference as *const objc2_core_foundation::CFNumber as *const std::ffi::c_void,
                );

                objc2_core_foundation::CFDictionary::new_copy(None, Some(&matching))
            },
            None => { return vec!(); } // Early return
        };

        // Change CFMutableDictionary to CFDictionary
        let matching: Option<objc2_core_foundation::CFRetained<objc2_core_foundation::CFDictionary>> = match matching {
            Some(matching) => {
                objc2_core_foundation::CFDictionary::new_copy(None, Some(&matching))
            },
            None => { return vec!(); } // Early return
        };

        let result = objc2_io_kit::IOServiceGetMatchingServices(
            objc2_io_kit::kIOMainPortDefault,
            matching,
            &mut iterator
        );

        if result != objc2_io_kit::kIOReturnSuccess {
            return vec!(); // Early return
        }

        loop {
            let device = objc2_io_kit::IOIteratorNext(iterator);
            if device == 0 {
                break;
            }

            let mut name = [0i8; 128];
            objc2_io_kit::IORegistryEntryGetName(device, &mut name);
            let name: &[u8] = std::slice::from_raw_parts(name.as_ptr() as *const u8, name.len());
            let name = match std::ffi::CStr::from_bytes_until_nul(name) {
                Ok(name) => {
                    match name.to_str() {
                        Ok(name) => name.to_string(),
                        Err(_) => {
                            objc2_io_kit::IOObjectRelease(device);
                            continue;
                        }
                    }
                }
                Err(_) => {
                    objc2_io_kit::IOObjectRelease(device);
                    continue;
                }
            };
            
            let mut source_id: u64 = 0;
            objc2_io_kit::IORegistryEntryGetRegistryEntryID(device, &mut source_id);
            let source_id = source_id.to_string();

            let location_id = match objc2_io_kit::kIOHIDLocationIDKey.to_str() {
                Ok(location_id) => {
                    objc2_core_foundation::CFString::from_str(location_id)
                },
                Err(_err) => {
                    objc2_io_kit::IOObjectRelease(device);
                    continue;
                },
            };
            let result = objc2_io_kit::IORegistryEntryCreateCFProperty(device, Some(&(*location_id)), None, 0);
            let location_id = match result {
                Some(location_id) => {
                    let location_id = location_id.downcast_ref::<objc2_core_foundation::CFNumber>();
                    match location_id {
                        Some(location_id) => {
                            match location_id.as_i64() {
                                Some(location_id) => location_id,
                                None => {
                                    objc2_io_kit::IOObjectRelease(device);
                                    continue;
                                }
                            }
                        }
                        None => {
                            objc2_io_kit::IOObjectRelease(device);
                            continue;
                        }
                    }
                },
                None => {
                    objc2_io_kit::IOObjectRelease(device);
                    continue;
                }
            };

            devices.push(DeviceInfo { name, source_id, location_id });


            objc2_io_kit::IOObjectRelease(device);
        }

        objc2_io_kit::IOObjectRelease(iterator);
    }

    devices
}

/// Returns true if the event could be sent
///
/// Assumes the event code is a linux code
#[cfg(target_os = "macos")]
pub fn send_input_key_event(key_event: &key_events::KeyEvent) -> bool {
    send_input_key(key_event.code, key_event.state.clone())
}

/// Useful for some keys that are handled differently on macOS.
///
/// Assumes the key_code is a linux code.
pub fn get_media_key_code(key_code: u16) -> Option<i64> {
    match key_code {
        constants::KEY_VOLUMEUP => Some(0 << 16),
        constants::KEY_VOLUMEDOWN => Some(1 << 16),
        constants::KEY_BRIGHTNESSUP => Some(2 << 16),
        constants::KEY_BRIGHTNESSDOWN => Some(3 << 16),
        constants::KEY_MUTE => Some(7 << 16),
        constants::KEY_PLAYPAUSE => Some(16 << 16),
        constants::KEY_NEXTSONG => Some(17 << 16),
        constants::KEY_PREVIOUSSONG => Some(18 << 16),
        constants::KEY_FASTFORWARD => Some(19 << 16),
        constants::KEY_REWIND => Some(20 << 16),
        _ => None,
    }
}

/// Returns true if an event could be sent
///
/// Assumes the key_code is a linux code
#[cfg(target_os = "macos")]
pub fn send_input_key(key_code: u16, key_action: key_events::KeyAction) -> bool {
    if let Some(media_key_code) = get_media_key_code(key_code) {
        return send_input_media_key(media_key_code, key_action)
    }

    let macos_scan_code = constants::linux_to_macos_scan_code(key_code);

    // Send pressed key event for PRESSED and REPEATED
    let is_key_down  = key_action != key_events::KeyAction::RELEASED;

    let key_event = objc2_core_graphics::CGEvent::new_keyboard_event(
        None,
        macos_scan_code,
        is_key_down
    );
    match key_event {
        Some(key_event) => {
            objc2_core_graphics::CGEvent::post(
                objc2_core_graphics::CGEventTapLocation::HIDEventTap,
                Some(&key_event)
            );
            true
        },
        None => false
    }
}

/// Returns true if an event could be sent.
/// On macOS, some keys are handled differently, such as volume up.
///
/// Assumes the media_key_code is a valid macOS media key code.
#[cfg(target_os = "macos")]
pub fn send_input_media_key(media_key_code: i64, key_action: key_events::KeyAction) -> bool {

    // Send pressed key event for PRESSED and REPEATED
    let is_key_down  = key_action != key_events::KeyAction::RELEASED;

    let media_key_event = objc2_core_graphics::CGEvent::new_keyboard_event(
        None,
        0,
        is_key_down
    );
    match media_key_event {
        Some(media_key_event) => {
            let flags: i64 = media_key_code | (if is_key_down { 0xA00 } else { 0xB00 });

            objc2_core_graphics::CGEvent::set_type(
                Some(media_key_event.as_ref()),
                objc2_core_graphics::CGEventType(14)
            );
            objc2_core_graphics::CGEvent::set_integer_value_field(
                Some(media_key_event.as_ref()),
                objc2_core_graphics::CGEventField(0x95),
                flags
            );

            objc2_core_graphics::CGEvent::post(
                objc2_core_graphics::CGEventTapLocation::HIDEventTap,
                Some(&media_key_event)
            );
            true
        },
        None => false
    }
}

/// Returns true if the event could be sent
#[cfg(target_os = "macos")]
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
#[cfg(target_os = "macos")]
pub fn send_input_mouse_button_event(key_code: u16, key_action: mouse_events::MouseAction) -> bool {
    let button: objc2_core_graphics::CGMouseButton;
    let mouse_event_type: objc2_core_graphics::CGEventType;
    if key_code == constants::BTN_LEFT {
        button = objc2_core_graphics::CGMouseButton::Left;
        mouse_event_type = match key_action {
            mouse_events::MouseAction::PRESSED => objc2_core_graphics::CGEventType::LeftMouseDown,
            mouse_events::MouseAction::RELEASED => objc2_core_graphics::CGEventType::LeftMouseUp,
        };
    } else if key_code == constants::BTN_RIGHT {
        button = objc2_core_graphics::CGMouseButton::Right;
        mouse_event_type = match key_action {
            mouse_events::MouseAction::PRESSED => objc2_core_graphics::CGEventType::RightMouseDown,
            mouse_events::MouseAction::RELEASED => objc2_core_graphics::CGEventType::RightMouseUp,
        };
    } else if key_code == constants::BTN_MIDDLE {
        button = objc2_core_graphics::CGMouseButton::Center;
        mouse_event_type = match key_action {
            mouse_events::MouseAction::PRESSED => objc2_core_graphics::CGEventType::OtherMouseDown,
            mouse_events::MouseAction::RELEASED => objc2_core_graphics::CGEventType::OtherMouseUp,
        };
    } else {
        return false; // Early return
    }

    let previous_cursor_position = get_previous_cursor_position();
    let mouse_button = objc2_core_graphics::CGEvent::new_mouse_event(
        None,
        mouse_event_type,
        objc2_core_foundation::CGPoint {
            x: previous_cursor_position.x as f64,
            y: previous_cursor_position.y as f64,
        },
        button
    );
    match mouse_button {
        Some(mouse_button) => {
            objc2_core_graphics::CGEvent::post(
                objc2_core_graphics::CGEventTapLocation::HIDEventTap,
                Some(&mouse_button)
            );
            true
        },
        None => false
    }
}

/// Returns true if an event could be sent
#[cfg(target_os = "macos")]
pub fn send_input_mouse_movement_event(translation: &mouse_events::MouseMovement, movement_type: mouse_events::MouseMovementType) -> bool {
    let new_position = match movement_type {
        mouse_events::MouseMovementType::ABSOLUTE => {
            objc2_core_foundation::CGPoint {
                x: translation.x as f64,
                y: translation.y as f64,
            }
        },
        mouse_events::MouseMovementType::RELATIVE => {
            let mut position = get_previous_cursor_position();
            position.x += translation.x;
            position.y += translation.y;

            objc2_core_foundation::CGPoint {
                x: position.x as f64,
                y: position.y as f64,
            }
        }
    };

    let mouse_move = objc2_core_graphics::CGEvent::new_mouse_event(
        None,
        objc2_core_graphics::CGEventType::MouseMoved,
        new_position,
        objc2_core_graphics::CGMouseButton(0)
    );
    match mouse_move {
        Some(mouse_move) => {
            if movement_type == mouse_events::MouseMovementType::RELATIVE {
                objc2_core_graphics::CGEvent::set_integer_value_field(
                    Some(mouse_move.as_ref()),
                    objc2_core_graphics::CGEventField::MouseEventDeltaX,
                    translation.x as i64
                );
                objc2_core_graphics::CGEvent::set_integer_value_field(
                    Some(mouse_move.as_ref()),
                    objc2_core_graphics::CGEventField::MouseEventDeltaY,
                    translation.y as i64
                );
            }
            objc2_core_graphics::CGEvent::post(
                objc2_core_graphics::CGEventTapLocation::HIDEventTap,
                Some(&mouse_move)
            );
            true
        },
        None => false
    }
}

/// Returns true if an event could be sent
#[cfg(target_os = "macos")]
pub fn send_input_mouse_wheel_event(movement: &mouse_events::WheelMovement) -> bool {
    let to_high_resolution = if movement.is_high_resolution
        { 1 }
        else { 120 };

    let mouse_scroll = objc2_core_graphics::CGEvent::new_scroll_wheel_event2(
        None,
        objc2_core_graphics::CGScrollEventUnit::Pixel,
        2,
        movement.vertical * to_high_resolution,
        movement.horizontal * to_high_resolution,
        0
    );
    match mouse_scroll {
        Some(mouse_scroll) => {
            objc2_core_graphics::CGEvent::post(
                objc2_core_graphics::CGEventTapLocation::HIDEventTap,
                Some(&mouse_scroll)
            );
            true
        },
        None => false
    }
}