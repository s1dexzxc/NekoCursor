use std::sync::atomic::{AtomicBool, Ordering};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateBitmap, DeleteObject, GetMonitorInfoW, MonitorFromPoint, BLENDFUNCTION, HBRUSH, HDC,
    MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN};
use windows::Win32::UI::WindowsAndMessaging::*;
use crate::renderer::Surface;

static CURSOR_CHANGED: AtomicBool = AtomicBool::new(false);

pub fn cursor_pos() -> POINT {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    p
}

pub fn scale_at(p: POINT) -> f64 {
    unsafe {
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut x = 96u32;
        let mut y = 96u32;
        if GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y).is_ok() && x > 0 {
            x as f64 / 96.0
        } else {
            1.0
        }
    }
}

pub fn work_area(p: POINT) -> (f64, f64, f64, f64) {
    unsafe {
        let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(m, &mut info).as_bool() {
            (info.rcWork.left as f64, info.rcWork.top as f64, info.rcWork.right as f64, info.rcWork.bottom as f64)
        } else {
            (0.0, 0.0, 1920.0, 1080.0)
        }
    }
}

pub fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

pub fn mouse_swapped() -> bool {
    unsafe { GetSystemMetrics(SM_SWAPBUTTON) != 0 }
}

pub fn last_input_time() -> u32 {
    unsafe {
        let mut li = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        let _ = GetLastInputInfo(&mut li);
        li.dwTime
    }
}

pub fn cursor_busy() -> bool {
    unsafe {
        let mut ci = CURSORINFO { cbSize: std::mem::size_of::<CURSORINFO>() as u32, ..Default::default() };
        if GetCursorInfo(&mut ci).is_err() { return false; }
        let wait = LoadCursorW(HINSTANCE::default(), IDC_WAIT).unwrap_or_default();
        let start = LoadCursorW(HINSTANCE::default(), IDC_APPSTARTING).unwrap_or_default();
        ci.hCursor == wait || ci.hCursor == start
    }
}

pub fn in_menu() -> bool {
    unsafe {
        let mut gt = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        GetGUIThreadInfo(0, &mut gt).is_ok() && (gt.flags.0 & 0x14) != 0
    }
}

pub fn fullscreen_game() -> bool {
    unsafe {
        SHQueryUserNotificationState().map_or(false, |s| s == QUNS_RUNNING_D3D_FULL_SCREEN)
    }
}

pub fn replace_pointer(dot: bool, scale: f64) {
    unsafe {
        let ids = [OCR_NORMAL, OCR_APPSTARTING];
        for id in ids {
            let icon = make_dot_cursor(dot, scale);
            if !icon.is_invalid() {
                if SetSystemCursor(HCURSOR(icon.0), id).is_err() {
                    let _ = DestroyIcon(icon);
                }
            }
        }
        CURSOR_CHANGED.store(true, Ordering::SeqCst);
    }
}

pub fn restore_pointer(force: bool) {
    if !force && !CURSOR_CHANGED.load(Ordering::SeqCst) { return; }
    unsafe {
        let _ = SystemParametersInfoW(SPI_SETCURSORS, 0, None, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
    CURSOR_CHANGED.store(false, Ordering::SeqCst);
}

unsafe fn make_dot_cursor(dot: bool, scale: f64) -> HICON {
    let n = GetSystemMetrics(SM_CXCURSOR).max(32);
    let mut pixels = vec![0u8; (n * n * 4) as usize];
    if dot {
        let r = 4.5 * scale as f32;
        let q = r - 1.5 * scale as f32;
        let m = n as f32 * 0.5;
        for y in 0..n {
            for x in 0..n {
                let d = (x as f32 + 0.5 - m).hypot(y as f32 + 0.5 - m);
                let idx = ((y * n + x) * 4) as usize;
                if d <= q {
                    pixels[idx] = 64; pixels[idx + 1] = 64; pixels[idx + 2] = 64; pixels[idx + 3] = 255;
                } else if d <= r {
                    pixels[idx] = 255; pixels[idx + 1] = 255; pixels[idx + 2] = 255; pixels[idx + 3] = 255;
                }
            }
        }
    }
    let row = ((n + 15) / 16 * 2) as usize;
    let mask = vec![255u8; row * n as usize];
    let h_mask = CreateBitmap(n, n, 1, 1, Some(mask.as_ptr() as *const _));
    let h_color = CreateBitmap(n, n, 1, 32, Some(pixels.as_ptr() as *const _));
    let info = ICONINFO {
        fIcon: false.into(),
        xHotspot: (n / 2) as u32,
        yHotspot: (n / 2) as u32,
        hbmMask: h_mask,
        hbmColor: h_color,
    };
    let icon = CreateIconIndirect(&info).unwrap_or_default();
    let _ = DeleteObject(h_mask);
    let _ = DeleteObject(h_color);
    icon
}

pub struct VolumeReader {
    enumr: Option<IMMDeviceEnumerator>,
}

impl VolumeReader {
    pub fn new() -> Self {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let enumr = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok();
            Self { enumr }
        }
    }
    pub fn read(&mut self) -> Option<f32> {
        unsafe {
            let e = self.enumr.as_ref()?;
            let dev = e.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
            let vol: IAudioEndpointVolume = dev.Activate(CLSCTX_ALL, None).ok()?;
            let mute = vol.GetMute().ok()?.as_bool();
            let level = vol.GetMasterVolumeLevelScalar().ok()?;
            Some(if mute { 0.0 } else { level })
        }
    }
}

pub struct LayeredWindow {
    pub hwnd: HWND,
    pub surface: Option<Surface>,
}

impl LayeredWindow {
    pub fn new(clickable: bool, class_name: PCWSTR, wnd_proc: WNDPROC) -> Self {
        unsafe {
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap().into();
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: wnd_proc,
                hInstance: hinst,
                hbrBackground: HBRUSH::default(),
                lpszClassName: class_name,
                ..Default::default()
            };
            RegisterClassExW(&wc);
            let mut ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            if !clickable { ex |= WS_EX_TRANSPARENT; }
            let hwnd = CreateWindowExW(
                ex, class_name, w!("NekoCursor"), WS_POPUP,
                0, 0, 8, 8, HWND::default(), HMENU::default(), hinst, None,
            ).expect("CreateWindowExW failed");
            Self { hwnd, surface: None }
        }
    }

    pub fn canvas(&mut self, w: i32, h: i32) -> &mut Surface {
        let need = match &self.surface {
            Some(s) => s.w != w || s.h != h,
            None => true,
        };
        if need {
            self.surface = Some(Surface::new(w, h));
        }
        self.surface.as_mut().unwrap()
    }

    pub fn present(&self, x: i32, y: i32, alpha: f64) {
        let Some(s) = &self.surface else { return; };
        unsafe {
            let at = POINT { x, y };
            let zero = POINT { x: 0, y: 0 };
            let size = SIZE { cx: s.w, cy: s.h };
            let blend = BLENDFUNCTION {
                BlendOp: 0,
                BlendFlags: 0,
                SourceConstantAlpha: (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
                AlphaFormat: 1,
            };
            let _ = UpdateLayeredWindow(
                self.hwnd, HDC::default(), Some(&at), Some(&size),
                s.dc, Some(&zero), COLORREF(0), Some(&blend), ULW_ALPHA,
            );
        }
    }

    pub fn show(&self, on: bool) {
        unsafe { let _ = ShowWindow(self.hwnd, if on { SW_SHOWNA } else { SW_HIDE }); }
    }

    pub fn raise(&self) {
        unsafe {
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER);
        }
    }
}

impl Drop for LayeredWindow {
    fn drop(&mut self) {
        self.surface = None;
        unsafe { let _ = DestroyWindow(self.hwnd); }
    }
}
