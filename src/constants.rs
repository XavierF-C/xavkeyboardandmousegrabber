
/// Same as evdev::EventType::KEY
pub const EVENT_TYPE_KEY: u16 = 0x01;

pub const KEY_ACTION_PRESSED: u16 = 1;
pub const KEY_ACTION_RELEASED: u16 = 0;
pub const KEY_ACTION_REPEATED: u16 = 2;

pub const MOUSE_ACTION_PRESSED: u16 = 1;
pub const MOUSE_ACTION_RELEASED: u16 = 0;

/// Same as evdev::EventType::RELATIVE
pub const MOUSE_MOVEMENT_TYPE_RELATIVE: u16 = 0x02;
pub const MOUSE_RELATIVE_STR: &str = "RELATIVE";

/// Same as evdev::EventType::ABSOLUTE
pub const MOUSE_MOVEMENT_TYPE_ABSOLUTE: u16 = 0x03;
pub const MOUSE_ABSOLUTE_STR: &str = "ABSOLUTE";

pub const MOUSE_WHEEL_TYPE_HWHEEL: u16 = 0;
pub const MOUSE_HWHEEL_STR: &str = "HWHEEL";
pub const MOUSE_WHEEL_TYPE_WHEEL: u16 = 1;
pub const MOUSE_WHEEL_STR: &str = "WHEEL";


/// Same as evdev::EventType::KEY_RESERVED. Mapped to [`KeyCode::KeyReserved`]
pub const KEY_RESERVED: u16 = 0;
pub const KEY_RESERVED_STR: &str = "KEY_RESERVED";

/// Same as evdev::EventType::KEY_ESC. Mapped to [`KeyCode::KeyEsc`]
pub const KEY_ESC: u16 = 1;
pub const KEY_ESC_STR: &str = "KEY_ESC";

/// Same as evdev::EventType::KEY_1. Mapped to [`KeyCode::Key1`]
pub const KEY_1: u16 = 2;
pub const KEY_1_STR: &str = "KEY_1";

/// Same as evdev::EventType::KEY_2. Mapped to [`KeyCode::Key2`]
pub const KEY_2: u16 = 3;
pub const KEY_2_STR: &str = "KEY_2";

/// Same as evdev::EventType::KEY_3. Mapped to [`KeyCode::Key3`]
pub const KEY_3: u16 = 4;
pub const KEY_3_STR: &str = "KEY_3";

/// Same as evdev::EventType::KEY_4. Mapped to [`KeyCode::Key4`]
pub const KEY_4: u16 = 5;
pub const KEY_4_STR: &str = "KEY_4";

/// Same as evdev::EventType::KEY_5. Mapped to [`KeyCode::Key5`]
pub const KEY_5: u16 = 6;
pub const KEY_5_STR: &str = "KEY_5";

/// Same as evdev::EventType::KEY_6. Mapped to [`KeyCode::Key6`]
pub const KEY_6: u16 = 7;
pub const KEY_6_STR: &str = "KEY_6";

/// Same as evdev::EventType::KEY_7. Mapped to [`KeyCode::Key7`]
pub const KEY_7: u16 = 8;
pub const KEY_7_STR: &str = "KEY_7";

/// Same as evdev::EventType::KEY_8. Mapped to [`KeyCode::Key8`]
pub const KEY_8: u16 = 9;
pub const KEY_8_STR: &str = "KEY_8";

/// Same as evdev::EventType::KEY_9. Mapped to [`KeyCode::Key9`]
pub const KEY_9: u16 = 10;
pub const KEY_9_STR: &str = "KEY_9";

/// Same as evdev::EventType::KEY_0. Mapped to [`KeyCode::Key0`]
pub const KEY_0: u16 = 11;
pub const KEY_0_STR: &str = "KEY_0";

/// Same as evdev::EventType::KEY_MINUS. Mapped to [`KeyCode::KeyMinus`]
pub const KEY_MINUS: u16 = 12;
pub const KEY_MINUS_STR: &str = "KEY_MINUS";

/// Same as evdev::EventType::KEY_EQUAL. Mapped to [`KeyCode::KeyEqual`]
pub const KEY_EQUAL: u16 = 13;
pub const KEY_EQUAL_STR: &str = "KEY_EQUAL";

/// Same as evdev::EventType::KEY_BACKSPACE. Mapped to [`KeyCode::KeyBackspace`]
pub const KEY_BACKSPACE: u16 = 14;
pub const KEY_BACKSPACE_STR: &str = "KEY_BACKSPACE";

/// Same as evdev::EventType::KEY_TAB. Mapped to [`KeyCode::KeyTab`]
pub const KEY_TAB: u16 = 15;
pub const KEY_TAB_STR: &str = "KEY_TAB";

/// Same as evdev::EventType::KEY_Q. Mapped to [`KeyCode::KeyQ`]
pub const KEY_Q: u16 = 16;
pub const KEY_Q_STR: &str = "KEY_Q";

/// Same as evdev::EventType::KEY_W. Mapped to [`KeyCode::KeyW`]
pub const KEY_W: u16 = 17;
pub const KEY_W_STR: &str = "KEY_W";

/// Same as evdev::EventType::KEY_E. Mapped to [`KeyCode::KeyE`]
pub const KEY_E: u16 = 18;
pub const KEY_E_STR: &str = "KEY_E";

/// Same as evdev::EventType::KEY_R. Mapped to [`KeyCode::KeyR`]
pub const KEY_R: u16 = 19;
pub const KEY_R_STR: &str = "KEY_R";

/// Same as evdev::EventType::KEY_T. Mapped to [`KeyCode::KeyT`]
pub const KEY_T: u16 = 20;
pub const KEY_T_STR: &str = "KEY_T";

/// Same as evdev::EventType::KEY_Y. Mapped to [`KeyCode::KeyY`]
pub const KEY_Y: u16 = 21;
pub const KEY_Y_STR: &str = "KEY_Y";

/// Same as evdev::EventType::KEY_U. Mapped to [`KeyCode::KeyU`]
pub const KEY_U: u16 = 22;
pub const KEY_U_STR: &str = "KEY_U";

/// Same as evdev::EventType::KEY_I. Mapped to [`KeyCode::KeyI`]
pub const KEY_I: u16 = 23;
pub const KEY_I_STR: &str = "KEY_I";

/// Same as evdev::EventType::KEY_O. Mapped to [`KeyCode::KeyO`]
pub const KEY_O: u16 = 24;
pub const KEY_O_STR: &str = "KEY_O";

/// Same as evdev::EventType::KEY_P. Mapped to [`KeyCode::KeyP`]
pub const KEY_P: u16 = 25;
pub const KEY_P_STR: &str = "KEY_P";

/// Same as evdev::EventType::KEY_LEFTBRACE. Mapped to [`KeyCode::KeyLeftBrace`]
pub const KEY_LEFTBRACE: u16 = 26;
pub const KEY_LEFTBRACE_STR: &str = "KEY_LEFTBRACE";

/// Same as evdev::EventType::KEY_RIGHTBRACE. Mapped to [`KeyCode::KeyRightBrace`]
pub const KEY_RIGHTBRACE: u16 = 27;
pub const KEY_RIGHTBRACE_STR: &str = "KEY_RIGHTBRACE";

/// Same as evdev::EventType::KEY_ENTER. Mapped to [`KeyCode::KeyEnter`]
pub const KEY_ENTER: u16 = 28;
pub const KEY_ENTER_STR: &str = "KEY_ENTER";

/// Same as evdev::EventType::KEY_LEFTCTRL. Mapped to [`KeyCode::KeyLeftCtrl`]
pub const KEY_LEFTCTRL: u16 = 29;
pub const KEY_LEFTCTRL_STR: &str = "KEY_LEFTCTRL";

/// Same as evdev::EventType::KEY_A. Mapped to [`KeyCode::KeyA`]
pub const KEY_A: u16 = 30;
pub const KEY_A_STR: &str = "KEY_A";

/// Same as evdev::EventType::KEY_S. Mapped to [`KeyCode::KeyS`]
pub const KEY_S: u16 = 31;
pub const KEY_S_STR: &str = "KEY_S";

/// Same as evdev::EventType::KEY_D. Mapped to [`KeyCode::KeyD`]
pub const KEY_D: u16 = 32;
pub const KEY_D_STR: &str = "KEY_D";

/// Same as evdev::EventType::KEY_F. Mapped to [`KeyCode::KeyF`]
pub const KEY_F: u16 = 33;
pub const KEY_F_STR: &str = "KEY_F";

/// Same as evdev::EventType::KEY_G. Mapped to [`KeyCode::KeyG`]
pub const KEY_G: u16 = 34;
pub const KEY_G_STR: &str = "KEY_G";

/// Same as evdev::EventType::KEY_H. Mapped to [`KeyCode::KeyH`]
pub const KEY_H: u16 = 35;
pub const KEY_H_STR: &str = "KEY_H";

/// Same as evdev::EventType::KEY_J. Mapped to [`KeyCode::KeyJ`]
pub const KEY_J: u16 = 36;
pub const KEY_J_STR: &str = "KEY_J";

/// Same as evdev::EventType::KEY_K. Mapped to [`KeyCode::KeyK`]
pub const KEY_K: u16 = 37;
pub const KEY_K_STR: &str = "KEY_K";

/// Same as evdev::EventType::KEY_L. Mapped to [`KeyCode::KeyL`]
pub const KEY_L: u16 = 38;
pub const KEY_L_STR: &str = "KEY_L";

/// Same as evdev::EventType::KEY_SEMICOLON. Mapped to [`KeyCode::KeySemicolon`]
pub const KEY_SEMICOLON: u16 = 39;
pub const KEY_SEMICOLON_STR: &str = "KEY_SEMICOLON";

/// Same as evdev::EventType::KEY_APOSTROPHE. Mapped to [`KeyCode::KeyApostrophe`]
pub const KEY_APOSTROPHE: u16 = 40;
pub const KEY_APOSTROPHE_STR: &str = "KEY_APOSTROPHE";

/// Same as evdev::EventType::KEY_GRAVE. Mapped to [`KeyCode::KeyGrave`]
pub const KEY_GRAVE: u16 = 41;
pub const KEY_GRAVE_STR: &str = "KEY_GRAVE";

/// Same as evdev::EventType::KEY_LEFTSHIFT. Mapped to [`KeyCode::KeyLeftShift`]
pub const KEY_LEFTSHIFT: u16 = 42;
pub const KEY_LEFTSHIFT_STR: &str = "KEY_LEFTSHIFT";

/// Same as evdev::EventType::KEY_BACKSLASH. Mapped to [`KeyCode::KeyBackslash`]
pub const KEY_BACKSLASH: u16 = 43;
pub const KEY_BACKSLASH_STR: &str = "KEY_BACKSLASH";

/// Same as evdev::EventType::KEY_Z. Mapped to [`KeyCode::KeyZ`]
pub const KEY_Z: u16 = 44;
pub const KEY_Z_STR: &str = "KEY_Z";

/// Same as evdev::EventType::KEY_X. Mapped to [`KeyCode::KeyX`]
pub const KEY_X: u16 = 45;
pub const KEY_X_STR: &str = "KEY_X";

/// Same as evdev::EventType::KEY_C. Mapped to [`KeyCode::KeyC`]
pub const KEY_C: u16 = 46;
pub const KEY_C_STR: &str = "KEY_C";

/// Same as evdev::EventType::KEY_V. Mapped to [`KeyCode::KeyV`]
pub const KEY_V: u16 = 47;
pub const KEY_V_STR: &str = "KEY_V";

/// Same as evdev::EventType::KEY_B. Mapped to [`KeyCode::KeyB`]
pub const KEY_B: u16 = 48;
pub const KEY_B_STR: &str = "KEY_B";

/// Same as evdev::EventType::KEY_N. Mapped to [`KeyCode::KeyN`]
pub const KEY_N: u16 = 49;
pub const KEY_N_STR: &str = "KEY_N";

/// Same as evdev::EventType::KEY_M. Mapped to [`KeyCode::KeyM`]
pub const KEY_M: u16 = 50;
pub const KEY_M_STR: &str = "KEY_M";

/// Same as evdev::EventType::KEY_COMMA. Mapped to [`KeyCode::KeyComma`]
pub const KEY_COMMA: u16 = 51;
pub const KEY_COMMA_STR: &str = "KEY_COMMA";

/// Same as evdev::EventType::KEY_DOT. Mapped to [`KeyCode::KeyDot`]
pub const KEY_DOT: u16 = 52;
pub const KEY_DOT_STR: &str = "KEY_DOT";

/// Same as evdev::EventType::KEY_SLASH. Mapped to [`KeyCode::KeySlash`]
pub const KEY_SLASH: u16 = 53;
pub const KEY_SLASH_STR: &str = "KEY_SLASH";

/// Same as evdev::EventType::KEY_RIGHTSHIFT. Mapped to [`KeyCode::KeyRightShift`]
pub const KEY_RIGHTSHIFT: u16 = 54;
pub const KEY_RIGHTSHIFT_STR: &str = "KEY_RIGHTSHIFT";

/// Same as evdev::EventType::KEY_KPASTERISK. Mapped to [`KeyCode::KeyKPAsterisk`]
pub const KEY_KPASTERISK: u16 = 55;
pub const KEY_KPASTERISK_STR: &str = "KEY_KPASTERISK";

/// Same as evdev::EventType::KEY_LEFTALT. Mapped to [`KeyCode::KeyLeftAlt`]
pub const KEY_LEFTALT: u16 = 56;
pub const KEY_LEFTALT_STR: &str = "KEY_LEFTALT";

/// Same as evdev::EventType::KEY_SPACE. Mapped to [`KeyCode::KeySpace`]
pub const KEY_SPACE: u16 = 57;
pub const KEY_SPACE_STR: &str = "KEY_SPACE";

/// Same as evdev::EventType::KEY_CAPSLOCK. Mapped to [`KeyCode::KeyCapsLock`]
pub const KEY_CAPSLOCK: u16 = 58;
pub const KEY_CAPSLOCK_STR: &str = "KEY_CAPSLOCK";

/// Same as evdev::EventType::KEY_F1. Mapped to [`KeyCode::KeyF1`]
pub const KEY_F1: u16 = 59;
pub const KEY_F1_STR: &str = "KEY_F1";

/// Same as evdev::EventType::KEY_F2. Mapped to [`KeyCode::KeyF2`]
pub const KEY_F2: u16 = 60;
pub const KEY_F2_STR: &str = "KEY_F2";

/// Same as evdev::EventType::KEY_F3. Mapped to [`KeyCode::KeyF3`]
pub const KEY_F3: u16 = 61;
pub const KEY_F3_STR: &str = "KEY_F3";

/// Same as evdev::EventType::KEY_F4. Mapped to [`KeyCode::KeyF4`]
pub const KEY_F4: u16 = 62;
pub const KEY_F4_STR: &str = "KEY_F4";

/// Same as evdev::EventType::KEY_F5. Mapped to [`KeyCode::KeyF5`]
pub const KEY_F5: u16 = 63;
pub const KEY_F5_STR: &str = "KEY_F5";

/// Same as evdev::EventType::KEY_F6. Mapped to [`KeyCode::KeyF6`]
pub const KEY_F6: u16 = 64;
pub const KEY_F6_STR: &str = "KEY_F6";

/// Same as evdev::EventType::KEY_F7. Mapped to [`KeyCode::KeyF7`]
pub const KEY_F7: u16 = 65;
pub const KEY_F7_STR: &str = "KEY_F7";

/// Same as evdev::EventType::KEY_F8. Mapped to [`KeyCode::KeyF8`]
pub const KEY_F8: u16 = 66;
pub const KEY_F8_STR: &str = "KEY_F8";

/// Same as evdev::EventType::KEY_F9. Mapped to [`KeyCode::KeyF9`]
pub const KEY_F9: u16 = 67;
pub const KEY_F9_STR: &str = "KEY_F9";

/// Same as evdev::EventType::KEY_F10. Mapped to [`KeyCode::KeyF10`]
pub const KEY_F10: u16 = 68;
pub const KEY_F10_STR: &str = "KEY_F10";

/// Same as evdev::EventType::KEY_NUMLOCK. Mapped to [`KeyCode::KeyNumLock`]
pub const KEY_NUMLOCK: u16 = 69;
pub const KEY_NUMLOCK_STR: &str = "KEY_NUMLOCK";

/// Same as evdev::EventType::KEY_SCROLLLOCK. Mapped to [`KeyCode::KeyScrollLock`]
pub const KEY_SCROLLLOCK: u16 = 70;
pub const KEY_SCROLLLOCK_STR: &str = "KEY_SCROLLLOCK";

/// Same as evdev::EventType::KEY_KP7. Mapped to [`KeyCode::KeyKP7`]
pub const KEY_KP7: u16 = 71;
pub const KEY_KP7_STR: &str = "KEY_KP7";

/// Same as evdev::EventType::KEY_KP8. Mapped to [`KeyCode::KeyKP8`]
pub const KEY_KP8: u16 = 72;
pub const KEY_KP8_STR: &str = "KEY_KP8";

/// Same as evdev::EventType::KEY_KP9. Mapped to [`KeyCode::KeyKP9`]
pub const KEY_KP9: u16 = 73;
pub const KEY_KP9_STR: &str = "KEY_KP9";

/// Same as evdev::EventType::KEY_KPMINUS. Mapped to [`KeyCode::KeyKPMinus`]
pub const KEY_KPMINUS: u16 = 74;
pub const KEY_KPMINUS_STR: &str = "KEY_KPMINUS";

/// Same as evdev::EventType::KEY_KP4. Mapped to [`KeyCode::KeyKP4`]
pub const KEY_KP4: u16 = 75;
pub const KEY_KP4_STR: &str = "KEY_KP4";

/// Same as evdev::EventType::KEY_KP5. Mapped to [`KeyCode::KeyKP5`]
pub const KEY_KP5: u16 = 76;
pub const KEY_KP5_STR: &str = "KEY_KP5";

/// Same as evdev::EventType::KEY_KP6. Mapped to [`KeyCode::KeyKP6`]
pub const KEY_KP6: u16 = 77;
pub const KEY_KP6_STR: &str = "KEY_KP6";

/// Same as evdev::EventType::KEY_KPPLUS. Mapped to [`KeyCode::KeyKPPlus`]
pub const KEY_KPPLUS: u16 = 78;
pub const KEY_KPPLUS_STR: &str = "KEY_KPPLUS";

/// Same as evdev::EventType::KEY_KP1. Mapped to [`KeyCode::KeyKP1`]
pub const KEY_KP1: u16 = 79;
pub const KEY_KP1_STR: &str = "KEY_KP1";

/// Same as evdev::EventType::KEY_KP2. Mapped to [`KeyCode::KeyKP2`]
pub const KEY_KP2: u16 = 80;
pub const KEY_KP2_STR: &str = "KEY_KP2";

/// Same as evdev::EventType::KEY_KP3. Mapped to [`KeyCode::KeyKP3`]
pub const KEY_KP3: u16 = 81;
pub const KEY_KP3_STR: &str = "KEY_KP3";

/// Same as evdev::EventType::KEY_KP0. Mapped to [`KeyCode::KeyKP0`]
pub const KEY_KP0: u16 = 82;
pub const KEY_KP0_STR: &str = "KEY_KP0";

/// Same as evdev::EventType::KEY_KPDOT. Mapped to [`KeyCode::KeyKPDot`]
pub const KEY_KPDOT: u16 = 83;
pub const KEY_KPDOT_STR: &str = "KEY_KPDOT";

// No key in evdev mapped to 84

/// Same as evdev::EventType::KEY_ZENKAKUHANKAKU. Mapped to [`KeyCode::KeyZenkakuHankaku`]
pub const KEY_ZENKAKUHANKAKU: u16 = 85;
pub const KEY_ZENKAKUHANKAKU_STR: &str = "KEY_ZENKAKUHANKAKU";

/// Same as evdev::EventType::KEY_102ND. Mapped to [`KeyCode::Key102ND`]
pub const KEY_102ND: u16 = 86;
pub const KEY_102ND_STR: &str = "KEY_102ND";

/// Same as evdev::EventType::KEY_F11. Mapped to [`KeyCode::KeyF11`]
pub const KEY_F11: u16 = 87;
pub const KEY_F11_STR: &str = "KEY_F11";

/// Same as evdev::EventType::KEY_F12. Mapped to [`KeyCode::KeyF12`]
pub const KEY_F12: u16 = 88;
pub const KEY_F12_STR: &str = "KEY_F12";

/// Same as evdev::EventType::KEY_RO. Mapped to [`KeyCode::KeyRo`]
pub const KEY_RO: u16 = 89;
pub const KEY_RO_STR: &str = "KEY_RO";

/// Same as evdev::EventType::KEY_KATAKANA. Mapped to [`KeyCode::KeyKatakana`]
pub const KEY_KATAKANA: u16 = 90;
pub const KEY_KATAKANA_STR: &str = "KEY_KATAKANA";

/// Same as evdev::EventType::KEY_HIRAGANA. Mapped to [`KeyCode::KeyHiragana`]
pub const KEY_HIRAGANA: u16 = 91;
pub const KEY_HIRAGANA_STR: &str = "KEY_HIRAGANA";

/// Same as evdev::EventType::KEY_HENKAN. Mapped to [`KeyCode::KeyHenkan`]
pub const KEY_HENKAN: u16 = 92;
pub const KEY_HENKAN_STR: &str = "KEY_HENKAN";

/// Same as evdev::EventType::KEY_KATAKANAHIRAGANA. Mapped to [`KeyCode::KeyKatakanaHiragana`]
pub const KEY_KATAKANAHIRAGANA: u16 = 93;
pub const KEY_KATAKANAHIRAGANA_STR: &str = "KEY_KATAKANAHIRAGANA";

/// Same as evdev::EventType::KEY_MUHENKAN. Mapped to [`KeyCode::KeyMuhenkan`]
pub const KEY_MUHENKAN: u16 = 94;
pub const KEY_MUHENKAN_STR: &str = "KEY_MUHENKAN";

/// Same as evdev::EventType::KEY_KPJPCOMMA. Mapped to [`KeyCode::KeyKPJPComma`]
pub const KEY_KPJPCOMMA: u16 = 95;
pub const KEY_KPJPCOMMA_STR: &str = "KEY_KPJPCOMMA";

/// Same as evdev::EventType::KEY_KPENTER. Mapped to [`KeyCode::KeyKPEnter`]
pub const KEY_KPENTER: u16 = 96;
pub const KEY_KPENTER_STR: &str = "KEY_KPENTER";

/// Same as evdev::EventType::KEY_RIGHTCTRL. Mapped to [`KeyCode::KeyRightCtrl`]
pub const KEY_RIGHTCTRL: u16 = 97;
pub const KEY_RIGHTCTRL_STR: &str = "KEY_RIGHTCTRL";

/// Same as evdev::EventType::KEY_KPSLASH. Mapped to [`KeyCode::KeyKPSlash`]
pub const KEY_KPSLASH: u16 = 98;
pub const KEY_KPSLASH_STR: &str = "KEY_KPSLASH";

/// Same as evdev::EventType::KEY_SYSRQ. Mapped to [`KeyCode::KeySysRQ`]
pub const KEY_SYSRQ: u16 = 99;
pub const KEY_SYSRQ_STR: &str = "KEY_SYSRQ";

/// Same as evdev::EventType::KEY_RIGHTALT. Mapped to [`KeyCode::KeyRightAlt`]
pub const KEY_RIGHTALT: u16 = 100;
pub const KEY_RIGHTALT_STR: &str = "KEY_RIGHTALT";

/// Same as evdev::EventType::KEY_LINEFEED. Mapped to [`KeyCode::KeyLineFeed`]
pub const KEY_LINEFEED: u16 = 101;
pub const KEY_LINEFEED_STR: &str = "KEY_LINEFEED";

/// Same as evdev::EventType::KEY_HOME. Mapped to [`KeyCode::KeyHome`]
pub const KEY_HOME: u16 = 102;
pub const KEY_HOME_STR: &str = "KEY_HOME";

/// Same as evdev::EventType::KEY_UP. Mapped to [`KeyCode::KeyUp`]
pub const KEY_UP: u16 = 103;
pub const KEY_UP_STR: &str = "KEY_UP";

/// Same as evdev::EventType::KEY_PAGEUP. Mapped to [`KeyCode::KeyPageUp`]
pub const KEY_PAGEUP: u16 = 104;
pub const KEY_PAGEUP_STR: &str = "KEY_PAGEUP";

/// Same as evdev::EventType::KEY_LEFT. Mapped to [`KeyCode::KeyLeft`]
pub const KEY_LEFT: u16 = 105;
pub const KEY_LEFT_STR: &str = "KEY_LEFT";

/// Same as evdev::EventType::KEY_RIGHT. Mapped to [`KeyCode::KeyRight`]
pub const KEY_RIGHT: u16 = 106;
pub const KEY_RIGHT_STR: &str = "KEY_RIGHT";

/// Same as evdev::EventType::KEY_END. Mapped to [`KeyCode::KeyEnd`]
pub const KEY_END: u16 = 107;
pub const KEY_END_STR: &str = "KEY_END";

/// Same as evdev::EventType::KEY_DOWN. Mapped to [`KeyCode::KeyDown`]
pub const KEY_DOWN: u16 = 108;
pub const KEY_DOWN_STR: &str = "KEY_DOWN";

/// Same as evdev::EventType::KEY_PAGEDOWN. Mapped to [`KeyCode::KeyPageDown`]
pub const KEY_PAGEDOWN: u16 = 109;
pub const KEY_PAGEDOWN_STR: &str = "KEY_PAGEDOWN";

/// Same as evdev::EventType::KEY_INSERT. Mapped to [`KeyCode::KeyInsert`]
pub const KEY_INSERT: u16 = 110;
pub const KEY_INSERT_STR: &str = "KEY_INSERT";

/// Same as evdev::EventType::KEY_DELETE. Mapped to [`KeyCode::KeyDelete`]
pub const KEY_DELETE: u16 = 111;
pub const KEY_DELETE_STR: &str = "KEY_DELETE";

/// Same as evdev::EventType::KEY_MACRO. Mapped to [`KeyCode::KeyMacro`]
pub const KEY_MACRO: u16 = 112;
pub const KEY_MACRO_STR: &str = "KEY_MACRO";

/// Same as evdev::EventType::KEY_MUTE. Mapped to [`KeyCode::KeyMute`]
pub const KEY_MUTE: u16 = 113;
pub const KEY_MUTE_STR: &str = "KEY_MUTE";

/// Same as evdev::EventType::KEY_VOLUMEDOWN. Mapped to [`KeyCode::KeyVolumeDown`]
pub const KEY_VOLUMEDOWN: u16 = 114;
pub const KEY_VOLUMEDOWN_STR: &str = "KEY_VOLUMEDOWN";

/// Same as evdev::EventType::KEY_VOLUMEUP. Mapped to [`KeyCode::KeyVolumeUp`]
pub const KEY_VOLUMEUP: u16 = 115;
pub const KEY_VOLUMEUP_STR: &str = "KEY_VOLUMEUP";

/// Same as evdev::EventType::KEY_POWER. Mapped to [`KeyCode::KeyPower`]
pub const KEY_POWER: u16 = 116;
pub const KEY_POWER_STR: &str = "KEY_POWER";

/// Same as evdev::EventType::KEY_KPEQUAL. Mapped to [`KeyCode::KeyKPEqual`]
pub const KEY_KPEQUAL: u16 = 117;
pub const KEY_KPEQUAL_STR: &str = "KEY_KPEQUAL";

/// Same as evdev::EventType::KEY_KPPLUSMINUS. Mapped to [`KeyCode::KeyKPPlusMinus`]
pub const KEY_KPPLUSMINUS: u16 = 118;
pub const KEY_KPPLUSMINUS_STR: &str = "KEY_KPPLUSMINUS";

/// Same as evdev::EventType::KEY_PAUSE. Mapped to [`KeyCode::KeyPause`]
pub const KEY_PAUSE: u16 = 119;
pub const KEY_PAUSE_STR: &str = "KEY_PAUSE";

/// Same as evdev::EventType::KEY_SCALE. Mapped to [`KeyCode::KeyScale`]
pub const KEY_SCALE: u16 = 120;
pub const KEY_SCALE_STR: &str = "KEY_SCALE";

/// Same as evdev::EventType::KEY_KPCOMMA. Mapped to [`KeyCode::KeyKPComma`]
pub const KEY_KPCOMMA: u16 = 121;
pub const KEY_KPCOMMA_STR: &str = "KEY_KPCOMMA";

/// Same as evdev::EventType::KEY_HANGEUL (also the same as evdev KEY_HANGUEL). Mapped to [`KeyCode::KeyHangeul`]
pub const KEY_HANGEUL: u16 = 122;
pub const KEY_HANGEUL_STR: &str = "KEY_HANGEUL";

/// Same as evdev::EventType::KEY_HANJA. Mapped to [`KeyCode::KeyHanja`]
pub const KEY_HANJA: u16 = 123;
pub const KEY_HANJA_STR: &str = "KEY_HANJA";

/// Same as evdev::EventType::KEY_YEN. Mapped to [`KeyCode::KeyYen`]
pub const KEY_YEN: u16 = 124;
pub const KEY_YEN_STR: &str = "KEY_YEN";

/// Same as evdev::EventType::KEY_LEFTMETA. Mapped to [`KeyCode::KeyLeftMeta`]
pub const KEY_LEFTMETA: u16 = 125;
pub const KEY_LEFTMETA_STR: &str = "KEY_LEFTMETA";

/// Same as evdev::EventType::KEY_RIGHTMETA. Mapped to [`KeyCode::KeyRightMeta`]
pub const KEY_RIGHTMETA: u16 = 126;
pub const KEY_RIGHTMETA_STR: &str = "KEY_RIGHTMETA";

/// Same as evdev::EventType::KEY_COMPOSE. Mapped to [`KeyCode::KeyCompose`]
pub const KEY_COMPOSE: u16 = 127;
pub const KEY_COMPOSE_STR: &str = "KEY_COMPOSE";

/// Same as evdev::EventType::KEY_STOP. Mapped to [`KeyCode::KeyStop`]
pub const KEY_STOP: u16 = 128;
pub const KEY_STOP_STR: &str = "KEY_STOP";

/// Same as evdev::EventType::KEY_AGAIN. Mapped to [`KeyCode::KeyAgain`]
pub const KEY_AGAIN: u16 = 129;
pub const KEY_AGAIN_STR: &str = "KEY_AGAIN";

/// Same as evdev::EventType::KEY_PROPS. Mapped to [`KeyCode::KeyProps`]
pub const KEY_PROPS: u16 = 130;
pub const KEY_PROPS_STR: &str = "KEY_PROPS";

/// Same as evdev::EventType::KEY_UNDO. Mapped to [`KeyCode::KeyUndo`]
pub const KEY_UNDO: u16 = 131;
pub const KEY_UNDO_STR: &str = "KEY_UNDO";

/// Same as evdev::EventType::KEY_FRONT. Mapped to [`KeyCode::KeyFront`]
pub const KEY_FRONT: u16 = 132;
pub const KEY_FRONT_STR: &str = "KEY_FRONT";

/// Same as evdev::EventType::KEY_COPY. Mapped to [`KeyCode::KeyCopy`]
pub const KEY_COPY: u16 = 133;
pub const KEY_COPY_STR: &str = "KEY_COPY";

/// Same as evdev::EventType::KEY_OPEN. Mapped to [`KeyCode::KeyOpen`]
pub const KEY_OPEN: u16 = 134;
pub const KEY_OPEN_STR: &str = "KEY_OPEN";

/// Same as evdev::EventType::KEY_PASTE. Mapped to [`KeyCode::KeyPaste`]
pub const KEY_PASTE: u16 = 135;
pub const KEY_PASTE_STR: &str = "KEY_PASTE";

/// Same as evdev::EventType::KEY_FIND. Mapped to [`KeyCode::KeyFind`]
pub const KEY_FIND: u16 = 136;
pub const KEY_FIND_STR: &str = "KEY_FIND";

/// Same as evdev::EventType::KEY_CUT. Mapped to [`KeyCode::KeyCut`]
pub const KEY_CUT: u16 = 137;
pub const KEY_CUT_STR: &str = "KEY_CUT";

/// Same as evdev::EventType::KEY_HELP. Mapped to [`KeyCode::KeyHelp`]
pub const KEY_HELP: u16 = 138;
pub const KEY_HELP_STR: &str = "KEY_HELP";

/// Same as evdev::EventType::KEY_MENU. Mapped to [`KeyCode::KeyMenu`]
pub const KEY_MENU: u16 = 139;
pub const KEY_MENU_STR: &str = "KEY_MENU";

/// Same as evdev::EventType::KEY_CALC. Mapped to [`KeyCode::KeyCalc`]
pub const KEY_CALC: u16 = 140;
pub const KEY_CALC_STR: &str = "KEY_CALC";

/// Same as evdev::EventType::KEY_SETUP. Mapped to [`KeyCode::KeySetup`]
pub const KEY_SETUP: u16 = 141;
pub const KEY_SETUP_STR: &str = "KEY_SETUP";

/// Same as evdev::EventType::KEY_SLEEP. Mapped to [`KeyCode::KeySleep`]
pub const KEY_SLEEP: u16 = 142;
pub const KEY_SLEEP_STR: &str = "KEY_SLEEP";

/// Same as evdev::EventType::KEY_WAKEUP. Mapped to [`KeyCode::KeyWakeUp`]
pub const KEY_WAKEUP: u16 = 143;
pub const KEY_WAKEUP_STR: &str = "KEY_WAKEUP";

/// Same as evdev::EventType::KEY_FILE. Mapped to [`KeyCode::KeyFile`]
pub const KEY_FILE: u16 = 144;
pub const KEY_FILE_STR: &str = "KEY_FILE";

/// Same as evdev::EventType::KEY_SENDFILE. Mapped to [`KeyCode::KeySendFile`]
pub const KEY_SENDFILE: u16 = 145;
pub const KEY_SENDFILE_STR: &str = "KEY_SENDFILE";

/// Same as evdev::EventType::KEY_DELETEFILE. Mapped to [`KeyCode::KeyDeleteFile`]
pub const KEY_DELETEFILE: u16 = 146;
pub const KEY_DELETEFILE_STR: &str = "KEY_DELETEFILE";

/// Same as evdev::EventType::KEY_XFER. Mapped to [`KeyCode::KeyXfer`]
pub const KEY_XFER: u16 = 147;
pub const KEY_XFER_STR: &str = "KEY_XFER";

/// Same as evdev::EventType::KEY_PROG1. Mapped to [`KeyCode::KeyProg1`]
pub const KEY_PROG1: u16 = 148;
pub const KEY_PROG1_STR: &str = "KEY_PROG1";

/// Same as evdev::EventType::KEY_PROG2. Mapped to [`KeyCode::KeyProg2`]
pub const KEY_PROG2: u16 = 149;
pub const KEY_PROG2_STR: &str = "KEY_PROG2";

/// Same as evdev::EventType::KEY_WWW. Mapped to [`KeyCode::KeyWww`]
pub const KEY_WWW: u16 = 150;
pub const KEY_WWW_STR: &str = "KEY_WWW";

/// Same as evdev::EventType::KEY_MSDOS. Mapped to [`KeyCode::KeyMSDos`]
pub const KEY_MSDOS: u16 = 151;
pub const KEY_MSDOS_STR: &str = "KEY_MSDOS";

/// Same as evdev::EventType::KEY_COFFEE (also the same as evdev KEY_SCREENLOCK). Mapped to [`KeyCode::KeyCoffee`]
pub const KEY_COFFEE: u16 = 152;
pub const KEY_COFFEE_STR: &str = "KEY_COFFEE";

/// Same as evdev::EventType::KEY_DIRECTION (also the same as evdev KEY_ROTATE_DISPLAY). Mapped to [`KeyCode::KeyDirection`]
pub const KEY_DIRECTION: u16 = 153;
pub const KEY_DIRECTION_STR: &str = "KEY_DIRECTION";

/// Same as evdev::EventType::KEY_CYCLEWINDOWS. Mapped to [`KeyCode::KeyCycleWindows`]
pub const KEY_CYCLEWINDOWS: u16 = 154;
pub const KEY_CYCLEWINDOWS_STR: &str = "KEY_CYCLEWINDOWS";

/// Same as evdev::EventType::KEY_MAIL. Mapped to [`KeyCode::KeyMail`]
pub const KEY_MAIL: u16 = 155;
pub const KEY_MAIL_STR: &str = "KEY_MAIL";

/// Same as evdev::EventType::KEY_BOOKMARKS. Mapped to [`KeyCode::KeyBookmarks`]
pub const KEY_BOOKMARKS: u16 = 156;
pub const KEY_BOOKMARKS_STR: &str = "KEY_BOOKMARKS";

/// Same as evdev::EventType::KEY_COMPUTER. Mapped to [`KeyCode::KeyComputer`]
pub const KEY_COMPUTER: u16 = 157;
pub const KEY_COMPUTER_STR: &str = "KEY_COMPUTER";

/// Same as evdev::EventType::KEY_BACK. Mapped to [`KeyCode::KeyBack`]
pub const KEY_BACK: u16 = 158;
pub const KEY_BACK_STR: &str = "KEY_BACK";

/// Same as evdev::EventType::KEY_FORWARD. Mapped to [`KeyCode::KeyForward`]
pub const KEY_FORWARD: u16 = 159;
pub const KEY_FORWARD_STR: &str = "KEY_FORWARD";

/// Same as evdev::EventType::KEY_CLOSECD. Mapped to [`KeyCode::KeyCloseCD`]
pub const KEY_CLOSECD: u16 = 160;
pub const KEY_CLOSECD_STR: &str = "KEY_CLOSECD";

/// Same as evdev::EventType::KEY_EJECTCD. Mapped to [`KeyCode::KeyEjectCD`]
pub const KEY_EJECTCD: u16 = 161;
pub const KEY_EJECTCD_STR: &str = "KEY_EJECTCD";

/// Same as evdev::EventType::KEY_EJECTCLOSECD. Mapped to [`KeyCode::KeyEjectCloseCD`]
pub const KEY_EJECTCLOSECD: u16 = 162;
pub const KEY_EJECTCLOSECD_STR: &str = "KEY_EJECTCLOSECD";

/// Same as evdev::EventType::KEY_NEXTSONG. Mapped to [`KeyCode::KeyNextSong`]
pub const KEY_NEXTSONG: u16 = 163;
pub const KEY_NEXTSONG_STR: &str = "KEY_NEXTSONG";

/// Same as evdev::EventType::KEY_PLAYPAUSE. Mapped to [`KeyCode::KeyPlayPause`]
pub const KEY_PLAYPAUSE: u16 = 164;
pub const KEY_PLAYPAUSE_STR: &str = "KEY_PLAYPAUSE";

/// Same as evdev::EventType::KEY_PREVIOUSSONG. Mapped to [`KeyCode::KeyPreviousSong`]
pub const KEY_PREVIOUSSONG: u16 = 165;
pub const KEY_PREVIOUSSONG_STR: &str = "KEY_PREVIOUSSONG";

/// Same as evdev::EventType::KEY_STOPCD. Mapped to [`KeyCode::KeyStopCD`]
pub const KEY_STOPCD: u16 = 166;
pub const KEY_STOPCD_STR: &str = "KEY_STOPCD";

/// Same as evdev::EventType::KEY_RECORD. Mapped to [`KeyCode::KeyRecord`]
pub const KEY_RECORD: u16 = 167;
pub const KEY_RECORD_STR: &str = "KEY_RECORD";

/// Same as evdev::EventType::KEY_REWIND. Mapped to [`KeyCode::KeyRewind`]
pub const KEY_REWIND: u16 = 168;
pub const KEY_REWIND_STR: &str = "KEY_REWIND";

/// Same as evdev::EventType::KEY_PHONE. Mapped to [`KeyCode::KeyPhone`]
pub const KEY_PHONE: u16 = 169;
pub const KEY_PHONE_STR: &str = "KEY_PHONE";

/// Same as evdev::EventType::KEY_ISO. Mapped to [`KeyCode::KeyIso`]
pub const KEY_ISO: u16 = 170;
pub const KEY_ISO_STR: &str = "KEY_ISO";

/// Same as evdev::EventType::KEY_CONFIG. Mapped to [`KeyCode::KeyConfig`]
pub const KEY_CONFIG: u16 = 171;
pub const KEY_CONFIG_STR: &str = "KEY_CONFIG";

/// Same as evdev::EventType::KEY_HOMEPAGE. Mapped to [`KeyCode::KeyHomePage`]
pub const KEY_HOMEPAGE: u16 = 172;
pub const KEY_HOMEPAGE_STR: &str = "KEY_HOMEPAGE";

/// Same as evdev::EventType::KEY_REFRESH. Mapped to [`KeyCode::KeyRefresh`]
pub const KEY_REFRESH: u16 = 173;
pub const KEY_REFRESH_STR: &str = "KEY_REFRESH";

/// Same as evdev::EventType::KEY_EXIT. Mapped to [`KeyCode::KeyExit`]
pub const KEY_EXIT: u16 = 174;
pub const KEY_EXIT_STR: &str = "KEY_EXIT";

/// Same as evdev::EventType::KEY_MOVE. Mapped to [`KeyCode::KeyMove`]
pub const KEY_MOVE: u16 = 175;
pub const KEY_MOVE_STR: &str = "KEY_MOVE";

/// Same as evdev::EventType::KEY_EDIT. Mapped to [`KeyCode::KeyEdit`]
pub const KEY_EDIT: u16 = 176;
pub const KEY_EDIT_STR: &str = "KEY_EDIT";

/// Same as evdev::EventType::KEY_SCROLLUP. Mapped to [`KeyCode::KeyScrollUp`]
pub const KEY_SCROLLUP: u16 = 177;
pub const KEY_SCROLLUP_STR: &str = "KEY_SCROLLUP";

/// Same as evdev::EventType::KEY_SCROLLDOWN. Mapped to [`KeyCode::KeyScrollDown`]
pub const KEY_SCROLLDOWN: u16 = 178;
pub const KEY_SCROLLDOWN_STR: &str = "KEY_SCROLLDOWN";

/// Same as evdev::EventType::KEY_KPLEFTPAREN. Mapped to [`KeyCode::KeyKPLeftParen`]
pub const KEY_KPLEFTPAREN: u16 = 179;
pub const KEY_KPLEFTPAREN_STR: &str = "KEY_KPLEFTPAREN";

/// Same as evdev::EventType::KEY_KPRIGHTPAREN. Mapped to [`KeyCode::KeyKPRightParen`]
pub const KEY_KPRIGHTPAREN: u16 = 180;
pub const KEY_KPRIGHTPAREN_STR: &str = "KEY_KPRIGHTPAREN";

/// Same as evdev::EventType::KEY_NEW. Mapped to [`KeyCode::KeyNew`]
pub const KEY_NEW: u16 = 181;
pub const KEY_NEW_STR: &str = "KEY_NEW";

/// Same as evdev::EventType::KEY_REDO. Mapped to [`KeyCode::KeyRedo`]
pub const KEY_REDO: u16 = 182;
pub const KEY_REDO_STR: &str = "KEY_REDO";

/// Same as evdev::EventType::KEY_F13. Mapped to [`KeyCode::KeyF13`]
pub const KEY_F13: u16 = 183;
pub const KEY_F13_STR: &str = "KEY_F13";

/// Same as evdev::EventType::KEY_F14. Mapped to [`KeyCode::KeyF14`]
pub const KEY_F14: u16 = 184;
pub const KEY_F14_STR: &str = "KEY_F14";

/// Same as evdev::EventType::KEY_F15. Mapped to [`KeyCode::KeyF15`]
pub const KEY_F15: u16 = 185;
pub const KEY_F15_STR: &str = "KEY_F15";

/// Same as evdev::EventType::KEY_F16. Mapped to [`KeyCode::KeyF16`]
pub const KEY_F16: u16 = 186;
pub const KEY_F16_STR: &str = "KEY_F16";

/// Same as evdev::EventType::KEY_F17. Mapped to [`KeyCode::KeyF17`]
pub const KEY_F17: u16 = 187;
pub const KEY_F17_STR: &str = "KEY_F17";

/// Same as evdev::EventType::KEY_F18. Mapped to [`KeyCode::KeyF18`]
pub const KEY_F18: u16 = 188;
pub const KEY_F18_STR: &str = "KEY_F18";

/// Same as evdev::EventType::KEY_F19. Mapped to [`KeyCode::KeyF19`]
pub const KEY_F19: u16 = 189;
pub const KEY_F19_STR: &str = "KEY_F19";

/// Same as evdev::EventType::KEY_F20. Mapped to [`KeyCode::KeyF20`]
pub const KEY_F20: u16 = 190;
pub const KEY_F20_STR: &str = "KEY_F20";

/// Same as evdev::EventType::KEY_F21. Mapped to [`KeyCode::KeyF21`]
pub const KEY_F21: u16 = 191;
pub const KEY_F21_STR: &str = "KEY_F21";

/// Same as evdev::EventType::KEY_F22. Mapped to [`KeyCode::KeyF22`]
pub const KEY_F22: u16 = 192;
pub const KEY_F22_STR: &str = "KEY_F22";

/// Same as evdev::EventType::KEY_F23. Mapped to [`KeyCode::KeyF23`]
pub const KEY_F23: u16 = 193;
pub const KEY_F23_STR: &str = "KEY_F23";

/// Same as evdev::EventType::KEY_F24. Mapped to [`KeyCode::KeyF24`]
pub const KEY_F24: u16 = 194;
pub const KEY_F24_STR: &str = "KEY_F24";

// No key in evdev mapped between [195, 199]

/// Same as evdev::EventType::KEY_PLAYCD. Mapped to [`KeyCode::KeyPlayCD`]
pub const KEY_PLAYCD: u16 = 200;
pub const KEY_PLAYCD_STR: &str = "KEY_PLAYCD";

/// Same as evdev::EventType::KEY_PAUSECD. Mapped to [`KeyCode::KeyPauseCD`]
pub const KEY_PAUSECD: u16 = 201;
pub const KEY_PAUSECD_STR: &str = "KEY_PAUSECD";

/// Same as evdev::EventType::KEY_PROG3. Mapped to [`KeyCode::KeyProg3`]
pub const KEY_PROG3: u16 = 202;
pub const KEY_PROG3_STR: &str = "KEY_PROG3";

/// Same as evdev::EventType::KEY_PROG4. Mapped to [`KeyCode::KeyProg4`]
pub const KEY_PROG4: u16 = 203;
pub const KEY_PROG4_STR: &str = "KEY_PROG4";

/// Same as evdev KEY_ALL_APPLICATIONS (also the same as evdev::EventType::KEY_DASHBOARD). Mapped to [`KeyCode::KeyAllApplications`]
pub const KEY_ALL_APPLICATIONS: u16 = 204;
pub const KEY_ALL_APPLICATIONS_STR: &str = "KEY_ALL_APPLICATIONS";

/// Same as evdev::EventType::KEY_SUSPEND. Mapped to [`KeyCode::KeySuspend`]
pub const KEY_SUSPEND: u16 = 205;
pub const KEY_SUSPEND_STR: &str = "KEY_SUSPEND";

/// Same as evdev::EventType::KEY_CLOSE. Mapped to [`KeyCode::KeyClose`]
pub const KEY_CLOSE: u16 = 206;
pub const KEY_CLOSE_STR: &str = "KEY_CLOSE";

/// Same as evdev::EventType::KEY_PLAY. Mapped to [`KeyCode::KeyPlay`]
pub const KEY_PLAY: u16 = 207;
pub const KEY_PLAY_STR: &str = "KEY_PLAY";

/// Same as evdev::EventType::KEY_FASTFORWARD. Mapped to [`KeyCode::KeyFastForward`]
pub const KEY_FASTFORWARD: u16 = 208;
pub const KEY_FASTFORWARD_STR: &str = "KEY_FASTFORWARD";

/// Same as evdev::EventType::KEY_BASSBOOST. Mapped to [`KeyCode::KeyBassBoost`]
pub const KEY_BASSBOOST: u16 = 209;
pub const KEY_BASSBOOST_STR: &str = "KEY_BASSBOOST";

/// Same as evdev::EventType::KEY_PRINT. Mapped to [`KeyCode::KeyPrint`]
pub const KEY_PRINT: u16 = 210;
pub const KEY_PRINT_STR: &str = "KEY_PRINT";

/// Same as evdev::EventType::KEY_HP. Mapped to [`KeyCode::KeyHP`]
pub const KEY_HP: u16 = 211;
pub const KEY_HP_STR: &str = "KEY_HP";

/// Same as evdev::EventType::KEY_CAMERA. Mapped to [`KeyCode::KeyCamera`]
pub const KEY_CAMERA: u16 = 212;
pub const KEY_CAMERA_STR: &str = "KEY_CAMERA";

/// Same as evdev::EventType::KEY_SOUND. Mapped to [`KeyCode::KeySound`]
pub const KEY_SOUND: u16 = 213;
pub const KEY_SOUND_STR: &str = "KEY_SOUND";

/// Same as evdev::EventType::KEY_QUESTION. Mapped to [`KeyCode::KeyQuestion`]
pub const KEY_QUESTION: u16 = 214;
pub const KEY_QUESTION_STR: &str = "KEY_QUESTION";

/// Same as evdev::EventType::KEY_EMAIL. Mapped to [`KeyCode::KeyEmail`]
pub const KEY_EMAIL: u16 = 215;
pub const KEY_EMAIL_STR: &str = "KEY_EMAIL";

/// Same as evdev::EventType::KEY_CHAT. Mapped to [`KeyCode::KeyChat`]
pub const KEY_CHAT: u16 = 216;
pub const KEY_CHAT_STR: &str = "KEY_CHAT";

/// Same as evdev::EventType::KEY_SEARCH. Mapped to [`KeyCode::KeySearch`]
pub const KEY_SEARCH: u16 = 217;
pub const KEY_SEARCH_STR: &str = "KEY_SEARCH";

/// Same as evdev::EventType::KEY_CONNECT. Mapped to [`KeyCode::KeyConnect`]
pub const KEY_CONNECT: u16 = 218;
pub const KEY_CONNECT_STR: &str = "KEY_CONNECT";

/// Same as evdev::EventType::KEY_FINANCE. Mapped to [`KeyCode::KeyFinance`]
pub const KEY_FINANCE: u16 = 219;
pub const KEY_FINANCE_STR: &str = "KEY_FINANCE";

/// Same as evdev::EventType::KEY_SPORT. Mapped to [`KeyCode::KeySport`]
pub const KEY_SPORT: u16 = 220;
pub const KEY_SPORT_STR: &str = "KEY_SPORT";

/// Same as evdev::EventType::KEY_SHOP. Mapped to [`KeyCode::KeyShop`]
pub const KEY_SHOP: u16 = 221;
pub const KEY_SHOP_STR: &str = "KEY_SHOP";

/// Same as evdev::EventType::KEY_ALTERASE. Mapped to [`KeyCode::KeyAlterase`]
pub const KEY_ALTERASE: u16 = 222;
pub const KEY_ALTERASE_STR: &str = "KEY_ALTERASE";

/// Same as evdev::EventType::KEY_CANCEL. Mapped to [`KeyCode::KeyCancel`]
pub const KEY_CANCEL: u16 = 223;
pub const KEY_CANCEL_STR: &str = "KEY_CANCEL";

/// Same as evdev::EventType::KEY_BRIGHTNESSDOWN. Mapped to [`KeyCode::KeyBrightnessDown`]
pub const KEY_BRIGHTNESSDOWN: u16 = 224;
pub const KEY_BRIGHTNESSDOWN_STR: &str = "KEY_BRIGHTNESSDOWN";

/// Same as evdev::EventType::KEY_BRIGHTNESSUP. Mapped to [`KeyCode::KeyBrightnessUp`]
pub const KEY_BRIGHTNESSUP: u16 = 225;
pub const KEY_BRIGHTNESSUP_STR: &str = "KEY_BRIGHTNESSUP";

/// Same as evdev::EventType::KEY_MEDIA. Mapped to [`KeyCode::KeyMedia`]
pub const KEY_MEDIA: u16 = 226;
pub const KEY_MEDIA_STR: &str = "KEY_MEDIA";

/// Same as evdev::EventType::KEY_SWITCHVIDEOMODE. Mapped to [`KeyCode::KeySwitchVideoMode`]
pub const KEY_SWITCHVIDEOMODE: u16 = 227;
pub const KEY_SWITCHVIDEOMODE_STR: &str = "KEY_SWITCHVIDEOMODE";

/// Same as evdev::EventType::KEY_KBDILLUMTOGGLE. Mapped to [`KeyCode::KeyKBDillumToggle`]
pub const KEY_KBDILLUMTOGGLE: u16 = 228;
pub const KEY_KBDILLUMTOGGLE_STR: &str = "KEY_KBDILLUMTOGGLE";

/// Same as evdev::EventType::KEY_KBDILLUMDOWN. Mapped to [`KeyCode::KeyKBDillumDown`]
pub const KEY_KBDILLUMDOWN: u16 = 229;
pub const KEY_KBDILLUMDOWN_STR: &str = "KEY_KBDILLUMDOWN";

/// Same as evdev::EventType::KEY_KBDILLUMUP. Mapped to [`KeyCode::KeyKBDillumUp`]
pub const KEY_KBDILLUMUP: u16 = 230;
pub const KEY_KBDILLUMUP_STR: &str = "KEY_KBDILLUMUP";

/// Same as evdev::EventType::KEY_SEND. Mapped to [`KeyCode::KeySend`]
pub const KEY_SEND: u16 = 231;
pub const KEY_SEND_STR: &str = "KEY_SEND";

/// Same as evdev::EventType::KEY_REPLY. Mapped to [`KeyCode::KeyReply`]
pub const KEY_REPLY: u16 = 232;
pub const KEY_REPLY_STR: &str = "KEY_REPLY";

/// Same as evdev::EventType::KEY_FORWARDMAIL. Mapped to [`KeyCode::KeyForwardMail`]
pub const KEY_FORWARDMAIL: u16 = 233;
pub const KEY_FORWARDMAIL_STR: &str = "KEY_FORWARDMAIL";

/// Same as evdev::EventType::KEY_SAVE. Mapped to [`KeyCode::KeySave`]
pub const KEY_SAVE: u16 = 234;
pub const KEY_SAVE_STR: &str = "KEY_SAVE";

/// Same as evdev::EventType::KEY_DOCUMENTS. Mapped to [`KeyCode::KeyDocuments`]
pub const KEY_DOCUMENTS: u16 = 235;
pub const KEY_DOCUMENTS_STR: &str = "KEY_DOCUMENTS";

/// Same as evdev::EventType::KEY_BATTERY. Mapped to [`KeyCode::KeyBattery`]
pub const KEY_BATTERY: u16 = 236;
pub const KEY_BATTERY_STR: &str = "KEY_BATTERY";

/// Same as evdev::EventType::KEY_BLUETOOTH. Mapped to [`KeyCode::KeyBluetooth`]
pub const KEY_BLUETOOTH: u16 = 237;
pub const KEY_BLUETOOTH_STR: &str = "KEY_BLUETOOTH";

/// Same as evdev::EventType::KEY_WLAN. Mapped to [`KeyCode::KeyWLAN`]
pub const KEY_WLAN: u16 = 238;
pub const KEY_WLAN_STR: &str = "KEY_WLAN";

/// Same as evdev::EventType::KEY_UWB. Mapped to [`KeyCode::KeyUWB`]
pub const KEY_UWB: u16 = 239;
pub const KEY_UWB_STR: &str = "KEY_UWB";

/// Same as evdev::EventType::KEY_UNKNOWN. Mapped to [`KeyCode::KeyUnknown`]
pub const KEY_UNKNOWN: u16 = 240;
pub const KEY_UNKNOWN_STR: &str = "KEY_UNKNOWN";

/// Same as evdev::EventType::KEY_VIDEO_NEXT. Mapped to [`KeyCode::KeyVideoNext`]
pub const KEY_VIDEO_NEXT: u16 = 241;
pub const KEY_VIDEO_NEXT_STR: &str = "KEY_VIDEO_NEXT";

/// Same as evdev::EventType::KEY_VIDEO_PREV. Mapped to [`KeyCode::KeyVideoPrev`]
pub const KEY_VIDEO_PREV: u16 = 242;
pub const KEY_VIDEO_PREV_STR: &str = "KEY_VIDEO_PREV";

/// Same as evdev::EventType::KEY_BRIGHTNESS_CYCLE. Mapped to [`KeyCode::KeyBrightnessCycle`]
pub const KEY_BRIGHTNESS_CYCLE: u16 = 243;
pub const KEY_BRIGHTNESS_CYCLE_STR: &str = "KEY_BRIGHTNESS_CYCLE";

/// Same as evdev::EventType::KEY_BRIGHTNESS_AUTO (also the same as evdev KEY_BRIGHTNESS_ZERO). Mapped to [`KeyCode::KeyBrightnessAuto`]
pub const KEY_BRIGHTNESS_AUTO: u16 = 244;
pub const KEY_BRIGHTNESS_AUTO_STR: &str = "KEY_BRIGHTNESS_AUTO";

/// Same as evdev::EventType::KEY_DISPLAY_OFF. Mapped to [`KeyCode::KeyDisplayOff`]
pub const KEY_DISPLAY_OFF: u16 = 245;
pub const KEY_DISPLAY_OFF_STR: &str = "KEY_DISPLAY_OFF";

/// Same as evdev::EventType::KEY_WWAN (also the same as evdev KEY_WIMAX). Mapped to [`KeyCode::KeyWWAN`]
pub const KEY_WWAN: u16 = 246;
pub const KEY_WWAN_STR: &str = "KEY_WWAN";

/// Same as evdev::EventType::KEY_RFKILL. Mapped to [`KeyCode::KeyRFKill`]
pub const KEY_RFKILL: u16 = 247;
pub const KEY_RFKILL_STR: &str = "KEY_RFKILL";

/// Same as evdev::EventType::KEY_MICMUTE. Mapped to [`KeyCode::KeyMicMute`]
pub const KEY_MICMUTE: u16 = 248;
pub const KEY_MICMUTE_STR: &str = "KEY_MICMUTE";



/// Same as evdev::EventType::BTN_LEFT Mapped to [`KeyCode::BtnLeft`]
pub const BTN_LEFT: u16 = 0x110;
pub const BTN_LEFT_STR: &str = "BTN_LEFT";

/// Same as evdev::EventType::BTN_RIGHT Mapped to [`KeyCode::BtnRight`]
pub const BTN_RIGHT: u16 = 0x111;
pub const BTN_RIGHT_STR: &str = "BTN_RIGHT";

/// Same as evdev::EventType::BTN_MIDDLE Mapped to [`KeyCode::BtnMiddle`]
pub const BTN_MIDDLE: u16 = 0x112;
pub const BTN_MIDDLE_STR: &str = "BTN_MIDDLE";

/// Same as evdev::EventType::BTN_TOUCH Mapped to [`KeyCode::BtnTouch`]
pub const BTN_TOUCH: u16 = 0x14a;
pub const BTN_TOUCH_STR: &str = "BTN_TOUCH";


// Evdev has more key codes. However, it is not necessary to enumerate all key codes.
// The only thing very important is that other operating systems (Windows, etc.) key codes are mapped to a linux key code.


/// Contains key codes from evdev used by this library for all platforms.
///
/// Some convenience methods are implemented for KeyCode:
/// - from (for u16, &str and String)
/// - to_string
/// - code_name
#[repr(u16)]
#[derive(Clone, Debug, Hash, PartialEq, PartialOrd, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum KeyCode {
    /// Default variant, when a conversion from u16 fails
    KeyReserved = KEY_RESERVED,
    KeyEsc = KEY_ESC,
    Key1 = KEY_1,
    Key2 = KEY_2,
    Key3 = KEY_3,
    Key4 = KEY_4,
    Key5 = KEY_5,
    Key6 = KEY_6,
    Key7 = KEY_7,
    Key8 = KEY_8,
    Key9 = KEY_9,
    Key0 = KEY_0,
    KeyMinus = KEY_MINUS,
    KeyEqual = KEY_EQUAL,
    KeyBackspace = KEY_BACKSPACE,
    KeyTab = KEY_TAB,
    KeyQ = KEY_Q,
    KeyW = KEY_W,
    KeyE = KEY_E,
    KeyR = KEY_R,
    KeyT = KEY_T,
    KeyY = KEY_Y,
    KeyU = KEY_U,
    KeyI = KEY_I,
    KeyO = KEY_O,
    KeyP = KEY_P,
    KeyLeftBrace = KEY_LEFTBRACE,
    KeyRightBrace = KEY_RIGHTBRACE,
    KeyEnter = KEY_ENTER,
    KeyLeftCtrl = KEY_LEFTCTRL,
    KeyA = KEY_A,
    KeyS = KEY_S,
    KeyD = KEY_D,
    KeyF = KEY_F,
    KeyG = KEY_G,
    KeyH = KEY_H,
    KeyJ = KEY_J,
    KeyK = KEY_K,
    KeyL = KEY_L,
    KeySemicolon = KEY_SEMICOLON,
    KeyApostrophe = KEY_APOSTROPHE,
    KeyGrave = KEY_GRAVE,
    KeyLeftShift = KEY_LEFTSHIFT,
    KeyBackslash = KEY_BACKSLASH,
    KeyZ = KEY_Z,
    KeyX = KEY_X,
    KeyC = KEY_C,
    KeyV = KEY_V,
    KeyB = KEY_B,
    KeyN = KEY_N,
    KeyM = KEY_M,
    KeyComma = KEY_COMMA,
    KeyDot = KEY_DOT,
    KeySlash = KEY_SLASH,
    KeyRightShift = KEY_RIGHTSHIFT,
    KeyKPAsterisk = KEY_KPASTERISK,
    KeyLeftAlt = KEY_LEFTALT,
    KeySpace = KEY_SPACE,
    KeyCapsLock = KEY_CAPSLOCK,
    KeyF1 = KEY_F1,
    KeyF2 = KEY_F2,
    KeyF3 = KEY_F3,
    KeyF4 = KEY_F4,
    KeyF5 = KEY_F5,
    KeyF6 = KEY_F6,
    KeyF7 = KEY_F7,
    KeyF8 = KEY_F8,
    KeyF9 = KEY_F9,
    KeyF10 = KEY_F10,
    KeyNumLock = KEY_NUMLOCK,
    KeyScrollLock = KEY_SCROLLLOCK,
    KeyKP7 = KEY_KP7,
    KeyKP8 = KEY_KP8,
    KeyKP9 = KEY_KP9,
    KeyKPMinus = KEY_KPMINUS,
    KeyKP4 = KEY_KP4,
    KeyKP5 = KEY_KP5,
    KeyKP6 = KEY_KP6,
    KeyKPPlus = KEY_KPPLUS,
    KeyKP1 = KEY_KP1,
    KeyKP2 = KEY_KP2,
    KeyKP3 = KEY_KP3,
    KeyKP0 = KEY_KP0,
    KeyKPDot = KEY_KPDOT,
    // No key in evdev mapped to 84
    KeyZenkakuHankaku = KEY_ZENKAKUHANKAKU,
    Key102ND = KEY_102ND,
    KeyF11 = KEY_F11,
    KeyF12 = KEY_F12,
    KeyRo = KEY_RO,
    KeyKatakana = KEY_KATAKANA,
    KeyHiragana = KEY_HIRAGANA,
    KeyHenkan = KEY_HENKAN,
    KeyKatakanaHiragana = KEY_KATAKANAHIRAGANA,
    KeyMuhenkan = KEY_MUHENKAN,
    KeyKPJPComma = KEY_KPJPCOMMA,
    KeyKPEnter = KEY_KPENTER,
    KeyRightCtrl = KEY_RIGHTCTRL,
    KeyKPSlash = KEY_KPSLASH,
    KeySysRQ = KEY_SYSRQ,
    KeyRightAlt = KEY_RIGHTALT,
    KeyLineFeed = KEY_LINEFEED,
    KeyHome = KEY_HOME,
    KeyUp = KEY_UP,
    KeyPageUp = KEY_PAGEUP,
    KeyLeft = KEY_LEFT,
    KeyRight = KEY_RIGHT,
    KeyEnd = KEY_END,
    KeyDown = KEY_DOWN,
    KeyPageDown = KEY_PAGEDOWN,
    KeyInsert = KEY_INSERT,
    KeyDelete = KEY_DELETE,
    KeyMacro = KEY_MACRO,
    KeyMute = KEY_MUTE,
    KeyVolumeDown = KEY_VOLUMEDOWN,
    KeyVolumeUp = KEY_VOLUMEUP,
    KeyPower = KEY_POWER,
    KeyKPEqual = KEY_KPEQUAL,
    KeyKPPlusMinus = KEY_KPPLUSMINUS,
    KeyPause = KEY_PAUSE,
    KeyScale = KEY_SCALE,
    KeyKPComma = KEY_KPCOMMA,
    KeyHangeul = KEY_HANGEUL,
    KeyHanja = KEY_HANJA,
    KeyYen = KEY_YEN,
    KeyLeftMeta = KEY_LEFTMETA,
    KeyRightMeta = KEY_RIGHTMETA,
    KeyCompose = KEY_COMPOSE,
    KeyStop = KEY_STOP,
    KeyAgain = KEY_AGAIN,
    KeyProps = KEY_PROPS,
    KeyUndo = KEY_UNDO,
    KeyFront = KEY_FRONT,
    KeyCopy = KEY_COPY,
    KeyOpen = KEY_OPEN,
    KeyPaste = KEY_PASTE,
    KeyFind = KEY_FIND,
    KeyCut = KEY_CUT,
    KeyHelp = KEY_HELP,
    KeyMenu = KEY_MENU,
    KeyCalc = KEY_CALC,
    KeySetup = KEY_SETUP,
    KeySleep = KEY_SLEEP,
    KeyWakeUp = KEY_WAKEUP,
    KeyFile = KEY_FILE,
    KeySendFile = KEY_SENDFILE,
    KeyDeleteFile = KEY_DELETEFILE,
    KeyXfer = KEY_XFER,
    KeyProg1 = KEY_PROG1,
    KeyProg2 = KEY_PROG2,
    KeyWww = KEY_WWW,
    KeyMSDos = KEY_MSDOS,
    KeyCoffee = KEY_COFFEE,
    KeyDirection = KEY_DIRECTION,
    KeyCycleWindows = KEY_CYCLEWINDOWS,
    KeyMail = KEY_MAIL,
    KeyBookmarks = KEY_BOOKMARKS,
    KeyComputer = KEY_COMPUTER,
    KeyBack = KEY_BACK,
    KeyForward = KEY_FORWARD,
    KeyCloseCD = KEY_CLOSECD,
    KeyEjectCD = KEY_EJECTCD,
    KeyEjectCloseCD = KEY_EJECTCLOSECD,
    KeyNextSong = KEY_NEXTSONG,
    KeyPlayPause = KEY_PLAYPAUSE,
    KeyPreviousSong = KEY_PREVIOUSSONG,
    KeyStopCD = KEY_STOPCD,
    KeyRecord = KEY_RECORD,
    KeyRewind = KEY_REWIND,
    KeyPhone = KEY_PHONE,
    KeyIso = KEY_ISO,
    KeyConfig = KEY_CONFIG,
    KeyHomePage = KEY_HOMEPAGE,
    KeyRefresh = KEY_REFRESH,
    KeyExit = KEY_EXIT,
    KeyMove = KEY_MOVE,
    KeyEdit = KEY_EDIT,
    KeyScrollUp = KEY_SCROLLUP,
    KeyScrollDown = KEY_SCROLLDOWN,
    KeyKPLeftParen = KEY_KPLEFTPAREN,
    KeyKPRightParen = KEY_KPRIGHTPAREN,
    KeyNew = KEY_NEW,
    KeyRedo = KEY_REDO,
    KeyF13 = KEY_F13,
    KeyF14 = KEY_F14,
    KeyF15 = KEY_F15,
    KeyF16 = KEY_F16,
    KeyF17 = KEY_F17,
    KeyF18 = KEY_F18,
    KeyF19 = KEY_F19,
    KeyF20 = KEY_F20,
    KeyF21 = KEY_F21,
    KeyF22 = KEY_F22,
    KeyF23 = KEY_F23,
    KeyF24 = KEY_F24,
    // No key in evdev mapped between [195, 199]
    KeyPlayCD = KEY_PLAYCD,
    KeyPauseCD = KEY_PAUSECD,
    KeyProg3 = KEY_PROG3,
    KeyProg4 = KEY_PROG4,
    KeyAllApplications = KEY_ALL_APPLICATIONS,
    KeySuspend = KEY_SUSPEND,
    KeyClose = KEY_CLOSE,
    KeyPlay = KEY_PLAY,
    KeyFastForward = KEY_FASTFORWARD,
    KeyBassBoost = KEY_BASSBOOST,
    KeyPrint = KEY_PRINT,
    KeyHP = KEY_HP,
    KeyCamera = KEY_CAMERA,
    KeySound = KEY_SOUND,
    KeyQuestion = KEY_QUESTION,
    KeyEmail = KEY_EMAIL,
    KeyChat = KEY_CHAT,
    KeySearch = KEY_SEARCH,
    KeyConnect = KEY_CONNECT,
    KeyFinance = KEY_FINANCE,
    KeySport = KEY_SPORT,
    KeyShop = KEY_SHOP,
    KeyAlterase = KEY_ALTERASE,
    KeyCancel = KEY_CANCEL,
    KeyBrightnessDown = KEY_BRIGHTNESSDOWN,
    KeyBrightnessUp = KEY_BRIGHTNESSUP,
    KeyMedia = KEY_MEDIA,
    KeySwitchVideoMode = KEY_SWITCHVIDEOMODE,
    KeyKBDillumToggle = KEY_KBDILLUMTOGGLE,
    KeyKBDillumDown = KEY_KBDILLUMDOWN,
    KeyKBDillumUp = KEY_KBDILLUMUP,
    KeySend = KEY_SEND,
    KeyReply = KEY_REPLY,
    KeyForwardMail = KEY_FORWARDMAIL,
    KeySave = KEY_SAVE,
    KeyDocuments = KEY_DOCUMENTS,
    KeyBattery = KEY_BATTERY,
    KeyBluetooth = KEY_BLUETOOTH,
    KeyWLAN = KEY_WLAN,
    KeyUWB = KEY_UWB,
    KeyUnknown = KEY_UNKNOWN,
    KeyVideoNext = KEY_VIDEO_NEXT,
    KeyVideoPrev = KEY_VIDEO_PREV,
    KeyBrightnessCycle = KEY_BRIGHTNESS_CYCLE,
    KeyBrightnessAuto = KEY_BRIGHTNESS_AUTO,
    KeyDisplayOff = KEY_DISPLAY_OFF,
    KeyWWAN = KEY_WWAN,
    KeyRFKill = KEY_RFKILL,
    KeyMicMute = KEY_MICMUTE,

    BtnLeft = BTN_LEFT,
    BtnRight = BTN_RIGHT,
    BtnMiddle = BTN_MIDDLE,
    BtnTouch = BTN_TOUCH,
}
impl From<u16> for KeyCode {
    /// Converts an u16 into a KeyCode. If the u16 is unknown, returns KeyReserved
    fn from(code: u16) -> Self {
        match code {
            // KeyReserved is the default variant
            val if val == KeyCode::KeyReserved as u16 => KeyCode::KeyReserved,
            val if val == KeyCode::KeyEsc as u16 => KeyCode::KeyEsc,
            val if val == KeyCode::Key1 as u16 => KeyCode::Key1,
            val if val == KeyCode::Key2 as u16 => KeyCode::Key2,
            val if val == KeyCode::Key3 as u16 => KeyCode::Key3,
            val if val == KeyCode::Key4 as u16 => KeyCode::Key4,
            val if val == KeyCode::Key5 as u16 => KeyCode::Key5,
            val if val == KeyCode::Key6 as u16 => KeyCode::Key6,
            val if val == KeyCode::Key7 as u16 => KeyCode::Key7,
            val if val == KeyCode::Key8 as u16 => KeyCode::Key8,
            val if val == KeyCode::Key9 as u16 => KeyCode::Key9,
            val if val == KeyCode::Key0 as u16 => KeyCode::Key0,
            val if val == KeyCode::KeyMinus as u16 => KeyCode::KeyMinus,
            val if val == KeyCode::KeyEqual as u16 => KeyCode::KeyEqual,
            val if val == KeyCode::KeyBackspace as u16 => KeyCode::KeyBackspace,
            val if val == KeyCode::KeyTab as u16 => KeyCode::KeyTab,
            val if val == KeyCode::KeyQ as u16 => KeyCode::KeyQ,
            val if val == KeyCode::KeyW as u16 => KeyCode::KeyW,
            val if val == KeyCode::KeyE as u16 => KeyCode::KeyE,
            val if val == KeyCode::KeyR as u16 => KeyCode::KeyR,
            val if val == KeyCode::KeyT as u16 => KeyCode::KeyT,
            val if val == KeyCode::KeyY as u16 => KeyCode::KeyY,
            val if val == KeyCode::KeyU as u16 => KeyCode::KeyU,
            val if val == KeyCode::KeyI as u16 => KeyCode::KeyI,
            val if val == KeyCode::KeyO as u16 => KeyCode::KeyO,
            val if val == KeyCode::KeyP as u16 => KeyCode::KeyP,
            val if val == KeyCode::KeyLeftBrace as u16 => KeyCode::KeyLeftBrace,
            val if val == KeyCode::KeyRightBrace as u16 => KeyCode::KeyRightBrace,
            val if val == KeyCode::KeyEnter as u16 => KeyCode::KeyEnter,
            val if val == KeyCode::KeyLeftCtrl as u16 => KeyCode::KeyLeftCtrl,
            val if val == KeyCode::KeyA as u16 => KeyCode::KeyA,
            val if val == KeyCode::KeyS as u16 => KeyCode::KeyS,
            val if val == KeyCode::KeyD as u16 => KeyCode::KeyD,
            val if val == KeyCode::KeyF as u16 => KeyCode::KeyF,
            val if val == KeyCode::KeyG as u16 => KeyCode::KeyG,
            val if val == KeyCode::KeyH as u16 => KeyCode::KeyH,
            val if val == KeyCode::KeyJ as u16 => KeyCode::KeyJ,
            val if val == KeyCode::KeyK as u16 => KeyCode::KeyK,
            val if val == KeyCode::KeyL as u16 => KeyCode::KeyL,
            val if val == KeyCode::KeySemicolon as u16 => KeyCode::KeySemicolon,
            val if val == KeyCode::KeyApostrophe as u16 => KeyCode::KeyApostrophe,
            val if val == KeyCode::KeyGrave as u16 => KeyCode::KeyGrave,
            val if val == KeyCode::KeyLeftShift as u16 => KeyCode::KeyLeftShift,
            val if val == KeyCode::KeyBackslash as u16 => KeyCode::KeyBackslash,
            val if val == KeyCode::KeyZ as u16 => KeyCode::KeyZ,
            val if val == KeyCode::KeyX as u16 => KeyCode::KeyX,
            val if val == KeyCode::KeyC as u16 => KeyCode::KeyC,
            val if val == KeyCode::KeyV as u16 => KeyCode::KeyV,
            val if val == KeyCode::KeyB as u16 => KeyCode::KeyB,
            val if val == KeyCode::KeyN as u16 => KeyCode::KeyN,
            val if val == KeyCode::KeyM as u16 => KeyCode::KeyM,
            val if val == KeyCode::KeyComma as u16 => KeyCode::KeyComma,
            val if val == KeyCode::KeyDot as u16 => KeyCode::KeyDot,
            val if val == KeyCode::KeySlash as u16 => KeyCode::KeySlash,
            val if val == KeyCode::KeyRightShift as u16 => KeyCode::KeyRightShift,
            val if val == KeyCode::KeyKPAsterisk as u16 => KeyCode::KeyKPAsterisk,
            val if val == KeyCode::KeyLeftAlt as u16 => KeyCode::KeyLeftAlt,
            val if val == KeyCode::KeySpace as u16 => KeyCode::KeySpace,
            val if val == KeyCode::KeyCapsLock as u16 => KeyCode::KeyCapsLock,
            val if val == KeyCode::KeyF1 as u16 => KeyCode::KeyF1,
            val if val == KeyCode::KeyF2 as u16 => KeyCode::KeyF2,
            val if val == KeyCode::KeyF3 as u16 => KeyCode::KeyF3,
            val if val == KeyCode::KeyF4 as u16 => KeyCode::KeyF4,
            val if val == KeyCode::KeyF5 as u16 => KeyCode::KeyF5,
            val if val == KeyCode::KeyF6 as u16 => KeyCode::KeyF6,
            val if val == KeyCode::KeyF7 as u16 => KeyCode::KeyF7,
            val if val == KeyCode::KeyF8 as u16 => KeyCode::KeyF8,
            val if val == KeyCode::KeyF9 as u16 => KeyCode::KeyF9,
            val if val == KeyCode::KeyF10 as u16 => KeyCode::KeyF10,
            val if val == KeyCode::KeyNumLock as u16 => KeyCode::KeyNumLock,
            val if val == KeyCode::KeyScrollLock as u16 => KeyCode::KeyScrollLock,
            val if val == KeyCode::KeyKP7 as u16 => KeyCode::KeyKP7,
            val if val == KeyCode::KeyKP8 as u16 => KeyCode::KeyKP8,
            val if val == KeyCode::KeyKP9 as u16 => KeyCode::KeyKP9,
            val if val == KeyCode::KeyKPMinus as u16 => KeyCode::KeyKPMinus,
            val if val == KeyCode::KeyKP4 as u16 => KeyCode::KeyKP4,
            val if val == KeyCode::KeyKP5 as u16 => KeyCode::KeyKP5,
            val if val == KeyCode::KeyKP6 as u16 => KeyCode::KeyKP6,
            val if val == KeyCode::KeyKPPlus as u16 => KeyCode::KeyKPPlus,
            val if val == KeyCode::KeyKP1 as u16 => KeyCode::KeyKP1,
            val if val == KeyCode::KeyKP2 as u16 => KeyCode::KeyKP2,
            val if val == KeyCode::KeyKP3 as u16 => KeyCode::KeyKP3,
            val if val == KeyCode::KeyKP0 as u16 => KeyCode::KeyKP0,
            val if val == KeyCode::KeyKPDot as u16 => KeyCode::KeyKPDot,
            // No key in evdev mapped to 84
            val if val == KeyCode::KeyZenkakuHankaku as u16 => KeyCode::KeyZenkakuHankaku,
            val if val == KeyCode::Key102ND as u16 => KeyCode::Key102ND,
            val if val == KeyCode::KeyF11 as u16 => KeyCode::KeyF11,
            val if val == KeyCode::KeyF12 as u16 => KeyCode::KeyF12,
            val if val == KeyCode::KeyRo as u16 => KeyCode::KeyRo,
            val if val == KeyCode::KeyKatakana as u16 => KeyCode::KeyKatakana,
            val if val == KeyCode::KeyHiragana as u16 => KeyCode::KeyHiragana,
            val if val == KeyCode::KeyHenkan as u16 => KeyCode::KeyHenkan,
            val if val == KeyCode::KeyKatakanaHiragana as u16 => KeyCode::KeyKatakanaHiragana,
            val if val == KeyCode::KeyMuhenkan as u16 => KeyCode::KeyMuhenkan,
            val if val == KeyCode::KeyKPJPComma as u16 => KeyCode::KeyKPJPComma,
            val if val == KeyCode::KeyKPEnter as u16 => KeyCode::KeyKPEnter,
            val if val == KeyCode::KeyRightCtrl as u16 => KeyCode::KeyRightCtrl,
            val if val == KeyCode::KeyKPSlash as u16 => KeyCode::KeyKPSlash,
            val if val == KeyCode::KeySysRQ as u16 => KeyCode::KeySysRQ,
            val if val == KeyCode::KeyRightAlt as u16 => KeyCode::KeyRightAlt,
            val if val == KeyCode::KeyLineFeed as u16 => KeyCode::KeyLineFeed,
            val if val == KeyCode::KeyHome as u16 => KeyCode::KeyHome,
            val if val == KeyCode::KeyUp as u16 => KeyCode::KeyUp,
            val if val == KeyCode::KeyPageUp as u16 => KeyCode::KeyPageUp,
            val if val == KeyCode::KeyLeft as u16 => KeyCode::KeyLeft,
            val if val == KeyCode::KeyRight as u16 => KeyCode::KeyRight,
            val if val == KeyCode::KeyEnd as u16 => KeyCode::KeyEnd,
            val if val == KeyCode::KeyDown as u16 => KeyCode::KeyDown,
            val if val == KeyCode::KeyPageDown as u16 => KeyCode::KeyPageDown,
            val if val == KeyCode::KeyInsert as u16 => KeyCode::KeyInsert,
            val if val == KeyCode::KeyDelete as u16 => KeyCode::KeyDelete,
            val if val == KeyCode::KeyMacro as u16 => KeyCode::KeyMacro,
            val if val == KeyCode::KeyMute as u16 => KeyCode::KeyMute,
            val if val == KeyCode::KeyVolumeDown as u16 => KeyCode::KeyVolumeDown,
            val if val == KeyCode::KeyVolumeUp as u16 => KeyCode::KeyVolumeUp,
            val if val == KeyCode::KeyPower as u16 => KeyCode::KeyPower,
            val if val == KeyCode::KeyKPEqual as u16 => KeyCode::KeyKPEqual,
            val if val == KeyCode::KeyKPPlusMinus as u16 => KeyCode::KeyKPPlusMinus,
            val if val == KeyCode::KeyPause as u16 => KeyCode::KeyPause,
            val if val == KeyCode::KeyScale as u16 => KeyCode::KeyScale,
            val if val == KeyCode::KeyKPComma as u16 => KeyCode::KeyKPComma,
            val if val == KeyCode::KeyHangeul as u16 => KeyCode::KeyHangeul,
            val if val == KeyCode::KeyHanja as u16 => KeyCode::KeyHanja,
            val if val == KeyCode::KeyYen as u16 => KeyCode::KeyYen,
            val if val == KeyCode::KeyLeftMeta as u16 => KeyCode::KeyLeftMeta,
            val if val == KeyCode::KeyRightMeta as u16 => KeyCode::KeyRightMeta,
            val if val == KeyCode::KeyCompose as u16 => KeyCode::KeyCompose,
            val if val == KeyCode::KeyStop as u16 => KeyCode::KeyStop,
            val if val == KeyCode::KeyAgain as u16 => KeyCode::KeyAgain,
            val if val == KeyCode::KeyProps as u16 => KeyCode::KeyProps,
            val if val == KeyCode::KeyUndo as u16 => KeyCode::KeyUndo,
            val if val == KeyCode::KeyFront as u16 => KeyCode::KeyFront,
            val if val == KeyCode::KeyCopy as u16 => KeyCode::KeyCopy,
            val if val == KeyCode::KeyOpen as u16 => KeyCode::KeyOpen,
            val if val == KeyCode::KeyPaste as u16 => KeyCode::KeyPaste,
            val if val == KeyCode::KeyFind as u16 => KeyCode::KeyFind,
            val if val == KeyCode::KeyCut as u16 => KeyCode::KeyCut,
            val if val == KeyCode::KeyHelp as u16 => KeyCode::KeyHelp,
            val if val == KeyCode::KeyMenu as u16 => KeyCode::KeyMenu,
            val if val == KeyCode::KeyCalc as u16 => KeyCode::KeyCalc,
            val if val == KeyCode::KeySetup as u16 => KeyCode::KeySetup,
            val if val == KeyCode::KeySleep as u16 => KeyCode::KeySleep,
            val if val == KeyCode::KeyWakeUp as u16 => KeyCode::KeyWakeUp,
            val if val == KeyCode::KeyFile as u16 => KeyCode::KeyFile,
            val if val == KeyCode::KeySendFile as u16 => KeyCode::KeySendFile,
            val if val == KeyCode::KeyDeleteFile as u16 => KeyCode::KeyDeleteFile,
            val if val == KeyCode::KeyXfer as u16 => KeyCode::KeyXfer,
            val if val == KeyCode::KeyProg1 as u16 => KeyCode::KeyProg1,
            val if val == KeyCode::KeyProg2 as u16 => KeyCode::KeyProg2,
            val if val == KeyCode::KeyWww as u16 => KeyCode::KeyWww,
            val if val == KeyCode::KeyMSDos as u16 => KeyCode::KeyMSDos,
            val if val == KeyCode::KeyCoffee as u16 => KeyCode::KeyCoffee,
            val if val == KeyCode::KeyDirection as u16 => KeyCode::KeyDirection,
            val if val == KeyCode::KeyCycleWindows as u16 => KeyCode::KeyCycleWindows,
            val if val == KeyCode::KeyMail as u16 => KeyCode::KeyMail,
            val if val == KeyCode::KeyBookmarks as u16 => KeyCode::KeyBookmarks,
            val if val == KeyCode::KeyComputer as u16 => KeyCode::KeyComputer,
            val if val == KeyCode::KeyBack as u16 => KeyCode::KeyBack,
            val if val == KeyCode::KeyForward as u16 => KeyCode::KeyForward,
            val if val == KeyCode::KeyCloseCD as u16 => KeyCode::KeyCloseCD,
            val if val == KeyCode::KeyEjectCD as u16 => KeyCode::KeyEjectCD,
            val if val == KeyCode::KeyEjectCloseCD as u16 => KeyCode::KeyEjectCloseCD,
            val if val == KeyCode::KeyNextSong as u16 => KeyCode::KeyNextSong,
            val if val == KeyCode::KeyPlayPause as u16 => KeyCode::KeyPlayPause,
            val if val == KeyCode::KeyPreviousSong as u16 => KeyCode::KeyPreviousSong,
            val if val == KeyCode::KeyStopCD as u16 => KeyCode::KeyStopCD,
            val if val == KeyCode::KeyRecord as u16 => KeyCode::KeyRecord,
            val if val == KeyCode::KeyRewind as u16 => KeyCode::KeyRewind,
            val if val == KeyCode::KeyPhone as u16 => KeyCode::KeyPhone,
            val if val == KeyCode::KeyIso as u16 => KeyCode::KeyIso,
            val if val == KeyCode::KeyConfig as u16 => KeyCode::KeyConfig,
            val if val == KeyCode::KeyHomePage as u16 => KeyCode::KeyHomePage,
            val if val == KeyCode::KeyRefresh as u16 => KeyCode::KeyRefresh,
            val if val == KeyCode::KeyExit as u16 => KeyCode::KeyExit,
            val if val == KeyCode::KeyMove as u16 => KeyCode::KeyMove,
            val if val == KeyCode::KeyEdit as u16 => KeyCode::KeyEdit,
            val if val == KeyCode::KeyScrollUp as u16 => KeyCode::KeyScrollUp,
            val if val == KeyCode::KeyScrollDown as u16 => KeyCode::KeyScrollDown,
            val if val == KeyCode::KeyKPLeftParen as u16 => KeyCode::KeyKPLeftParen,
            val if val == KeyCode::KeyKPRightParen as u16 => KeyCode::KeyKPRightParen,
            val if val == KeyCode::KeyNew as u16 => KeyCode::KeyNew,
            val if val == KeyCode::KeyRedo as u16 => KeyCode::KeyRedo,
            val if val == KeyCode::KeyF13 as u16 => KeyCode::KeyF13,
            val if val == KeyCode::KeyF14 as u16 => KeyCode::KeyF14,
            val if val == KeyCode::KeyF15 as u16 => KeyCode::KeyF15,
            val if val == KeyCode::KeyF16 as u16 => KeyCode::KeyF16,
            val if val == KeyCode::KeyF17 as u16 => KeyCode::KeyF17,
            val if val == KeyCode::KeyF18 as u16 => KeyCode::KeyF18,
            val if val == KeyCode::KeyF19 as u16 => KeyCode::KeyF19,
            val if val == KeyCode::KeyF20 as u16 => KeyCode::KeyF20,
            val if val == KeyCode::KeyF21 as u16 => KeyCode::KeyF21,
            val if val == KeyCode::KeyF22 as u16 => KeyCode::KeyF22,
            val if val == KeyCode::KeyF23 as u16 => KeyCode::KeyF23,
            val if val == KeyCode::KeyF24 as u16 => KeyCode::KeyF24,
            // No key in evdev mapped between [195, 199]
            val if val == KeyCode::KeyPlayCD as u16 => KeyCode::KeyPlayCD,
            val if val == KeyCode::KeyPauseCD as u16 => KeyCode::KeyPauseCD,
            val if val == KeyCode::KeyProg3 as u16 => KeyCode::KeyProg3,
            val if val == KeyCode::KeyProg4 as u16 => KeyCode::KeyProg4,
            val if val == KeyCode::KeyAllApplications as u16 => KeyCode::KeyAllApplications,
            val if val == KeyCode::KeySuspend as u16 => KeyCode::KeySuspend,
            val if val == KeyCode::KeyClose as u16 => KeyCode::KeyClose,
            val if val == KeyCode::KeyPlay as u16 => KeyCode::KeyPlay,
            val if val == KeyCode::KeyFastForward as u16 => KeyCode::KeyFastForward,
            val if val == KeyCode::KeyBassBoost as u16 => KeyCode::KeyBassBoost,
            val if val == KeyCode::KeyPrint as u16 => KeyCode::KeyPrint,
            val if val == KeyCode::KeyHP as u16 => KeyCode::KeyHP,
            val if val == KeyCode::KeyCamera as u16 => KeyCode::KeyCamera,
            val if val == KeyCode::KeySound as u16 => KeyCode::KeySound,
            val if val == KeyCode::KeyQuestion as u16 => KeyCode::KeyQuestion,
            val if val == KeyCode::KeyEmail as u16 => KeyCode::KeyEmail,
            val if val == KeyCode::KeyChat as u16 => KeyCode::KeyChat,
            val if val == KeyCode::KeySearch as u16 => KeyCode::KeySearch,
            val if val == KeyCode::KeyConnect as u16 => KeyCode::KeyConnect,
            val if val == KeyCode::KeyFinance as u16 => KeyCode::KeyFinance,
            val if val == KeyCode::KeySport as u16 => KeyCode::KeySport,
            val if val == KeyCode::KeyShop as u16 => KeyCode::KeyShop,
            val if val == KeyCode::KeyAlterase as u16 => KeyCode::KeyAlterase,
            val if val == KeyCode::KeyCancel as u16 => KeyCode::KeyCancel,
            val if val == KeyCode::KeyBrightnessDown as u16 => KeyCode::KeyBrightnessDown,
            val if val == KeyCode::KeyBrightnessUp as u16 => KeyCode::KeyBrightnessUp,
            val if val == KeyCode::KeyMedia as u16 => KeyCode::KeyMedia,
            val if val == KeyCode::KeySwitchVideoMode as u16 => KeyCode::KeySwitchVideoMode,
            val if val == KeyCode::KeyKBDillumToggle as u16 => KeyCode::KeyKBDillumToggle,
            val if val == KeyCode::KeyKBDillumDown as u16 => KeyCode::KeyKBDillumDown,
            val if val == KeyCode::KeyKBDillumUp as u16 => KeyCode::KeyKBDillumUp,
            val if val == KeyCode::KeySend as u16 => KeyCode::KeySend,
            val if val == KeyCode::KeyReply as u16 => KeyCode::KeyReply,
            val if val == KeyCode::KeyForwardMail as u16 => KeyCode::KeyForwardMail,
            val if val == KeyCode::KeySave as u16 => KeyCode::KeySave,
            val if val == KeyCode::KeyDocuments as u16 => KeyCode::KeyDocuments,
            val if val == KeyCode::KeyBattery as u16 => KeyCode::KeyBattery,
            val if val == KeyCode::KeyBluetooth as u16 => KeyCode::KeyBluetooth,
            val if val == KeyCode::KeyWLAN as u16 => KeyCode::KeyWLAN,
            val if val == KeyCode::KeyUWB as u16 => KeyCode::KeyUWB,
            val if val == KeyCode::KeyUnknown as u16 => KeyCode::KeyUnknown,
            val if val == KeyCode::KeyVideoNext as u16 => KeyCode::KeyVideoNext,
            val if val == KeyCode::KeyVideoPrev as u16 => KeyCode::KeyVideoPrev,
            val if val == KeyCode::KeyBrightnessCycle as u16 => KeyCode::KeyBrightnessCycle,
            val if val == KeyCode::KeyBrightnessAuto as u16 => KeyCode::KeyBrightnessAuto,
            val if val == KeyCode::KeyDisplayOff as u16 => KeyCode::KeyDisplayOff,
            val if val == KeyCode::KeyWWAN as u16 => KeyCode::KeyWWAN,
            val if val == KeyCode::KeyRFKill as u16 => KeyCode::KeyRFKill,
            val if val == KeyCode::KeyMicMute as u16 => KeyCode::KeyMicMute,

            val if val == KeyCode::BtnLeft as u16 => KeyCode::BtnLeft,
            val if val == KeyCode::BtnRight as u16 => KeyCode::BtnRight,
            val if val == KeyCode::BtnMiddle as u16 => KeyCode::BtnMiddle,
            val if val == KeyCode::BtnTouch as u16 => KeyCode::BtnTouch,
            _ => KeyCode::KeyReserved,
        }
    }
}
impl From<&str> for KeyCode {
    /// Converts a &str into a KeyCode. If the string is unknown, returns KeyReserved
    fn from(string: &str) -> Self {
        match string {
            // KeyReserved is the default variant
            val if val == KEY_RESERVED_STR => KeyCode::KeyReserved,
            val if val == KEY_ESC_STR => KeyCode::KeyEsc,
            val if val == KEY_1_STR => KeyCode::Key1,
            val if val == KEY_2_STR => KeyCode::Key2,
            val if val == KEY_3_STR => KeyCode::Key3,
            val if val == KEY_4_STR => KeyCode::Key4,
            val if val == KEY_5_STR => KeyCode::Key5,
            val if val == KEY_6_STR => KeyCode::Key6,
            val if val == KEY_7_STR => KeyCode::Key7,
            val if val == KEY_8_STR => KeyCode::Key8,
            val if val == KEY_9_STR => KeyCode::Key9,
            val if val == KEY_0_STR => KeyCode::Key0,
            val if val == KEY_MINUS_STR => KeyCode::KeyMinus,
            val if val == KEY_EQUAL_STR => KeyCode::KeyEqual,
            val if val == KEY_BACKSPACE_STR => KeyCode::KeyBackspace,
            val if val == KEY_TAB_STR => KeyCode::KeyTab,
            val if val == KEY_Q_STR => KeyCode::KeyQ,
            val if val == KEY_W_STR => KeyCode::KeyW,
            val if val == KEY_E_STR => KeyCode::KeyE,
            val if val == KEY_R_STR => KeyCode::KeyR,
            val if val == KEY_T_STR => KeyCode::KeyT,
            val if val == KEY_Y_STR => KeyCode::KeyY,
            val if val == KEY_U_STR => KeyCode::KeyU,
            val if val == KEY_I_STR => KeyCode::KeyI,
            val if val == KEY_O_STR => KeyCode::KeyO,
            val if val == KEY_P_STR => KeyCode::KeyP,
            val if val == KEY_LEFTBRACE_STR => KeyCode::KeyLeftBrace,
            val if val == KEY_RIGHTBRACE_STR => KeyCode::KeyRightBrace,
            val if val == KEY_ENTER_STR => KeyCode::KeyEnter,
            val if val == KEY_LEFTCTRL_STR => KeyCode::KeyLeftCtrl,
            val if val == KEY_A_STR => KeyCode::KeyA,
            val if val == KEY_S_STR => KeyCode::KeyS,
            val if val == KEY_D_STR => KeyCode::KeyD,
            val if val == KEY_F_STR => KeyCode::KeyF,
            val if val == KEY_G_STR => KeyCode::KeyG,
            val if val == KEY_H_STR => KeyCode::KeyH,
            val if val == KEY_J_STR => KeyCode::KeyJ,
            val if val == KEY_K_STR => KeyCode::KeyK,
            val if val == KEY_L_STR => KeyCode::KeyL,
            val if val == KEY_SEMICOLON_STR => KeyCode::KeySemicolon,
            val if val == KEY_APOSTROPHE_STR => KeyCode::KeyApostrophe,
            val if val == KEY_GRAVE_STR => KeyCode::KeyGrave,
            val if val == KEY_LEFTSHIFT_STR => KeyCode::KeyLeftShift,
            val if val == KEY_BACKSLASH_STR => KeyCode::KeyBackslash,
            val if val == KEY_Z_STR => KeyCode::KeyZ,
            val if val == KEY_X_STR => KeyCode::KeyX,
            val if val == KEY_C_STR => KeyCode::KeyC,
            val if val == KEY_V_STR => KeyCode::KeyV,
            val if val == KEY_B_STR => KeyCode::KeyB,
            val if val == KEY_N_STR => KeyCode::KeyN,
            val if val == KEY_M_STR => KeyCode::KeyM,
            val if val == KEY_COMMA_STR => KeyCode::KeyComma,
            val if val == KEY_DOT_STR => KeyCode::KeyDot,
            val if val == KEY_SLASH_STR => KeyCode::KeySlash,
            val if val == KEY_RIGHTSHIFT_STR => KeyCode::KeyRightShift,
            val if val == KEY_KPASTERISK_STR => KeyCode::KeyKPAsterisk,
            val if val == KEY_LEFTALT_STR => KeyCode::KeyLeftAlt,
            val if val == KEY_SPACE_STR => KeyCode::KeySpace,
            val if val == KEY_CAPSLOCK_STR => KeyCode::KeyCapsLock,
            val if val == KEY_F1_STR => KeyCode::KeyF1,
            val if val == KEY_F2_STR => KeyCode::KeyF2,
            val if val == KEY_F3_STR => KeyCode::KeyF3,
            val if val == KEY_F4_STR => KeyCode::KeyF4,
            val if val == KEY_F5_STR => KeyCode::KeyF5,
            val if val == KEY_F6_STR => KeyCode::KeyF6,
            val if val == KEY_F7_STR => KeyCode::KeyF7,
            val if val == KEY_F8_STR => KeyCode::KeyF8,
            val if val == KEY_F9_STR => KeyCode::KeyF9,
            val if val == KEY_F10_STR => KeyCode::KeyF10,
            val if val == KEY_NUMLOCK_STR => KeyCode::KeyNumLock,
            val if val == KEY_SCROLLLOCK_STR => KeyCode::KeyScrollLock,
            val if val == KEY_KP7_STR => KeyCode::KeyKP7,
            val if val == KEY_KP8_STR => KeyCode::KeyKP8,
            val if val == KEY_KP9_STR => KeyCode::KeyKP9,
            val if val == KEY_KPMINUS_STR => KeyCode::KeyKPMinus,
            val if val == KEY_KP4_STR => KeyCode::KeyKP4,
            val if val == KEY_KP5_STR => KeyCode::KeyKP5,
            val if val == KEY_KP6_STR => KeyCode::KeyKP6,
            val if val == KEY_KPPLUS_STR => KeyCode::KeyKPPlus,
            val if val == KEY_KP1_STR => KeyCode::KeyKP1,
            val if val == KEY_KP2_STR => KeyCode::KeyKP2,
            val if val == KEY_KP3_STR => KeyCode::KeyKP3,
            val if val == KEY_KP0_STR => KeyCode::KeyKP0,
            val if val == KEY_KPDOT_STR => KeyCode::KeyKPDot,
            // No key in evdev mapped to 84
            val if val == KEY_ZENKAKUHANKAKU_STR=> KeyCode::KeyZenkakuHankaku,
            val if val == KEY_102ND_STR => KeyCode::Key102ND,
            val if val == KEY_F11_STR => KeyCode::KeyF11,
            val if val == KEY_F12_STR => KeyCode::KeyF12,
            val if val == KEY_RO_STR => KeyCode::KeyRo,
            val if val == KEY_KATAKANA_STR => KeyCode::KeyKatakana,
            val if val == KEY_HIRAGANA_STR => KeyCode::KeyHiragana,
            val if val == KEY_HENKAN_STR => KeyCode::KeyHenkan,
            val if val == KEY_KATAKANAHIRAGANA_STR => KeyCode::KeyKatakanaHiragana,
            val if val == KEY_MUHENKAN_STR => KeyCode::KeyMuhenkan,
            val if val == KEY_KPJPCOMMA_STR => KeyCode::KeyKPJPComma,
            val if val == KEY_KPENTER_STR => KeyCode::KeyKPEnter,
            val if val == KEY_RIGHTCTRL_STR => KeyCode::KeyRightCtrl,
            val if val == KEY_KPSLASH_STR => KeyCode::KeyKPSlash,
            val if val == KEY_SYSRQ_STR => KeyCode::KeySysRQ,
            val if val == KEY_RIGHTALT_STR => KeyCode::KeyRightAlt,
            val if val == KEY_LINEFEED_STR => KeyCode::KeyLineFeed,
            val if val == KEY_HOME_STR => KeyCode::KeyHome,
            val if val == KEY_UP_STR => KeyCode::KeyUp,
            val if val == KEY_PAGEUP_STR => KeyCode::KeyPageUp,
            val if val == KEY_LEFT_STR => KeyCode::KeyLeft,
            val if val == KEY_RIGHT_STR => KeyCode::KeyRight,
            val if val == KEY_END_STR => KeyCode::KeyEnd,
            val if val == KEY_DOWN_STR => KeyCode::KeyDown,
            val if val == KEY_PAGEDOWN_STR => KeyCode::KeyPageDown,
            val if val == KEY_INSERT_STR => KeyCode::KeyInsert,
            val if val == KEY_DELETE_STR => KeyCode::KeyDelete,
            val if val == KEY_MACRO_STR => KeyCode::KeyMacro,
            val if val == KEY_MUTE_STR => KeyCode::KeyMute,
            val if val == KEY_VOLUMEDOWN_STR => KeyCode::KeyVolumeDown,
            val if val == KEY_VOLUMEUP_STR => KeyCode::KeyVolumeUp,
            val if val == KEY_POWER_STR => KeyCode::KeyPower,
            val if val == KEY_KPEQUAL_STR => KeyCode::KeyKPEqual,
            val if val == KEY_KPPLUSMINUS_STR => KeyCode::KeyKPPlusMinus,
            val if val == KEY_PAUSE_STR => KeyCode::KeyPause,
            val if val == KEY_SCALE_STR => KeyCode::KeyScale,
            val if val == KEY_KPCOMMA_STR => KeyCode::KeyKPComma,
            val if val == KEY_HANGEUL_STR => KeyCode::KeyHangeul,
            val if val == KEY_HANJA_STR => KeyCode::KeyHanja,
            val if val == KEY_YEN_STR => KeyCode::KeyYen,
            val if val == KEY_LEFTMETA_STR => KeyCode::KeyLeftMeta,
            val if val == KEY_RIGHTMETA_STR => KeyCode::KeyRightMeta,
            val if val == KEY_COMPOSE_STR => KeyCode::KeyCompose,
            val if val == KEY_STOP_STR => KeyCode::KeyStop,
            val if val == KEY_AGAIN_STR => KeyCode::KeyAgain,
            val if val == KEY_PROPS_STR => KeyCode::KeyProps,
            val if val == KEY_UNDO_STR => KeyCode::KeyUndo,
            val if val == KEY_FRONT_STR => KeyCode::KeyFront,
            val if val == KEY_COPY_STR => KeyCode::KeyCopy,
            val if val == KEY_OPEN_STR => KeyCode::KeyOpen,
            val if val == KEY_PASTE_STR => KeyCode::KeyPaste,
            val if val == KEY_FIND_STR => KeyCode::KeyFind,
            val if val == KEY_CUT_STR => KeyCode::KeyCut,
            val if val == KEY_HELP_STR => KeyCode::KeyHelp,
            val if val == KEY_MENU_STR => KeyCode::KeyMenu,
            val if val == KEY_CALC_STR => KeyCode::KeyCalc,
            val if val == KEY_SETUP_STR => KeyCode::KeySetup,
            val if val == KEY_SLEEP_STR => KeyCode::KeySleep,
            val if val == KEY_WAKEUP_STR => KeyCode::KeyWakeUp,
            val if val == KEY_FILE_STR => KeyCode::KeyFile,
            val if val == KEY_SENDFILE_STR => KeyCode::KeySendFile,
            val if val == KEY_DELETEFILE_STR => KeyCode::KeyDeleteFile,
            val if val == KEY_XFER_STR => KeyCode::KeyXfer,
            val if val == KEY_PROG1_STR => KeyCode::KeyProg1,
            val if val == KEY_PROG2_STR => KeyCode::KeyProg2,
            val if val == KEY_WWW_STR => KeyCode::KeyWww,
            val if val == KEY_MSDOS_STR => KeyCode::KeyMSDos,
            val if val == KEY_COFFEE_STR => KeyCode::KeyCoffee,
            val if val == KEY_DIRECTION_STR => KeyCode::KeyDirection,
            val if val == KEY_CYCLEWINDOWS_STR => KeyCode::KeyCycleWindows,
            val if val == KEY_MAIL_STR => KeyCode::KeyMail,
            val if val == KEY_BOOKMARKS_STR => KeyCode::KeyBookmarks,
            val if val == KEY_COMPUTER_STR => KeyCode::KeyComputer,
            val if val == KEY_BACK_STR => KeyCode::KeyBack,
            val if val == KEY_FORWARD_STR => KeyCode::KeyForward,
            val if val == KEY_CLOSECD_STR => KeyCode::KeyCloseCD,
            val if val == KEY_EJECTCD_STR => KeyCode::KeyEjectCD,
            val if val == KEY_EJECTCLOSECD_STR => KeyCode::KeyEjectCloseCD,
            val if val == KEY_NEXTSONG_STR => KeyCode::KeyNextSong,
            val if val == KEY_PLAYPAUSE_STR => KeyCode::KeyPlayPause,
            val if val == KEY_PREVIOUSSONG_STR => KeyCode::KeyPreviousSong,
            val if val == KEY_STOPCD_STR => KeyCode::KeyStopCD,
            val if val == KEY_RECORD_STR => KeyCode::KeyRecord,
            val if val == KEY_REWIND_STR => KeyCode::KeyRewind,
            val if val == KEY_PHONE_STR => KeyCode::KeyPhone,
            val if val == KEY_ISO_STR => KeyCode::KeyIso,
            val if val == KEY_CONFIG_STR  => KeyCode::KeyConfig,
            val if val == KEY_HOMEPAGE_STR => KeyCode::KeyHomePage,
            val if val == KEY_REFRESH_STR => KeyCode::KeyRefresh,
            val if val == KEY_EXIT_STR => KeyCode::KeyExit,
            val if val == KEY_MOVE_STR => KeyCode::KeyMove,
            val if val == KEY_EDIT_STR => KeyCode::KeyEdit,
            val if val == KEY_SCROLLUP_STR => KeyCode::KeyScrollUp,
            val if val == KEY_SCROLLDOWN_STR => KeyCode::KeyScrollDown,
            val if val == KEY_KPLEFTPAREN_STR => KeyCode::KeyKPLeftParen,
            val if val == KEY_KPRIGHTPAREN_STR => KeyCode::KeyKPRightParen,
            val if val == KEY_NEW_STR => KeyCode::KeyNew,
            val if val == KEY_REDO_STR => KeyCode::KeyRedo,
            val if val == KEY_F13_STR => KeyCode::KeyF13,
            val if val == KEY_F14_STR => KeyCode::KeyF14,
            val if val == KEY_F15_STR => KeyCode::KeyF15,
            val if val == KEY_F16_STR => KeyCode::KeyF16,
            val if val == KEY_F17_STR => KeyCode::KeyF17,
            val if val == KEY_F18_STR => KeyCode::KeyF18,
            val if val == KEY_F19_STR => KeyCode::KeyF19,
            val if val == KEY_F20_STR => KeyCode::KeyF20,
            val if val == KEY_F21_STR => KeyCode::KeyF21,
            val if val == KEY_F22_STR => KeyCode::KeyF22,
            val if val == KEY_F23_STR => KeyCode::KeyF23,
            val if val == KEY_F24_STR => KeyCode::KeyF24,
            // No key in evdev mapped between [195, 199]
            val if val == KEY_PLAYCD_STR => KeyCode::KeyPlayCD,
            val if val == KEY_PAUSECD_STR => KeyCode::KeyPauseCD,
            val if val == KEY_PROG3_STR => KeyCode::KeyProg3,
            val if val == KEY_PROG4_STR => KeyCode::KeyProg4,
            val if val == KEY_ALL_APPLICATIONS_STR => KeyCode::KeyAllApplications,
            val if val == KEY_SUSPEND_STR => KeyCode::KeySuspend,
            val if val == KEY_CLOSE_STR => KeyCode::KeyClose,
            val if val == KEY_PLAY_STR => KeyCode::KeyPlay,
            val if val == KEY_FASTFORWARD_STR => KeyCode::KeyFastForward,
            val if val == KEY_BASSBOOST_STR => KeyCode::KeyBassBoost,
            val if val == KEY_PRINT_STR => KeyCode::KeyPrint,
            val if val == KEY_HP_STR => KeyCode::KeyHP,
            val if val == KEY_CAMERA_STR => KeyCode::KeyCamera,
            val if val == KEY_SOUND_STR => KeyCode::KeySound,
            val if val == KEY_QUESTION_STR => KeyCode::KeyQuestion,
            val if val == KEY_EMAIL_STR => KeyCode::KeyEmail,
            val if val == KEY_CHAT_STR => KeyCode::KeyChat,
            val if val == KEY_SEARCH_STR => KeyCode::KeySearch,
            val if val == KEY_CONNECT_STR => KeyCode::KeyConnect,
            val if val == KEY_FINANCE_STR => KeyCode::KeyFinance,
            val if val == KEY_SPORT_STR => KeyCode::KeySport,
            val if val == KEY_SHOP_STR => KeyCode::KeyShop,
            val if val == KEY_ALTERASE_STR => KeyCode::KeyAlterase,
            val if val == KEY_CANCEL_STR => KeyCode::KeyCancel,
            val if val == KEY_BRIGHTNESSDOWN_STR => KeyCode::KeyBrightnessDown,
            val if val == KEY_BRIGHTNESSUP_STR => KeyCode::KeyBrightnessUp,
            val if val == KEY_MEDIA_STR => KeyCode::KeyMedia,
            val if val == KEY_SWITCHVIDEOMODE_STR => KeyCode::KeySwitchVideoMode,
            val if val == KEY_KBDILLUMTOGGLE_STR => KeyCode::KeyKBDillumToggle,
            val if val == KEY_KBDILLUMDOWN_STR => KeyCode::KeyKBDillumDown,
            val if val == KEY_KBDILLUMUP_STR => KeyCode::KeyKBDillumUp,
            val if val == KEY_SEND_STR => KeyCode::KeySend,
            val if val == KEY_REPLY_STR => KeyCode::KeyReply,
            val if val == KEY_FORWARDMAIL_STR => KeyCode::KeyForwardMail,
            val if val == KEY_SAVE_STR => KeyCode::KeySave,
            val if val == KEY_DOCUMENTS_STR => KeyCode::KeyDocuments,
            val if val == KEY_BATTERY_STR => KeyCode::KeyBattery,
            val if val == KEY_BLUETOOTH_STR => KeyCode::KeyBluetooth,
            val if val == KEY_WLAN_STR => KeyCode::KeyWLAN,
            val if val == KEY_UWB_STR => KeyCode::KeyUWB,
            val if val == KEY_UNKNOWN_STR => KeyCode::KeyUnknown,
            val if val == KEY_VIDEO_NEXT_STR => KeyCode::KeyVideoNext,
            val if val == KEY_VIDEO_PREV_STR => KeyCode::KeyVideoPrev,
            val if val == KEY_BRIGHTNESS_CYCLE_STR => KeyCode::KeyBrightnessCycle,
            val if val == KEY_BRIGHTNESS_AUTO_STR => KeyCode::KeyBrightnessAuto,
            val if val == KEY_DISPLAY_OFF_STR => KeyCode::KeyDisplayOff,
            val if val == KEY_WWAN_STR => KeyCode::KeyWWAN,
            val if val == KEY_RFKILL_STR => KeyCode::KeyRFKill,
            val if val == KEY_MICMUTE_STR => KeyCode::KeyMicMute,

            val if val == BTN_LEFT_STR => KeyCode::BtnLeft,
            val if val == BTN_RIGHT_STR => KeyCode::BtnRight,
            val if val == BTN_MIDDLE_STR => KeyCode::BtnMiddle,
            val if val == BTN_TOUCH_STR => KeyCode::BtnTouch,
            _ => KeyCode::KeyReserved,
        }
    }
}
impl From<String> for KeyCode {
    /// Converts a String into a KeyCode. If the string is unknown, returns KeyReserved
    fn from(string: String) -> Self {
        KeyCode::from(string.as_str())
    }
}
impl std::fmt::Display for KeyCode {
    /// Displays the key code and the code name, e.g. "0 (KEY_RESERVED)"
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = self.code_name();
        let code = (*self).clone() as u16;
        write!(f, "{} ({})", code, name)
    }
}
impl KeyCode {
    /// Returns a short string representing the code, using the linux evdev code name.
    pub fn code_name(&self) -> String {
        match self {
            KeyCode::KeyReserved => KEY_RESERVED_STR.to_string(),
            KeyCode::KeyEsc => KEY_ESC_STR.to_string(),
            KeyCode::Key1 => KEY_1_STR.to_string(),
            KeyCode::Key2 => KEY_2_STR.to_string(),
            KeyCode::Key3 => KEY_3_STR.to_string(),
            KeyCode::Key4 => KEY_4_STR.to_string(),
            KeyCode::Key5 => KEY_5_STR.to_string(),
            KeyCode::Key6 => KEY_6_STR.to_string(),
            KeyCode::Key7 => KEY_7_STR.to_string(),
            KeyCode::Key8 => KEY_8_STR.to_string(),
            KeyCode::Key9 => KEY_9_STR.to_string(),
            KeyCode::Key0 => KEY_0_STR.to_string(),
            KeyCode::KeyMinus => KEY_MINUS_STR.to_string(),
            KeyCode::KeyEqual => KEY_EQUAL_STR.to_string(),
            KeyCode::KeyBackspace => KEY_BACKSPACE_STR.to_string(),
            KeyCode::KeyTab => KEY_TAB_STR.to_string(),
            KeyCode::KeyQ => KEY_Q_STR.to_string(),
            KeyCode::KeyW => KEY_W_STR.to_string(),
            KeyCode::KeyE => KEY_E_STR.to_string(),
            KeyCode::KeyR => KEY_R_STR.to_string(),
            KeyCode::KeyT => KEY_T_STR.to_string(),
            KeyCode::KeyY => KEY_Y_STR.to_string(),
            KeyCode::KeyU => KEY_U_STR.to_string(),
            KeyCode::KeyI => KEY_I_STR.to_string(),
            KeyCode::KeyO => KEY_O_STR.to_string(),
            KeyCode::KeyP => KEY_P_STR.to_string(),
            KeyCode::KeyLeftBrace => KEY_LEFTBRACE_STR.to_string(),
            KeyCode::KeyRightBrace => KEY_RIGHTBRACE_STR.to_string(),
            KeyCode::KeyEnter => KEY_ENTER_STR.to_string(),
            KeyCode::KeyLeftCtrl => KEY_LEFTCTRL_STR.to_string(),
            KeyCode::KeyA => KEY_A_STR.to_string(),
            KeyCode::KeyS => KEY_S_STR.to_string(),
            KeyCode::KeyD => KEY_D_STR.to_string(),
            KeyCode::KeyF => KEY_F_STR.to_string(),
            KeyCode::KeyG => KEY_G_STR.to_string(),
            KeyCode::KeyH => KEY_H_STR.to_string(),
            KeyCode::KeyJ => KEY_J_STR.to_string(),
            KeyCode::KeyK => KEY_K_STR.to_string(),
            KeyCode::KeyL => KEY_L_STR.to_string(),
            KeyCode::KeySemicolon => KEY_SEMICOLON_STR.to_string(),
            KeyCode::KeyApostrophe => KEY_APOSTROPHE_STR.to_string(),
            KeyCode::KeyGrave => KEY_GRAVE_STR.to_string(),
            KeyCode::KeyLeftShift => KEY_LEFTSHIFT_STR.to_string(),
            KeyCode::KeyBackslash => KEY_BACKSLASH_STR.to_string(),
            KeyCode::KeyZ => KEY_Z_STR.to_string(),
            KeyCode::KeyX => KEY_X_STR.to_string(),
            KeyCode::KeyC => KEY_C_STR.to_string(),
            KeyCode::KeyV => KEY_V_STR.to_string(),
            KeyCode::KeyB => KEY_B_STR.to_string(),
            KeyCode::KeyN => KEY_N_STR.to_string(),
            KeyCode::KeyM => KEY_M_STR.to_string(),
            KeyCode::KeyComma => KEY_COMMA_STR.to_string(),
            KeyCode::KeyDot => KEY_DOT_STR.to_string(),
            KeyCode::KeySlash => KEY_SLASH_STR.to_string(),
            KeyCode::KeyRightShift => KEY_RIGHTSHIFT_STR.to_string(),
            KeyCode::KeyKPAsterisk => KEY_KPASTERISK_STR.to_string(),
            KeyCode::KeyLeftAlt => KEY_LEFTALT_STR.to_string(),
            KeyCode::KeySpace => KEY_SPACE_STR.to_string(),
            KeyCode::KeyCapsLock => KEY_CAPSLOCK_STR.to_string(),
            KeyCode::KeyF1 => KEY_F1_STR.to_string(),
            KeyCode::KeyF2 => KEY_F2_STR.to_string(),
            KeyCode::KeyF3 => KEY_F3_STR.to_string(),
            KeyCode::KeyF4 => KEY_F4_STR.to_string(),
            KeyCode::KeyF5 => KEY_F5_STR.to_string(),
            KeyCode::KeyF6 => KEY_F6_STR.to_string(),
            KeyCode::KeyF7 => KEY_F7_STR.to_string(),
            KeyCode::KeyF8 => KEY_F8_STR.to_string(),
            KeyCode::KeyF9 => KEY_F9_STR.to_string(),
            KeyCode::KeyF10 => KEY_F10_STR.to_string(),
            KeyCode::KeyNumLock => KEY_NUMLOCK_STR.to_string(),
            KeyCode::KeyScrollLock => KEY_SCROLLLOCK_STR.to_string(),
            KeyCode::KeyKP7 => KEY_KP7_STR.to_string(),
            KeyCode::KeyKP8 => KEY_KP8_STR.to_string(),
            KeyCode::KeyKP9 => KEY_KP9_STR.to_string(),
            KeyCode::KeyKPMinus => KEY_KPMINUS_STR.to_string(),
            KeyCode::KeyKP4 => KEY_KP4_STR.to_string(),
            KeyCode::KeyKP5 => KEY_KP5_STR.to_string(),
            KeyCode::KeyKP6 => KEY_KP6_STR.to_string(),
            KeyCode::KeyKPPlus => KEY_KPPLUS_STR.to_string(),
            KeyCode::KeyKP1 => KEY_KP1_STR.to_string(),
            KeyCode::KeyKP2 => KEY_KP2_STR.to_string(),
            KeyCode::KeyKP3 => KEY_KP3_STR.to_string(),
            KeyCode::KeyKP0 => KEY_KP0_STR.to_string(),
            KeyCode::KeyKPDot => KEY_KPDOT_STR.to_string(),
            // No key in evdev mapped to 84
            KeyCode::KeyZenkakuHankaku => KEY_ZENKAKUHANKAKU_STR.to_string(),
            KeyCode::Key102ND => KEY_102ND_STR.to_string(),
            KeyCode::KeyF11 => KEY_F11_STR.to_string(),
            KeyCode::KeyF12 => KEY_F12_STR.to_string(),
            KeyCode::KeyRo => KEY_RO_STR.to_string(),
            KeyCode::KeyKatakana => KEY_KATAKANA_STR.to_string(),
            KeyCode::KeyHiragana => KEY_HIRAGANA_STR.to_string(),
            KeyCode::KeyHenkan => KEY_HENKAN_STR.to_string(),
            KeyCode::KeyKatakanaHiragana => KEY_KATAKANAHIRAGANA_STR.to_string(),
            KeyCode::KeyMuhenkan => KEY_MUHENKAN_STR.to_string(),
            KeyCode::KeyKPJPComma => KEY_KPJPCOMMA_STR.to_string(),
            KeyCode::KeyKPEnter => KEY_KPENTER_STR.to_string(),
            KeyCode::KeyRightCtrl => KEY_RIGHTCTRL_STR.to_string(),
            KeyCode::KeyKPSlash => KEY_KPSLASH_STR.to_string(),
            KeyCode::KeySysRQ => KEY_SYSRQ_STR.to_string(),
            KeyCode::KeyRightAlt => KEY_RIGHTALT_STR.to_string(),
            KeyCode::KeyLineFeed => KEY_LINEFEED_STR.to_string(),
            KeyCode::KeyHome => KEY_HOME_STR.to_string(),
            KeyCode::KeyUp => KEY_UP_STR.to_string(),
            KeyCode::KeyPageUp => KEY_PAGEUP_STR.to_string(),
            KeyCode::KeyLeft => KEY_LEFT_STR.to_string(),
            KeyCode::KeyRight => KEY_RIGHT_STR.to_string(),
            KeyCode::KeyEnd => KEY_END_STR.to_string(),
            KeyCode::KeyDown => KEY_DOWN_STR.to_string(),
            KeyCode::KeyPageDown => KEY_PAGEDOWN_STR.to_string(),
            KeyCode::KeyInsert => KEY_INSERT_STR.to_string(),
            KeyCode::KeyDelete => KEY_DELETE_STR.to_string(),
            KeyCode::KeyMacro => KEY_MACRO_STR.to_string(),
            KeyCode::KeyMute => KEY_MUTE_STR.to_string(),
            KeyCode::KeyVolumeDown => KEY_VOLUMEDOWN_STR.to_string(),
            KeyCode::KeyVolumeUp => KEY_VOLUMEUP_STR.to_string(),
            KeyCode::KeyPower => KEY_POWER_STR.to_string(),
            KeyCode::KeyKPEqual => KEY_KPEQUAL_STR.to_string(),
            KeyCode::KeyKPPlusMinus => KEY_KPPLUSMINUS_STR.to_string(),
            KeyCode::KeyPause => KEY_PAUSE_STR.to_string(),
            KeyCode::KeyScale => KEY_SCALE_STR.to_string(),
            KeyCode::KeyKPComma => KEY_KPCOMMA_STR.to_string(),
            KeyCode::KeyHangeul => KEY_HANGEUL_STR.to_string(),
            KeyCode::KeyHanja => KEY_HANJA_STR.to_string(),
            KeyCode::KeyYen => KEY_YEN_STR.to_string(),
            KeyCode::KeyLeftMeta => KEY_LEFTMETA_STR.to_string(),
            KeyCode::KeyRightMeta => KEY_RIGHTMETA_STR.to_string(),
            KeyCode::KeyCompose => KEY_COMPOSE_STR.to_string(),
            KeyCode::KeyStop => KEY_STOP_STR.to_string(),
            KeyCode::KeyAgain => KEY_AGAIN_STR.to_string(),
            KeyCode::KeyProps => KEY_PROPS_STR.to_string(),
            KeyCode::KeyUndo => KEY_UNDO_STR.to_string(),
            KeyCode::KeyFront => KEY_FRONT_STR.to_string(),
            KeyCode::KeyCopy => KEY_COPY_STR.to_string(),
            KeyCode::KeyOpen => KEY_OPEN_STR.to_string(),
            KeyCode::KeyPaste => KEY_PASTE_STR.to_string(),
            KeyCode::KeyFind => KEY_FIND_STR.to_string(),
            KeyCode::KeyCut => KEY_CUT_STR.to_string(),
            KeyCode::KeyHelp => KEY_HELP_STR.to_string(),
            KeyCode::KeyMenu => KEY_MENU_STR.to_string(),
            KeyCode::KeyCalc => KEY_CALC_STR.to_string(),
            KeyCode::KeySetup => KEY_SETUP_STR.to_string(),
            KeyCode::KeySleep => KEY_SLEEP_STR.to_string(),
            KeyCode::KeyWakeUp => KEY_WAKEUP_STR.to_string(),
            KeyCode::KeyFile => KEY_FILE_STR.to_string(),
            KeyCode::KeySendFile => KEY_SENDFILE_STR.to_string(),
            KeyCode::KeyDeleteFile => KEY_DELETEFILE_STR.to_string(),
            KeyCode::KeyXfer => KEY_XFER_STR.to_string(),
            KeyCode::KeyProg1 => KEY_PROG1_STR.to_string(),
            KeyCode::KeyProg2 => KEY_PROG2_STR.to_string(),
            KeyCode::KeyWww => KEY_WWW_STR.to_string(),
            KeyCode::KeyMSDos => KEY_MSDOS_STR.to_string(),
            KeyCode::KeyCoffee => KEY_COFFEE_STR.to_string(),
            KeyCode::KeyDirection => KEY_DIRECTION_STR.to_string(),
            KeyCode::KeyCycleWindows => KEY_CYCLEWINDOWS_STR.to_string(),
            KeyCode::KeyMail => KEY_MAIL_STR.to_string(),
            KeyCode::KeyBookmarks => KEY_BOOKMARKS_STR.to_string(),
            KeyCode::KeyComputer => KEY_COMPUTER_STR.to_string(),
            KeyCode::KeyBack => KEY_BACK_STR.to_string(),
            KeyCode::KeyForward => KEY_FORWARD_STR.to_string(),
            KeyCode::KeyCloseCD => KEY_CLOSECD_STR.to_string(),
            KeyCode::KeyEjectCD => KEY_EJECTCD_STR.to_string(),
            KeyCode::KeyEjectCloseCD => KEY_EJECTCLOSECD_STR.to_string(),
            KeyCode::KeyNextSong => KEY_NEXTSONG_STR.to_string(),
            KeyCode::KeyPlayPause => KEY_PLAYPAUSE_STR.to_string(),
            KeyCode::KeyPreviousSong => KEY_PREVIOUSSONG_STR.to_string(),
            KeyCode::KeyStopCD => KEY_STOPCD_STR.to_string(),
            KeyCode::KeyRecord => KEY_RECORD_STR.to_string(),
            KeyCode::KeyRewind => KEY_REWIND_STR.to_string(),
            KeyCode::KeyPhone => KEY_PHONE_STR.to_string(),
            KeyCode::KeyIso => KEY_ISO_STR.to_string(),
            KeyCode::KeyConfig => KEY_CONFIG_STR.to_string(),
            KeyCode::KeyHomePage => KEY_HOMEPAGE_STR.to_string(),
            KeyCode::KeyRefresh => KEY_REFRESH_STR.to_string(),
            KeyCode::KeyExit => KEY_EXIT_STR.to_string(),
            KeyCode::KeyMove => KEY_MOVE_STR.to_string(),
            KeyCode::KeyEdit => KEY_EDIT_STR.to_string(),
            KeyCode::KeyScrollUp => KEY_SCROLLUP_STR.to_string(),
            KeyCode::KeyScrollDown => KEY_SCROLLDOWN_STR.to_string(),
            KeyCode::KeyKPLeftParen => KEY_KPLEFTPAREN_STR.to_string(),
            KeyCode::KeyKPRightParen => KEY_KPRIGHTPAREN_STR.to_string(),
            KeyCode::KeyNew => KEY_NEW_STR.to_string(),
            KeyCode::KeyRedo => KEY_REDO_STR.to_string(),
            KeyCode::KeyF13 => KEY_F13_STR.to_string(),
            KeyCode::KeyF14 => KEY_F14_STR.to_string(),
            KeyCode::KeyF15 => KEY_F15_STR.to_string(),
            KeyCode::KeyF16 => KEY_F16_STR.to_string(),
            KeyCode::KeyF17 => KEY_F17_STR.to_string(),
            KeyCode::KeyF18 => KEY_F18_STR.to_string(),
            KeyCode::KeyF19 => KEY_F19_STR.to_string(),
            KeyCode::KeyF20 => KEY_F20_STR.to_string(),
            KeyCode::KeyF21 => KEY_F21_STR.to_string(),
            KeyCode::KeyF22 => KEY_F22_STR.to_string(),
            KeyCode::KeyF23 => KEY_F23_STR.to_string(),
            KeyCode::KeyF24 => KEY_F24_STR.to_string(),
            // No key in evdev mapped between [195, 199]
            KeyCode::KeyPlayCD => KEY_PLAYCD_STR.to_string(),
            KeyCode::KeyPauseCD => KEY_PAUSECD_STR.to_string(),
            KeyCode::KeyProg3 => KEY_PROG3_STR.to_string(),
            KeyCode::KeyProg4 => KEY_PROG4_STR.to_string(),
            KeyCode::KeyAllApplications => KEY_ALL_APPLICATIONS_STR.to_string(),
            KeyCode::KeySuspend => KEY_SUSPEND_STR.to_string(),
            KeyCode::KeyClose => KEY_CLOSE_STR.to_string(),
            KeyCode::KeyPlay => KEY_PLAY_STR.to_string(),
            KeyCode::KeyFastForward => KEY_FASTFORWARD_STR.to_string(),
            KeyCode::KeyBassBoost => KEY_BASSBOOST_STR.to_string(),
            KeyCode::KeyPrint => KEY_PRINT_STR.to_string(),
            KeyCode::KeyHP => KEY_HP_STR.to_string(),
            KeyCode::KeyCamera => KEY_CAMERA_STR.to_string(),
            KeyCode::KeySound => KEY_SOUND_STR.to_string(),
            KeyCode::KeyQuestion => KEY_QUESTION_STR.to_string(),
            KeyCode::KeyEmail => KEY_EMAIL_STR.to_string(),
            KeyCode::KeyChat => KEY_CHAT_STR.to_string(),
            KeyCode::KeySearch => KEY_SEARCH_STR.to_string(),
            KeyCode::KeyConnect => KEY_CONNECT_STR.to_string(),
            KeyCode::KeyFinance => KEY_FINANCE_STR.to_string(),
            KeyCode::KeySport => KEY_SPORT_STR.to_string(),
            KeyCode::KeyShop => KEY_SHOP_STR.to_string(),
            KeyCode::KeyAlterase => KEY_ALTERASE_STR.to_string(),
            KeyCode::KeyCancel => KEY_CANCEL_STR.to_string(),
            KeyCode::KeyBrightnessDown => KEY_BRIGHTNESSDOWN_STR.to_string(),
            KeyCode::KeyBrightnessUp => KEY_BRIGHTNESSUP_STR.to_string(),
            KeyCode::KeyMedia => KEY_MEDIA_STR.to_string(),
            KeyCode::KeySwitchVideoMode => KEY_SWITCHVIDEOMODE_STR.to_string(),
            KeyCode::KeyKBDillumToggle => KEY_KBDILLUMTOGGLE_STR.to_string(),
            KeyCode::KeyKBDillumDown => KEY_KBDILLUMDOWN_STR.to_string(),
            KeyCode::KeyKBDillumUp => KEY_KBDILLUMUP_STR.to_string(),
            KeyCode::KeySend => KEY_SEND_STR.to_string(),
            KeyCode::KeyReply => KEY_REPLY_STR.to_string(),
            KeyCode::KeyForwardMail => KEY_FORWARDMAIL_STR.to_string(),
            KeyCode::KeySave => KEY_SAVE_STR.to_string(),
            KeyCode::KeyDocuments => KEY_DOCUMENTS_STR.to_string(),
            KeyCode::KeyBattery => KEY_BATTERY_STR.to_string(),
            KeyCode::KeyBluetooth => KEY_BLUETOOTH_STR.to_string(),
            KeyCode::KeyWLAN => KEY_WLAN_STR.to_string(),
            KeyCode::KeyUWB => KEY_UWB_STR.to_string(),
            KeyCode::KeyUnknown => KEY_UNKNOWN_STR.to_string(),
            KeyCode::KeyVideoNext => KEY_VIDEO_NEXT_STR.to_string(),
            KeyCode::KeyVideoPrev => KEY_VIDEO_PREV_STR.to_string(),
            KeyCode::KeyBrightnessCycle => KEY_BRIGHTNESS_CYCLE_STR.to_string(),
            KeyCode::KeyBrightnessAuto => KEY_BRIGHTNESS_AUTO_STR.to_string(),
            KeyCode::KeyDisplayOff => KEY_DISPLAY_OFF_STR.to_string(),
            KeyCode::KeyWWAN => KEY_WWAN_STR.to_string(),
            KeyCode::KeyRFKill => KEY_RFKILL_STR.to_string(),
            KeyCode::KeyMicMute => KEY_MICMUTE_STR.to_string(),

            KeyCode::BtnLeft => BTN_LEFT_STR.to_string(),
            KeyCode::BtnRight => BTN_RIGHT_STR.to_string(),
            KeyCode::BtnMiddle => BTN_MIDDLE_STR.to_string(),
            KeyCode::BtnTouch => BTN_TOUCH_STR.to_string(),
        }
    }
}

pub const LAST_BASIC_KEY: u16 = 248;
pub const UNMAPPED_KEYS: &[u16] = &[84, 195, 196, 197, 198, 199];
pub const UNMAPPED_KEYS_COUNT: usize = UNMAPPED_KEYS.len();
pub const BASIC_KEYS_COUNT: usize = (LAST_BASIC_KEY as usize + 1) - UNMAPPED_KEYS_COUNT;

/// Returns a list of key codes, in range [start, end[
/// 
/// Some keys are not mapped in evdev, therefore the resulting vec's length can be smaller than (end - start)
pub fn get_key_codes_in_range(start: u16, end: u16) -> Vec<KeyCode> {
    if start >= end {
        return vec!();
    }

    let mut key_codes = Vec::with_capacity((end - start) as usize);
    for code in start..end {
        if UNMAPPED_KEYS.contains(&code) {
            continue;
        }
        let key_code = KeyCode::from(code);
        key_codes.push(key_code);
    }
    key_codes
}

/// Returns a basic list of key codes supported by many keyboards
pub fn get_basic_keyboard_key_codes() -> Vec<KeyCode> {
    get_key_codes_in_range(0, LAST_BASIC_KEY + 1)
}

/// Mapped to evdev [`KEY_A`]
pub const MACOS_KEY_A: u16 = 0x00;

/// Mapped to evdev [`KEY_S`]
pub const MACOS_KEY_S: u16 = 0x01;

/// Mapped to evdev [`KEY_D`]
pub const MACOS_KEY_D: u16 = 0x02;

/// Mapped to evdev [`KEY_F`]
pub const MACOS_KEY_F: u16 = 0x03;

/// Mapped to evdev [`KEY_H`]
pub const MACOS_KEY_H: u16 = 0x04;

/// Mapped to evdev [`KEY_G`]
pub const MACOS_KEY_G: u16 = 0x05;

/// Mapped to evdev [`KEY_Z`]
pub const MACOS_KEY_Z: u16 = 0x06;

/// Mapped to evdev [`KEY_X`]
pub const MACOS_KEY_X: u16 = 0x07;

/// Mapped to evdev [`KEY_C`]
pub const MACOS_KEY_C: u16 = 0x08;

/// Mapped to evdev [`KEY_V`]
pub const MACOS_KEY_V: u16 = 0x09;

/// Mapped to evdev [`KEY_102ND`]
pub const MACOS_KEY_ISO_SELECTION: u16 = 0x0A;

/// Mapped to evdev [`KEY_B`]
pub const MACOS_KEY_B: u16 = 0x0B;

/// Mapped to evdev [`KEY_Q`]
pub const MACOS_KEY_Q: u16 = 0x0C;

/// Mapped to evdev [`KEY_W`]
pub const MACOS_KEY_W: u16 = 0x0D;

/// Mapped to evdev [`KEY_E`]
pub const MACOS_KEY_E: u16 = 0x0E;

/// Mapped to evdev [`KEY_R`]
pub const MACOS_KEY_R: u16 = 0x0F;

/// Mapped to evdev [`KEY_Y`]
pub const MACOS_KEY_Y: u16 = 0x10;

/// Mapped to evdev [`KEY_T`]
pub const MACOS_KEY_T: u16 = 0x11;

/// Mapped to evdev [`KEY_1`]
pub const MACOS_KEY_1: u16 = 0x12;

/// Mapped to evdev [`KEY_2`]
pub const MACOS_KEY_2: u16 = 0x13;

/// Mapped to evdev [`KEY_3`]
pub const MACOS_KEY_3: u16 = 0x14;

/// Mapped to evdev [`KEY_4`]
pub const MACOS_KEY_4: u16 = 0x15;

/// Mapped to evdev [`KEY_6`]
pub const MACOS_KEY_6: u16 = 0x16;

/// Mapped to evdev [`KEY_5`]
pub const MACOS_KEY_5: u16 = 0x17;

/// Mapped to evdev [`KEY_EQUAL`]
pub const MACOS_KEY_EQUAL: u16 = 0x18;

/// Mapped to evdev [`KEY_9`]
pub const MACOS_KEY_9: u16 = 0x19;

/// Mapped to evdev [`KEY_7`]
pub const MACOS_KEY_7: u16 = 0x1A;

/// Mapped to evdev [`KEY_MINUS`]
pub const MACOS_KEY_MINUS: u16 = 0x1B;

/// Mapped to evdev [`KEY_8`]
pub const MACOS_KEY_8: u16 = 0x1C;

/// Mapped to evdev [`KEY_0`]
pub const MACOS_KEY_0: u16 = 0x1D;

/// Mapped to evdev [`KEY_RIGHTBRACE`]
pub const MACOS_KEY_RIGHT_BRACKET: u16 = 0x1E;

/// Mapped to evdev [`KEY_O`]
pub const MACOS_KEY_O: u16 = 0x1F;

/// Mapped to evdev [`KEY_U`]
pub const MACOS_KEY_U: u16 = 0x20;

/// Mapped to evdev [`KEY_LEFTBRACE`]
pub const MACOS_KEY_LEFT_BRACKET: u16 = 0x21;

/// Mapped to evdev [`KEY_I`]
pub const MACOS_KEY_I: u16 = 0x22;

/// Mapped to evdev [`KEY_P`]
pub const MACOS_KEY_P: u16 = 0x23;

/// Mapped to evdev [`KEY_ENTER`]
pub const MACOS_KEY_RETURN: u16 = 0x24;

/// Mapped to evdev [`KEY_L`]
pub const MACOS_KEY_L: u16 = 0x25;

/// Mapped to evdev [`KEY_J`]
pub const MACOS_KEY_J: u16 = 0x26;

/// Mapped to evdev [`KEY_APOSTROPHE`]
pub const MACOS_KEY_QUOTE: u16 = 0x27;

/// Mapped to evdev [`KEY_K`]
pub const MACOS_KEY_K: u16 = 0x28;

/// Mapped to evdev [`KEY_SEMICOLON`]
pub const MACOS_KEY_SEMICOLON: u16 = 0x29;

/// Mapped to evdev [`KEY_BACKSLASH`]
pub const MACOS_KEY_BACKSLASH: u16 = 0x2A;

/// Mapped to evdev [`KEY_COMMA`]
pub const MACOS_KEY_COMMA: u16 = 0x2B;

/// Mapped to evdev [`KEY_SLASH`]
pub const MACOS_KEY_SLASH: u16 = 0x2C;

/// Mapped to evdev [`KEY_N`]
pub const MACOS_KEY_N: u16 = 0x2D;

/// Mapped to evdev [`KEY_M`]
pub const MACOS_KEY_M: u16 = 0x2E;

/// Mapped to evdev [`KEY_DOT`]
pub const MACOS_KEY_PERIOD: u16 = 0x2F;

/// Mapped to evdev [`KEY_TAB`]
pub const MACOS_KEY_TAB: u16 = 0x30;

/// Mapped to evdev [`KEY_SPACE`]
pub const MACOS_KEY_SPACE: u16 = 0x31;

/// Mapped to evdev [`KEY_GRAVE`]
pub const MACOS_KEY_GRAVE: u16 = 0x32;

/// Mapped to evdev [`KEY_BACKSPACE`]
pub const MACOS_KEY_DELETE: u16 = 0x33;

// Key 0x34 does not seem to be mapped in macOS.

/// Mapped to evdev [`KEY_ESC`]
pub const MACOS_KEY_ESCAPE: u16 = 0x35;

/// Mapped to evdev [`KEY_RIGHTMETA`]
pub const MACOS_KEY_RIGHT_COMMAND: u16 = 0x36;

/// Mapped to evdev [`KEY_LEFTMETA`]
pub const MACOS_KEY_COMMAND: u16 = 0x37;

/// Mapped to evdev [`KEY_LEFTSHIFT`]
pub const MACOS_KEY_SHIFT: u16 = 0x38;

/// Mapped to evdev [`KEY_CAPSLOCK`]
pub const MACOS_KEY_CAPS_LOCK: u16 = 0x39;

/// Mapped to evdev [`KEY_LEFTALT`]
pub const MACOS_KEY_OPTION: u16 = 0x3A;

/// Mapped to evdev [`KEY_LEFTCTRL`]
pub const MACOS_KEY_CONTROL: u16 = 0x3B;

/// Mapped to evdev [`KEY_RIGHTSHIFT`]
pub const MACOS_KEY_RIGHT_SHIFT: u16 = 0x3C;

/// Mapped to evdev [`KEY_RIGHTALT`]
pub const MACOS_KEY_RIGHT_OPTION: u16 = 0x3D;

/// Mapped to evdev [`KEY_RIGHTCTRL`]
pub const MACOS_KEY_RIGHT_CONTROL: u16 = 0x3E;

/// Mapped to evdev [`KEY_RESERVED`] (no value in evdev)
pub const MACOS_KEY_FUNCTION: u16 = 0x3F;

/// Mapped to evdev [`KEY_F17`]
pub const MACOS_KEY_F17: u16 = 0x40;

/// Mapped to evdev [`KEY_KPDOT`]
pub const MACOS_KEY_KEYPAD_DECIMAL: u16 = 0x41;

// Key 0x42 does not seem to be mapped in macOS.

/// Mapped to evdev [`KEY_KPASTERISK`]
pub const MACOS_KEY_KEYPAD_MULTIPLY: u16 = 0x43;

// Key 0x44 does not seem to be mapped in macOS.

/// Mapped to evdev [`KEY_KPPLUS`]
pub const MACOS_KEY_KEYPAD_PLUS: u16 = 0x45;

// Key 0x46 does not seem to be mapped in macOS.

/// Mapped to evdev [`KEY_NUMLOCK`]
pub const MACOS_KEY_KEYPAD_CLEAR: u16 = 0x47;

/// Mapped to evdev [`KEY_VOLUMEUP`]
pub const MACOS_KEY_VOLUME_UP: u16 = 0x48;

/// Mapped to evdev [`KEY_VOLUMEDOWN`]
pub const MACOS_KEY_VOLUME_DOWN: u16 = 0x49;

/// Mapped to evdev [`KEY_MUTE`]
pub const MACOS_KEY_MUTE: u16 = 0x4A;

/// Mapped to evdev [`KEY_KPSLASH`]
pub const MACOS_KEY_KEYPAD_DIVIDE: u16 = 0x4B;

/// Mapped to evdev [`KEY_KPENTER`]
pub const MACOS_KEY_KEYPAD_ENTER: u16 = 0x4C;

// Key 0x4F does not seem to be mapped in macOS.

/// Mapped to evdev [`KEY_KPMINUS`]
pub const MACOS_KEY_KEYPAD_MINUS: u16 = 0x4E;

/// Mapped to evdev [`KEY_F18`]
pub const MACOS_KEY_F18: u16 = 0x4F;

/// Mapped to evdev [`KEY_F19`]
pub const MACOS_KEY_F19: u16 = 0x50;

/// Mapped to evdev [`KEY_KPEQUAL`]
pub const MACOS_KEY_KEYPAD_EQUALS: u16 = 0x51;

/// Mapped to evdev [`KEY_KP0`]
pub const MACOS_KEY_KEYPAD_0: u16 = 0x52;

/// Mapped to evdev [`KEY_KP1`]
pub const MACOS_KEY_KEYPAD_1: u16 = 0x53;

/// Mapped to evdev [`KEY_KP2`]
pub const MACOS_KEY_KEYPAD_2: u16 = 0x54;

/// Mapped to evdev [`KEY_KP3`]
pub const MACOS_KEY_KEYPAD_3: u16 = 0x55;

/// Mapped to evdev [`KEY_KP4`]
pub const MACOS_KEY_KEYPAD_4: u16 = 0x56;

/// Mapped to evdev [`KEY_KP5`]
pub const MACOS_KEY_KEYPAD_5: u16 = 0x57;

/// Mapped to evdev [`KEY_KP6`]
pub const MACOS_KEY_KEYPAD_6: u16 = 0x58;

/// Mapped to evdev [`KEY_KP7`]
pub const MACOS_KEY_KEYPAD_7: u16 = 0x59;

/// Mapped to evdev [`KEY_F20`]
pub const MACOS_KEY_F20: u16 = 0x5A;

/// Mapped to evdev [`KEY_KP8`]
pub const MACOS_KEY_KEYPAD_8: u16 = 0x5B;

/// Mapped to evdev [`KEY_KP9`]
pub const MACOS_KEY_KEYPAD_9: u16 = 0x5C;

/// Mapped to evdev [`KEY_YEN`]
pub const MACOS_KEY_YEN: u16 = 0x5D;

/// Mapped to evdev [`KEY_RO`]
pub const MACOS_KEY_UNDERSCORE: u16 = 0x5E;

/// Mapped to evdev [`KEY_KPCOMMA`]
pub const MACOS_KEY_KEYPAD_COMMA: u16 = 0x5F;

/// Mapped to evdev [`KEY_F5`]
pub const MACOS_KEY_F5: u16 = 0x60;

/// Mapped to evdev [`KEY_F6`]
pub const MACOS_KEY_F6: u16 = 0x61;

/// Mapped to evdev [`KEY_F7`]
pub const MACOS_KEY_F7: u16 = 0x62;

/// Mapped to evdev [`KEY_F3`]
pub const MACOS_KEY_F3: u16 = 0x63;

/// Mapped to evdev [`KEY_F8`]
pub const MACOS_KEY_F8: u16 = 0x64;

/// Mapped to evdev [`KEY_F9`]
pub const MACOS_KEY_F9: u16 = 0x65;

/// Mapped to evdev [`KEY_HANJA`]
pub const MACOS_KEY_EISU: u16 = 0x66;

/// Mapped to evdev [`KEY_F11`]
pub const MACOS_KEY_F11: u16 = 0x67;

/// Mapped to evdev [`KEY_KATAKANA`]
pub const MACOS_KEY_KANA: u16 = 0x68;

/// Mapped to evdev [`KEY_F13`]
pub const MACOS_KEY_F13: u16 = 0x69;

/// Mapped to evdev [`KEY_F16`]
pub const MACOS_KEY_F16: u16 = 0x6A;

/// Mapped to evdev [`KEY_F14`]
pub const MACOS_KEY_F14: u16 = 0x6B;

// Key 0x6C does not seem to be mapped in macOS.

/// Mapped to evdev [`KEY_F10`]
pub const MACOS_KEY_F10: u16 = 0x6D;

/// Mapped to evdev [`KEY_COMPOSE`]
pub const MACOS_KEY_CONTEXT_MENU: u16 = 0x6E;

/// Mapped to evdev [`KEY_F12`]
pub const MACOS_KEY_F12: u16 = 0x6F;

// Key 0x70 does not seem to be mapped in macOS.

/// Mapped to evdev [`KEY_F15`]
pub const MACOS_KEY_F15: u16 = 0x71;

/// Mapped to evdev [`KEY_INSERT`]
pub const MACOS_KEY_HELP: u16 = 0x72;

/// Mapped to evdev [`KEY_HOME`]
pub const MACOS_KEY_HOME: u16 = 0x73;

/// Mapped to evdev [`KEY_PAGEUP`]
pub const MACOS_KEY_PAGE_UP: u16 = 0x74;

/// Mapped to evdev [`KEY_DELETE`]
pub const MACOS_KEY_FORWARD_DELETE: u16 = 0x75;

/// Mapped to evdev [`KEY_F4`]
pub const MACOS_KEY_F4: u16 = 0x76;

/// Mapped to evdev [`KEY_END`]
pub const MACOS_KEY_END: u16 = 0x77;

/// Mapped to evdev [`KEY_F2`]
pub const MACOS_KEY_F2: u16 = 0x78;

/// Mapped to evdev [`KEY_PAGEDOWN`]
pub const MACOS_KEY_PAGE_DOWN: u16 = 0x79;

/// Mapped to evdev [`KEY_F1`]
pub const MACOS_KEY_F1: u16 = 0x7A;

/// Mapped to evdev [`KEY_LEFT`]
pub const MACOS_KEY_LEFT_ARROW: u16 = 0x7B;

/// Mapped to evdev [`KEY_RIGHT`]
pub const MACOS_KEY_RIGHT_ARROW: u16 = 0x7C;

/// Mapped to evdev [`KEY_DOWN`]
pub const MACOS_KEY_DOWN_ARROW: u16 = 0x7D;

/// Mapped to evdev [`KEY_UP`]
pub const MACOS_KEY_UP_ARROW: u16 = 0x7E;

/// Mapped to evdev [`KEY_RESERVED`]
pub const MACOS_KEY_INVALID: u16 = 0xFFFF;

/// Converts linux (evdev) scan code to macos scan code
///
/// Some evdev scan codes do not have an equivalent macOS scan code:
/// - [`KEY_HIRAGANA`] is mapped to [`MACOS_KEY_KANA`]
/// - [`KEY_HENKAN`] is mapped to [`MACOS_KEY_UNDERSCORE`]
/// - [`KEY_KATAKANAHIRAGANA`] is mapped to [`MACOS_KEY_KANA`]
/// - [`KEY_MUHENKAN`] is mapped to [`MACOS_KEY_KANA`]
/// - [`KEY_KPJPCOMMA`] is mapped to [`MACOS_KEY_KEYPAD_COMMA`]
/// - [`KEY_SYSRQ`] is mapped to [`MACOS_KEY_F13`]
/// - [`KEY_LINEFEED`] is mapped to [`MACOS_KEY_RETURN`]
/// - [`KEY_POWER`] is mapped to [`MACOS_KEY_EISU`]
/// - [`KEY_PAUSE`] is mapped to [`MACOS_KEY_F8`]
/// - [`KEY_HANGEUL`] is mapped to [`MACOS_KEY_GRAVE`]
///
/// Explicitly unmapped scan codes:
/// - [`KEY_KPPLUSMINUS`] is mapped to [`MACOS_KEY_INVALID`]
/// - [`KEY_SCALE`] is mapped to [`MACOS_KEY_INVALID`]
///
/// Macos reference: <https://github.com/phracker/MacOSX-SDKs/blob/master/MacOSX10.6.sdk/System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/HIToolbox.framework/Versions/A/Headers/Events.h>
///
/// Chromium reference: <https://chromium.googlesource.com/chromium/src/+/dff16958029d9a8fb9004351f72e961ed4143e83/ui/events/keycodes/dom/keycode_converter_data.inc>
pub fn linux_to_macos_scan_code(linux_scan_code: u16) -> u16 {
    match linux_scan_code {
        KEY_A => MACOS_KEY_A,
        KEY_S => MACOS_KEY_S,
        KEY_D => MACOS_KEY_D,
        KEY_F => MACOS_KEY_F,
        KEY_H => MACOS_KEY_H,
        KEY_G => MACOS_KEY_G,
        KEY_Z => MACOS_KEY_Z,
        KEY_X => MACOS_KEY_X,
        KEY_C => MACOS_KEY_C,
        KEY_V => MACOS_KEY_V,
        KEY_102ND => MACOS_KEY_ISO_SELECTION,
        KEY_B => MACOS_KEY_B,
        KEY_Q => MACOS_KEY_Q,
        KEY_W => MACOS_KEY_W,
        KEY_E => MACOS_KEY_E,
        KEY_R => MACOS_KEY_R,
        KEY_Y => MACOS_KEY_Y,
        KEY_T => MACOS_KEY_T,
        KEY_1 => MACOS_KEY_1,
        KEY_2 => MACOS_KEY_2,
        KEY_3 => MACOS_KEY_3,
        KEY_4 => MACOS_KEY_4,
        KEY_6 => MACOS_KEY_6,
        KEY_5 => MACOS_KEY_5,
        KEY_EQUAL => MACOS_KEY_EQUAL,
        KEY_9 => MACOS_KEY_9,
        KEY_7 => MACOS_KEY_7,
        KEY_MINUS => MACOS_KEY_MINUS,
        KEY_8 => MACOS_KEY_8,
        KEY_0 => MACOS_KEY_0,
        KEY_RIGHTBRACE => MACOS_KEY_RIGHT_BRACKET,
        KEY_O => MACOS_KEY_O,
        KEY_U => MACOS_KEY_U,
        KEY_LEFTBRACE => MACOS_KEY_LEFT_BRACKET,
        KEY_I => MACOS_KEY_I,
        KEY_P => MACOS_KEY_P,
        KEY_ENTER => MACOS_KEY_RETURN,
        KEY_L => MACOS_KEY_L,
        KEY_J => MACOS_KEY_J,
        KEY_APOSTROPHE => MACOS_KEY_QUOTE,
        KEY_K => MACOS_KEY_K,
        KEY_SEMICOLON => MACOS_KEY_SEMICOLON,
        KEY_BACKSLASH => MACOS_KEY_BACKSLASH,
        KEY_COMMA => MACOS_KEY_COMMA,
        KEY_SLASH => MACOS_KEY_SLASH,
        KEY_N => MACOS_KEY_N,
        KEY_M => MACOS_KEY_M,
        KEY_DOT => MACOS_KEY_PERIOD,
        KEY_TAB => MACOS_KEY_TAB,
        KEY_SPACE => MACOS_KEY_SPACE,
        KEY_GRAVE => MACOS_KEY_GRAVE,
        KEY_BACKSPACE => MACOS_KEY_DELETE,
        KEY_ESC => MACOS_KEY_ESCAPE,
        KEY_RIGHTMETA => MACOS_KEY_RIGHT_COMMAND,
        KEY_LEFTMETA => MACOS_KEY_COMMAND,
        KEY_LEFTSHIFT => MACOS_KEY_SHIFT,
        KEY_CAPSLOCK => MACOS_KEY_CAPS_LOCK,
        KEY_LEFTALT => MACOS_KEY_OPTION,
        KEY_LEFTCTRL => MACOS_KEY_CONTROL,
        KEY_RIGHTSHIFT => MACOS_KEY_RIGHT_SHIFT,
        KEY_RIGHTALT => MACOS_KEY_RIGHT_OPTION,
        KEY_RIGHTCTRL => MACOS_KEY_RIGHT_CONTROL,
        KEY_F17 => MACOS_KEY_F17,
        KEY_KPDOT => MACOS_KEY_KEYPAD_DECIMAL,
        KEY_KPASTERISK => MACOS_KEY_KEYPAD_MULTIPLY,
        KEY_KPPLUS => MACOS_KEY_KEYPAD_PLUS,
        KEY_NUMLOCK => MACOS_KEY_KEYPAD_CLEAR,
        KEY_VOLUMEUP => MACOS_KEY_VOLUME_UP,
        KEY_VOLUMEDOWN => MACOS_KEY_VOLUME_DOWN,
        KEY_MUTE => MACOS_KEY_MUTE,
        KEY_KPSLASH => MACOS_KEY_KEYPAD_DIVIDE,
        KEY_KPENTER => MACOS_KEY_KEYPAD_ENTER,
        KEY_KPMINUS => MACOS_KEY_KEYPAD_MINUS,
        KEY_F18 => MACOS_KEY_F18,
        KEY_F19 => MACOS_KEY_F19,
        KEY_KPEQUAL => MACOS_KEY_KEYPAD_EQUALS,
        KEY_KP0 => MACOS_KEY_KEYPAD_0,
        KEY_KP1 => MACOS_KEY_KEYPAD_1,
        KEY_KP2 => MACOS_KEY_KEYPAD_2,
        KEY_KP3 => MACOS_KEY_KEYPAD_3,
        KEY_KP4 => MACOS_KEY_KEYPAD_4,
        KEY_KP5 => MACOS_KEY_KEYPAD_5,
        KEY_KP6 => MACOS_KEY_KEYPAD_6,
        KEY_KP7 => MACOS_KEY_KEYPAD_7,
        KEY_F20 => MACOS_KEY_F20,
        KEY_KP8 => MACOS_KEY_KEYPAD_8,
        KEY_KP9 => MACOS_KEY_KEYPAD_9,
        KEY_YEN => MACOS_KEY_YEN,
        KEY_RO => MACOS_KEY_UNDERSCORE,
        KEY_KPCOMMA => MACOS_KEY_KEYPAD_COMMA,
        KEY_F5 => MACOS_KEY_F5,
        KEY_F6 => MACOS_KEY_F6,
        KEY_F7 => MACOS_KEY_F7,
        KEY_F3 => MACOS_KEY_F3,
        KEY_F8 => MACOS_KEY_F8,
        KEY_F9 => MACOS_KEY_F9,
        KEY_HANJA => MACOS_KEY_EISU,
        KEY_F11 => MACOS_KEY_F11,
        KEY_KATAKANA => MACOS_KEY_KANA,
        KEY_F13 => MACOS_KEY_F13,
        KEY_F16 => MACOS_KEY_F16,
        KEY_F14 => MACOS_KEY_F14,
        KEY_F10 => MACOS_KEY_F10,
        KEY_COMPOSE => MACOS_KEY_CONTEXT_MENU,
        KEY_F12 => MACOS_KEY_F12,
        KEY_F15 => MACOS_KEY_F15,
        KEY_INSERT => MACOS_KEY_HELP,
        KEY_HOME => MACOS_KEY_HOME,
        KEY_PAGEUP => MACOS_KEY_PAGE_UP,
        KEY_DELETE => MACOS_KEY_FORWARD_DELETE,
        KEY_F4 => MACOS_KEY_F4,
        KEY_END => MACOS_KEY_END,
        KEY_F2 => MACOS_KEY_F2,
        KEY_PAGEDOWN => MACOS_KEY_PAGE_DOWN,
        KEY_F1 => MACOS_KEY_F1,
        KEY_LEFT => MACOS_KEY_LEFT_ARROW,
        KEY_RIGHT => MACOS_KEY_RIGHT_ARROW,
        KEY_DOWN => MACOS_KEY_DOWN_ARROW,
        KEY_UP => MACOS_KEY_UP_ARROW,

        // Conflicted keys
        KEY_ZENKAKUHANKAKU => MACOS_KEY_GRAVE,
        KEY_HIRAGANA => MACOS_KEY_KANA,
        KEY_HENKAN => MACOS_KEY_UNDERSCORE,
        KEY_KATAKANAHIRAGANA => MACOS_KEY_KANA,
        KEY_MUHENKAN => MACOS_KEY_KANA,
        KEY_KPJPCOMMA => MACOS_KEY_KEYPAD_COMMA,
        KEY_SYSRQ => MACOS_KEY_F13,
        KEY_LINEFEED => MACOS_KEY_RETURN,
        KEY_POWER => MACOS_KEY_EISU,
        KEY_PAUSE => MACOS_KEY_F8,
        KEY_HANGEUL => MACOS_KEY_GRAVE,

        // Explicitly unmapped keys
        KEY_KPPLUSMINUS => MACOS_KEY_INVALID,
        KEY_SCALE => MACOS_KEY_INVALID,

        KEY_RESERVED => MACOS_KEY_INVALID,
        _ => linux_scan_code,
    }
}

/// Converts macos scan code to linux (evdev) scan code
///
/// Macos reference: <https://github.com/phracker/MacOSX-SDKs/blob/master/MacOSX10.6.sdk/System/Library/Frameworks/Carbon.framework/Versions/A/Frameworks/HIToolbox.framework/Versions/A/Headers/Events.h>
///
/// Chromium reference: <https://chromium.googlesource.com/chromium/src/+/dff16958029d9a8fb9004351f72e961ed4143e83/ui/events/keycodes/dom/keycode_converter_data.inc>
pub fn macos_to_linux_scan_code(macos_scan_code: u16) -> u16 {
    match macos_scan_code {
        MACOS_KEY_A => KEY_A,
        MACOS_KEY_S => KEY_S,
        MACOS_KEY_D => KEY_D,
        MACOS_KEY_F => KEY_F,
        MACOS_KEY_H => KEY_H,
        MACOS_KEY_G => KEY_G,
        MACOS_KEY_Z => KEY_Z,
        MACOS_KEY_X => KEY_X,
        MACOS_KEY_C => KEY_C,
        MACOS_KEY_V => KEY_V,
        MACOS_KEY_ISO_SELECTION => KEY_102ND,
        MACOS_KEY_B => KEY_B,
        MACOS_KEY_Q => KEY_Q,
        MACOS_KEY_W => KEY_W,
        MACOS_KEY_E => KEY_E,
        MACOS_KEY_R => KEY_R,
        MACOS_KEY_Y => KEY_Y,
        MACOS_KEY_T => KEY_T,
        MACOS_KEY_1 => KEY_1,
        MACOS_KEY_2 => KEY_2,
        MACOS_KEY_3 => KEY_3,
        MACOS_KEY_4 => KEY_4,
        MACOS_KEY_6 => KEY_6,
        MACOS_KEY_5 => KEY_5,
        MACOS_KEY_EQUAL => KEY_EQUAL,
        MACOS_KEY_9 => KEY_9,
        MACOS_KEY_7 => KEY_7,
        MACOS_KEY_MINUS => KEY_MINUS,
        MACOS_KEY_8 => KEY_8,
        MACOS_KEY_0 => KEY_0,
        MACOS_KEY_RIGHT_BRACKET => KEY_RIGHTBRACE,
        MACOS_KEY_O => KEY_O,
        MACOS_KEY_U => KEY_U,
        MACOS_KEY_LEFT_BRACKET => KEY_LEFTBRACE,
        MACOS_KEY_I => KEY_I,
        MACOS_KEY_P => KEY_P,
        MACOS_KEY_RETURN => KEY_ENTER,
        MACOS_KEY_L => KEY_L,
        MACOS_KEY_J => KEY_J,
        MACOS_KEY_QUOTE => KEY_APOSTROPHE,
        MACOS_KEY_K => KEY_K,
        MACOS_KEY_SEMICOLON => KEY_SEMICOLON,
        MACOS_KEY_BACKSLASH => KEY_BACKSLASH,
        MACOS_KEY_COMMA => KEY_COMMA,
        MACOS_KEY_SLASH => KEY_SLASH,
        MACOS_KEY_N => KEY_N,
        MACOS_KEY_M => KEY_M,
        MACOS_KEY_PERIOD => KEY_DOT,
        MACOS_KEY_TAB => KEY_TAB,
        MACOS_KEY_SPACE => KEY_SPACE,
        MACOS_KEY_GRAVE => KEY_GRAVE,
        MACOS_KEY_DELETE => KEY_BACKSPACE,
        MACOS_KEY_ESCAPE => KEY_ESC,
        MACOS_KEY_RIGHT_COMMAND => KEY_RIGHTMETA,
        MACOS_KEY_COMMAND => KEY_LEFTMETA,
        MACOS_KEY_SHIFT => KEY_LEFTSHIFT,
        MACOS_KEY_CAPS_LOCK => KEY_CAPSLOCK,
        MACOS_KEY_OPTION => KEY_LEFTALT,
        MACOS_KEY_CONTROL => KEY_LEFTCTRL,
        MACOS_KEY_RIGHT_SHIFT => KEY_RIGHTSHIFT,
        MACOS_KEY_RIGHT_OPTION => KEY_RIGHTALT,
        MACOS_KEY_RIGHT_CONTROL => KEY_RIGHTCTRL,
        MACOS_KEY_FUNCTION => KEY_RESERVED,
        MACOS_KEY_F17 => KEY_F17,
        MACOS_KEY_KEYPAD_DECIMAL => KEY_KPDOT,
        MACOS_KEY_KEYPAD_MULTIPLY => KEY_KPASTERISK,
        MACOS_KEY_KEYPAD_PLUS => KEY_KPPLUS,
        MACOS_KEY_KEYPAD_CLEAR => KEY_NUMLOCK,
        MACOS_KEY_VOLUME_UP => KEY_VOLUMEUP,
        MACOS_KEY_VOLUME_DOWN => KEY_VOLUMEDOWN,
        MACOS_KEY_MUTE => KEY_MUTE,
        MACOS_KEY_KEYPAD_DIVIDE => KEY_KPSLASH,
        MACOS_KEY_KEYPAD_ENTER => KEY_KPENTER,
        MACOS_KEY_KEYPAD_MINUS => KEY_KPMINUS,
        MACOS_KEY_F18 => KEY_F18,
        MACOS_KEY_F19 => KEY_F19,
        MACOS_KEY_KEYPAD_EQUALS => KEY_KPEQUAL,
        MACOS_KEY_KEYPAD_0 => KEY_KP0,
        MACOS_KEY_KEYPAD_1 => KEY_KP1,
        MACOS_KEY_KEYPAD_2 => KEY_KP2,
        MACOS_KEY_KEYPAD_3 => KEY_KP3,
        MACOS_KEY_KEYPAD_4 => KEY_KP4,
        MACOS_KEY_KEYPAD_5 => KEY_KP5,
        MACOS_KEY_KEYPAD_6 => KEY_KP6,
        MACOS_KEY_KEYPAD_7 => KEY_KP7,
        MACOS_KEY_F20 => KEY_F20,
        MACOS_KEY_KEYPAD_8 => KEY_KP8,
        MACOS_KEY_KEYPAD_9 => KEY_KP9,
        MACOS_KEY_YEN => KEY_YEN,
        MACOS_KEY_UNDERSCORE => KEY_RO,
        MACOS_KEY_KEYPAD_COMMA => KEY_KPCOMMA,
        MACOS_KEY_F5 => KEY_F5,
        MACOS_KEY_F6 => KEY_F6,
        MACOS_KEY_F7 => KEY_F7,
        MACOS_KEY_F3 => KEY_F3,
        MACOS_KEY_F8 => KEY_F8,
        MACOS_KEY_F9 => KEY_F9,
        MACOS_KEY_EISU => KEY_HANJA,
        MACOS_KEY_F11 => KEY_F11,
        MACOS_KEY_KANA => KEY_KATAKANA,
        MACOS_KEY_F13 => KEY_F13,
        MACOS_KEY_F16 => KEY_F16,
        MACOS_KEY_F14 => KEY_F14,
        MACOS_KEY_F10 => KEY_F10,
        MACOS_KEY_CONTEXT_MENU => KEY_COMPOSE,
        MACOS_KEY_F12 => KEY_F12,
        MACOS_KEY_F15 => KEY_F15,
        MACOS_KEY_HELP => KEY_INSERT,
        MACOS_KEY_HOME => KEY_HOME,
        MACOS_KEY_PAGE_UP => KEY_PAGEUP,
        MACOS_KEY_FORWARD_DELETE => KEY_DELETE,
        MACOS_KEY_F4 => KEY_F4,
        MACOS_KEY_END => KEY_END,
        MACOS_KEY_F2 => KEY_F2,
        MACOS_KEY_PAGE_DOWN => KEY_PAGEDOWN,
        MACOS_KEY_F1 => KEY_F1,
        MACOS_KEY_LEFT_ARROW => KEY_LEFT,
        MACOS_KEY_RIGHT_ARROW => KEY_RIGHT,
        MACOS_KEY_DOWN_ARROW => KEY_DOWN,
        MACOS_KEY_UP_ARROW => KEY_UP,

        MACOS_KEY_INVALID => KEY_RESERVED,
        _ => macos_scan_code,
    }
}

/// Mapped to evdev [`KEY_SYSRQ`]
pub const WINDOWS_KEY_PRINT_SCREEN: u16 = 0xE037;

/// This key seems ambiguous with [`WINDOWS_KEY_NUMLOCK_AND_CLEAR`]
/// Mapped to evdev [`KEY_PAUSE`] (or [`KEY_NUMLOCK`])
pub const WINDOWS_KEY_KEYBOARD_PAUSE: u16 = 0xE045;

/// Mapped to evdev [`KEY_INSERT`]
pub const WINDOWS_KEY_INSERT: u16 = 0xE052;

/// Mapped to evdev [`KEY_HOME`]
pub const WINDOWS_KEY_HOME: u16 = 0xE047;

/// Mapped to evdev [`KEY_PAGEUP`]
pub const WINDOWS_KEY_PAGE_UP: u16 = 0xE049;

/// Mapped to evdev [`KEY_DELETE`]
pub const WINDOWS_KEY_DELETE_FORWARD: u16 = 0xE053;

/// Mapped to evdev [`KEY_END`]
pub const WINDOWS_KEY_END: u16 = 0xE04F;

/// Mapped to evdev [`KEY_PAGEDOWN`]
pub const WINDOWS_KEY_PAGE_DOWN: u16 = 0xE051;

/// Mapped to evdev [`KEY_RIGHT`]
pub const WINDOWS_KEY_RIGHT_ARROW: u16 = 0xE04D;

/// Mapped to evdev [`KEY_LEFT`]
pub const WINDOWS_KEY_LEFT_ARROW: u16 = 0xE04B;

/// Mapped to evdev [`KEY_DOWN`]
pub const WINDOWS_KEY_DOWN_ARROW: u16 = 0xE050;

/// Mapped to evdev [`KEY_UP`]
pub const WINDOWS_KEY_UP_ARROW: u16 = 0xE048;

/// This key seems ambiguous with [`WINDOWS_KEY_KEYBOARD_PAUSE`]
/// Mapped to evdev [`KEY_NUMLOCK`] (or [`KEY_PAUSE`])
pub const WINDOWS_KEY_NUMLOCK_AND_CLEAR: u16 = 0xE045;

/// Mapped to evdev [`KEY_KPSLASH`]
pub const WINDOWS_KEY_FORWARD_SLASH: u16 = 0xE035;

/// Mapped to evdev [`KEY_KPENTER`]
pub const WINDOWS_KEY_KEYPAD_ENTER: u16 = 0xE01C;

/// Mapped to evdev [`KEY_COMPOSE`]
pub const WINDOWS_KEY_KEYBOARD_APPLICATION: u16 = 0xE05D;

/// Mapped to evdev [`KEY_KPEQUAL`]
pub const WINDOWS_KEY_KEYPAD_EQUALS: u16 = 0x0059;

/// Mapped to evdev [`KEY_F13`]
pub const WINDOWS_KEY_F13: u16 = 0x0064;

/// Mapped to evdev [`KEY_F14`]
pub const WINDOWS_KEY_F14: u16 = 0x0065;

/// Mapped to evdev [`KEY_F15`]
pub const WINDOWS_KEY_F15: u16 = 0x0066;

/// Mapped to evdev [`KEY_F16`]
pub const WINDOWS_KEY_F16: u16 = 0x0067;

/// Mapped to evdev [`KEY_F17`]
pub const WINDOWS_KEY_F17: u16 = 0x0068;

/// Mapped to evdev [`KEY_F18`]
pub const WINDOWS_KEY_F18: u16 = 0x0069;

/// Mapped to evdev [`KEY_F19`]
pub const WINDOWS_KEY_F19: u16 = 0x006A;

/// Mapped to evdev [`KEY_F20`]
pub const WINDOWS_KEY_F20: u16 = 0x006B;

/// Mapped to evdev [`KEY_F21`]
pub const WINDOWS_KEY_F21: u16 = 0x006C;

/// Mapped to evdev [`KEY_F22`]
pub const WINDOWS_KEY_F22: u16 = 0x006D;

/// Mapped to evdev [`KEY_F23`]
pub const WINDOWS_KEY_F23: u16 = 0x006E;

/// Mapped to evdev [`KEY_F24`] (or [`KEY_ZENKAKUHANKAKU`])
pub const WINDOWS_KEY_F24: u16 = 0x0076;

/// Mapped to evdev [`KEY_KPCOMMA`]
pub const WINDOWS_KEY_KEYPAD_COMMA: u16 = 0x007E;

/// Mapped to evdev [`KEY_RO`]
pub const WINDOWS_KEY_INTERNATIONAL_1: u16 = 0x0073;

/// Mapped to evdev [`KEY_KATAKANAHIRAGANA`]
pub const WINDOWS_KEY_INTERNATIONAL_2: u16 = 0x0070;

/// Mapped to evdev [`KEY_YEN`]
pub const WINDOWS_KEY_INTERNATIONAL_3: u16 = 0x007D;

/// Mapped to evdev [`KEY_HENKAN`]
pub const WINDOWS_KEY_INTERNATIONAL_4: u16 = 0x0079;

/// Mapped to evdev [`KEY_MUHENKAN`]
pub const WINDOWS_KEY_INTERNATIONAL_5: u16 = 0x007B;

/// Mapped to evdev [`KEY_KPJPCOMMA`]
pub const WINDOWS_KEY_INTERNATIONAL_6: u16 = 0x005C;

/// Mapped to evdev [`KEY_HANGEUL`]
pub const WINDOWS_KEY_LANG1: u16 = 0x0072;

/// Mapped to evdev [`KEY_HANJA`]
pub const WINDOWS_KEY_LANG2: u16 = 0x0071;

/// Mapped to evdev [`KEY_KATAKANA`]
pub const WINDOWS_KEY_LANG3: u16 = 0x0078;

/// Mapped to evdev [`KEY_HIRAGANA`]
pub const WINDOWS_KEY_LANG4: u16 = 0x0077;

/// Mapped to evdev [`KEY_ZENKAKUHANKAKU`] (or [`KEY_F24`])
pub const WINDOWS_KEY_LANG5: u16 = 0x0076;

/// Mapped to evdev [`KEY_LEFTMETA`]
pub const WINDOWS_KEY_LEFT_GUI: u16 = 0xE05B;

/// Mapped to evdev [`KEY_LEFTCTRL`]
pub const WINDOWS_KEY_LEFT_CONTROL: u16 = 0x001D;

/// Mapped to evdev [`KEY_RIGHTCTRL`]
pub const WINDOWS_KEY_RIGHT_CONTROL: u16 = 0xE01D;

/// Mapped to evdev [`KEY_LEFTALT`]
pub const WINDOWS_KEY_LEFT_ALT: u16 = 0x0038;

/// Mapped to evdev [`KEY_RIGHTALT`]
pub const WINDOWS_KEY_RIGHT_ALT: u16 = 0xE038;

/// Mapped to evdev [`KEY_RIGHTMETA`]
pub const WINDOWS_KEY_RIGHT_GUI: u16 = 0xE05C;

/// Mapped to evdev [`KEY_NEXTSONG`]
pub const WINDOWS_KEY_SCAN_NEXT_TRACK: u16 = 0xE019;

/// Mapped to evdev [`KEY_PREVIOUSSONG`]
pub const WINDOWS_KEY_SCAN_PREVIOUS_TRACK: u16 = 0xE010;

/// Mapped to evdev [`KEY_STOPCD`]
pub const WINDOWS_KEY_STOP: u16 = 0xE024;

/// Mapped to evdev [`KEY_PLAYPAUSE`]
pub const WINDOWS_KEY_PLAY_PAUSE: u16 = 0xE022;

/// Mapped to evdev [`KEY_MUTE`]
pub const WINDOWS_KEY_MUTE: u16 = 0xE020;

/// Mapped to evdev [`KEY_VOLUMEUP`]
pub const WINDOWS_KEY_VOLUME_INCREMENT: u16 = 0xE030;

/// Mapped to evdev [`KEY_VOLUMEDOWN`]
pub const WINDOWS_KEY_VOLUME_DECREMENT: u16 = 0xE02E;

/// Mapped to evdev [`KEY_CONFIG`]
pub const WINDOWS_KEY_AL_CONSUMER_CONTROL_CONFIGURATION: u16 = 0xE06D;

/// Mapped to evdev [`KEY_MAIL`]
pub const WINDOWS_KEY_AL_EMAIL_READER: u16 = 0xE06C;

/// Mapped to evdev [`KEY_CALC`]
pub const WINDOWS_KEY_AL_CALCULATOR: u16 = 0xE021;

/// Mapped to evdev [`KEY_FILE`]
pub const WINDOWS_KEY_AL_LOCAL_MACHINE_BROWSER: u16 = 0xE06B;

/// Mapped to evdev [`KEY_SEARCH`]
pub const WINDOWS_KEY_AC_SEARCH: u16 = 0xE065;

/// Mapped to evdev [`KEY_HOMEPAGE`]
pub const WINDOWS_KEY_AC_HOME: u16 = 0xE032;

/// Mapped to evdev [`KEY_BACK`]
pub const WINDOWS_KEY_AC_BACK: u16 = 0xE06A;

/// Mapped to evdev [`KEY_FORWARD`]
pub const WINDOWS_KEY_AC_FORWARD: u16 = 0xE069;

/// Mapped to evdev [`KEY_STOP`]
pub const WINDOWS_KEY_AC_STOP: u16 = 0xE068;

/// Mapped to evdev [`KEY_REFRESH`]
pub const WINDOWS_KEY_AC_REFRESH: u16 = 0xE067;

/// Mapped to evdev [`KEY_BOOKMARKS`]
pub const WINDOWS_KEY_AC_BOOKMARKS: u16 = 0xE066;

/// Converts linux (evdev) scan code to windows scan code
/// 
/// Some evdev scan codes do not have an equivalent Windows scan code:
/// - [`KEY_LINEFEED`] is mapped to enter (0x001C)
/// - [`KEY_MACRO`] is mapped to nothing (0x0000)
/// - [`KEY_KPPLUSMINUS`] is mapped to nothing (0x0000)
/// - [`KEY_SCALE`] is mapped to nothing (0x0000)
/// 
/// Windows reference is column "Scan 1 Make" in table from <https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input>
///
/// Chromium reference: <https://chromium.googlesource.com/chromium/src/+/dff16958029d9a8fb9004351f72e961ed4143e83/ui/events/keycodes/dom/keycode_converter_data.inc>
pub fn linux_to_windows_scan_code(linux_scan_code: u16) -> u16 {
    match linux_scan_code {
        // Windows does not seem to have KEY_LINEFEED scan code.
        KEY_LINEFEED => KEY_ENTER,
        // Windows does not seem to have KEY_MACRO scan code.
        KEY_MACRO => KEY_RESERVED,
        // Windows does not seem to have KEY_KPPLUSMINUS scan code.
        KEY_KPPLUSMINUS => KEY_RESERVED,
        // Windows does not seem to have KEY_SCALE scan code.
        KEY_SCALE => KEY_RESERVED,

        KEY_SYSRQ => WINDOWS_KEY_PRINT_SCREEN,
        KEY_PAUSE => WINDOWS_KEY_KEYBOARD_PAUSE,
        KEY_INSERT => WINDOWS_KEY_INSERT,
        KEY_HOME => WINDOWS_KEY_HOME,
        KEY_PAGEUP => WINDOWS_KEY_PAGE_UP,
        KEY_DELETE => WINDOWS_KEY_DELETE_FORWARD,
        KEY_END => WINDOWS_KEY_END,
        KEY_PAGEDOWN => WINDOWS_KEY_PAGE_DOWN,
        KEY_RIGHT => WINDOWS_KEY_RIGHT_ARROW,
        KEY_LEFT => WINDOWS_KEY_LEFT_ARROW,
        KEY_DOWN => WINDOWS_KEY_DOWN_ARROW,
        KEY_UP => WINDOWS_KEY_UP_ARROW,
        KEY_NUMLOCK => WINDOWS_KEY_NUMLOCK_AND_CLEAR,
        KEY_KPSLASH => WINDOWS_KEY_FORWARD_SLASH,
        KEY_KPENTER => WINDOWS_KEY_KEYPAD_ENTER,
        KEY_COMPOSE => WINDOWS_KEY_KEYBOARD_APPLICATION,
        KEY_KPEQUAL => WINDOWS_KEY_KEYPAD_EQUALS,
        KEY_F13 => WINDOWS_KEY_F13,
        KEY_F14 => WINDOWS_KEY_F14,
        KEY_F15 => WINDOWS_KEY_F15,
        KEY_F16 => WINDOWS_KEY_F16,
        KEY_F17 => WINDOWS_KEY_F17,
        KEY_F18 => WINDOWS_KEY_F18,
        KEY_F19 => WINDOWS_KEY_F19,
        KEY_F20 => WINDOWS_KEY_F20,
        KEY_F21 => WINDOWS_KEY_F21,
        KEY_F22 => WINDOWS_KEY_F22,
        KEY_F23 => WINDOWS_KEY_F23,
        KEY_F24 => WINDOWS_KEY_F24,
        KEY_KPCOMMA => WINDOWS_KEY_KEYPAD_COMMA,
        KEY_RO => WINDOWS_KEY_INTERNATIONAL_1,
        KEY_KATAKANAHIRAGANA => WINDOWS_KEY_INTERNATIONAL_2,
        KEY_YEN => WINDOWS_KEY_INTERNATIONAL_3,
        KEY_HENKAN => WINDOWS_KEY_INTERNATIONAL_4,
        KEY_MUHENKAN => WINDOWS_KEY_INTERNATIONAL_5,
        KEY_KPJPCOMMA => WINDOWS_KEY_INTERNATIONAL_6,
        KEY_HANGEUL => WINDOWS_KEY_LANG1,
        KEY_HANJA => WINDOWS_KEY_LANG2,
        KEY_KATAKANA => WINDOWS_KEY_LANG3,
        KEY_HIRAGANA => WINDOWS_KEY_LANG4,
        KEY_ZENKAKUHANKAKU => WINDOWS_KEY_LANG5,
        KEY_LEFTMETA => WINDOWS_KEY_LEFT_GUI,
        KEY_LEFTCTRL => WINDOWS_KEY_LEFT_CONTROL,
        KEY_RIGHTCTRL => WINDOWS_KEY_RIGHT_CONTROL,
        KEY_LEFTALT => WINDOWS_KEY_LEFT_ALT,
        KEY_RIGHTALT => WINDOWS_KEY_RIGHT_ALT,
        KEY_RIGHTMETA => WINDOWS_KEY_RIGHT_GUI,
        KEY_NEXTSONG => WINDOWS_KEY_SCAN_NEXT_TRACK,
        KEY_PREVIOUSSONG => WINDOWS_KEY_SCAN_PREVIOUS_TRACK,
        KEY_STOPCD => WINDOWS_KEY_STOP,
        KEY_PLAYPAUSE => WINDOWS_KEY_PLAY_PAUSE,
        KEY_MUTE => WINDOWS_KEY_MUTE,
        KEY_VOLUMEUP => WINDOWS_KEY_VOLUME_INCREMENT,
        KEY_VOLUMEDOWN => WINDOWS_KEY_VOLUME_DECREMENT,
        KEY_CONFIG => WINDOWS_KEY_AL_CONSUMER_CONTROL_CONFIGURATION,
        KEY_MAIL => WINDOWS_KEY_AL_EMAIL_READER,
        KEY_CALC => WINDOWS_KEY_AL_CALCULATOR,
        KEY_FILE => WINDOWS_KEY_AL_LOCAL_MACHINE_BROWSER,
        KEY_SEARCH => WINDOWS_KEY_AC_SEARCH,
        KEY_HOMEPAGE => WINDOWS_KEY_AC_HOME,
        KEY_BACK => WINDOWS_KEY_AC_BACK,
        KEY_FORWARD => WINDOWS_KEY_AC_FORWARD,
        KEY_STOP => WINDOWS_KEY_AC_STOP,
        KEY_REFRESH => WINDOWS_KEY_AC_REFRESH,
        KEY_BOOKMARKS => WINDOWS_KEY_AC_BOOKMARKS,

        _ => linux_scan_code,
    }
}

/// Converts windows scan code to linux (evdev) scan code
///
/// Only two windows scan codes are not mapped, because of a conflict:
/// - [`WINDOWS_KEY_KEYBOARD_PAUSE`] (0xE045), would be in conflict with WINDOWS_KEY_NUMLOCK_AND_CLEAR
/// - [`WINDOWS_KEY_F24`] (0x0076), would be in conflict with WINDOWS_KEY_LANG5
///
/// Windows reference is column "Scan 1 Make" in table from <https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input>
///
/// Chromium reference: <https://chromium.googlesource.com/chromium/src/+/dff16958029d9a8fb9004351f72e961ed4143e83/ui/events/keycodes/dom/keycode_converter_data.inc>
pub fn windows_to_linux_scan_code(windows_scan_code: u16) -> u16 {
    match windows_scan_code {
        WINDOWS_KEY_PRINT_SCREEN => KEY_SYSRQ,
        
        // WINDOWS_KEY_KEYBOARD_PAUSE not mapped because of scan code conflict with WINDOWS_KEY_NUMLOCK_AND_CLEAR
        // WINDOWS_KEY_KEYBOARD_PAUSE => KEY_PAUSE,
        
        WINDOWS_KEY_INSERT => KEY_INSERT,
        WINDOWS_KEY_HOME => KEY_HOME,
        WINDOWS_KEY_PAGE_UP => KEY_PAGEUP,
        WINDOWS_KEY_DELETE_FORWARD => KEY_DELETE,
        WINDOWS_KEY_END => KEY_END,
        WINDOWS_KEY_PAGE_DOWN => KEY_PAGEDOWN,
        WINDOWS_KEY_RIGHT_ARROW => KEY_RIGHT,
        WINDOWS_KEY_LEFT_ARROW => KEY_LEFT,
        WINDOWS_KEY_DOWN_ARROW => KEY_DOWN,
        WINDOWS_KEY_UP_ARROW => KEY_UP,

        // In conflict with WINDOWS_KEY_KEYBOARD_PAUSE
        WINDOWS_KEY_NUMLOCK_AND_CLEAR => KEY_NUMLOCK,

        WINDOWS_KEY_FORWARD_SLASH => KEY_KPSLASH,
        WINDOWS_KEY_KEYPAD_ENTER => KEY_KPENTER,
        WINDOWS_KEY_KEYBOARD_APPLICATION => KEY_COMPOSE,
        WINDOWS_KEY_KEYPAD_EQUALS => KEY_KPEQUAL,
        WINDOWS_KEY_F13 => KEY_F13,
        WINDOWS_KEY_F14 => KEY_F14,
        WINDOWS_KEY_F15 => KEY_F15,
        WINDOWS_KEY_F16 => KEY_F16,
        WINDOWS_KEY_F17 => KEY_F17,
        WINDOWS_KEY_F18 => KEY_F18,
        WINDOWS_KEY_F19 => KEY_F19,
        WINDOWS_KEY_F20 => KEY_F20,
        WINDOWS_KEY_F21 => KEY_F21,
        WINDOWS_KEY_F22 => KEY_F22,
        WINDOWS_KEY_F23 => KEY_F23,
        
        // WINDOWS_KEY_F24 not mapped because of scan code conflict with WINDOWS_KEY_LANG5
        // WINDOWS_KEY_F24 => KEY_F24,
 
        WINDOWS_KEY_KEYPAD_COMMA => KEY_KPCOMMA,
        WINDOWS_KEY_INTERNATIONAL_1 => KEY_RO,
        WINDOWS_KEY_INTERNATIONAL_2 => KEY_KATAKANAHIRAGANA,
        WINDOWS_KEY_INTERNATIONAL_3 => KEY_YEN,
        WINDOWS_KEY_INTERNATIONAL_4 => KEY_HENKAN,
        WINDOWS_KEY_INTERNATIONAL_5 => KEY_MUHENKAN,
        WINDOWS_KEY_INTERNATIONAL_6 => KEY_KPJPCOMMA,
        WINDOWS_KEY_LANG1 => KEY_HANGEUL,
        WINDOWS_KEY_LANG2 => KEY_HANJA,
        WINDOWS_KEY_LANG3 => KEY_KATAKANA,
        WINDOWS_KEY_LANG4 => KEY_HIRAGANA,

        // In conflict wiht WINDOWS_KEY_F24
        WINDOWS_KEY_LANG5 => KEY_ZENKAKUHANKAKU,

        WINDOWS_KEY_LEFT_GUI => KEY_LEFTMETA,
        WINDOWS_KEY_LEFT_CONTROL => KEY_LEFTCTRL,
        WINDOWS_KEY_RIGHT_CONTROL => KEY_RIGHTCTRL,
        WINDOWS_KEY_LEFT_ALT => KEY_LEFTALT,
        WINDOWS_KEY_RIGHT_ALT => KEY_RIGHTALT,
        WINDOWS_KEY_RIGHT_GUI => KEY_RIGHTMETA,
        WINDOWS_KEY_SCAN_NEXT_TRACK => KEY_NEXTSONG,
        WINDOWS_KEY_SCAN_PREVIOUS_TRACK => KEY_PREVIOUSSONG,
        WINDOWS_KEY_STOP => KEY_STOPCD,
        WINDOWS_KEY_PLAY_PAUSE => KEY_PLAYPAUSE,
        WINDOWS_KEY_MUTE => KEY_MUTE,
        WINDOWS_KEY_VOLUME_INCREMENT => KEY_VOLUMEUP,
        WINDOWS_KEY_VOLUME_DECREMENT => KEY_VOLUMEDOWN,
        WINDOWS_KEY_AL_CONSUMER_CONTROL_CONFIGURATION => KEY_CONFIG,
        WINDOWS_KEY_AL_EMAIL_READER => KEY_MAIL,
        WINDOWS_KEY_AL_CALCULATOR => KEY_CALC,
        WINDOWS_KEY_AL_LOCAL_MACHINE_BROWSER => KEY_FILE,
        WINDOWS_KEY_AC_SEARCH => KEY_SEARCH,
        WINDOWS_KEY_AC_HOME => KEY_HOMEPAGE,
        WINDOWS_KEY_AC_BACK => KEY_BACK,
        WINDOWS_KEY_AC_FORWARD => KEY_FORWARD,
        WINDOWS_KEY_AC_STOP => KEY_STOP,
        WINDOWS_KEY_AC_REFRESH => KEY_REFRESH,
        WINDOWS_KEY_AC_BOOKMARKS => KEY_BOOKMARKS,

        _ => windows_scan_code,
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_key_codes_in_range_works_for_basic_keys() {
        let basic_keys = get_key_codes_in_range(0, LAST_BASIC_KEY + 1);
        assert_eq!(basic_keys.len(), BASIC_KEYS_COUNT);
        let mut set_keys = std::collections::HashSet::new();
        set_keys.extend(basic_keys);
        assert_eq!(set_keys.len(), BASIC_KEYS_COUNT);
    }

    #[test]
    fn get_key_codes_in_range_works_for_basic_key_names() {
        let basic_keys = get_key_codes_in_range(0, LAST_BASIC_KEY + 1);
        for key_code in basic_keys {
            let name = key_code.code_name();
            let key_code_from_string = KeyCode::from(name);
            assert_eq!(key_code, key_code_from_string);
        }
    }

    #[test]
    fn get_key_codes_in_range_works_for_basic_mouse_buttons() {
        let basic_mouse_buttons = get_key_codes_in_range(0x110, 0x112 + 1);
        assert_eq!(basic_mouse_buttons.len(), 3);
        assert_eq!(basic_mouse_buttons[0], KeyCode::BtnLeft);
        assert_eq!(basic_mouse_buttons[1], KeyCode::BtnRight);
        assert_eq!(basic_mouse_buttons[2], KeyCode::BtnMiddle);
    }

    #[test]
    fn macos_and_linux_basic_scan_code_conversion_is_coherent() {
        for linux_key_code in get_basic_keyboard_key_codes() {
            let linux_scan_code = linux_key_code.clone() as u16;
            let macos_scan_code = linux_to_macos_scan_code(linux_scan_code);

            // Exceptions for conflicted macOS scan code
            if linux_key_code == KeyCode::KeyZenkakuHankaku {
                assert_eq!(macos_scan_code, MACOS_KEY_GRAVE);
                continue;
            } else if linux_key_code == KeyCode::KeyHiragana {
                assert_eq!(macos_scan_code, MACOS_KEY_KANA);
                continue;
            } else if linux_key_code == KeyCode::KeyHenkan {
                assert_eq!(macos_scan_code, MACOS_KEY_UNDERSCORE);
                continue;
            } else if linux_key_code == KeyCode::KeyKatakanaHiragana {
                assert_eq!(macos_scan_code, MACOS_KEY_KANA);
                continue;
            } else if linux_key_code == KeyCode::KeyMuhenkan {
                assert_eq!(macos_scan_code, MACOS_KEY_KANA);
                continue;
            } else if linux_key_code == KeyCode::KeyKPJPComma {
                assert_eq!(macos_scan_code, MACOS_KEY_KEYPAD_COMMA);
                continue;
            } else if linux_key_code == KeyCode::KeySysRQ {
                assert_eq!(macos_scan_code, MACOS_KEY_F13);
                continue;
            } else if linux_key_code == KeyCode::KeyLineFeed {
                assert_eq!(macos_scan_code, MACOS_KEY_RETURN);
                continue;
            } else if linux_key_code == KeyCode::KeyPower {
                assert_eq!(macos_scan_code, MACOS_KEY_EISU);
                continue;
            } else if linux_key_code == KeyCode::KeyPause {
                assert_eq!(macos_scan_code, MACOS_KEY_F8);
                continue;
            } else if linux_key_code == KeyCode::KeyHangeul {
                assert_eq!(macos_scan_code, MACOS_KEY_GRAVE);
                continue;
            }

            // Exceptions for keys available only on linux
            if linux_key_code == KeyCode::KeyKPPlusMinus {
                assert_eq!(macos_scan_code, MACOS_KEY_INVALID);
                continue;
            } else if linux_key_code == KeyCode::KeyScale {
                assert_eq!(macos_scan_code, MACOS_KEY_INVALID);
                continue;
            }

            assert_eq!(linux_scan_code, macos_to_linux_scan_code(macos_scan_code));
        }
    }

    #[test]
    fn windows_and_linux_basic_scan_code_conversion_is_coherent() {
        for linux_key_code in get_basic_keyboard_key_codes() {
            let linux_scan_code = linux_key_code.clone() as u16;

            // Exceptions for conflicted windows scan code
            if linux_key_code == KeyCode::KeyPause {
                let windows_scan_code = linux_to_windows_scan_code(linux_scan_code);
                assert_eq!(windows_scan_code, WINDOWS_KEY_KEYBOARD_PAUSE);
                assert_eq!(windows_scan_code, WINDOWS_KEY_NUMLOCK_AND_CLEAR);
                continue;
            } else if linux_key_code == KeyCode::KeyF24 {
                let windows_scan_code = linux_to_windows_scan_code(linux_scan_code);
                assert_eq!(windows_scan_code, WINDOWS_KEY_F24);
                assert_eq!(windows_scan_code, WINDOWS_KEY_LANG5);
                continue;
            }

            // Exceptions for keys available only on linux
            if linux_key_code == KeyCode::KeyLineFeed {
                let windows_scan_code = linux_to_windows_scan_code(linux_scan_code);
                assert_eq!(windows_scan_code, KEY_ENTER);
                continue;
            } else if linux_key_code == KeyCode::KeyMacro {
                let windows_scan_code = linux_to_windows_scan_code(linux_scan_code);
                assert_eq!(windows_scan_code, KEY_RESERVED);
                continue;
            } else if linux_key_code == KeyCode::KeyKPPlusMinus {
                let windows_scan_code = linux_to_windows_scan_code(linux_scan_code);
                assert_eq!(windows_scan_code, KEY_RESERVED);
                continue;
            } else if linux_key_code == KeyCode::KeyScale {
                let windows_scan_code = linux_to_windows_scan_code(linux_scan_code);
                assert_eq!(windows_scan_code, KEY_RESERVED);
                continue;
            }

            let windows_scan_code = linux_to_windows_scan_code(linux_scan_code);
            assert_eq!(linux_scan_code, windows_to_linux_scan_code(windows_scan_code));
        }
    }
}