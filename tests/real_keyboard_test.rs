use core::time;
use std::{io};
use tokio;

use xavkeyboardandmousegrabber::{self, globals, KeyAction, KeyProperties};

// Tests in this file assume that a real (normal) keyboard is plugged in.

#[tokio::test]
async fn real_keyboard_is_found() {
    let mut keyboards = xavkeyboardandmousegrabber::list_available_keyboards();
    let mut chosen_keyboard;
    loop {
        assert!(keyboards.len() > 0);
        chosen_keyboard = keyboards.remove(keyboards.len() - 1);
        if chosen_keyboard.supported_keys.iter().find(|key| key.name == "KEY_ENTER").is_some() {
            break;
        }
    }

    assert!(chosen_keyboard.device_name.len() > 0);
    assert_ne!(chosen_keyboard.device_name, "Unnamed Device");

    assert!(chosen_keyboard.device_path.len() > 0);

    assert!(chosen_keyboard.supported_keys.len() > 0);
}

#[tokio::test]
async fn real_keyboard_can_be_emulated() {
    let mut keyboards = xavkeyboardandmousegrabber::list_available_keyboards();
    assert!(keyboards.len() > 0);
    let mut chosen_keyboard;
    loop {
        assert!(keyboards.len() > 0);
        chosen_keyboard = keyboards.remove(keyboards.len() - 1);
        if chosen_keyboard.supported_keys.iter().find(|key| key.name == "KEY_ENTER").is_some() {
            break;
        }
    }

    // Ensures that the enter key is at the end of vector
    let mut enter_key = KeyProperties{ name: "KEY_ENTER".to_string(), code: 28 };
    {
        let enter_key_keyboard = chosen_keyboard.supported_keys.iter().find(|key| key.name == "KEY_ENTER");
        let enter_key_keyboard = enter_key_keyboard.expect("There should be an enter key found");
        enter_key.code = enter_key_keyboard.code;
    }
    chosen_keyboard.supported_keys.retain(|key| key.name != "KEY_ENTER");
    chosen_keyboard.supported_keys.push(enter_key);
    let supported_keys: Vec<xavkeyboardandmousegrabber::KeyProperties> = chosen_keyboard.supported_keys.clone();

    assert!(chosen_keyboard.supported_keys.len() > 0);
    
    let mut keys_to_test = Vec::new();
    let mut expected_output = String::from("");
    for key in &chosen_keyboard.supported_keys {
        let mut should_test = true;
        // TODO, generalize keys to test, consider the keyboard layout
        match key.name.as_str() {
            "KEY_A" => (), // expected_output += "a",
            "KEY_B" => (), // expected_output += "b",
            "KEY_C" => (), // expected_output += "c",
            "KEY_D" => (), // expected_output += "d",
            "KEY_E" => (), // expected_output += "e",
            "KEY_F" => (), // expected_output += "f",
            "KEY_G" => (), // expected_output += "g",
            "KEY_H" => (), // expected_output += "h",
            "KEY_I" => (), // expected_output += "i",
            "KEY_J" => (), // expected_output += "j",
            "KEY_K" => (), // expected_output += "k",
            "KEY_L" => (), // expected_output += "l",
            "KEY_M" => (), // expected_output += "m",
            "KEY_N" => (), // expected_output += "n",
            "KEY_O" => (), // expected_output += "o",
            "KEY_P" => (), // expected_output += "p",
            "KEY_Q" => (), // expected_output += "q",
            "KEY_R" => (), // expected_output += "r",
            "KEY_S" => (), // expected_output += "s",
            "KEY_T" => (), // expected_output += "t",
            "KEY_U" => (), // expected_output += "u",
            "KEY_V" => (), // expected_output += "v",
            "KEY_W" => (), // expected_output += "w",
            "KEY_X" => (), // expected_output += "x",
            "KEY_Y" => (), // expected_output += "y",
            "KEY_Z" => (), // expected_output += "z",
            "KEY_0" => (), // expected_output += "0",
            "KEY_1" => (), // expected_output += "1",
            "KEY_2" => (), // expected_output += "2",
            "KEY_3" => (), // expected_output += "3",
            "KEY_4" => (), // expected_output += "4",
            "KEY_5" => (), // expected_output += "5",
            "KEY_6" => (), // expected_output += "6",
            "KEY_7" => (), // expected_output += "7",
            "KEY_8" => (), // expected_output += "8",
            "KEY_9" => (), // expected_output += "9",
            "KEY_ENTER" => (), // expected_output += "\n",
            _ => should_test = false,
        }

        if should_test {
            expected_output += &format!("{}-{}", key.code.to_string(), key.code.to_string());
            keys_to_test.push(key.clone());
        }
    }
    let keys_count = keys_to_test.len();

    // For windows, init the Windows message loop
    globals::XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(globals::xavkeyboardandmousegrabber_handle_init);
    #[cfg(target_os = "windows")]
    tokio::time::sleep(time::Duration::from_millis(100)).await; // Wait enough time for the message loop to be initialized

    let receiver_thread = tokio::task::spawn(async move {
        // On linux, allow some time for virtual keyboard to be visible
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(250 + 50)).await;
        let keyboards = xavkeyboardandmousegrabber::list_available_keyboards();

        // On windows, no virtual device is created, so device_path remains empty
        #[cfg(not(target_os="macos"))]
        let mut device_path = "".to_string();

        #[cfg(target_os="macos")]
        let mut device_path = "0".to_string(); // On macOS, device_path is from null source

        for keyboard in keyboards {
            if keyboard.device_name.contains("Test Virtual Keyboard") {
                device_path = keyboard.device_path.clone();
            }
        }
        #[cfg(not(any(target_os="macos", target_os = "windows")))]
        assert!(device_path.chars().count() > 0);
        // On macOS and windows, no virtual device is created, so device_path is empty or null

        let mut virtual_keyboard = xavkeyboardandmousegrabber::keyboard::get_keyboard(device_path.to_string(), false).expect("Virtual Keyboard should be available");

        fn get_keys_output(vec: &Vec::<xavkeyboardandmousegrabber::KeyEvent>) -> String {
            return vec.iter()
                .filter(|event| event.state == KeyAction::PRESSED || event.state == KeyAction::RELEASED)
                .fold(String::new(),
                |acc, event| format!(
                    "{}{}",
                    acc,
                    if event.state != KeyAction::RELEASED { event.code.to_string() } else { format!("-{}", event.code) }
                ));
        }

        let mut event_list = Vec::<xavkeyboardandmousegrabber::KeyEvent>::new();
        for _t in 1..500 {
            if let Ok(events) = virtual_keyboard.get_recent_events() {
                event_list.extend(events);
            }
            tokio::time::sleep(time::Duration::from_millis(10)).await;

            let keys = get_keys_output(&event_list);
            if keys.len() >= expected_output.len() {
                break;
            }
        }

        let keys = get_keys_output(&event_list);
        assert_eq!(keys, expected_output);
    });

    let emitter_thread = tokio::task::spawn(async move {
        let mut virtual_keyboard = xavkeyboardandmousegrabber::VirtualKeyboardBuilder::new()
            .delay_ms(0)
            .name("Test Virtual Keyboard".to_string())
            .set_supported_keys(&supported_keys)
            .build()
            .expect("real_keyboard_can_be_emulated is not building virtual keyboard: {}");

        // On linux, allow some time for receiver thread to start listening to evdev events
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(250 + 100)).await;

        // TODO, verify if this is a bug or necessary on Linux
        // Synchronize
        #[cfg(target_os = "linux")]
        let _ = virtual_keyboard.send_key_event(0, xavkeyboardandmousegrabber::KeyAction::REPEATED);
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(1)).await;
        #[cfg(target_os = "linux")]
        let _ = virtual_keyboard.send_key_event(0, xavkeyboardandmousegrabber::KeyAction::RELEASED);
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(1)).await;

        for key in keys_to_test {
            let _ = virtual_keyboard.send_key_event(key.code, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            tokio::time::sleep(time::Duration::from_millis(1)).await;
            let _ = virtual_keyboard.send_key_event(key.code, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            tokio::time::sleep(time::Duration::from_millis(1)).await;
        }

        // On linux, give evdev enough time to send all key events
        #[cfg(target_os = "linux")]
        tokio::time::sleep(time::Duration::from_millis(100)).await;
    });

    emitter_thread.await.expect("Should await emitter thread");
    receiver_thread.await.expect("Should await receiver thread");

    let mut stdin  = String::from("");
    io::stdin().read_line(&mut stdin).expect("Should be able to read stdin");
    assert_eq!(stdin.len(), keys_count);
}