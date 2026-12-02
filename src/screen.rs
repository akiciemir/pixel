use std::ptr::null_mut;

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::{CLR_INVALID, GetDC, GetPixel, ReleaseDC};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

use crate::color::Rgb;

pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

pub fn set_cursor_pos(x: i32, y: i32) {
    unsafe { SetCursorPos(x, y) };
}

pub fn pixel(x: i32, y: i32) -> Rgb {
    unsafe {
        let screen = GetDC(null_mut());
        let c = GetPixel(screen, x, y);
        ReleaseDC(null_mut(), screen);
        if c == CLR_INVALID {
            return Rgb::new(0, 0, 0);
        }
        Rgb::new(c as u8, (c >> 8) as u8, (c >> 16) as u8)
    }
}
