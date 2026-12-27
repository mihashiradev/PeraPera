use super::OnKey;
use std::ptr::null_mut;
use std::sync::Mutex;
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{CloseHandle, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::{IsUserAnAdmin, ShellExecuteW};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Marks our own key presses so they are not taken for the user's.
const SIGNATURE: usize = 0x5045_5241;
/// The extra left Ctrl that Windows adds to AltGr.
const ALTGR_CTRL_SCAN: u32 = 0x21d;

static ON_KEY: Mutex<Option<OnKey>> = Mutex::new(None);

pub fn accessibility_granted(_ask: bool) -> bool {
    true
}

/// Windows hides keys from us and drops our input when an elevated window is focused,
/// unless we are elevated too.
pub fn elevated() -> Option<bool> {
    // SAFETY: no preconditions.
    Some(unsafe { IsUserAnAdmin() } != 0)
}

/// Starts an elevated copy that waits for this process to quit. Blocks while the system asks
/// the user; `false` if they refused.
pub fn restart_elevated() -> bool {
    use std::os::windows::ffi::OsStrExt;

    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let args: Vec<u16> = format!("{}{}\0", super::REPLACES, std::process::id())
        .encode_utf16()
        .collect();
    // SAFETY: both strings are null-terminated and outlive the call.
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            w!("runas"),
            exe.as_ptr(),
            args.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    result as usize > 32 // the documented success check
}

/// Two copies cannot run at once, so let the previous one quit first.
pub fn wait_for_predecessor(pid: u32) {
    // SAFETY: the handle is checked and closed here.
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !process.is_null() {
            WaitForSingleObject(process, 10_000);
            CloseHandle(process);
        }
    }
}

/// Listens to the keyboard on this thread. Does not return.
pub fn listen(on_key: OnKey) {
    *ON_KEY.lock().unwrap() = Some(on_key);
    // SAFETY: a plain hook installation; the system needs the message loop to call it.
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        if SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), module, 0).is_null() {
            eprintln!("failed to hook the keyboard");
            return;
        }
        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {}
    }
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let event = &*(lparam as *const KBDLLHOOKSTRUCT);
        let altgr = event.vkCode == VK_LCONTROL as u32 && event.scanCode == ALTGR_CTRL_SCAN;
        if event.dwExtraInfo != SIGNATURE && !altgr {
            let down = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let name = key_name(event.vkCode as u16);
            if let Some(on_key) = ON_KEY.lock().unwrap().as_mut() {
                if on_key(&name, down, mouse_clicked()) {
                    return 1;
                }
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// Whether a mouse button is down now or was pressed since the previous call.
pub fn mouse_clicked() -> bool {
    // Poll every button without short-circuiting: polling resets the "pressed" mark.
    // SAFETY: no preconditions.
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON]
        .map(|b| unsafe { GetAsyncKeyState(b as i32) } != 0)
        .contains(&true)
}

/// With Ctrl or Alt held, a typed letter would become a command.
pub fn modifiers_down() -> bool {
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .iter()
        // SAFETY: no preconditions.
        .any(|&k| unsafe { GetAsyncKeyState(k as i32) } < 0)
}

/// The window that will receive the input.
pub fn focus() -> isize {
    // SAFETY: no preconditions.
    unsafe { GetForegroundWindow() as isize }
}

/// Erases `back` characters and types `text` in one batch, so other key presses cannot get in between.
pub fn type_text(back: usize, text: &str) {
    let key = |vk: u16, scan: u16, flags: u32| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: SIGNATURE,
            },
        },
    };
    let mut inputs = Vec::with_capacity((back + text.len()) * 2);
    for _ in 0..back {
        inputs.push(key(VK_BACK, 0x0e, 0));
        inputs.push(key(VK_BACK, 0x0e, KEYEVENTF_KEYUP));
    }
    for unit in text.encode_utf16() {
        inputs.push(key(0, unit, KEYEVENTF_UNICODE));
        inputs.push(key(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
    if !inputs.is_empty() {
        // SAFETY: the pointer and length belong to the same vector.
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                size_of::<INPUT>() as i32,
            )
        };
    }
}

fn key_name(vk: u16) -> String {
    let name = match vk {
        VK_LCONTROL | VK_CONTROL => "ctrl_left",
        VK_RCONTROL => "ctrl_right",
        VK_LMENU | VK_MENU => "alt_left",
        VK_RMENU => "alt_right",
        VK_LSHIFT | VK_SHIFT => "shift_left",
        VK_RSHIFT => "shift_right",
        VK_LWIN => "meta_left",
        VK_RWIN => "meta_right",
        VK_ESCAPE => "escape",
        VK_SPACE => "space",
        VK_RETURN => "enter",
        VK_TAB => "tab",
        VK_BACK => "backspace",
        VK_INSERT => "insert",
        VK_DELETE => "delete",
        VK_HOME => "home",
        VK_END => "end",
        VK_PRIOR => "page_up",
        VK_NEXT => "page_down",
        VK_UP => "up",
        VK_DOWN => "down",
        VK_LEFT => "left",
        VK_RIGHT => "right",
        VK_CAPITAL => "caps_lock",
        VK_SCROLL => "scroll_lock",
        VK_NUMLOCK => "num_lock",
        VK_PAUSE => "pause",
        VK_SNAPSHOT => "print_screen",
        VK_APPS => "menu",
        VK_OEM_3 => "`",
        VK_OEM_MINUS => "-",
        VK_OEM_PLUS => "=",
        VK_OEM_4 => "[",
        VK_OEM_6 => "]",
        VK_OEM_5 => "\\",
        VK_OEM_1 => ";",
        VK_OEM_7 => "'",
        VK_OEM_COMMA => ",",
        VK_OEM_PERIOD => ".",
        VK_OEM_2 => "/",
        _ => "",
    };
    if !name.is_empty() {
        return name.into();
    }
    match vk {
        VK_0..=VK_9 | VK_A..=VK_Z => char::from(vk as u8).to_ascii_lowercase().into(),
        VK_F1..=VK_F24 => format!("f{}", vk - VK_F1 + 1),
        VK_NUMPAD0..=VK_NUMPAD9 => format!("num_{}", vk - VK_NUMPAD0),
        _ => format!("key_{vk}"),
    }
}
