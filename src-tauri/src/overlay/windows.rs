use super::draw::{draw, Frame};
use crate::settings::Anchor;
use std::ptr::{null, null_mut};
use tauri::AppHandle;
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// A layered window: click-through, never activated, absent from the taskbar.
pub struct Window {
    hwnd: HWND,
    shown: bool,
}

impl Window {
    pub fn new(_app: &AppHandle) -> Window {
        // SAFETY: the class and window get valid strings and live on this thread.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(null());
            let class = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: instance,
                lpszClassName: w!("PeraPeraOverlay"),
                ..std::mem::zeroed()
            };
            // Registering again fails, which is fine: the class already exists.
            RegisterClassW(&class);
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW
                    | WS_EX_TOPMOST,
                w!("PeraPeraOverlay"),
                w!("PeraPera"),
                WS_POPUP,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            )
        };
        Window { hwnd, shown: false }
    }

    pub fn present(&mut self, frame: Frame, anchor: Anchor) {
        // SAFETY: every handle is created and freed here, and the buffer size matches the bitmap.
        unsafe {
            let mut msg = std::mem::zeroed();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }

            let (area, scale) = screen();
            let map = draw(&frame, scale);
            let (w, h) = (map.width() as i32, map.height() as i32);
            let margin = super::MARGIN * scale as f64;
            let (fx, fy) = anchor.factors();
            let along = |from: i32, to: i32, size: i32, f: f64| {
                (from as f64 + margin + ((to - from - size) as f64 - 2.0 * margin) * f).round()
                    as i32
            };
            let pos = POINT {
                x: along(area.left, area.right, w, fx),
                y: along(area.top, area.bottom, h, fy),
            };

            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w,
                    biHeight: -h, // top-down rows
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..std::mem::zeroed()
                },
                ..std::mem::zeroed()
            };
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if !bitmap.is_null() {
                let out = std::slice::from_raw_parts_mut(bits as *mut u8, map.data().len());
                for (o, p) in out.as_chunks_mut().0.iter_mut().zip(map.pixels()) {
                    *o = [p.blue(), p.green(), p.red(), p.alpha()];
                }
                let old = SelectObject(dc, bitmap);
                let blend = BLENDFUNCTION {
                    BlendOp: AC_SRC_OVER as u8,
                    BlendFlags: 0,
                    SourceConstantAlpha: 255,
                    AlphaFormat: AC_SRC_ALPHA as u8,
                };
                UpdateLayeredWindow(
                    self.hwnd,
                    null_mut(),
                    &pos,
                    &SIZE { cx: w, cy: h },
                    dc,
                    &POINT { x: 0, y: 0 },
                    0,
                    &blend,
                    ULW_ALPHA,
                );
                SelectObject(dc, old);
                DeleteObject(bitmap);
            }
            DeleteDC(dc);

            if !self.shown {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                self.shown = true;
            }
        }
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: the window was created by this same thread.
        unsafe { DestroyWindow(self.hwnd) };
    }
}

/// Work area and scale of the monitor under the cursor.
unsafe fn screen() -> (RECT, f32) {
    let mut cursor = POINT { x: 0, y: 0 };
    GetCursorPos(&mut cursor);
    let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTOPRIMARY);
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..std::mem::zeroed()
    };
    GetMonitorInfoW(monitor, &mut info);
    let (mut dpi, mut dpi_y) = (96, 96);
    GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
    (info.rcWork, dpi as f32 / 96.0)
}
