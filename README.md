# Xav Keyboard and Mouse Grabber

Cross-platform library for Linux, macOs, and Windows to read, block and simulate keyboard and mouse events.

## Limitations

Linux
* To work, the library requires input group permission. If security is not a concern, using root permission is sufficient.

MacOS
* To work, the library requires accessibility permission.

Windows
* For some features, the library requires admin permission. For example, if you open an application as an administrator, the library requires admin permission to be able to send or read events for that application.
* For the application to work in login screen or admin prompt, it must be launched with PsExec alongside admin privileges.
* For keyboard events, some events are only received when the focus is on the application using the library and no menu is open.

## Installation

To view examples and basic installtion steps, check the documentation: https://docs.rs/xavkeyboardandmousegrabber/latest/xavkeyboardandmousegrabber/

Linux
* For debian based distributions, such as Mint, Debian, and Ubuntu, the following commands can be used to add the input group to the current user: <br>
`groups` (optional, to view the groups assigned to your user) <br>
`sudo usermod -aG input $USER` <br>
`sudo gpasswd -d $USER input` (optional, to remove the input permission from your user) <br>
Restart your computer, or log out and log in for the permissions to apply. <br>
* For Red Hat based distributions, such as Fedora, the following commands can be used to add the input group to the current user, as well as allowing the input group to access uinput for input emulation to work: <br>
`sudo usermod -aG input $USER` <br>
`echo "uinput" | sudo tee /etc/modules-load.d/uinput.conf` <br>
`echo 'KERNEL=="uinput", GROUP="input"' | sudo tee /etc/udev/rules.d/uinput.rules` <br>
Restart your computer, or log out and log in for the permissions to apply. <br>

Note: Security can be improved by granting the input group permission to a specific executable and user, instead of adding it globally to the current user.

MacOS
* Once you have created an application, add the accessibility permission: <br>
Open System Settings. <br>
Go to Privacy & Security. <br>
Go to Accessibility. <br>
Add the application using the library. <br>

Windows
* Nothing special to do.

Run tests: <br>
`cargo test --no-fail-fast -- --no-capture --test-threads=1` <br>

Note about the tests:
* The tests include some integration tests using real mouses and keyboards, and are thus not deterministic.
  Because of this, some tests may fail intermittently (or always fail because no mouse or keyboard is discovered).
* On Linux, focus should be on the terminal running the tests. <br>
* On Windows, focus should be on the terminal running the tests, but the cursor should not be over. <br>

## Purpose

This library was initially created for the project https://github.com/XavierF-C/xavkeyboardandmousecontroller, a software KVM.

However, I have published this library because it might be helpful to others. If you find a bug or have an idea to implement, consider opening an issue. I make no promise to resolve all issues quickly, but I intend to maintain the library.

## License

Licensed under either of

 * Apache License, Version 2.0
   ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
 * MIT license
   ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual-licensed as above, without any additional terms or conditions.
