/// Simple example to show how to sends events from a virtual keyboard
fn main() {
    let virtual_keyboard_result = xavkeyboardandmousegrabber::VirtualKeyboardBuilder::new()
        .delay_ms(250) // Only useful on linux
        .name("User Virtual Keyboard Device".to_string())
        .set_supported_keys(
            &xavkeyboardandmousegrabber::get_default_supported_keys()
        )
        .build();
    match virtual_keyboard_result {
        Ok(mut virtual_keyboard) => {
            // The virtual_keyboard can be used here. A Key event can be sent using multiple methods, with evdev scan codes:
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::KeyH as u16, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::KeyH as u16, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KEY_E, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KEY_E, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            let _ = virtual_keyboard.send_key_event(38 /* L */, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            let _ = virtual_keyboard.send_key_event(38 /* L */, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::from("KEY_L") as u16, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::from("KEY_L") as u16, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::KeyO as u16, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::KeyO as u16, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            // On a Canadian keyboard, outputs "!"
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::KeyLeftShift as u16, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::Key1 as u16, xavkeyboardandmousegrabber::KeyAction::PRESSED);
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::Key1 as u16, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            let _ = virtual_keyboard.send_key_event(xavkeyboardandmousegrabber::KeyCode::KeyLeftShift as u16, xavkeyboardandmousegrabber::KeyAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            println!("");
            // Output should be: hello!
        },
        Err(err) => {
            println!("virtual keyboard was not built: {}", err);
        },
    }
}