#![windows_subsystem = "windows"]

mod orbs;
mod renderer;
mod state;

use orbs::OrbState;
use renderer::{render_frame, render_tray_icon_bgra, widget_dimensions, Palette, ShapeMode};
use state::{DesktopConfig, StateWatcher};
use std::ffi::OsStr;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use std::time::Instant;
use windows_sys::Win32::Foundation::{
    GetLastError, COLORREF, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateBitmap, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
    SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DispatchMessageW, GetCursorPos, GetMessageW, GetSystemMetrics,
    GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW, PostQuitMessage, RegisterClassW,
    SetCursor, SetForegroundWindow, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, TrackPopupMenu, TranslateMessage, UpdateLayeredWindow, GWL_EXSTYLE,
    GWLP_USERDATA, HICON, HTCLIENT, HTTRANSPARENT, HWND_NOTOPMOST, HWND_TOPMOST, ICONINFO,
    IDC_ARROW, IDC_SIZEALL, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING,
    MF_UNCHECKED, MSG, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SPI_GETWORKAREA, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SW_SHOWNOACTIVATE, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, ULW_ALPHA, WM_APP, WM_CLOSE, WM_DESTROY, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_NCHITTEST, WM_RBUTTONUP, WM_SETCURSOR, WM_TIMER, WNDCLASSW,
    WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const WM_TRAYICON: u32 = WM_APP + 1;
const TIMER_RENDER: usize = 1;
const TRAY_ID: u32 = 1;
const RUN_REG_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_REG_NAME: &str = "AntigravityThinkingOrbs";

// Menu command IDs
const CMD_POS_TL: usize = 101;
const CMD_POS_TR: usize = 102;
const CMD_POS_BL: usize = 103;
const CMD_POS_BR: usize = 104;
const CMD_POS_CENTER: usize = 105;

const CMD_SIZE_72: usize = 201;
const CMD_SIZE_96: usize = 202;
const CMD_SIZE_116: usize = 203;
const CMD_SIZE_152: usize = 204;

const CMD_SHAPE_CIRCLE: usize = 251;
const CMD_SHAPE_HORIZONTAL: usize = 252;

const CMD_PAL_BASE: usize = 300;
const CMD_MODE_LIVE: usize = 400;
const CMD_MODE_STATE_BASE: usize = 401;

const CMD_TOGGLE_TOPMOST: usize = 501;
const CMD_TOGGLE_LOCK: usize = 502;
const CMD_TOGGLE_CLICK_THROUGH: usize = 503;
const CMD_TOGGLE_STARTUP: usize = 504;
const CMD_EXIT: usize = 599;

fn wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn copy_wide_buf(dst: &mut [u16], s: &str) {
    dst.fill(0);
    let max = dst.len().saturating_sub(1);
    for (i, ch) in s.encode_utf16().take(max).enumerate() {
        dst[i] = ch;
    }
}

fn is_startup_enabled() -> bool {
    unsafe {
        let sub = wide_null(RUN_REG_PATH);
        let name = wide_null(RUN_REG_NAME);
        let mut hkey: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
            return false;
        }
        let res = RegQueryValueExW(hkey, name.as_ptr(), null_mut(), null_mut(), null_mut(), null_mut());
        RegCloseKey(hkey);
        res == 0
    }
}

fn set_startup_enabled(enable: bool) {
    unsafe {
        let sub = wide_null(RUN_REG_PATH);
        let name = wide_null(RUN_REG_NAME);
        let mut hkey: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, KEY_WRITE, &mut hkey) != 0 {
            return;
        }
        if enable {
            if let Ok(exe) = std::env::current_exe() {
                let val = wide_null(&format!("\"{}\"", exe.display()));
                let byte_len = (val.len() * size_of::<u16>()) as u32;
                let _ = RegSetValueExW(
                    hkey,
                    name.as_ptr(),
                    0,
                    REG_SZ,
                    val.as_ptr() as *const u8,
                    byte_len,
                );
            }
        } else {
            let _ = RegDeleteValueW(hkey, name.as_ptr());
        }
        RegCloseKey(hkey);
    }
}

unsafe fn create_tray_icon() -> HICON {
    let size = 32_i32;
    let pixels = render_tray_icon_bgra(size as usize);
    let mut bmi: BITMAPINFO = zeroed();
    bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = size;
    bmi.bmiHeader.biHeight = -size; // top-down
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = null_mut();
    let hbm_color = CreateDIBSection(null_mut(), &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if hbm_color.is_null() || bits.is_null() {
        return null_mut();
    }
    std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u8, pixels.len());

    let mask_bytes = vec![0_u8; ((size * size) / 8) as usize];
    let hbm_mask = CreateBitmap(size, size, 1, 1, mask_bytes.as_ptr() as *const core::ffi::c_void);

    let icon_info = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hbm_mask,
        hbmColor: hbm_color,
    };
    let hicon = CreateIconIndirect(&icon_info);
    if !hbm_mask.is_null() {
        DeleteObject(hbm_mask);
    }
    DeleteObject(hbm_color);
    hicon
}

struct DibSurface {
    hdc: HDC,
    hbmp: HBITMAP,
    bits: *mut u8,
    width: usize,
    height: usize,
}

impl DibSurface {
    unsafe fn new(width: usize, height: usize) -> Option<Self> {
        let screen_dc = GetDC(null_mut());
        let mem_dc = CreateCompatibleDC(screen_dc);
        ReleaseDC(null_mut(), screen_dc);
        if mem_dc.is_null() {
            return None;
        }

        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width as i32;
        bmi.bmiHeader.biHeight = -(height as i32); // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits: *mut core::ffi::c_void = null_mut();
        let hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if hbmp.is_null() || bits.is_null() {
            DeleteDC(mem_dc);
            return None;
        }
        SelectObject(mem_dc, hbmp);

        Some(Self {
            hdc: mem_dc,
            hbmp,
            bits: bits as *mut u8,
            width,
            height,
        })
    }

    fn as_slice_mut(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.width * self.height * 4) }
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        unsafe {
            if !self.hbmp.is_null() {
                DeleteObject(self.hbmp);
            }
            if !self.hdc.is_null() {
                DeleteDC(self.hdc);
            }
        }
    }
}

struct AppData {
    hwnd: HWND,
    config: DesktopConfig,
    watcher: StateWatcher,
    preview_state: Option<OrbState>,
    surface: DibSurface,
    tray_icon: HICON,
    start_instant: Instant,
    dragging: bool,
    drag_offset_x: i32,
    drag_offset_y: i32,
    win_x: i32,
    win_y: i32,
}

impl AppData {
    fn dims(&self) -> (usize, usize, usize, usize) {
        widget_dimensions(self.config.size, self.config.shape)
    }

    fn active_orb_state(&self) -> (OrbState, bool) {
        if let Some(st) = self.preview_state {
            (st, false)
        } else {
            (self.watcher.current.state, self.watcher.current.is_error)
        }
    }

    fn status_summary(&self) -> String {
        if let Some(st) = self.preview_state {
            format!("Prévia: {} ({})", st.pt_label(), st.as_str())
        } else if self.watcher.current.has_events {
            if let Some(ref tool) = self.watcher.current.tool_name {
                format!("Ao vivo: {} ({})", self.watcher.current.label, tool)
            } else {
                format!("Ao vivo: {}", self.watcher.current.label)
            }
        } else {
            "Ao vivo: Aguardando Antigravity".to_string()
        }
    }

    unsafe fn render_and_present(&mut self) {
        let (win_w, win_h, body_w, body_h) = self.dims();
        if self.surface.width != win_w || self.surface.height != win_h {
            if let Some(surf) = DibSurface::new(win_w, win_h) {
                self.surface = surf;
            } else {
                return;
            }
        }
        let (orb_state, is_error) = self.active_orb_state();
        let t = self.start_instant.elapsed().as_secs_f64();

        render_frame(
            self.surface.as_slice_mut(),
            win_w,
            win_h,
            body_w,
            body_h,
            self.config.shape,
            orb_state,
            self.config.palette,
            is_error,
            t,
            self.config.speed,
        );

        let pt_dst = POINT {
            x: self.win_x,
            y: self.win_y,
        };
        let sz = SIZE {
            cx: win_w as i32,
            cy: win_h as i32,
        };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let screen_dc = GetDC(null_mut());
        let _ = UpdateLayeredWindow(
            self.hwnd,
            screen_dc,
            &pt_dst,
            &sz,
            self.surface.hdc,
            &pt_src,
            0 as COLORREF,
            &blend,
            ULW_ALPHA,
        );
        ReleaseDC(null_mut(), screen_dc);
    }

    unsafe fn add_tray_icon(&self) {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = self.tray_icon;
        copy_wide_buf(&mut nid.szTip, &self.watcher.tooltip_text());
        Shell_NotifyIconW(NIM_ADD, &nid);
    }

    unsafe fn update_tray_tooltip(&self) {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ID;
        nid.uFlags = NIF_TIP;
        let tip = if let Some(st) = self.preview_state {
            format!("Thinking Orbs — Prévia: {}", st.pt_label())
        } else {
            self.watcher.tooltip_text()
        };
        copy_wide_buf(&mut nid.szTip, &tip);
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }

    unsafe fn remove_tray_icon(&self) {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_ID;
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }

    unsafe fn apply_ex_styles(&self) {
        let mut style = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
        style |= (WS_EX_LAYERED | WS_EX_TOOLWINDOW) as isize;
        if self.config.click_through {
            style |= WS_EX_TRANSPARENT as isize;
        } else {
            style &= !(WS_EX_TRANSPARENT as isize);
        }
        SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, style);

        let z_insert = if self.config.always_on_top {
            HWND_TOPMOST
        } else {
            HWND_NOTOPMOST
        };
        SetWindowPos(
            self.hwnd,
            z_insert,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }

    unsafe fn move_to(&mut self, x: i32, y: i32, save: bool) {
        let (win_w, win_h, _, _) = self.dims();
        let (cx, cy) = clamp_to_virtual_screen(x, y, win_w as i32, win_h as i32);
        self.win_x = cx;
        self.win_y = cy;
        SetWindowPos(
            self.hwnd,
            null_mut(),
            cx,
            cy,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        if save {
            self.config.x = Some(cx);
            self.config.y = Some(cy);
            self.config.save();
        }
    }

    unsafe fn apply_geometry_change(&mut self, new_size: i32, new_shape: ShapeMode) {
        if new_size == self.config.size && new_shape == self.config.shape {
            return;
        }
        let (old_w, old_h, _, _) = self.dims();
        let center_x = self.win_x + (old_w as i32) / 2;
        let center_y = self.win_y + (old_h as i32) / 2;

        self.config.size = new_size;
        self.config.shape = new_shape;
        let (new_w, new_h, _, _) = self.dims();
        if let Some(surf) = DibSurface::new(new_w, new_h) {
            self.surface = surf;
        }
        let (nx, ny) = clamp_to_virtual_screen(
            center_x - (new_w as i32) / 2,
            center_y - (new_h as i32) / 2,
            new_w as i32,
            new_h as i32,
        );
        self.win_x = nx;
        self.win_y = ny;
        SetWindowPos(
            self.hwnd,
            null_mut(),
            nx,
            ny,
            new_w as i32,
            new_h as i32,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        self.config.x = Some(nx);
        self.config.y = Some(ny);
        self.config.save();
        self.render_and_present();
    }

    unsafe fn snap_to_corner(&mut self, cmd: usize) {
        let mut wa: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0);
        let (w, h, _, _) = self.dims();
        let ww = w as i32;
        let wh = h as i32;
        let margin = 24;
        let (x, y) = match cmd {
            CMD_POS_TL => (wa.left + margin, wa.top + margin),
            CMD_POS_TR => (wa.right - ww - margin, wa.top + margin),
            CMD_POS_BL => (wa.left + margin, wa.bottom - wh - margin),
            CMD_POS_BR => (wa.right - ww - margin, wa.bottom - wh - margin),
            _ => (
                wa.left + (wa.right - wa.left - ww) / 2,
                wa.top + (wa.bottom - wa.top - wh) / 2,
            ),
        };
        self.move_to(x, y, true);
    }

    unsafe fn show_context_menu(&mut self) {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }

        let status = wide_null(&self.status_summary());
        AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, status.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());

        // Posição rápida submenu
        let pos_menu = CreatePopupMenu();
        let pos_items = [
            (CMD_POS_TL, "Superior Esquerdo"),
            (CMD_POS_TR, "Superior Direito"),
            (CMD_POS_BL, "Inferior Esquerdo"),
            (CMD_POS_BR, "Inferior Direito"),
            (CMD_POS_CENTER, "Centro"),
        ];
        for (id, label) in pos_items {
            let w = wide_null(label);
            AppendMenuW(pos_menu, MF_STRING, id, w.as_ptr());
        }
        let pos_title = wide_null("Posição rápida");
        AppendMenuW(menu, MF_POPUP, pos_menu as usize, pos_title.as_ptr());

        // Tamanho submenu
        let size_menu = CreatePopupMenu();
        let size_items = [
            (CMD_SIZE_72, 72, "Pequeno (72px)"),
            (CMD_SIZE_96, 96, "Médio (96px)"),
            (CMD_SIZE_116, 116, "Grande (116px)"),
            (CMD_SIZE_152, 152, "Extra Grande (152px)"),
        ];
        for (id, sz, label) in size_items {
            let w = wide_null(label);
            let flag = if self.config.size == sz {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
            AppendMenuW(size_menu, MF_STRING | flag, id, w.as_ptr());
        }
        let size_title = wide_null("Tamanho");
        AppendMenuW(menu, MF_POPUP, size_menu as usize, size_title.as_ptr());

        // Formato submenu
        let shape_menu = CreatePopupMenu();
        let circle_w = wide_null("Redondo (Orb)");
        AppendMenuW(
            shape_menu,
            MF_STRING | if self.config.shape == ShapeMode::Circle { MF_CHECKED } else { MF_UNCHECKED },
            CMD_SHAPE_CIRCLE,
            circle_w.as_ptr(),
        );
        let horiz_w = wide_null("Horizontal (Barra)");
        AppendMenuW(
            shape_menu,
            MF_STRING | if self.config.shape == ShapeMode::Horizontal { MF_CHECKED } else { MF_UNCHECKED },
            CMD_SHAPE_HORIZONTAL,
            horiz_w.as_ptr(),
        );
        let shape_title = wide_null("Formato");
        AppendMenuW(menu, MF_POPUP, shape_menu as usize, shape_title.as_ptr());

        // Cor / Fundo submenu
        let pal_menu = CreatePopupMenu();
        for (i, &pal) in Palette::ALL.iter().enumerate() {
            if matches!(pal, Palette::Black) {
                AppendMenuW(pal_menu, MF_SEPARATOR, 0, null());
            }
            let w = wide_null(pal.pt_label());
            let flag = if self.config.palette == pal {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
            AppendMenuW(pal_menu, MF_STRING | flag, CMD_PAL_BASE + i, w.as_ptr());
        }
        let pal_title = wide_null("Cor / Fundo");
        AppendMenuW(menu, MF_POPUP, pal_menu as usize, pal_title.as_ptr());

        // Modo / Testar Estado submenu
        let mode_menu = CreatePopupMenu();
        let live_w = wide_null("Ao vivo (Antigravity)");
        AppendMenuW(
            mode_menu,
            MF_STRING | if self.preview_state.is_none() { MF_CHECKED } else { MF_UNCHECKED },
            CMD_MODE_LIVE,
            live_w.as_ptr(),
        );
        AppendMenuW(mode_menu, MF_SEPARATOR, 0, null());
        for (i, &st) in OrbState::ALL.iter().enumerate() {
            let w = wide_null(&format!("{} ({})", st.pt_label(), st.as_str()));
            let flag = if self.preview_state == Some(st) {
                MF_CHECKED
            } else {
                MF_UNCHECKED
            };
            AppendMenuW(
                mode_menu,
                MF_STRING | flag,
                CMD_MODE_STATE_BASE + i,
                w.as_ptr(),
            );
        }
        let mode_title = wide_null("Modo / Testar Estado");
        AppendMenuW(menu, MF_POPUP, mode_menu as usize, mode_title.as_ptr());

        AppendMenuW(menu, MF_SEPARATOR, 0, null());

        // Toggles
        let top_w = wide_null("Sempre no topo");
        AppendMenuW(
            menu,
            MF_STRING | if self.config.always_on_top { MF_CHECKED } else { MF_UNCHECKED },
            CMD_TOGGLE_TOPMOST,
            top_w.as_ptr(),
        );
        let lock_w = wide_null("Travar posição");
        AppendMenuW(
            menu,
            MF_STRING | if self.config.locked { MF_CHECKED } else { MF_UNCHECKED },
            CMD_TOGGLE_LOCK,
            lock_w.as_ptr(),
        );
        let ct_w = wide_null("Passar cliques (Click-through)");
        AppendMenuW(
            menu,
            MF_STRING | if self.config.click_through { MF_CHECKED } else { MF_UNCHECKED },
            CMD_TOGGLE_CLICK_THROUGH,
            ct_w.as_ptr(),
        );
        let start_w = wide_null("Iniciar com o Windows");
        AppendMenuW(
            menu,
            MF_STRING | if is_startup_enabled() { MF_CHECKED } else { MF_UNCHECKED },
            CMD_TOGGLE_STARTUP,
            start_w.as_ptr(),
        );

        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        let exit_w = wide_null("Fechar");
        AppendMenuW(menu, MF_STRING, CMD_EXIT, exit_w.as_ptr());

        let mut pt: POINT = zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(self.hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON | TPM_NONOTIFY | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            self.hwnd,
            null(),
        ) as usize;
        DestroyMenu(menu);

        match cmd {
            0 => {}
            CMD_POS_TL | CMD_POS_TR | CMD_POS_BL | CMD_POS_BR | CMD_POS_CENTER => {
                self.snap_to_corner(cmd);
            }
            CMD_SIZE_72 => self.apply_geometry_change(72, self.config.shape),
            CMD_SIZE_96 => self.apply_geometry_change(96, self.config.shape),
            CMD_SIZE_116 => self.apply_geometry_change(116, self.config.shape),
            CMD_SIZE_152 => self.apply_geometry_change(152, self.config.shape),
            CMD_SHAPE_CIRCLE => self.apply_geometry_change(self.config.size, ShapeMode::Circle),
            CMD_SHAPE_HORIZONTAL => self.apply_geometry_change(self.config.size, ShapeMode::Horizontal),
            CMD_TOGGLE_TOPMOST => {
                self.config.always_on_top = !self.config.always_on_top;
                self.apply_ex_styles();
                self.config.save();
            }
            CMD_TOGGLE_LOCK => {
                self.config.locked = !self.config.locked;
                self.config.save();
            }
            CMD_TOGGLE_CLICK_THROUGH => {
                self.config.click_through = !self.config.click_through;
                self.apply_ex_styles();
                self.config.save();
            }
            CMD_TOGGLE_STARTUP => {
                set_startup_enabled(!is_startup_enabled());
            }
            CMD_MODE_LIVE => {
                self.preview_state = None;
                self.update_tray_tooltip();
            }
            CMD_EXIT => {
                PostQuitMessage(0);
            }
            x if x >= CMD_PAL_BASE && x < CMD_PAL_BASE + Palette::ALL.len() => {
                self.config.palette = Palette::ALL[x - CMD_PAL_BASE];
                self.config.save();
            }
            x if x >= CMD_MODE_STATE_BASE && x < CMD_MODE_STATE_BASE + OrbState::ALL.len() => {
                self.preview_state = Some(OrbState::ALL[x - CMD_MODE_STATE_BASE]);
                self.update_tray_tooltip();
            }
            _ => {}
        }
    }
}

unsafe fn clamp_to_virtual_screen(x: i32, y: i32, win_w: i32, win_h: i32) -> (i32, i32) {
    let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
    let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
    let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
    let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
    let min_x = vx;
    let min_y = vy;
    let max_x = (vx + vw - win_w).max(min_x);
    let max_y = (vy + vh - win_h).max(min_y);
    (x.clamp(min_x, max_x), y.clamp(min_y, max_y))
}

unsafe fn initial_position(config: &DesktopConfig, win_w: i32, win_h: i32) -> (i32, i32) {
    if let (Some(x), Some(y)) = (config.x, config.y) {
        return clamp_to_virtual_screen(x, y, win_w, win_h);
    }
    let mut wa: RECT = zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0);
    let margin = 28;
    (wa.right - win_w - margin, wa.bottom - win_h - margin)
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppData;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let app = &mut *ptr;

    match msg {
        WM_TIMER => {
            if wparam == TIMER_RENDER {
                if app.watcher.poll() && app.preview_state.is_none() {
                    app.update_tray_tooltip();
                }
                app.render_and_present();
            }
            0
        }
        WM_NCHITTEST => {
            let sx = (lparam & 0xFFFF) as i16 as i32;
            let sy = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let mut wr: RECT = zeroed();
            GetWindowRect(hwnd, &mut wr);
            let (win_w, win_h, body_w, body_h) = app.dims();
            let dx = (sx - wr.left) as f64 - (win_w as f64) / 2.0;
            let dy = (sy - wr.top) as f64 - (win_h as f64) / 2.0;
            let half_h = (body_h as f64) / 2.0;
            let inside = match app.config.shape {
                ShapeMode::Circle => dx.hypot(dy) <= half_h + 2.0,
                ShapeMode::Horizontal => {
                    let half_seg = ((body_w.saturating_sub(body_h)) as f64) / 2.0;
                    let qx = (dx.abs() - half_seg).max(0.0);
                    qx.hypot(dy) <= half_h + 2.0
                }
            };
            if inside {
                HTCLIENT as LRESULT
            } else {
                HTTRANSPARENT as LRESULT
            }
        }
        WM_SETCURSOR => {
            let cursor_id = if app.config.locked {
                IDC_ARROW
            } else {
                IDC_SIZEALL
            };
            SetCursor(LoadCursorW(null_mut(), cursor_id));
            1
        }
        WM_LBUTTONDOWN => {
            if !app.config.locked {
                let mut pt: POINT = zeroed();
                GetCursorPos(&mut pt);
                app.dragging = true;
                app.drag_offset_x = pt.x - app.win_x;
                app.drag_offset_y = pt.y - app.win_y;
                SetCapture(hwnd);
            }
            0
        }
        WM_MOUSEMOVE => {
            if app.dragging {
                let mut pt: POINT = zeroed();
                GetCursorPos(&mut pt);
                let nx = pt.x - app.drag_offset_x;
                let ny = pt.y - app.drag_offset_y;
                app.win_x = nx;
                app.win_y = ny;
                SetWindowPos(
                    hwnd,
                    null_mut(),
                    nx,
                    ny,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            0
        }
        WM_LBUTTONUP => {
            if app.dragging {
                app.dragging = false;
                ReleaseCapture();
                app.config.x = Some(app.win_x);
                app.config.y = Some(app.win_y);
                app.config.save();
            }
            0
        }
        WM_RBUTTONUP => {
            app.show_context_menu();
            0
        }
        WM_TRAYICON => {
            let ev = (lparam & 0xFFFF) as u32;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                app.show_context_menu();
            }
            0
        }
        WM_CLOSE => {
            KillTimer(hwnd, TIMER_RENDER);
            app.remove_tray_icon();
            PostQuitMessage(0);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_RENDER);
            app.remove_tray_icon();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // Single-instance guard
        let mutex_name = wide_null("Local\\AntigravityThinkingOrbsDesktopMutex");
        let _mutex = CreateMutexW(null(), 0, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }

        let hinstance = GetModuleHandleW(null());
        let class_name = wide_null("AntigravityThinkingOrbsDesktop");

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: class_name.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_SIZEALL),
            ..zeroed()
        };
        RegisterClassW(&wc);

        let config = DesktopConfig::load();
        let watcher = StateWatcher::new();
        let (win_w, win_h, _, _) = widget_dimensions(config.size, config.shape);
        let (init_x, init_y) = initial_position(&config, win_w as i32, win_h as i32);

        let mut ex_style = WS_EX_LAYERED | WS_EX_TOOLWINDOW;
        if config.always_on_top {
            ex_style |= WS_EX_TOPMOST;
        }
        if config.click_through {
            ex_style |= WS_EX_TRANSPARENT;
        }

        let title = wide_null("Thinking Orbs");
        let hwnd = CreateWindowExW(
            ex_style,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            init_x,
            init_y,
            win_w as i32,
            win_h as i32,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if hwnd.is_null() {
            return;
        }

        let Some(surface) = DibSurface::new(win_w, win_h) else {
            return;
        };
        let tray_icon = create_tray_icon();

        let mut app = Box::new(AppData {
            hwnd,
            config,
            watcher,
            preview_state: None,
            surface,
            tray_icon,
            start_instant: Instant::now(),
            dragging: false,
            drag_offset_x: 0,
            drag_offset_y: 0,
            win_x: init_x,
            win_y: init_y,
        });

        SetWindowLongPtrW(hwnd, GWLP_USERDATA, app.as_mut() as *mut AppData as isize);
        app.add_tray_icon();
        app.render_and_present();
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        SetTimer(hwnd, TIMER_RENDER, 16, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        app.remove_tray_icon();
        if !app.tray_icon.is_null() {
            DestroyIcon(app.tray_icon);
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
    }
}
