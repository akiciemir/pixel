use std::ptr::{null, null_mut};
use std::sync::Once;

use windows_sys::Win32::Foundation::{COLORREF, HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    COLORONCOLOR, CreateSolidBrush, DEFAULT_GUI_FONT, DeleteObject, FillRect, FrameRect, GetDC,
    GetMonitorInfoW, GetStockObject, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    ReleaseDC, SRCCOPY, SelectObject, SetBkMode, SetStretchBltMode, SetTextColor, StretchBlt,
    TRANSPARENT, TextOutW,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_TOPMOST, LWA_ALPHA, RegisterClassW,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SetLayeredWindowAttributes, SetWindowDisplayAffinity,
    SetWindowPos, ShowWindow, WDA_EXCLUDEFROMCAPTURE, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::color::Rgb;

const RADIUS: i32 = 7;
const CELL: i32 = 9;
const PAD: i32 = 4;
const LABEL: i32 = 26;
const GAP: i32 = 24;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn colorref(c: Rgb) -> COLORREF {
    c.r as u32 | (c.g as u32) << 8 | (c.b as u32) << 16
}

/// Click-through topmost popup that shows a zoomed view of the pixels around the cursor.
pub struct Magnifier {
    hwnd: HWND,
}

impl Magnifier {
    pub fn create() -> Option<Magnifier> {
        static REGISTER: Once = Once::new();
        let class = wide("PixelMagnifier");
        unsafe {
            let instance = GetModuleHandleW(null());
            REGISTER.call_once(|| {
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(DefWindowProcW),
                    hInstance: instance,
                    lpszClassName: class.as_ptr(),
                    ..std::mem::zeroed()
                };
                RegisterClassW(&wc);
            });
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_LAYERED
                    | WS_EX_TRANSPARENT,
                class.as_ptr(),
                wide("Pixel magnifier").as_ptr(),
                WS_POPUP,
                -32000,
                -32000,
                1,
                1,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return None;
            }
            SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
            // The magnifier samples the screen, so it must never see itself.
            SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            Some(Magnifier { hwnd })
        }
    }

    /// Moves the popup beside the cursor (flipping near monitor edges) and repaints it.
    pub fn update(&self, x: i32, y: i32, color: Rgb) {
        unsafe {
            let scale = GetDpiForWindow(self.hwnd).max(96) as i32;
            let px = |v: i32| v * scale / 96;
            let cell = px(CELL);
            let zoom = cell * (2 * RADIUS + 1);
            let (w, h) = (zoom + 2 * px(PAD), zoom + 2 * px(PAD) + px(LABEL));
            let gap = px(GAP);

            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(
                MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST),
                &mut info,
            );
            let area = info.rcWork;
            let left = if x + gap + w > area.right {
                x - gap - w
            } else {
                x + gap
            };
            let top = if y + gap + h > area.bottom {
                y - gap - h
            } else {
                y + gap
            };
            SetWindowPos(self.hwnd, HWND_TOPMOST, left, top, w, h, SWP_NOACTIVATE);

            let dc = GetDC(self.hwnd);
            let screen = GetDC(null_mut());
            let fill = |rect: RECT, c: Rgb| {
                let brush = CreateSolidBrush(colorref(c));
                FillRect(dc, &rect, brush);
                DeleteObject(brush);
            };
            let frame = |rect: RECT, c: Rgb| {
                let brush = CreateSolidBrush(colorref(c));
                FrameRect(dc, &rect, brush);
                DeleteObject(brush);
            };
            fill(
                RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                },
                Rgb::new(0x1F, 0x1F, 0x25),
            );
            let pad = px(PAD);
            SetStretchBltMode(dc, COLORONCOLOR);
            StretchBlt(
                dc,
                pad,
                pad,
                zoom,
                zoom,
                screen,
                x - RADIUS,
                y - RADIUS,
                2 * RADIUS + 1,
                2 * RADIUS + 1,
                SRCCOPY,
            );
            ReleaseDC(null_mut(), screen);

            let c0 = pad + RADIUS * cell;
            let center = RECT {
                left: c0 - 1,
                top: c0 - 1,
                right: c0 + cell + 1,
                bottom: c0 + cell + 1,
            };
            let ring = color.readable_text();
            frame(center, ring);
            frame(
                RECT {
                    left: center.left - 1,
                    top: center.top - 1,
                    right: center.right + 1,
                    bottom: center.bottom + 1,
                },
                ring,
            );
            frame(
                RECT {
                    left: 0,
                    top: 0,
                    right: w,
                    bottom: h,
                },
                Rgb::new(0x3F, 0x3F, 0x46),
            );

            let label_top = pad + zoom + px(5);
            let sw = px(16);
            let swatch = RECT {
                left: pad,
                top: label_top,
                right: pad + sw,
                bottom: label_top + sw,
            };
            fill(swatch, color);
            frame(swatch, Rgb::new(0x71, 0x71, 0x7A));
            let old = SelectObject(dc, GetStockObject(DEFAULT_GUI_FONT));
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, colorref(Rgb::new(255, 255, 255)));
            let text: Vec<u16> = color.hex().encode_utf16().collect();
            TextOutW(
                dc,
                pad + sw + px(8),
                label_top + px(1),
                text.as_ptr(),
                text.len() as i32,
            );
            SelectObject(dc, old);
            ReleaseDC(self.hwnd, dc);
        }
    }
}

impl Drop for Magnifier {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.hwnd) };
    }
}
