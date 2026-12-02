use std::io;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU8, Ordering};

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, SetWindowsHookExW, UnhookWindowsHookEx,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN,
    WM_RBUTTONUP, WM_SYSKEYDOWN,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickEvent {
    Pick,
    Cancel,
}

const NONE: u8 = 0;
const PICK: u8 = 1;
const CANCEL: u8 = 2;

static EVENT: AtomicU8 = AtomicU8::new(NONE);
static LEFT_DOWN: AtomicBool = AtomicBool::new(false);
static NUDGE_X: AtomicI32 = AtomicI32::new(0);
static NUDGE_Y: AtomicI32 = AtomicI32::new(0);

/// Low-level mouse and keyboard hooks that swallow clicks and picking keys while installed.
/// They must be installed on the thread that runs the window message loop.
pub struct PickHooks {
    mouse: HHOOK,
    keyboard: HHOOK,
}

impl PickHooks {
    pub fn install() -> io::Result<PickHooks> {
        EVENT.store(NONE, Ordering::Relaxed);
        LEFT_DOWN.store(false, Ordering::Relaxed);
        NUDGE_X.store(0, Ordering::Relaxed);
        NUDGE_Y.store(0, Ordering::Relaxed);
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), module, 0);
            if mouse.is_null() {
                return Err(io::Error::last_os_error());
            }
            let keyboard = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), module, 0);
            if keyboard.is_null() {
                let err = io::Error::last_os_error();
                UnhookWindowsHookEx(mouse);
                return Err(err);
            }
            Ok(PickHooks { mouse, keyboard })
        }
    }

    pub fn take_event(&self) -> Option<PickEvent> {
        match EVENT.swap(NONE, Ordering::Relaxed) {
            PICK => Some(PickEvent::Pick),
            CANCEL => Some(PickEvent::Cancel),
            _ => None,
        }
    }

    pub fn take_nudge(&self) -> (i32, i32) {
        (
            NUDGE_X.swap(0, Ordering::Relaxed),
            NUDGE_Y.swap(0, Ordering::Relaxed),
        )
    }
}

impl Drop for PickHooks {
    fn drop(&mut self) {
        unsafe {
            UnhookWindowsHookEx(self.mouse);
            UnhookWindowsHookEx(self.keyboard);
        }
    }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        match wparam as u32 {
            WM_LBUTTONDOWN => {
                LEFT_DOWN.store(true, Ordering::Relaxed);
                return 1;
            }
            // Acting on release keeps the matching button-up away from the window below.
            WM_LBUTTONUP if LEFT_DOWN.swap(false, Ordering::Relaxed) => {
                EVENT.store(PICK, Ordering::Relaxed);
                return 1;
            }
            WM_RBUTTONDOWN => return 1,
            WM_RBUTTONUP => {
                EVENT.store(CANCEL, Ordering::Relaxed);
                return 1;
            }
            _ => {}
        }
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) }.vkCode as u16;
        let down = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        let step = if unsafe { GetAsyncKeyState(i32::from(VK_SHIFT)) } < 0 {
            10
        } else {
            1
        };
        let nudge = |dx, dy| {
            NUDGE_X.fetch_add(dx, Ordering::Relaxed);
            NUDGE_Y.fetch_add(dy, Ordering::Relaxed);
        };
        // Picking keys are swallowed on both press and release; only presses act.
        match (key, down) {
            (VK_ESCAPE, true) => EVENT.store(CANCEL, Ordering::Relaxed),
            (VK_RETURN | VK_SPACE, true) => EVENT.store(PICK, Ordering::Relaxed),
            (VK_LEFT, true) => nudge(-step, 0),
            (VK_RIGHT, true) => nudge(step, 0),
            (VK_UP, true) => nudge(0, -step),
            (VK_DOWN, true) => nudge(0, step),
            (VK_ESCAPE | VK_RETURN | VK_SPACE | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN, false) => {}
            _ => return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) },
        }
        return 1;
    }
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}
