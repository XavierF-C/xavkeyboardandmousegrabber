/// Simple example to show how to sends events from a virtual mouse
fn main() {
    let virtual_mouse_result = xavkeyboardandmousegrabber::VirtualMouseBuilder::new()
        .delay_ms(250) // Only useful on linux
        .name("User Virtual Mouse Device".to_string())
        .set_supported_keys(
            &xavkeyboardandmousegrabber::get_default_supported_mouse_buttons()
        )
        .build();
    match virtual_mouse_result {
        Ok(mut virtual_mouse) => {
            std::thread::sleep(std::time::Duration::from_millis(1));
            // Example of a relative mouse move:
            let _ = virtual_mouse.move_cursor(xavkeyboardandmousegrabber::MouseMovement {
                x: 20, // toward the right
                y: 15, // toward the bottom
            });
            std::thread::sleep(std::time::Duration::from_millis(1));
            // Example of setting the mouse to an absolute coordinate (upper left corner):
            let _ = virtual_mouse.move_cursor_absolute(xavkeyboardandmousegrabber::MouseMovement {
                x: 0,
                y: 0,
            });
            std::thread::sleep(std::time::Duration::from_millis(1));

            // Left click
            let _ = virtual_mouse.send_button_event(xavkeyboardandmousegrabber::BTN_LEFT, xavkeyboardandmousegrabber::MouseAction::PRESSED);
            let _ = virtual_mouse.send_button_event(xavkeyboardandmousegrabber::BTN_LEFT, xavkeyboardandmousegrabber::MouseAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            // Right click, with another method
            let _ = virtual_mouse.send_button_event(xavkeyboardandmousegrabber::KeyCode::BtnRight as u16, xavkeyboardandmousegrabber::MouseAction::PRESSED);
            let _ = virtual_mouse.send_button_event(xavkeyboardandmousegrabber::KeyCode::BtnRight as u16, xavkeyboardandmousegrabber::MouseAction::RELEASED);
            std::thread::sleep(std::time::Duration::from_millis(1));
            // Mouse horizontal wheel movement (scrolling)
            let _ = virtual_mouse.move_wheel(xavkeyboardandmousegrabber::WheelMovement { horizontal: 1, vertical: 0, is_high_resolution: false });

        },
        Err(err) => {
            println!("virtual mouse was not built: {}", err);
        },
    }
}