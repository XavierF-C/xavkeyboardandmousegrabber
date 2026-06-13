/// Simple example to show how to fetch events from a mouse device
fn main() {
    let mut available_mouses = xavkeyboardandmousegrabber::list_available_mouses();
    if !available_mouses.is_empty() {
        let mouse_properties = available_mouses.pop().unwrap();
        let blocking_mode = false;
        let mouse_result = xavkeyboardandmousegrabber::get_mouse(mouse_properties.device_path, blocking_mode);
        if let Ok(mut mouse) = mouse_result {
            println!("Listening on mouse {} with device path {}", mouse.device_name, mouse.device_path);
            // Showing an example using a loop.
            let mut i = 0;
            loop {
                i += 1;
                std::thread::sleep(std::time::Duration::from_millis(1));
                // For this example, make the loop last about 3 second.
                if i > 3000 {
                    break;
                }

                let events_result = mouse.get_recent_events();
                if let Ok(events) = events_result {
                    for event in events {
                        match event {
                            xavkeyboardandmousegrabber::MouseEvent::KeyEvent(key_event) => {
                                println!("Mouse key event: {:?}", key_event);
                            },
                            xavkeyboardandmousegrabber::MouseEvent::MovementEvent(movement_event) => {
                                println!("Mouse movement event: {:?}", movement_event);
                            },
                            xavkeyboardandmousegrabber::MouseEvent::WheelEvent(wheel_event) => {
                                println!("Mouse wheel event: {:?}", wheel_event);
                            },
                        }
                    }
                }
            }
        }
    } 
}