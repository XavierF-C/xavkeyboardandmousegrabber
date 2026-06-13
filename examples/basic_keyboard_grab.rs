/// Simple example to show how to grab or ungrab all keyboards
#[allow(clippy::needless_doctest_main)]
fn main() {
    let available_keyboards = xavkeyboardandmousegrabber::list_available_keyboards();
    let mut keyboards = vec!();
    for keyboard_properties in available_keyboards {
        let blocking_mode = false;
        let keyboard_result = xavkeyboardandmousegrabber::get_keyboard(keyboard_properties.device_path, blocking_mode);
        if let Ok(mut keyboard) = keyboard_result {
            // Grab a keyboard
            if keyboard.grab().is_ok() {
                println!("Grabbed keyboard {}!", keyboard.device_name);
            }
            keyboards.push(keyboard);
        }
    }

    // Ungrab a keyboard 
    if !keyboards.is_empty() {
        let mut keyboard = keyboards.pop().unwrap();
        if keyboard.ungrab().is_ok() {
            println!("Ungrabbed keyboard {}!", keyboard.device_name);
        }
    }

    // When keyboards are dropped, they are also ungrabbed
    drop(keyboards);
}