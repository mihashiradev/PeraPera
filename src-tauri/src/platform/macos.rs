use super::OnKey;
use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::runloop::{kCFRunLoopCommonModes, kCFRunLoopDefaultMode, CFRunLoop};
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::event::{
    CGEvent, CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType, CallbackResult, EventField,
};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use objc2_app_kit::NSWorkspace;
use std::sync::Mutex;
use std::time::Duration;

/// Marks our own key presses so they are not taken for the user's.
const SIGNATURE: i64 = 0x5045_5241;
const BACKSPACE: u16 = 51;
/// The system accepts no more than this per event.
const MAX_UTF16: usize = 20;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: CFStringRef;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
    fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
}

/// Without Accessibility we can neither hear keys nor type.
pub fn accessibility_granted(ask: bool) -> bool {
    // SAFETY: the key is a system constant and the dictionary outlives the call.
    unsafe {
        let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
        let options = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::from(ask))]);
        AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef())
    }
}

/// macOS has no such notion: Accessibility covers every app.
pub fn elevated() -> Option<bool> {
    None
}

pub fn restart_elevated() -> bool {
    false
}

pub fn wait_for_predecessor(_pid: u32) {}

/// Listens to the keyboard on this thread. Does not return.
pub fn listen(on_key: OnKey) {
    accessibility_granted(true);
    let on_key = std::sync::Arc::new(Mutex::new(on_key));
    let tap = loop {
        let on_key = on_key.clone();
        let tap = CGEventTap::new(
            CGEventTapLocation::Session,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::Default,
            vec![
                CGEventType::KeyDown,
                CGEventType::KeyUp,
                CGEventType::FlagsChanged,
            ],
            move |_, kind, event| {
                if handle(&mut on_key.lock().unwrap(), kind, event) {
                    CallbackResult::Drop
                } else {
                    CallbackResult::Keep
                }
            },
        );
        match tap {
            Ok(tap) => break tap,
            // No permission yet: wait until it is granted.
            Err(()) => std::thread::sleep(Duration::from_secs(1)),
        }
    };
    let Ok(source) = tap.mach_port().create_runloop_source(0) else {
        eprintln!("failed to hook the keyboard");
        return;
    };
    // SAFETY: the modes are system constants.
    let (common, default) = unsafe { (kCFRunLoopCommonModes, kCFRunLoopDefaultMode) };
    CFRunLoop::get_current().add_source(&source, common);
    loop {
        // The system disables a tap that once answered too slowly. Enable it again.
        tap.enable();
        CFRunLoop::run_in_mode(default, Duration::from_secs(1), false);
    }
}

fn handle(on_key: &mut OnKey, kind: CGEventType, event: &CGEvent) -> bool {
    if event.get_integer_value_field(EventField::EVENT_SOURCE_USER_DATA) == SIGNATURE {
        return false;
    }
    let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u16;
    let down = match kind {
        CGEventType::KeyDown => true,
        CGEventType::KeyUp => false,
        CGEventType::FlagsChanged => match modifier_bit(code) {
            Some(bit) => event.get_flags().bits() & bit != 0,
            None => return false,
        },
        _ => return false,
    };
    on_key(&key_name(code), down, mouse_clicked())
}

pub fn mouse_clicked() -> bool {
    // SAFETY: no preconditions; 0 is the combined session state.
    (0..3).any(|button| unsafe { CGEventSourceButtonState(0, button) })
}

/// Our events clear modifiers explicitly, so held keys do not matter.
pub fn modifiers_down() -> bool {
    false
}

/// The app that will receive the input.
pub fn focus() -> isize {
    NSWorkspace::sharedWorkspace()
        .frontmostApplication()
        .map_or(0, |app| app.processIdentifier() as isize)
}

pub fn type_text(back: usize, text: &str) {
    let Ok(source) = CGEventSource::new(CGEventSourceStateID::Private) else {
        return;
    };
    let post = |code: u16, down: bool, text: &[u16]| {
        if let Ok(event) = CGEvent::new_keyboard_event(source.clone(), code, down) {
            event.set_flags(CGEventFlags::empty());
            event.set_integer_value_field(EventField::EVENT_SOURCE_USER_DATA, SIGNATURE);
            if !text.is_empty() {
                event.set_string_from_utf16_unchecked(text);
            }
            event.post(CGEventTapLocation::Session);
        }
    };
    for _ in 0..back {
        post(BACKSPACE, true, &[]);
        post(BACKSPACE, false, &[]);
    }
    let mut chunk = Vec::with_capacity(MAX_UTF16);
    let flush = |chunk: &mut Vec<u16>| {
        if !chunk.is_empty() {
            post(0, true, chunk);
            post(0, false, chunk);
            chunk.clear();
        }
    };
    for c in text.chars() {
        // Do not split a surrogate pair.
        if chunk.len() + c.len_utf16() > MAX_UTF16 {
            flush(&mut chunk);
        }
        chunk.extend_from_slice(c.encode_utf16(&mut [0; 2]));
    }
    flush(&mut chunk);
}

/// Bits that tell which of the two keys is pressed (IOLLEvent.h).
fn modifier_bit(code: u16) -> Option<u64> {
    Some(match code {
        59 => 0x1,
        56 => 0x2,
        60 => 0x4,
        55 => 0x8,
        54 => 0x10,
        58 => 0x20,
        61 => 0x40,
        62 => 0x2000,
        63 => 0x80_0000,
        _ => return None,
    })
}

#[rustfmt::skip]
fn key_name(code: u16) -> String {
    let name = match code {
        59 => "ctrl_left", 62 => "ctrl_right", 58 => "alt_left", 61 => "alt_right",
        56 => "shift_left", 60 => "shift_right", 55 => "meta_left", 54 => "meta_right", 63 => "fn",
        53 => "escape", 49 => "space", 36 => "enter", 48 => "tab", 51 => "backspace",
        114 => "insert", 117 => "delete", 115 => "home", 119 => "end", 116 => "page_up", 121 => "page_down",
        126 => "up", 125 => "down", 123 => "left", 124 => "right",
        122 => "f1", 120 => "f2", 99 => "f3", 118 => "f4", 96 => "f5", 97 => "f6", 98 => "f7", 100 => "f8",
        101 => "f9", 109 => "f10", 103 => "f11", 111 => "f12", 105 => "f13", 107 => "f14", 113 => "f15",
        106 => "f16", 64 => "f17", 79 => "f18", 80 => "f19", 90 => "f20",
        0 => "a", 11 => "b", 8 => "c", 2 => "d", 14 => "e", 3 => "f", 5 => "g", 4 => "h", 34 => "i",
        38 => "j", 40 => "k", 37 => "l", 46 => "m", 45 => "n", 31 => "o", 35 => "p", 12 => "q", 15 => "r",
        1 => "s", 17 => "t", 32 => "u", 9 => "v", 13 => "w", 7 => "x", 16 => "y", 6 => "z",
        29 => "0", 18 => "1", 19 => "2", 20 => "3", 21 => "4", 23 => "5", 22 => "6", 26 => "7", 28 => "8", 25 => "9",
        50 => "`", 27 => "-", 24 => "=", 33 => "[", 30 => "]", 42 => "\\", 41 => ";", 39 => "'",
        43 => ",", 47 => ".", 44 => "/",
        _ => return format!("key_{code}"),
    };
    name.into()
}
