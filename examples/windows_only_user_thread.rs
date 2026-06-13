#[cfg(target_os = "windows")]
use {
    windows::Win32,
};

// To run this example, from the root folder:
// cargo run --example windows_only_user_thread


/// On Windows only, shows how a user can initialize the library using his own windows message loop thread.
///
/// This example is only helpful if the user requires the control of the main loop. Otherwise, a much simpler
/// init can be accomplished, like in the example `basic_keyboard_grab.rs`.
fn main() {
    #[cfg(target_os = "windows")] {
        let user_windows_message_loop_thread = std::thread::spawn(|| unsafe {
            let h_instance = Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
            let user_class_name = windows_strings::w!("UserDefinedClassName");
            let wnd_class = Win32::UI::WindowsAndMessaging::WNDCLASSEXW {
                cbSize: (std::mem::size_of::<Win32::UI::WindowsAndMessaging::WNDCLASSEXW>()) as u32,
                style: Win32::UI::WindowsAndMessaging::WNDCLASS_STYLES::default(),
                lpfnWndProc: Some(xavkeyboardandmousegrabber::globals::raw_input_callback), // This callback is critical. Otherwise, the library won't receive and send events
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: Win32::Foundation::HINSTANCE::from(h_instance),
                hIcon: Win32::UI::WindowsAndMessaging::HICON::default(),
                hCursor: Win32::UI::WindowsAndMessaging::HCURSOR::default(),
                hbrBackground: Win32::Graphics::Gdi::HBRUSH::default(),
                lpszMenuName: windows_strings::w!("USer menu name"),
                lpszClassName: user_class_name,
                hIconSm: Win32::UI::WindowsAndMessaging::HICON::default(),
            };
            let register_class = Win32::UI::WindowsAndMessaging::RegisterClassExW(&wnd_class);
            if register_class == 0 {
                // Here, error should be managed for a robust application
                let last_error = Win32::Foundation::GetLastError();
                println!("wnd_class failure: {:?}", last_error);
            }
            let hwnd = Win32::UI::WindowsAndMessaging::CreateWindowExW(
                Win32::UI::WindowsAndMessaging::WS_EX_NOACTIVATE,
                user_class_name.clone(),
                windows_strings::w!("User window name"),
                Win32::UI::WindowsAndMessaging::WS_DISABLED,
                Win32::UI::WindowsAndMessaging::CW_USEDEFAULT,
                Win32::UI::WindowsAndMessaging::CW_USEDEFAULT,
                Win32::UI::WindowsAndMessaging::CW_USEDEFAULT,
                Win32::UI::WindowsAndMessaging::CW_USEDEFAULT,
                None,
                None,
                None,
                None
            );
            let hwnd = match hwnd {
                Ok(hwnd) => hwnd,
                Err(err) => {
                    // User should manage the error for a robust application.
                    let last_error = Win32::Foundation::GetLastError();
                    println!("Failed to initialize window handle: {}, {:?}", err, last_error);
                    return;
                },
            };

            let result = xavkeyboardandmousegrabber::globals::xavkeyboardandmousegrabber_handle_user_windows_thread_init(hwnd);
            if let Err(err) = result {
                // User should manage the error. This almost certainly means that the library won't work.
                println!("Failed to initialize keyboard and mouse events capture: {}", err);
            }

            let mut msg = Win32::UI::WindowsAndMessaging::MSG::default();
            let mut i = 0;
            loop {
                i += 1;
                std::thread::sleep(std::time::Duration::from_millis(1));
                // For this example, make the loop last about 3 seconds.
                if i > 3000 {
                    break;
                }

                // Using PeekMessageW beforeGetMessageW, so that the loop is not blocked for this example
                let peek_result = Win32::UI::WindowsAndMessaging::PeekMessageW(&mut msg, None, 0, 0, Win32::UI::WindowsAndMessaging::PM_NOREMOVE);
                if peek_result.0 > 0 {
                    // Normal Windows message handling
                    let result = Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0);
                    if result.0 > 0 {
                        // User can interact with received Windows events

                        let _ = Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
                        Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
                    } else if result.0 == 0 {
                        // User should manage loop failure for a robust application.
                        let last_error = Win32::Foundation::GetLastError();
                        println!("Window loop failure: {:?}", last_error);

                        break;
                    } else {
                        // Maybe do some error handling
                    }
                }
            }
        });

        // Wait some time to let the init be finalized, for the sake of this example
        std::thread::sleep(std::time::Duration::from_millis(1000));

        // Example to use a virtual mouse
        let virtual_mouse_result = xavkeyboardandmousegrabber::VirtualMouseBuilder::new()
            .delay_ms(0) // On Windows, delay is not needed
            .name("User Virtual Mouse Device".to_string())
            .set_supported_keys(
                &xavkeyboardandmousegrabber::get_default_supported_mouse_buttons()
            )
            .build();
        match virtual_mouse_result {
            Ok(mut virtual_mouse) => {
                // The virtual mouse can be used here.

                // Example of a relative mouse move:
                let _ = virtual_mouse.move_cursor(xavkeyboardandmousegrabber::MouseMovement {
                    x: 10, // toward the right
                    y: 5, // toward the bottom
                });
            },
            Err(err) => {
                println!("virtual mouse was not built: {}", err);
            },
        }

        // Example to grab all available keyboards
        let available_keyboards = xavkeyboardandmousegrabber::list_available_keyboards();
        let mut keyboards = vec!();
        for keyboard_properties in available_keyboards {
            let blocking_mode = false;
            let keyboard_result = xavkeyboardandmousegrabber::get_keyboard(keyboard_properties.device_path, blocking_mode);
            if let Ok(mut keyboard) = keyboard_result {
                if keyboard.grab().is_ok() {
                    println!("Grabbed keyboard {}!", keyboard.device_name);
                }
                keyboards.push(keyboard);
            }
        }

        // Ensures that the loop is completed before exiting the example
        let _ = user_windows_message_loop_thread.join();
    }
}