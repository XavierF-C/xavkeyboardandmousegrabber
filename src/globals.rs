//! Module globals.rs has some global variables about the library's internal state.
//! Used mostly for macOS and Windows.
//!
//! On macOS, the library will create a thread after the first call to `xavkeyboardandmousegrabber_handle_init`.
//!
//! On Windows, the library will create a thread after the first call to `xavkeyboardandmousegrabber_handle_init`.
//! The purpose of this thread is to receive events from a Windows message loop. In order to do so, this library
//! uses two primary Windows APIs: RegisterRawInputDevices and SetWindowsHookExW.
//!
//! For most users, this module should not be directly used, because some of the code is not cross-platform.
//!
//! One use case for a user to use functions of this module would be to control the thread
//! having the Windows message loop. For such a case, an example can be found:
//!
//! /examples/windows_only_user_thread.rs (cargo run --example windows_only_user_thread)
//! ```
#![doc = include_str!("../examples/windows_only_user_thread.rs")]
//! ```

#[cfg(any(target_os = "macos", target_os = "windows"))]
use std::sync::Arc;
use std::sync::{Mutex, OnceLock};

#[cfg(target_os = "macos")]
use {
    std::{collections::{HashMap, HashSet, VecDeque}},
    crate::macos_utils,
};

#[cfg(target_os = "windows")]
use {
    std::{collections::{HashSet, VecDeque}, sync::{atomic::{AtomicBool, AtomicU16}}},
    windows::Win32,
    crate::windows_utils,
};

#[cfg(target_os = "windows")]
use crate::constants;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::key_events;
#[cfg(any(target_os = "macos", target_os = "windows"))]
use crate::mouse_events;

/// Contains some internal information of the library xavkeyboardandmousegrabber
pub static XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE: OnceLock::<Mutex<XavKeyboardAndMouseGrabberHandle>> = OnceLock::new();

#[cfg(target_os = "windows")]
#[derive(Debug)]
pub struct HwndHandle {
    hwnd: windows::Win32::Foundation::HWND
}
#[cfg(target_os = "windows")]
unsafe impl Send for HwndHandle {}

/// On Windows, contains an handle to the hwnd window handle. Initialized after calling `xavkeyboardandmousegrabber_handle_user_windows_thread_init`.
#[cfg(target_os = "windows")]
pub static HWND_WINDOW_HANDLE: OnceLock::<Mutex<HwndHandle>> = OnceLock::new();

/// On Windows, is true when one or multiple keyboards need to blocked
#[cfg(target_os = "windows")]
pub static SHOULD_BLOCK_KEYBOARDS: AtomicBool = AtomicBool::new(false);

/// On Windows, is true when one or multiple mouses need to blocked
#[cfg(target_os = "windows")]
pub static SHOULD_BLOCK_MOUSES: AtomicBool = AtomicBool::new(false);

/// On Windows, represents the last key pressed. Used for repeated key events.
/// If the value is 0, it means that no last key pressed is registered.
#[cfg(target_os = "windows")]
pub static LAST_PRESSED_KEY_CODE: AtomicU16 = AtomicU16::new(0);

/// Currently only used for macOS and windows
pub fn xavkeyboardandmousegrabber_handle_init() -> Mutex<XavKeyboardAndMouseGrabberHandle> {
    #[cfg(target_os = "macos")]
    let thread_handle = std::thread::spawn(|| {
        let match_port;
        unsafe {
            let result = objc2_core_graphics::CGEvent::tap_create(
                objc2_core_graphics::CGEventTapLocation::HIDEventTap,
                objc2_core_graphics::CGEventTapPlacement::HeadInsertEventTap,
                objc2_core_graphics::CGEventTapOptions::Default,
                objc2_core_graphics::kCGEventMaskForAllEvents as u64,
                Some(macos_utils::tap_callback),
                std::ptr::null_mut()
            );
            match_port = match result {
                Some(match_port) => match_port,
                None => {
                    // TODO error handling
                    return; // Early return
                }
            };
        }
        let result = objc2_core_foundation::CFMachPort::
            new_run_loop_source(None, Some(&match_port), 0);

        let run_loop_source = match result {
            Some(run_loop_source) => run_loop_source,
            None => {
                // TODO error handling
                return; // Early return
            }
        };

        let current_loop = match objc2_core_foundation::CFRunLoop::current() {
            Some(current_loop) => current_loop,
            None => {
                // TODO error handling
                return; // Early return
            }
        };
        unsafe {
            current_loop.add_source(Some(&run_loop_source), objc2_core_foundation::kCFRunLoopCommonModes);
        }

        objc2_core_graphics::CGEvent::tap_enable(&match_port, true);
        objc2_core_foundation::CFRunLoop::run();
    });

    #[cfg(target_os = "macos")]
    let xavkeyboardandmousegrabber_handle = XavKeyboardAndMouseGrabberHandle {
        thread_handle: Some(thread_handle),
        signal_keyboard_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
        signal_mouse_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
        cursor_position: mouse_events::MouseMovement{ x: 0, y: 0 },
        modifier_key_flags: HashMap::new(),
        grabbed_keyboards: HashSet::new(),
        keyboard_device_events: VecDeque::new(),
        grabbed_mouses: HashSet::new(),
        mouse_device_events: VecDeque::new(),
    };

    // TODO, make the thread optional. Using an Option argument ?
    #[cfg(target_os = "windows")]
    let thread_handle = std::thread::spawn(|| unsafe {
        let h_instance = Win32::System::LibraryLoader::GetModuleHandleW(None).unwrap();
        let wnd_class = Win32::UI::WindowsAndMessaging::WNDCLASSEXW {
            cbSize: (std::mem::size_of::<Win32::UI::WindowsAndMessaging::WNDCLASSEXW>()) as u32,
            style: Win32::UI::WindowsAndMessaging::WNDCLASS_STYLES::default(),
            lpfnWndProc: Some(raw_input_callback),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: Win32::Foundation::HINSTANCE::from(h_instance),
            hIcon: Win32::UI::WindowsAndMessaging::HICON::default(),
            hCursor: Win32::UI::WindowsAndMessaging::HCURSOR::default(),
            hbrBackground: Win32::Graphics::Gdi::HBRUSH::default(),
            lpszMenuName: windows_strings::w!("Menu name for mouse and keyboards"),
            lpszClassName: windows_strings::w!("xavkeyboardandmousegrabber"),
            hIconSm: Win32::UI::WindowsAndMessaging::HICON::default(),
        };
        let register_class = Win32::UI::WindowsAndMessaging::RegisterClassExW(&wnd_class);
        if register_class == 0 {
            // TODO windows, manage thread failure
            println!("TODO DEBUG wnd_class failure");
        }
        let hwnd = Win32::UI::WindowsAndMessaging::CreateWindowExW(
            Win32::UI::WindowsAndMessaging::WS_EX_NOACTIVATE,
            windows_strings::w!("xavkeyboardandmousegrabber"),
            windows_strings::w!("Mouse and keyboards"),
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
        // TODO windows, manage thread failure
        let hwnd = hwnd.unwrap();
        let result = xavkeyboardandmousegrabber_handle_user_windows_thread_init(hwnd);
        if let Err(err) = result {
            // TODO window, manage failure
            println!("Failed to initialize keyboard and mouse events capture: {}", err);
        }

        let mut msg = Win32::UI::WindowsAndMessaging::MSG::default();
        loop {
            let result = Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, None, 0, 0);

            if result.0 > 0 {
                let _ = Win32::UI::WindowsAndMessaging::TranslateMessage(&msg);
                Win32::UI::WindowsAndMessaging::DispatchMessageW(&msg);
            } else if result.0 == 0 {
                break;
                // TODO windows, manage thread failure
            } else  {
                // TODO windows, maybe do some error handling
            }
        }
    });

    #[cfg(target_os = "windows")]
    let xavkeyboardandmousegrabber_handle = XavKeyboardAndMouseGrabberHandle {
        thread_handle: Some(thread_handle),
        signal_keyboard_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
        signal_mouse_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
        keyboard_hook: None,
        mouse_hook: None,
        grabbed_keyboards: HashSet::new(),
        pressed_key_codes: HashSet::new(),
        keyboard_device_events: VecDeque::new(),
        real_keyboard_events: VecDeque::new(),
        grabbed_mouses: HashSet::new(),
        mouse_device_events: VecDeque::new(),
        real_mouse_events: VecDeque::new(),
    };

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let xavkeyboardandmousegrabber_handle = XavKeyboardAndMouseGrabberHandle {
        thread_handle: None,
    };

    Mutex::new(xavkeyboardandmousegrabber_handle)
}

/// On macoOS, can be used to create the XavKeyboardAndMouseGrabberHandle from a user thread.
///
/// When this function is used, it should be called before other calls to this library.
#[cfg(target_os = "macos")]
pub fn xavkeyboardandmousegrabber_handle_user_macos_thread_init() -> Result<(), String> {
    let _xavkeyboardandmousegrabber_handle = XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(|| Mutex::new(
        XavKeyboardAndMouseGrabberHandle::default()
    ));
    Ok(())
}

/// On Windows, can be used to create the XavKeyboardAndMouseGrabberHandle from a user thread.
///
/// Check the example in /examples/windows_only_user_thread.rs on how this function can be used.
///
/// When this function is used, it should be called before other calls to this library.
#[cfg(target_os = "windows")]
pub fn xavkeyboardandmousegrabber_handle_user_windows_thread_init(hwnd_window_handle: windows::Win32::Foundation::HWND) -> Result<(), String> {
    let raw_keyboard_input_device = Win32::UI::Input::RAWINPUTDEVICE{
        usUsagePage: Win32::Devices::HumanInterfaceDevice::HID_USAGE_PAGE_GENERIC,
        usUsage: Win32::Devices::HumanInterfaceDevice::HID_USAGE_GENERIC_KEYBOARD,
        dwFlags: Win32::UI::Input::RIDEV_INPUTSINK, // Get events independently of focus
        hwndTarget: hwnd_window_handle,
    };
    let raw_mouse_input_device = Win32::UI::Input::RAWINPUTDEVICE{
        usUsagePage: Win32::Devices::HumanInterfaceDevice::HID_USAGE_PAGE_GENERIC,
        usUsage: Win32::Devices::HumanInterfaceDevice::HID_USAGE_GENERIC_MOUSE,
        dwFlags: Win32::UI::Input::RIDEV_INPUTSINK, // Get events independently of focus
        hwndTarget: hwnd_window_handle,
    };
    let _ = HWND_WINDOW_HANDLE.set(Mutex::new(HwndHandle{ hwnd: hwnd_window_handle }));
    // Not yet tested if other types like hid/touch should be supported.
    /*
    let raw_touch_input_device = Win32::UI::Input::RAWINPUTDEVICE{
        usUsagePage: Win32::Devices::HumanInterfaceDevice::HID_USAGE_GENERIC_PORTABLE_DEVICE_CONTROL,
        usUsage: Win32::Devices::HumanInterfaceDevice::HID_USAGE_DIGITIZER_TOUCH_PAD,
        dwFlags: Win32::UI::Input::RIDEV_INPUTSINK,// Get events independently of focus
        hwndTarget: hwnd,
    }; */
    let devices = vec!(raw_keyboard_input_device, raw_mouse_input_device, /*raw_touch_input_device*/);
    let result;
    unsafe {
        result = Win32::UI::Input::RegisterRawInputDevices(
            &devices,
            std::mem::size_of::<Win32::UI::Input::RAWINPUTDEVICE>() as u32
        );
    }
    if let Err(_err) = result {
        println!("TODO DEBUG raw input failure");
        // TODO windows, manage thread failure
    }

    // TODO, handle error
    let xavkeyboardandmousegrabber_handle = XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(|| Mutex::new(
        XavKeyboardAndMouseGrabberHandle::default()
    ));
    let mut lock = xavkeyboardandmousegrabber_handle.lock();
    if let Ok(handle) = &mut lock {
        let res = handle.set_keyboard_hook();
        if let Err(err) = res {
            println!("Failed keyboard hook: {}", err);
        }
        let res = handle.set_mouse_hook();
        if let Err(err) = res {
            println!("Faile mouse hook: {}", err);
        }

        xavkeyboardandmousegrabber_handle_update(handle);
    }
    drop(lock);

    Ok(())
}

/// Currently mainly used for windows. Should be called after an update to XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.
/// 
/// On macOS, used to optimize memory usage.
#[allow(unused)]
pub fn xavkeyboardandmousegrabber_handle_update(handle: &mut std::sync::MutexGuard<XavKeyboardAndMouseGrabberHandle>) {
    #[cfg(target_os = "macos")] {
        // Try to optimize memory. Could be optimized to use less CPU on average.
        if 4 * handle.keyboard_device_events.len() <= handle.keyboard_device_events.capacity() {
            handle.keyboard_device_events.shrink_to_fit();
        }
        if 4 * handle.mouse_device_events.len() <= handle.mouse_device_events.capacity() {
            handle.mouse_device_events.shrink_to_fit();
        }
    }
    
    #[cfg(target_os = "windows")] {
        SHOULD_BLOCK_KEYBOARDS.store(!handle.grabbed_keyboards.is_empty(), std::sync::atomic::Ordering::SeqCst);
        SHOULD_BLOCK_MOUSES.store(!handle.grabbed_mouses.is_empty(), std::sync::atomic::Ordering::SeqCst);

        // Update information about repeated key events
        if handle.pressed_key_codes.is_empty() {
            LAST_PRESSED_KEY_CODE.store(0, std::sync::atomic::Ordering::SeqCst);
        }

        // Try to optimize memory. Could be optimized to use less CPU on average.
        if 4 * handle.keyboard_device_events.len() <= handle.keyboard_device_events.capacity() {
            handle.keyboard_device_events.shrink_to_fit();
        }
        if 4 * handle.real_keyboard_events.len() <= handle.real_keyboard_events.capacity() {
            handle.real_keyboard_events.shrink_to_fit();
        }
        if 4 * handle.mouse_device_events.len() <= handle.mouse_device_events.capacity() {
            handle.mouse_device_events.shrink_to_fit();
        }
        if 4 * handle.real_mouse_events.len() <= handle.real_mouse_events.capacity() {
            handle.real_mouse_events.shrink_to_fit();
        }

        // TODO, maybe create or delete hooks, depending on grabbed_mouses/grabbed_keyboards
    }
}

/// Windows only function.
///
/// This sets the focus on the window that was passed to `xavkeyboardandmousegrabber_handle_user_windows_thread_init`.
///
/// Returns true if it succeeded.
pub fn set_focus_to_hwnd_window() -> bool {
    #[cfg(target_os = "windows")] {
        let hwnd_handle = HWND_WINDOW_HANDLE.get();
        match hwnd_handle {
            Some(hwnd_handle) => {
                match hwnd_handle.lock() {
                    Ok(hwnd) => unsafe {
                        Win32::UI::WindowsAndMessaging::SetForegroundWindow(hwnd.hwnd).as_bool()
                    },
                    Err(_) => false,
                }
            },
            None => false,
        }
    }

    #[cfg(not(target_os = "windows"))] {
        false
    }
}

#[cfg(target_os = "macos")]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyboardDeviceEvent {
    pub keyboard_event: key_events::KeyEvent,
    pub timestamp: u64,
    pub device_id: String,
}

#[cfg(target_os = "windows")]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyboardDeviceEvent {
    pub keyboard_event: key_events::KeyEvent,
    pub timestamp: u64,
    pub device_path: String,
}

#[cfg(target_os = "macos")]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MouseDeviceEvent {
    pub mouse_event: mouse_events::MouseEvent,
    pub timestamp: u64,
    pub device_id: String,
}

#[cfg(target_os = "windows")]
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MouseDeviceEvent {
    pub mouse_event: mouse_events::MouseEvent,
    pub timestamp: u64,
    pub device_path: String,
}

/// Contains some internal information of the library xavkeyboardandmousegrabber
///
/// On linux, currently not used
///
/// On macOS, used to manage interactions core graphics apis.
///
/// On Windows, used to manage interactions with win32 apis.
#[derive(Debug)]
pub struct XavKeyboardAndMouseGrabberHandle {
    /// On macOS or Windows, used to store the event loop thread handle
    ///
    /// If a user utilizes his own thread with `xavkeyboardandmousegrabber_handle_user_macos_thread_init`
    /// or `xavkeyboardandmousegrabber_handle_user_windows_thread_init`, the thread_handle is left to None.
    /// In this case, the user is free to update this variable.
    pub thread_handle: Option<std::thread::JoinHandle<()>>,

    /// Implementation detail for blocking_mode to work for Keyboard.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub signal_keyboard_event: Arc<(std::sync::Mutex<()>, std::sync::Condvar)>,

    /// Implementation detail for blocking_mode to work for Keyboard.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub signal_mouse_event: Arc<(std::sync::Mutex<()>, std::sync::Condvar)>,

    /// On macOS, used to "block" the mouse movement when a mouse is grabbed.
    #[cfg(target_os = "macos")]
    pub cursor_position: mouse_events::MouseMovement,

    /// On macOS, used to memorize state of keys caps lock, option, command, control and shift.
    #[cfg(target_os = "macos")]
    pub modifier_key_flags: HashMap<u16, bool>,

    /// On macOS, a list of keyboards grabbed by a struct Keyboard
    #[cfg(target_os = "macos")]
    pub grabbed_keyboards: HashSet<String>,

    /// On macOS, used by struct Keyboard to fetch events
    #[cfg(target_os = "macos")]
    pub keyboard_device_events: VecDeque<KeyboardDeviceEvent>,

    /// On macOS, a list of mouses grabbed by a struct Mouse
    #[cfg(target_os = "macos")]
    pub grabbed_mouses: HashSet<String>,

    /// On macOS, used by struct Mouse to fetch events
    #[cfg(target_os = "macos")]
    pub mouse_device_events: VecDeque<MouseDeviceEvent>,

    /// On Windows, used to keep track of WH_KEYBOARD_LL hook
    #[cfg(target_os = "windows")]
    pub keyboard_hook: Option<Win32::UI::WindowsAndMessaging::HHOOK>,

    /// On Windows, used to keep track of WH_MOUSE_LL hook
    #[cfg(target_os = "windows")]
    pub mouse_hook: Option<Win32::UI::WindowsAndMessaging::HHOOK>,

    /// On Windows, a list of keyboards grabbed by a struct Keyboard
    #[cfg(target_os = "windows")]
    pub grabbed_keyboards: HashSet<String>,

    /// On Windows, a list of key codes pressed. Used to generate repeated key events.
    #[cfg(target_os = "windows")]
    pub pressed_key_codes: HashSet<u16>,

    /// On Windows, used by struct Keyboard to fetch events
    #[cfg(target_os = "windows")]
    pub keyboard_device_events: VecDeque<KeyboardDeviceEvent>,

    /// On Windows, used to heuristically distinguish events from a real devices(such as an integrated keyboard) with null hdevice handle from synthetic events
    #[cfg(target_os = "windows")]
    pub real_keyboard_events: VecDeque<KeyboardDeviceEvent>,

    /// On Windows, a list of mouses grabbed by a struct Mouse
    #[cfg(target_os = "windows")]
    pub grabbed_mouses: HashSet<String>,

    /// On Windows, used by struct Mouse to fetch events
    #[cfg(target_os = "windows")]
    pub mouse_device_events: VecDeque<MouseDeviceEvent>,

    /// On Windows, used to heuristically distinguish events from a real devices(such as an integrated touchpad) with null hdevice handle from synthetic events
    #[cfg(target_os = "windows")]
    pub real_mouse_events: VecDeque<MouseDeviceEvent>,
}
impl Default for XavKeyboardAndMouseGrabberHandle {
    /// Creates an empty XavKeyboardAndMouseGrabberHandle, with an empty thread_handle
    fn default() -> Self {
        #[cfg(target_os = "macos")]
        let xavkeyboardandmousegrabber_handle = XavKeyboardAndMouseGrabberHandle {
            thread_handle: None,
            signal_keyboard_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
            signal_mouse_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
            cursor_position: mouse_events::MouseMovement{ x: 0, y: 0 },
            modifier_key_flags: HashMap::new(),
            grabbed_keyboards: HashSet::new(),
            keyboard_device_events: VecDeque::new(),
            grabbed_mouses: HashSet::new(),
            mouse_device_events: VecDeque::new(),
        };

        #[cfg(target_os = "windows")]
        let xavkeyboardandmousegrabber_handle = XavKeyboardAndMouseGrabberHandle {
            thread_handle: None,
            signal_keyboard_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
            signal_mouse_event: Arc::new((std::sync::Mutex::new(()), std::sync::Condvar::new())),
            keyboard_hook: None,
            mouse_hook: None,
            grabbed_keyboards: HashSet::new(),
            pressed_key_codes: HashSet::new(),
            keyboard_device_events: VecDeque::new(),
            real_keyboard_events: VecDeque::new(),
            grabbed_mouses: HashSet::new(),
            mouse_device_events: VecDeque::new(),
            real_mouse_events: VecDeque::new(),
        };

        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let xavkeyboardandmousegrabber_handle = XavKeyboardAndMouseGrabberHandle {
            thread_handle: None,
        };

        xavkeyboardandmousegrabber_handle
    }
}
#[cfg(target_os = "windows")]
unsafe impl Send for XavKeyboardAndMouseGrabberHandle {} // To allow windows hooks to work

#[cfg(target_os = "windows")]
impl Drop for XavKeyboardAndMouseGrabberHandle {
    fn drop(&mut self) {
        #[cfg(target_os = "windows")] {
            let _ = self.remove_keyboard_hook();
            let _ = self.remove_mouse_hook();
        }
    }
}

impl XavKeyboardAndMouseGrabberHandle {
    /// On Windows, add a new keyboard hook, when not created
    #[cfg(target_os = "windows")]
    pub fn set_keyboard_hook(&mut self) -> Result<(), String> {
        if self.keyboard_hook.is_some() {
            return Ok(());
        }
        let keyboard_hook_result;
        unsafe {
            keyboard_hook_result = Win32::UI::WindowsAndMessaging::SetWindowsHookExW(
                Win32::UI::WindowsAndMessaging::WH_KEYBOARD_LL,
                Some(keyboard_hook_callback),
                Some(Win32::Foundation::HINSTANCE::default()),
                0,
            );
        }
        match keyboard_hook_result {
            Ok(hook) => {
                self.keyboard_hook = Some(hook);
                Ok(())
            },
            Err(err) => Err(format!("set_keyboard_hook error: {}", err)),
        }
    }

    /// On Windows, add a new mouse hook, when not created
    #[cfg(target_os = "windows")]
    pub fn set_mouse_hook(&mut self) -> Result<(), String> {
        if self.mouse_hook.is_some() {
            return Ok(());
        }
        let mouse_hook_result;
        unsafe {
            mouse_hook_result = Win32::UI::WindowsAndMessaging::SetWindowsHookExW(
                Win32::UI::WindowsAndMessaging::WH_MOUSE_LL,
                Some(mouse_hook_callback),
                Some(Win32::Foundation::HINSTANCE::default()),
                0,
            );
        }
        match mouse_hook_result {
            Ok(hook) => {
                self.mouse_hook = Some(hook);
                Ok(())
            },
            Err(err) => Err(format!("set_mouse_hook`error: {}", err)),
        }
    }

    #[cfg(target_os = "windows")]
    #[allow(clippy::result_unit_err)]
    pub fn remove_keyboard_hook(&mut self) -> Result<(), ()> {
        if let Some(hook) = self.keyboard_hook {
            let result;
            unsafe {
                result = Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
            }
            self.keyboard_hook = None;
            return match result {
                Ok(_) => Ok(()),
                Err(_) => Err(()),
            };
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    #[allow(clippy::result_unit_err)]
    pub fn remove_mouse_hook(&mut self) -> Result<(), ()> {
        if let Some(hook) = self.mouse_hook {
            let result;
            unsafe {
                result = Win32::UI::WindowsAndMessaging::UnhookWindowsHookEx(hook);
            }
            self.mouse_hook = None;
            return match result {
                Ok(_) => Ok(()),
                Err(_) => Err(()),
            };
        }
        Ok(())
    }

    /// Heuristic to attempt to distinguish a synthetic event from a real device event, without an hdevice handle.
    /// Returns true if the event is assumed to be valid non synthetic event.
    #[cfg(target_os = "windows")]
    pub fn guess_valid_non_synthetic_keyboard_event(&mut self, keyboard_device_event: &KeyboardDeviceEvent) -> bool {
        // The smaller the value, the more likely an event is to be classified as synthetic
        const TOLERANCE_MS: u64 = 30; // Higher value than mouse, because a missed key stroke (e.g. because of lag) would be missed more often.

        // Clear events too old to be considered a valid real device event
        self.real_keyboard_events.retain(|device_event| device_event.timestamp > keyboard_device_event.timestamp - TOLERANCE_MS);

        // Assumes it is a valid real device event if one event matches
        let previous_len = self.real_keyboard_events.len();
        self.real_keyboard_events.retain(|device_event| {
            device_event.keyboard_event.code != keyboard_device_event.keyboard_event.code
                || device_event.keyboard_event.state != keyboard_device_event.keyboard_event.state
        });
        previous_len != self.real_keyboard_events.len()
    }

    /// Heuristic to attempt to distinguish a synthetic event from a real device event, without an hdevice handle.
    /// Returns true if the event is assumed to be valid non synthetic event.
    #[cfg(target_os = "windows")]
    pub fn guess_valid_non_synthetic_mouse_event(&mut self, mouse_device_event: &MouseDeviceEvent) -> bool {
        // The smaller the value, the more likely an event is to be classified as synthetic
        const TOLERANCE_MS: u64 = 20; // The higher the value, the more likely an event will not be dropped when there is lag

        // Clear events too old to be considered a valid real device event
        self.real_mouse_events.retain(|device_event| device_event.timestamp > mouse_device_event.timestamp - TOLERANCE_MS);

        // Assumes it is a valid real device event if one event matches
        let previous_len = self.real_mouse_events.len();
        self.real_mouse_events.retain(|device_event| {
            match &device_event.mouse_event {
                mouse_events::MouseEvent::KeyEvent(a) => {
                    match &mouse_device_event.mouse_event {
                        mouse_events::MouseEvent::KeyEvent(b) =>
                            a.code != b.code || a.state != b.state,
                        _ => true,
                    }
                },
                mouse_events::MouseEvent::MovementEvent(a) => {
                    match &mouse_device_event.mouse_event {
                        mouse_events::MouseEvent::MovementEvent(b) => {
                            // It is quite hard to match a mouse move event on Windows
                            // Windows mouse hook have acceleration applied, but not mouse raw input
                            // Therefore, a match can be made if x and y are correlated, and have
                            // a similar ratio.
                            
                            // For now, no correlation is done
                            // let correlated = (a.x.abs() + b.x.abs() == i32::abs(a.x + b.x))
                            //     && (a.y.abs() + b.y.abs() == i32::abs(a.y + b.y));
                            // a.movement_type != b.movement_type || a.x != b.x || a.y != b.y,
                            
                            !(a.movement_type == b.movement_type /* && correlated */)
                        },
                        _ => true,
                    }
                },
                mouse_events::MouseEvent::WheelEvent(a) => {
                    match &mouse_device_event.mouse_event {
                        mouse_events::MouseEvent::WheelEvent(b) =>
                            a.horizontal != b.horizontal || a.vertical != b.vertical,
                        _ => true,
                    }
                },
            }
        });
        previous_len != self.real_mouse_events.len()
    }
}

/// # Safety
///
/// The parameters should be sourced from Windows API calls.
#[cfg(target_os = "windows")]
pub unsafe extern "system" fn raw_input_callback(hwnd: windows::Win32::Foundation::HWND, umsg: u32, wparam: Win32::Foundation::WPARAM, lparam: Win32::Foundation::LPARAM) -> Win32::Foundation::LRESULT {
    unsafe {
        match umsg {
            Win32::UI::WindowsAndMessaging::WM_INPUT => {
                let mut size: u32 = 0;
                let size_ptr: *mut u32 = &mut size;

                let hrawinput = windows::Win32::UI::Input::HRAWINPUT(lparam.0 as *mut std::ffi::c_void);
                // First call to get buffer size
                let _ = windows::Win32::UI::Input::GetRawInputData(
                    hrawinput,
                    windows::Win32::UI::Input::RID_HEADER,
                    None,
                    size_ptr,
                    std::mem::size_of::<windows::Win32::UI::Input::RAWINPUTHEADER>() as u32,
                );
                let mut pdata_buffer = Vec::with_capacity(*size_ptr as usize);
                let pdata: *mut windows::Win32::UI::Input::RAWINPUT = pdata_buffer.as_mut_ptr();
                let _ = windows::Win32::UI::Input::GetRawInputData(
                    hrawinput,
                    windows::Win32::UI::Input::RID_HEADER,
                    Some(pdata as *mut std::ffi::c_void),
                    size_ptr,
                    std::mem::size_of::<windows::Win32::UI::Input::RAWINPUTHEADER>() as u32,
                );

                let hdevice = (*pdata).header.hDevice;
                let pathname = windows_utils::get_input_device_pathname(&hdevice);

                match (*pdata).header.dwType {
                    val if windows::Win32::UI::Input::RID_DEVICE_INFO_TYPE(val) == windows::Win32::UI::Input::RIM_TYPEMOUSE => {
                        windows_utils::process_raw_mouse_events(hrawinput, pathname);
                    },
                    val if windows::Win32::UI::Input::RID_DEVICE_INFO_TYPE(val) == windows::Win32::UI::Input::RIM_TYPEKEYBOARD => {
                        windows_utils::process_raw_keyboard_events(hrawinput, pathname);
                    },
                    _ => () /* For now, nothing is done without other device types */,
                }
            },
            Win32::UI::WindowsAndMessaging::WM_DESTROY => {
                // TODO windows, manage send a signal to end the thread/to set an error flag
            },
            _ => (),
        }
    }
    Win32::UI::WindowsAndMessaging::DefWindowProcW(hwnd, umsg, wparam, lparam)
}

/// # Safety
///
/// The parameters should be sourced from Windows API calls.
#[cfg(target_os = "windows")]
pub unsafe extern "system" fn keyboard_hook_callback(code: i32, wparam: Win32::Foundation::WPARAM, lparam: Win32::Foundation::LPARAM) -> Win32::Foundation::LRESULT {
    if code < 0 {
        return Win32::UI::WindowsAndMessaging::CallNextHookEx(None, code, wparam, lparam);
    };

    let must_be_blocked = SHOULD_BLOCK_KEYBOARDS.load(std::sync::atomic::Ordering::SeqCst);

    let keyboard_event_info = lparam.0 as *mut Win32::UI::WindowsAndMessaging::KBDLLHOOKSTRUCT;

    let scan_code;
    let flags;
    unsafe {
        scan_code = (*keyboard_event_info).scanCode;
        flags = (*keyboard_event_info).flags.0;
    }
    let is_real_device = flags & 0x10 == 0;

    let is_pressed = flags & Win32::UI::WindowsAndMessaging::LLKHF_UP.0 == 0;

    let mut received_events_to_send: Vec<KeyboardDeviceEvent> = Vec::new();
    let now = std::time::SystemTime::now();
    let since_the_epoch = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or(std::time::Duration::new(0, 0));
    let timestamp_ms = since_the_epoch.as_millis() as u64;

    if is_pressed {
        let key_pressed_event = key_events::KeyEvent {
            state: key_events::KeyAction::PRESSED,
            code: scan_code as u16,
            name: constants::KeyCode::from(scan_code as u16).code_name(),
        };
        received_events_to_send.push(KeyboardDeviceEvent {
            keyboard_event: key_pressed_event,
            timestamp: timestamp_ms,
            device_path: "".to_string(),
        });
    } else {
        let key_released_event = key_events::KeyEvent {
            state: key_events::KeyAction::RELEASED,
            code: scan_code as u16,
            name: constants::KeyCode::from(scan_code as u16).code_name(),
        };
        received_events_to_send.push(KeyboardDeviceEvent {
            keyboard_event: key_released_event,
            timestamp: timestamp_ms,
            device_path: "".to_string(),
        });
    }

    if is_real_device && !received_events_to_send.is_empty() {
        let xavkeyboardandmousegrabber_handle = XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(xavkeyboardandmousegrabber_handle_init);
        let mut lock = xavkeyboardandmousegrabber_handle.lock();
        let _ = match &mut lock {
            Ok(handle)  => {
                let real_keyboard_events = &mut handle.real_keyboard_events;
                real_keyboard_events.extend(received_events_to_send);
                xavkeyboardandmousegrabber_handle_update(handle);
                Ok(())
            },
            Err(_) => Err(()),
        };
    } else if !is_real_device && !received_events_to_send.is_empty() {
        let xavkeyboardandmousegrabber_handle = XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(xavkeyboardandmousegrabber_handle_init);
        let mut lock = xavkeyboardandmousegrabber_handle.lock();
        let _ = match &mut lock {
            Ok(handle)  => {
                let keyboard_device_events = &mut handle.keyboard_device_events;
                keyboard_device_events.extend(received_events_to_send);
                xavkeyboardandmousegrabber_handle_update(handle);
                handle.signal_keyboard_event.1.notify_all();
                Ok(())
            },
            Err(_) => Err(()),
        };
    }

    // Synthetic events are never blocked, as a limitation on Windows, because synthetic events are required for the grab functionality.
    if is_real_device && must_be_blocked {
        return Win32::Foundation::LRESULT(-1);
    }

    unsafe {
        Win32::UI::WindowsAndMessaging::CallNextHookEx(None, code, wparam, lparam)
    }
}

/// # Safety
///
/// The parameters should be sourced from Windows API calls.
#[cfg(target_os = "windows")]
pub unsafe extern "system" fn mouse_hook_callback(code: i32, wparam: Win32::Foundation::WPARAM, lparam: Win32::Foundation::LPARAM) -> Win32::Foundation::LRESULT {
    if code < 0 {
        return Win32::UI::WindowsAndMessaging::CallNextHookEx(None, code, wparam, lparam);
    };
    
    let must_be_blocked = SHOULD_BLOCK_MOUSES.load(std::sync::atomic::Ordering::SeqCst);

    let mouse_event_info = lparam.0 as *mut Win32::UI::WindowsAndMessaging::MSLLHOOKSTRUCT;
    let x;
    let y;
    // let mut dw_extra_info = 0;
    // let mut dw_flags = 0;
    let mouse_data;
    let is_real_device;
    unsafe {
        x = (*mouse_event_info).pt.x;
        y = (*mouse_event_info).pt.y;
        // dw_extra_info  = (*mouse_event_info).dwExtraInfo;
        // dw_flags  = (*mouse_event_info).flags;
        mouse_data = (*mouse_event_info).mouseData;
        is_real_device = ((*mouse_event_info).flags & 0x1) == 0;
    }

    let mut received_events_to_send: Vec<MouseDeviceEvent> = Vec::new();
    let now = std::time::SystemTime::now();
    let since_the_epoch = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or(std::time::Duration::new(0, 0));
    let timestamp_ms = since_the_epoch.as_millis() as u64;

    // Some synthetic events are seen both by the hook callback and raw input callback,
    // therefore some synthetic events are not copied to the received events.
    match wparam {
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE => {
            if is_real_device {
                // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_MOVE.0;
                let mouse_movement = mouse_events::MouseMovementEvent {
                    code: 0, // unused on Windows
                    name: "".to_string(), // unused on Windows
                    movement_type: mouse_events::MouseMovementType::RELATIVE as u16,
                    x, // This data is not relative, and not used currently
                    y, // This data is not relative, and not used currently
                };
                received_events_to_send.push(MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::MovementEvent(mouse_movement),
                    timestamp: timestamp_ms,
                    device_path: "".to_string(),
                });
            }
        },

        // TODO Maybe WM_POINTERDOWN and WM_POINTERUP should be checked
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_POINTERUPDATE => {
            if is_real_device {
                let mouse_movement: crate::MouseMovementEvent = mouse_events::MouseMovementEvent {
                    code: 0, // unused on Windows
                    name: "".to_string(), // unused on Windows
                    movement_type: mouse_events::MouseMovementType::ABSOLUTE as u16,
                    x, // TODO
                    y, // TODO
                };
                received_events_to_send.push(MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::MovementEvent(mouse_movement),
                    timestamp: timestamp_ms,
                    device_path: "".to_string(),
                });
            }
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_LEFTDOWN.0;
            let mouse_key_event = mouse_events::MouseKeyEvent {
                state: mouse_events::MouseAction::PRESSED,
                code: constants::BTN_LEFT,
                name: constants::BTN_LEFT_STR.to_string(),
            };
            received_events_to_send.push(MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                timestamp: timestamp_ms,
                device_path: "".to_string(),
            });
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_LBUTTONUP => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_LEFTUP.0;
            let mouse_key_event = mouse_events::MouseKeyEvent {
                state: mouse_events::MouseAction::RELEASED,
                code: constants::BTN_LEFT,
                name: constants::BTN_LEFT_STR.to_string(),
            };
            received_events_to_send.push(MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                timestamp: timestamp_ms,
                device_path: "".to_string(),
            });
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_MBUTTONDOWN => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_MIDDLEDOWN.0;
            let mouse_key_event = mouse_events::MouseKeyEvent {
                state: mouse_events::MouseAction::PRESSED,
                code: constants::BTN_MIDDLE,
                name: constants::BTN_MIDDLE_STR.to_string(),
            };
            received_events_to_send.push(MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                timestamp: timestamp_ms,
                device_path: "".to_string(),
            });
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_MBUTTONUP => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_MIDDLEUP.0;
            let mouse_key_event = mouse_events::MouseKeyEvent {
                state: mouse_events::MouseAction::RELEASED,
                code: constants::BTN_MIDDLE,
                name: constants::BTN_MIDDLE_STR.to_string(),
            };
            received_events_to_send.push(MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                timestamp: timestamp_ms,
                device_path: "".to_string(),
            });
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_RBUTTONDOWN => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_RIGHTDOWN.0;
            let mouse_key_event = mouse_events::MouseKeyEvent {
                state: mouse_events::MouseAction::PRESSED,
                code: constants::BTN_RIGHT,
                name: constants::BTN_RIGHT_STR.to_string(),
            };
            received_events_to_send.push(MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                timestamp: timestamp_ms,
                device_path: "".to_string(),
            });
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_RBUTTONUP => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_RIGHTUP.0;
            let mouse_key_event = mouse_events::MouseKeyEvent {
                state: mouse_events::MouseAction::RELEASED,
                code: constants::BTN_RIGHT,
                name: constants::BTN_RIGHT_STR.to_string(),
            };
            received_events_to_send.push(MouseDeviceEvent {
                mouse_event: mouse_events::MouseEvent::KeyEvent(mouse_key_event),
                timestamp: timestamp_ms,
                device_path: "".to_string(),
            });
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_XBUTTONDOWN => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_XDOWN.0;
            // Can this be mapped in a cross plaftorm way ?
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_XBUTTONUP => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_XUP.0;
            // Can this be mapped in a cross plaftorm way ?
        },

        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_MOUSEHWHEEL => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_HWHEEL.0;
            if is_real_device {
                let mouse_wheel_event = mouse_events::WheelEvent {
                    code: constants::MOUSE_WHEEL_TYPE_HWHEEL,
                    name: "HWHEEL".to_string(),
                    horizontal: (mouse_data >> 16) as i16 as i32, // Use upper word, double cast to include negative values
                    vertical: 0,
                    is_high_resolution: true,
                };
                received_events_to_send.push(MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::WheelEvent(mouse_wheel_event),
                    timestamp: timestamp_ms,
                    device_path: "".to_string(),
                });
            }
        },
        val if val.0 as u32 == Win32::UI::WindowsAndMessaging::WM_MOUSEWHEEL => {
            // dw_flags = Win32::UI::Input::KeyboardAndMouse::MOUSEEVENTF_WHEEL.0;
            if is_real_device {
                let mouse_wheel_event = mouse_events::WheelEvent {
                    code: constants::MOUSE_WHEEL_TYPE_WHEEL,
                    name: "WHEEL".to_string(),
                    horizontal: 0,
                    vertical: (mouse_data >> 16) as i16 as i32, // Use upper word, double cast to include negative values
                    is_high_resolution: true,
                };
                received_events_to_send.push(MouseDeviceEvent {
                    mouse_event: mouse_events::MouseEvent::WheelEvent(mouse_wheel_event),
                    timestamp: timestamp_ms,
                    device_path: "".to_string(),
                });
            }
        },
        _ => (),
    }

    if is_real_device && !received_events_to_send.is_empty() {
        let xavkeyboardandmousegrabber_handle = XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(xavkeyboardandmousegrabber_handle_init);
        let mut lock = xavkeyboardandmousegrabber_handle.lock();
        let _ = match &mut lock {
            Ok(handle)  => {
                let real_mouse_events = &mut handle.real_mouse_events;
                real_mouse_events.extend(received_events_to_send);
                xavkeyboardandmousegrabber_handle_update(handle);
                Ok(())
            },
            Err(_) => Err(()),
        };
    } else if !is_real_device && !received_events_to_send.is_empty() {
        let xavkeyboardandmousegrabber_handle = XAV_KEYBOARD_AND_MOUSE_GRABBER_HANDLE.get_or_init(xavkeyboardandmousegrabber_handle_init);
        let mut lock = xavkeyboardandmousegrabber_handle.lock();
        let _ = match &mut lock {
            Ok(handle)  => {
                let mouse_device_events = &mut handle.mouse_device_events;
                mouse_device_events.extend(received_events_to_send);
                xavkeyboardandmousegrabber_handle_update(handle);
                handle.signal_mouse_event.1.notify_all();
                Ok(())
            },
            Err(_) => Err(()),
        };
    }

    // Synthetic events are never blocked, as a limitation on Windows, because synthetic events are required for the grab functionality.
    if is_real_device && must_be_blocked {
        return Win32::Foundation::LRESULT(-1);
    }

    unsafe {
        Win32::UI::WindowsAndMessaging::CallNextHookEx(None, code, wparam, lparam)
    }
}
