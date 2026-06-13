/// Simple example to show how to fetch events from a keyboard device
fn main() {
    let mut available_keyboards = xavkeyboardandmousegrabber::list_available_keyboards();
    if !available_keyboards.is_empty() {
        let keyboard_properties = available_keyboards.pop().unwrap();
        let blocking_mode = false;
        let keyboard_result = xavkeyboardandmousegrabber::get_keyboard(keyboard_properties.device_path, blocking_mode);
        if let Ok(mut keyboard) = keyboard_result {
            println!("Listening on keyboard {} with device path {}", keyboard.device_name, keyboard.device_path);
            // Showing an example using a loop.
            let mut i = 0;
            loop {
                i += 1;
                std::thread::sleep(std::time::Duration::from_millis(1));
                // For this example, make the loop last about 3 second.
                if i > 3000 {
                    break;
                }

                let events_result = keyboard.get_recent_events();
                if let Ok(events) = events_result {
                    for event in events {
                        println!("Keyboard key event: {:?}", event);
                    }
                }
            }
        }
    } 
}