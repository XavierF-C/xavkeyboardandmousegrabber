use core::time;
use tokio;

use xavkeyboardandmousegrabber::{self, constants, globals, MouseEvent};


#[tokio::test]
async fn virtual_mouse_basics_works() {
    let mut virtual_mouse = xavkeyboardandmousegrabber::VirtualMouseBuilder::new()
        .delay_ms(100)
        .name("Test Virtual Mouse Device".to_string())
        .set_supported_keys(&xavkeyboardandmousegrabber::mouse_events::get_default_supported_mouse_buttons())
        .build()
        .expect("virtual_mouse_basics_works is not building: {}");

    let available_mouses = xavkeyboardandmousegrabber::mouse::list_available_mouses();

    assert!(available_mouses.len() > 0);

    // On windows, no virtual device is created, so device_path remains empty
    #[cfg(not(target_os="macos"))]
    let mut device_path = "".to_string();

    #[cfg(target_os="macos")]
    let mut device_path = "0".to_string(); // On macOS, device_path is from null source

    for mouse in &available_mouses {
        if mouse.device_name.contains("Test Virtual Mouse Device") {
            device_path = mouse.device_path.clone();
        }
    }
    #[cfg(not(any(target_os="macos", target_os = "windows")))]
    assert!(device_path.chars().count() > 0);
    // On macOS and windows, no virtual device is created, so device_path is empty or null

    let mut mouse = xavkeyboardandmousegrabber::mouse::get_mouse(device_path, false).expect("Mouse should be available");

    // For macOS and windows, init the Windows message loop
    globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
    #[cfg(target_os = "macos")]
    tokio::time::sleep(time::Duration::from_millis(100)).await; // Wait enough time for the tap to be initialized
    #[cfg(target_os = "windows")]
    tokio::time::sleep(time::Duration::from_millis(100)).await; // Wait enough time for the message loop to be initialized

    let receiver_thread = tokio::task::spawn(async move {
        // Allow some time for the virtual mouse to be created (linux only)
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(100)).await;
        
        let mut event_list = Vec::<xavkeyboardandmousegrabber::MouseEvent>::new();
        let mut has_btn_left_pressed = false;
        let mut has_btn_left_released = false;
        let mut has_btn_right_pressed = false;
        let mut has_btn_right_released = false;
        let mut has_rel_x_translation = false;
        let mut has_rel_y_translation = false;
        let mut has_abs_x_position = false;
        let mut has_abs_y_position = false;
        let mut has_rel_wheel = false;
        let mut has_rel_hwheel = false;
        let mut has_rel_wheel_hi_res = false;
        let mut has_rel_hwheel_hi_res = false;
        for _t in 1..200 {
            if let Ok(events) = mouse.get_recent_events() {
                event_list.extend(events);
            }
            tokio::time::sleep(time::Duration::from_millis(10)).await;

            for event in &event_list {
                match event {
                    MouseEvent::KeyEvent(key_event) => {
                        if key_event.name.contains(constants::BTN_LEFT_STR) && key_event.state == xavkeyboardandmousegrabber::MouseAction::PRESSED {
                            has_btn_left_pressed = true;
                        }
                        if key_event.name.contains(constants::BTN_LEFT_STR) && key_event.state == xavkeyboardandmousegrabber::MouseAction::RELEASED {
                            has_btn_left_released = true;
                        }
                        if key_event.name.contains(constants::BTN_RIGHT_STR) && key_event.state == xavkeyboardandmousegrabber::MouseAction::PRESSED {
                            has_btn_right_pressed = true;
                        }
                        if key_event.name.contains(constants::BTN_RIGHT_STR) && key_event.state == xavkeyboardandmousegrabber::MouseAction::RELEASED {
                            has_btn_right_released = true;
                        }
                    },
                    MouseEvent::MovementEvent(movement_event) => {
                        // TODO, what should the event name contains? Should it be checked, e.g. "REL_X"
                        if movement_event.movement_type == constants::MOUSE_MOVEMENT_TYPE_RELATIVE as u16 && movement_event.x == 10 {
                            has_rel_x_translation = true;
                        }
                        if movement_event.movement_type == constants::MOUSE_MOVEMENT_TYPE_RELATIVE as u16 && movement_event.y == 10 {
                            has_rel_y_translation = true;
                        }
                        if movement_event.movement_type == constants::MOUSE_MOVEMENT_TYPE_ABSOLUTE as u16 && movement_event.x == 5 {
                            has_abs_x_position = true;
                        }
                        if movement_event.movement_type == constants::MOUSE_MOVEMENT_TYPE_ABSOLUTE as u16 && movement_event.y == 5 {
                            has_abs_y_position = true;
                        }
                    },
                    MouseEvent::WheelEvent(wheel_event) => {
                        // TODO, what should the event name contains? Should it be checked, e.g. "REL_X"
                        /*
                        if wheel_event.name.contains("REL_WHEEL") && !wheel_event.name.contains("REL_WHEEL_HI_RES") && wheel_event.vertical == -1 {
                            has_rel_wheel = true;
                        }
                        if wheel_event.name.contains("REL_HWHEEL") && !wheel_event.name.contains("REL_HWHEEL_HI_RES") && wheel_event.horizontal == 1 {
                            has_rel_hwheel = true;
                        }
                        if wheel_event.name.contains("REL_WHEEL_HI_RES") && wheel_event.vertical == -120 {
                            has_rel_wheel_hi_res = true;
                        }
                        if wheel_event.name.contains("REL_HWHEEL_HI_RES") && wheel_event.horizontal == 120 {
                            has_rel_hwheel_hi_res = true;
                        }
                        */
                        if !wheel_event.is_high_resolution && wheel_event.vertical == -1 {
                            has_rel_wheel = true;
                        }
                        if !wheel_event.is_high_resolution && wheel_event.horizontal == 1 {
                            has_rel_hwheel = true;
                        }
                        if wheel_event.is_high_resolution && wheel_event.vertical == -120 {
                            has_rel_wheel_hi_res = true;
                        }
                        if wheel_event.is_high_resolution && wheel_event.horizontal == 120 {
                            has_rel_hwheel_hi_res = true;
                        }
                    },
                }
            }
            if has_btn_left_pressed && has_btn_left_released && has_btn_right_pressed && has_btn_right_released
                && has_rel_x_translation && has_rel_y_translation && has_abs_x_position && has_abs_y_position
                && has_rel_wheel && has_rel_hwheel && has_rel_wheel_hi_res && has_rel_hwheel_hi_res {
                break;
            }
        }
        assert!(has_btn_left_pressed);
        assert!(has_btn_left_released);
        assert!(has_btn_right_pressed);
        assert!(has_btn_right_released);

        assert!(has_rel_x_translation);
        assert!(has_rel_y_translation);
        assert!(has_abs_x_position);
        assert!(has_abs_y_position);

        // Non high resolution wheel movement is currently only for linux
        #[cfg(target_os = "linux")]
        assert!(has_rel_wheel);
        #[cfg(target_os = "linux")]
        assert!(has_rel_hwheel);
        assert!(has_rel_wheel_hi_res);
        assert!(has_rel_hwheel_hi_res);
        let minimum_events_count = 8;
        assert!(event_list.len() >= minimum_events_count);
    });

    let emitter_thread = tokio::task::spawn(async move {
        tokio::time::sleep(time::Duration::from_millis(250)).await; // Ensures that mouse is ready

        let _ = virtual_mouse.send_button_event(constants::BTN_LEFT, xavkeyboardandmousegrabber::MouseAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_mouse.send_button_event(constants::BTN_LEFT, xavkeyboardandmousegrabber::MouseAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        let _ = virtual_mouse.send_button_event(constants::BTN_RIGHT, xavkeyboardandmousegrabber::MouseAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_mouse.send_button_event(constants::BTN_RIGHT, xavkeyboardandmousegrabber::MouseAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        let _ = virtual_mouse.move_cursor(xavkeyboardandmousegrabber::MouseMovement { x: 10, y: 10 });
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        let _ = virtual_mouse.move_cursor_absolute(xavkeyboardandmousegrabber::MouseMovement { x: 5, y: 5 });
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        let _ = virtual_mouse.move_wheel(xavkeyboardandmousegrabber::WheelMovement { horizontal: 1, vertical: -1, is_high_resolution: false });
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        let _ = virtual_mouse.move_wheel(xavkeyboardandmousegrabber::WheelMovement { horizontal: 120, vertical: -120, is_high_resolution: true });
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        tokio::time::sleep(time::Duration::from_millis(400)).await; // Ensures that events can all be read
    });

    receiver_thread.await.expect("Should await receiver thread");
    emitter_thread.await.expect("Should await emitter thread");
}

#[tokio::test]
async fn mouse_works_in_blocked_mode() {
    let mut virtual_mouse = xavkeyboardandmousegrabber::VirtualMouseBuilder::new()
        .delay_ms(100)
        .name("Test Virtual Mouse Blocked".to_string())
        .set_supported_keys(&xavkeyboardandmousegrabber::mouse_events::get_default_supported_mouse_buttons())
        .build()
        .expect("virtual_mouse_basics_works is not building: {}");

    let available_mouses = xavkeyboardandmousegrabber::mouse::list_available_mouses();

    assert!(available_mouses.len() > 0);

    // On windows, no virtual device is created, so device_path remains empty
    #[cfg(not(target_os="macos"))]
    let mut device_path = "".to_string();

    #[cfg(target_os="macos")]
    let mut device_path = "0".to_string(); // On macOS, device_path is from null source

    for mouse in &available_mouses {
        if mouse.device_name.contains("Test Virtual Mouse Blocked") {
            device_path = mouse.device_path.clone();
        }
    }

    let mut mouse = xavkeyboardandmousegrabber::mouse::get_mouse(device_path, true).expect("Mouse should be available");

    // For macOS and windows, init the Windows message loop
    globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);

    let receiver_thread = tokio::task::spawn(async move {
        // Allow some time for the virtual mouse to be created (linux only)
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(100)).await;

        let do_not_block_main_thread_handle = tokio::task::spawn_blocking(move || {
            let mut event_list = Vec::<xavkeyboardandmousegrabber::MouseEvent>::new();
            if let Ok(events) = mouse.get_recent_events() {
                event_list.extend(events);
            }
            return event_list;
        });
        let result = do_not_block_main_thread_handle.await.unwrap();
        let movement_event = result.iter().find(|event| {
            match event {
                MouseEvent::MovementEvent(movement) => movement.x == 1 || movement.y == 1,
                _ => false,
            }
        });
        assert!(movement_event.is_some());
    });

    let emitter_thread = tokio::task::spawn(async move {
        tokio::time::sleep(time::Duration::from_millis(1000)).await; // Ensures that mouse is ready
        let _ = virtual_mouse.move_cursor(xavkeyboardandmousegrabber::MouseMovement { x: 1, y: 1 });
    });

    receiver_thread.await.expect("Should await receiver thread");
    emitter_thread.await.expect("Should await emitter thread");
}