use core::time;
use tokio::{self};

use xavkeyboardandmousegrabber::{self, constants, globals};


#[tokio::test]
async fn virtual_keyboard_basics_works() {
    // Delay useful on Linux
    #[cfg(target_os = "linux")]
    let delay = 250;
    #[cfg(not(target_os = "linux"))]
    let delay = 0;

    let mut virtual_keyboard = xavkeyboardandmousegrabber::VirtualKeyboardBuilder::new()
        .delay_ms(delay)
        .name("Test Virtual Device".to_string())
        .set_supported_keys(&[
            xavkeyboardandmousegrabber::KeyProperties {
                name: constants::KEY_E_STR.to_string(),
                code: constants::KEY_E as u16,
            },
            xavkeyboardandmousegrabber::KeyProperties {
                name: constants::KEY_ENTER_STR.to_string(),
                code: constants::KEY_ENTER as u16,
            },
            xavkeyboardandmousegrabber::KeyProperties {
                name: constants::KEY_A_STR.to_string(),
                code: constants::KEY_A as u16,
            },
            xavkeyboardandmousegrabber::KeyProperties {
                name: constants::KEY_D_STR.to_string(),
                code: constants::KEY_D as u16,
            },
            xavkeyboardandmousegrabber::KeyProperties {
                name: constants::KEY_LEFTSHIFT_STR.to_string(),
                code: constants::KEY_LEFTSHIFT as u16,
            },
            xavkeyboardandmousegrabber::KeyProperties {
                name: constants::KEY_C_STR.to_string(),
                code: constants::KEY_C as u16,
            },
            xavkeyboardandmousegrabber::KeyProperties {
                name: constants::KEY_B_STR.to_string(),
                code: constants::KEY_B as u16,
            },
        ])
        .build()
        .expect("virtual_keyboard_basics_works is not building: {}");

    // For windows, init the Windows message loop
    globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
    #[cfg(target_os = "windows")]
    tokio::time::sleep(time::Duration::from_millis(100)).await; // Wait enough time for the message loop to be initialized

    let thread = tokio::task::spawn(async move {
        let _ = virtual_keyboard.send_key_event(30, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(30, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        let _ = virtual_keyboard.send_key_event(48, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(48, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        let _ = virtual_keyboard.send_key_event(46, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(46, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        // should output an uppercase letter
        let _ = virtual_keyboard.send_key_event(42, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(32, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(32, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(42, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(10)).await;
        
        let _ = virtual_keyboard.send_key_event(18, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(18, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        // Press enter
        let _ = virtual_keyboard.send_key_event(28, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(28, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
    });

    thread.await.expect("Should await thread");
    let mut stdin  = String::from("");
    std::io::stdin().read_line(&mut stdin).expect("Should be able to read stdin");

    assert_eq!(stdin, "abcDe\n");
}

#[tokio::test]
async fn keyboard_works_in_blocked_mode() {
    let mut virtual_keyboard = xavkeyboardandmousegrabber::VirtualKeyboardBuilder::new()
        .delay_ms(100)
        .name("Test Virtual Keyboard Blocked".to_string())
        .set_supported_keys(&xavkeyboardandmousegrabber::key_events::get_default_supported_keys())
        .build()
        .expect("keyboard_works_in_blocked_mode is not building: {}");

    let available_keyboards = xavkeyboardandmousegrabber::keyboard::list_available_keyboards();

    assert!(available_keyboards.len() > 0);

    // On windows, no virtual device is created, so device_path remains empty
    #[cfg(not(target_os="macos"))]
    let mut device_path = "".to_string();

    #[cfg(target_os="macos")]
    let mut device_path = "0".to_string(); // On macOS, device_path is from null source

    for keyboard in &available_keyboards {
        if keyboard.device_name.contains("Test Virtual Keyboard Blocked") {
            device_path = keyboard.device_path.clone();
        }
    }

    let mut keyboard = xavkeyboardandmousegrabber::keyboard::get_keyboard(device_path, true).expect("Keyboard should be available");

    // For macOS and windows, init the Windows message loop
    globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);

    let receiver_thread = tokio::task::spawn(async move {
        // Allow some time for the virtual keyboard to be created (linux only)
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(100)).await;

        let do_not_block_main_thread_handle = tokio::task::spawn_blocking(move || {
            let mut event_list = Vec::<xavkeyboardandmousegrabber::KeyEvent>::new();
            if let Ok(events) = keyboard.get_recent_events() {
                event_list.extend(events);
            }
            return event_list;
        });
        let result = do_not_block_main_thread_handle.await.unwrap();
        let space_event = result.iter().find(|event| event.code == constants::KEY_BACKSPACE);
        assert!(space_event.is_some());
    });

    let emitter_thread = tokio::task::spawn(async move {
        tokio::time::sleep(time::Duration::from_millis(1000)).await; // Ensures that keyboard is ready
        let _ = virtual_keyboard.send_key_event(constants::KEY_BACKSPACE, xavkeyboardandmousegrabber::KeyAction::PRESSED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        let _ = virtual_keyboard.send_key_event(constants::KEY_BACKSPACE, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        tokio::time::sleep(time::Duration::from_millis(1)).await;
    });

    receiver_thread.await.expect("Should await receiver thread");
    emitter_thread.await.expect("Should await emitter thread");
}