/// Simple example to show how to grab or ungrab all mouses
fn main() {
    let available_mouses = xavkeyboardandmousegrabber::list_available_mouses();
    let mut mouses = vec!();
    for mouse_properties in available_mouses {
        let blocking_mode = false;
        let mouse_result = xavkeyboardandmousegrabber::get_mouse(mouse_properties.device_path, blocking_mode);
        if let Ok(mut mouse) = mouse_result {
            // Grab a mouse
            if mouse.grab().is_ok() {
                println!("Grabbed mouse {}!", mouse.device_name);
            }
            mouses.push(mouse);
        }
    }

    // Ungrab a mouse 
    if !mouses.is_empty() {
        let mut mouse = mouses.pop().unwrap();
        if mouse.ungrab().is_ok() {
            println!("Ungrabbed mouse {}!", mouse.device_name);
        }
    }

    // When mouses are dropped, they are also ungrabbed
    drop(mouses);
}