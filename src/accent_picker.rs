//! AMOLED black Accent Color picker dialog with interactive 2D HSV palette, Hue slider,
//! 12 curated presets, editable HEX code input, live preview, RTL, DPI, and High Contrast support.
use super::{
    i18n, menu,
    ui_common::{
        DibBuffer, apply_amoled_chrome, colorref_to_d2d, compute_clamped_dialog_scale,
        create_bgra_dc_target, create_round_stroke_style, high_contrast_enabled,
        release_capture_if_owned, rgba_u8 as rgba,
    },
};
use std::cell::{Cell, RefCell};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dxgi::Common::*,
            Gdi::*,
        },
        System::{
            DataExchange::*,
            LibraryLoader::GetModuleHandleW,
            Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock},
        },
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::*,
            Input::KeyboardAndMouse::{
                GetKeyState, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
                VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT,
                VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 468;
const LOGICAL_H: i32 = 532;
const MARGIN: f32 = 16.0;
const SV_LEFT: f32 = MARGIN;
const SV_TOP: f32 = 52.0;
const SV_RIGHT: f32 = 452.0;
const SV_BOTTOM: f32 = 232.0;
const HUE_TOP: f32 = 244.0;
const HUE_BOTTOM: f32 = 264.0;
const PRESETS_LABEL_TOP: f32 = 276.0;
const PRESETS_TOP: f32 = 298.0;
const SWATCH_SIZE: f32 = 30.0;
const HEX_CARD_TOP: f32 = 382.0;
const HEX_CARD_BOTTOM: f32 = 446.0;
const HINT_TOP: f32 = 452.0;
const FOOTER_TOP: f32 = 482.0;
const FOOTER_BOTTOM: f32 = 516.0;

const SV_BMP_W: u32 = 180;
const SV_BMP_H: u32 = 90;
const HUE_BMP_W: u32 = 360;
const HUE_BMP_H: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    SystemBtn,
    SvCanvas,
    HueBar,
    Swatch(usize),
    HexBox,
    ApplyBtn,
    DoneBtn,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusTarget {
    SystemBtn,
    Swatch(usize),
    HexBox,
    ApplyBtn,
    DoneBtn,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DragMode {
    None,
    Sv,
    Hue,
}

struct State {
    owner: HWND,
    scale: f32,
    on_change_msg: u32,
    hue: f32, // 0.0..360.0
    sat: f32, // 0.0..1.0
    val: f32, // 0.0..1.0
    use_system: bool,
    hex_text: String,
    hex_caret: usize,
    hex_select_all: bool,
    hex_invalid: bool,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    focus: Option<FocusTarget>,
    drag: DragMode,
    dirty_registry: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            owner: HWND::default(),
            scale: 1.0,
            on_change_msg: 0,
            hue: 206.0,
            sat: 1.0,
            val: 0.83,
            use_system: true,
            hex_text: "#0078D4".to_owned(),
            hex_caret: 7,
            hex_select_all: false,
            hex_invalid: false,
            hover: None,
            pressed: None,
            focus: None,
            drag: DragMode::None,
            dirty_registry: false,
        }
    }
}

thread_local! {
    static DIALOG: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<State> = RefCell::new(State::default());
    static PAINTER: RefCell<Option<DialogPainter>> = const { RefCell::new(None) };
}

pub(super) fn rgb_to_hsv(rgb: (u8, u8, u8)) -> (f32, f32, f32) {
    let r = f32::from(rgb.0) / 255.0;
    let g = f32::from(rgb.1) / 255.0;
    let b = f32::from(rgb.2) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let sat = if max <= 1e-6 { 0.0 } else { delta / max };
    (
        hue.clamp(0.0, 360.0),
        sat.clamp(0.0, 1.0),
        max.clamp(0.0, 1.0),
    )
}

pub(super) fn hsv_to_rgb(hue: f32, sat: f32, val: f32) -> (u8, u8, u8) {
    let h = hue.rem_euclid(360.0);
    let s = sat.clamp(0.0, 1.0);
    let v = val.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = v - c;
    let (rp, gp, bp) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((rp + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((gp + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((bp + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}

pub(super) fn open(owner: HWND, notify_msg: u32) {
    // SAFETY: All Win32 handles stay on the UI thread.
    unsafe {
        let existing = DIALOG.with(Cell::get);
        if !existing.is_invalid() {
            let _ = ShowWindow(existing, SW_RESTORE);
            let _ = SetForegroundWindow(existing);
            let _ = InvalidateRect(Some(existing), None, false);
            return;
        }
        let Ok(module_handle) = GetModuleHandleW(None) else {
            return;
        };
        let module = HINSTANCE(module_handle.0);
        let class = w!("VelliumTextActionsAccent");
        let big_icon = menu::app_icon_large().unwrap_or_default();
        let small_icon = menu::titlebar_icon().unwrap_or_default();
        let definition = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(dialog_proc),
            hInstance: module,
            lpszClassName: class,
            hbrBackground: HBRUSH::default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: big_icon,
            hIconSm: small_icon,
            ..Default::default()
        };
        RegisterClassExW(&definition);
        let dpi = GetDpiForWindow(owner).max(96);
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let mut owner_rc = RECT::default();
        let _ = GetWindowRect(owner, &mut owner_rc);
        let monitor = MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST);
        let mut mon_info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(monitor, &mut mon_info).as_bool() {
            mon_info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };
        let mut chrome = RECT::default();
        let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, WINDOW_EX_STYLE(0), dpi);
        let chrome_w = (chrome.right - chrome.left).max(0);
        let chrome_h = (chrome.bottom - chrome.top).max(0);
        let scale = compute_clamped_dialog_scale(
            (work.right - work.left, work.bottom - work.top),
            (chrome_w, chrome_h),
            (LOGICAL_W as f32, LOGICAL_H as f32),
            240,
            dpi,
        );
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: (LOGICAL_W as f32 * scale).round() as i32,
            bottom: (LOGICAL_H as f32 * scale).round() as i32,
        };
        let _ = AdjustWindowRectExForDpi(&mut frame, style, false, WINDOW_EX_STYLE(0), dpi);
        let win_w = frame.right - frame.left;
        let win_h = frame.bottom - frame.top;
        let x = (owner_rc.left + ((owner_rc.right - owner_rc.left - win_w) / 2))
            .clamp(work.left, (work.right - win_w).max(work.left));
        let y = (owner_rc.top + ((owner_rc.bottom - owner_rc.top - win_h) / 2))
            .clamp(work.top, (work.bottom - win_h).max(work.top));

        let custom = menu::custom_accent_rgb();
        let start_rgb = custom.unwrap_or_else(menu::system_accent_rgb);
        let (h, s, v) = rgb_to_hsv(start_rgb);
        let hex = menu::format_hex_color(start_rgb);

        STATE.with(|cell| {
            let mut st = cell.borrow_mut();
            st.owner = owner;
            st.scale = scale;
            st.on_change_msg = notify_msg;
            st.hue = h;
            st.sat = s;
            st.val = v;
            st.use_system = custom.is_none();
            st.hex_caret = hex.len();
            st.hex_text = hex;
            st.hex_select_all = false;
            st.hex_invalid = false;
            st.hover = None;
            st.pressed = None;
            st.focus = None;
            st.drag = DragMode::None;
            st.dirty_registry = false;
        });

        let title = menu::wide(&i18n::t("accent-picker-title"));
        let Ok(hwnd) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            PCWSTR(title.as_ptr()),
            style,
            x,
            y,
            win_w,
            win_h,
            Some(owner),
            None,
            Some(module),
            None,
        ) else {
            return;
        };
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_BIG as usize)),
            Some(LPARAM(big_icon.0 as isize)),
        );
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_SMALL as usize)),
            Some(LPARAM(small_icon.0 as isize)),
        );
        apply_amoled_chrome(hwnd, COLORREF(0x0024_1E1E));
        DIALOG.with(|slot| slot.set(hwnd));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub(super) fn close() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Destroys only our owned Accent picker HWND on the UI thread.
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

const fn rect(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

fn contains(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn heading_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(176.0, 12.0, SV_RIGHT, 42.0)
    } else {
        rect(SV_LEFT + 2.0, 12.0, 292.0, 42.0)
    }
}

fn system_btn_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(SV_LEFT, 13.0, 166.0, 41.0)
    } else {
        rect(302.0, 13.0, SV_RIGHT, 41.0)
    }
}

fn sv_rect() -> D2D_RECT_F {
    rect(SV_LEFT, SV_TOP, SV_RIGHT, SV_BOTTOM)
}

fn hue_rect() -> D2D_RECT_F {
    rect(SV_LEFT, HUE_TOP, SV_RIGHT, HUE_BOTTOM)
}

fn swatch_rect(index: usize, rtl: bool) -> D2D_RECT_F {
    let col = index % 6;
    let row = index / 6;
    let total_w = SV_RIGHT - SV_LEFT;
    let gap_x = (total_w - 6.0 * SWATCH_SIZE) / 5.0;
    let left = if rtl {
        SV_RIGHT - SWATCH_SIZE - col as f32 * (SWATCH_SIZE + gap_x)
    } else {
        SV_LEFT + col as f32 * (SWATCH_SIZE + gap_x)
    };
    let top = PRESETS_TOP + row as f32 * (SWATCH_SIZE + 10.0);
    rect(left, top, left + SWATCH_SIZE, top + SWATCH_SIZE)
}

fn hex_row_rects(rtl: bool) -> (D2D_RECT_F, D2D_RECT_F, D2D_RECT_F) {
    let top = HEX_CARD_TOP + 13.0;
    let bottom = HEX_CARD_BOTTOM - 13.0;
    let swatch_w = 56.0;
    let apply_w = 96.0;
    let pad = 12.0;
    let gap = 10.0;
    if rtl {
        let apply = rect(SV_LEFT + pad, top, SV_LEFT + pad + apply_w, bottom);
        let swatch = rect(SV_RIGHT - pad - swatch_w, top, SV_RIGHT - pad, bottom);
        let input = rect(apply.right + gap, top, swatch.left - gap, bottom);
        (swatch, input, apply)
    } else {
        let swatch = rect(SV_LEFT + pad, top, SV_LEFT + pad + swatch_w, bottom);
        let apply = rect(SV_RIGHT - pad - apply_w, top, SV_RIGHT - pad, bottom);
        let input = rect(swatch.right + gap, top, apply.left - gap, bottom);
        (swatch, input, apply)
    }
}

fn footer_rects(rtl: bool) -> (D2D_RECT_F, D2D_RECT_F) {
    let done_w = 108.0;
    if rtl {
        (
            rect(SV_LEFT + done_w + 12.0, FOOTER_TOP, SV_RIGHT, FOOTER_BOTTOM),
            rect(SV_LEFT, FOOTER_TOP, SV_LEFT + done_w, FOOTER_BOTTOM),
        )
    } else {
        (
            rect(SV_LEFT, FOOTER_TOP, SV_RIGHT - done_w - 12.0, FOOTER_BOTTOM),
            rect(SV_RIGHT - done_w, FOOTER_TOP, SV_RIGHT, FOOTER_BOTTOM),
        )
    }
}

fn hit_test(x: f32, y: f32, rtl: bool) -> Option<Hit> {
    if contains(system_btn_rect(rtl), x, y) {
        return Some(Hit::SystemBtn);
    }
    if contains(sv_rect(), x, y) {
        return Some(Hit::SvCanvas);
    }
    if contains(hue_rect(), x, y) {
        return Some(Hit::HueBar);
    }
    for i in 0..menu::PRESET_ACCENTS.len() {
        if contains(swatch_rect(i, rtl), x, y) {
            return Some(Hit::Swatch(i));
        }
    }
    let (_, input_rc, apply_rc) = hex_row_rects(rtl);
    if contains(input_rc, x, y) {
        return Some(Hit::HexBox);
    }
    if contains(apply_rc, x, y) {
        return Some(Hit::ApplyBtn);
    }
    let (_, done_rc) = footer_rects(rtl);
    if contains(done_rc, x, y) {
        return Some(Hit::DoneBtn);
    }
    None
}

fn notify_owner() {
    let (owner, msg) = STATE.with(|s| {
        let st = s.borrow();
        (st.owner, st.on_change_msg)
    });
    if !owner.is_invalid() && msg != 0 {
        // SAFETY: Posts accent-changed notification strictly to our own Settings owner HWND.
        let _ = unsafe { PostMessageW(Some(owner), msg, WPARAM(0), LPARAM(0)) };
    }
}

fn apply_rgb_choice(rgb: (u8, u8, u8), persist: bool, keep_hue: bool) {
    STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if !keep_hue {
            let (h, s, v) = rgb_to_hsv(rgb);
            if s > 0.005 {
                st.hue = h;
            }
            st.sat = s;
            st.val = v;
        }
        st.use_system = false;
        let hex = menu::format_hex_color(rgb);
        st.hex_caret = hex.len();
        st.hex_text = hex;
        st.hex_select_all = false;
        st.hex_invalid = false;
        st.dirty_registry = !persist;
    });
    if persist {
        let _ = menu::set_custom_accent_rgb(Some(rgb));
    } else {
        menu::preview_custom_accent_rgb(Some(rgb));
    }
    notify_owner();
}

fn apply_system_choice() {
    let sys_rgb = menu::system_accent_rgb();
    let (h, s, v) = rgb_to_hsv(sys_rgb);
    let hex = menu::format_hex_color(sys_rgb);
    STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.hue = h;
        st.sat = s;
        st.val = v;
        st.use_system = true;
        st.hex_caret = hex.len();
        st.hex_text = hex;
        st.hex_select_all = false;
        st.hex_invalid = false;
        st.dirty_registry = false;
    });
    let _ = menu::set_custom_accent_rgb(None);
    notify_owner();
}

fn commit_if_dirty() {
    let commit = STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if !st.dirty_registry {
            return None;
        }
        st.dirty_registry = false;
        if st.use_system {
            Some(None)
        } else {
            Some(Some(hsv_to_rgb(st.hue, st.sat, st.val)))
        }
    });
    if let Some(choice) = commit {
        let _ = menu::set_custom_accent_rgb(choice);
    }
}

fn update_from_sv_point(lx: f32, ly: f32) {
    let r = sv_rect();
    let s = ((lx - r.left) / (r.right - r.left)).clamp(0.0, 1.0);
    let v = (1.0 - (ly - r.top) / (r.bottom - r.top)).clamp(0.0, 1.0);
    let rgb = STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.sat = s;
        st.val = v;
        hsv_to_rgb(st.hue, st.sat, st.val)
    });
    apply_rgb_choice(rgb, false, true);
}

fn update_from_hue_point(lx: f32) {
    let r = hue_rect();
    let ratio = ((lx - r.left) / (r.right - r.left)).clamp(0.0, 1.0);
    let hue = (ratio * 360.0).min(359.99);
    let rgb = STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        st.hue = hue;
        if st.sat < 0.02 && st.val < 0.02 {
            st.sat = 0.85;
            st.val = 0.85;
        }
        hsv_to_rgb(st.hue, st.sat, st.val)
    });
    apply_rgb_choice(rgb, false, true);
}

fn apply_hex_input(commit_strict: bool) -> bool {
    let text = STATE.with(|s| s.borrow().hex_text.clone());
    if let Some(rgb) = menu::parse_hex_color(&text) {
        apply_rgb_choice(rgb, true, false);
        true
    } else {
        if commit_strict {
            STATE.with(|s| s.borrow_mut().hex_invalid = true);
        }
        false
    }
}

fn read_clipboard_ascii_hex(hwnd: HWND) -> Option<String> {
    // SAFETY: Reads bounded CF_UNICODETEXT on explicit user Ctrl+V inside HEX input.
    unsafe {
        if IsClipboardFormatAvailable(13).is_err() || OpenClipboard(Some(hwnd)).is_err() {
            return None;
        }
        let result = (|| -> Option<String> {
            let handle = GetClipboardData(13).ok()?;
            let mem = HGLOBAL(handle.0);
            let units = (GlobalSize(mem) / size_of::<u16>()).min(64);
            if units == 0 {
                return None;
            }
            let ptr = GlobalLock(mem).cast::<u16>();
            if ptr.is_null() {
                return None;
            }
            let slice = std::slice::from_raw_parts(ptr, units);
            let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
            let s = String::from_utf16_lossy(&slice[..len]);
            let _ = GlobalUnlock(mem);
            Some(s)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn copy_hex_to_clipboard(hwnd: HWND, text: &str) {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: Writes a tiny NUL-terminated UTF-16 hex string to the clipboard on explicit Ctrl+C.
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(block) = GlobalAlloc(GMEM_MOVEABLE, units.len() * size_of::<u16>()) {
            let ptr = GlobalLock(block).cast::<u16>();
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(units.as_ptr(), ptr, units.len());
                let _ = GlobalUnlock(block);
                if SetClipboardData(13, Some(HANDLE(block.0))).is_err() {
                    let _ = GlobalFree(Some(block));
                }
            } else {
                let _ = GlobalFree(Some(block));
            }
        }
        let _ = CloseClipboard();
    }
}

fn handle_hex_char(ch: char) -> bool {
    if !ch.is_ascii_hexdigit() && ch != '#' {
        return false;
    }
    let upper = ch.to_ascii_uppercase();
    let auto_apply_rgb = STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if st.hex_select_all {
            st.hex_text.clear();
            st.hex_caret = 0;
            st.hex_select_all = false;
        }
        if upper == '#' && (st.hex_text.starts_with('#') || st.hex_caret != 0) {
            return None;
        }
        if st.hex_text.len() >= 7 {
            return None;
        }
        let pos = st.hex_caret.min(st.hex_text.len());
        st.hex_text.insert(pos, upper);
        st.hex_caret = pos + 1;
        st.hex_invalid = false;
        let digits = st.hex_text.strip_prefix('#').unwrap_or(&st.hex_text);
        if digits.len() == 6 {
            menu::parse_hex_color(&st.hex_text)
        } else {
            None
        }
    });
    if let Some(rgb) = auto_apply_rgb {
        // Keep user's exact typed text & caret while updating HSV + live accent!
        STATE.with(|cell| {
            let mut st = cell.borrow_mut();
            let (h, s, v) = rgb_to_hsv(rgb);
            if s > 0.005 {
                st.hue = h;
            }
            st.sat = s;
            st.val = v;
            st.use_system = false;
            st.hex_invalid = false;
            st.dirty_registry = false;
        });
        let _ = menu::set_custom_accent_rgb(Some(rgb));
        notify_owner();
    }
    true
}

fn next_focus(current: Option<FocusTarget>, reverse: bool) -> FocusTarget {
    let order = [
        FocusTarget::SystemBtn,
        FocusTarget::Swatch(0),
        FocusTarget::HexBox,
        FocusTarget::ApplyBtn,
        FocusTarget::DoneBtn,
    ];
    let Some(cur) = current else {
        return if reverse {
            FocusTarget::DoneBtn
        } else {
            FocusTarget::SystemBtn
        };
    };
    let normalized = match cur {
        FocusTarget::Swatch(_) => FocusTarget::Swatch(0),
        other => other,
    };
    let idx = order.iter().position(|&t| t == normalized).unwrap_or(0);
    if reverse {
        order[(idx + order.len() - 1) % order.len()]
    } else {
        order[(idx + 1) % order.len()]
    }
}

extern "system" fn dialog_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: Standard Win32 dialog procedure scoped to our owned Accent Color picker window.
    unsafe {
        match msg {
            WM_DPICHANGED => {
                let dpi = (wparam.0 & 0xFFFF) as u32;
                let suggested = *(lparam.0 as *const RECT);
                let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
                let mut chrome = RECT::default();
                let _ =
                    AdjustWindowRectExForDpi(&mut chrome, style, false, WINDOW_EX_STYLE(0), dpi);
                let cw = (chrome.right - chrome.left).max(0);
                let ch = (chrome.bottom - chrome.top).max(0);
                let monitor = MonitorFromRect(&suggested, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                let work = if GetMonitorInfoW(monitor, &mut mi).as_bool() {
                    mi.rcWork
                } else {
                    RECT {
                        left: 0,
                        top: 0,
                        right: 1920,
                        bottom: 1080,
                    }
                };
                let scale = compute_clamped_dialog_scale(
                    (work.right - work.left, work.bottom - work.top),
                    (cw, ch),
                    (LOGICAL_W as f32, LOGICAL_H as f32),
                    240,
                    dpi,
                );
                STATE.with(|s| s.borrow_mut().scale = scale);
                let mut frame = RECT {
                    left: 0,
                    top: 0,
                    right: (LOGICAL_W as f32 * scale).round() as i32,
                    bottom: (LOGICAL_H as f32 * scale).round() as i32,
                };
                let _ = AdjustWindowRectExForDpi(&mut frame, style, false, WINDOW_EX_STYLE(0), dpi);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    frame.right - frame.left,
                    frame.bottom - frame.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                apply_amoled_chrome(hwnd, COLORREF(0x0024_1E1E));
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
                apply_amoled_chrome(hwnd, COLORREF(0x0024_1E1E));
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let mut client = RECT::default();
                let _ = GetClientRect(hwnd, &mut client);
                let retry = paint(dc, client);
                let _ = EndPaint(hwnd, &ps);
                if retry {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let (scale, drag) = STATE.with(|s| {
                    let st = s.borrow();
                    (st.scale.max(0.5), st.drag)
                });
                let lx = px / scale;
                let ly = py / scale;
                match drag {
                    DragMode::Sv => {
                        update_from_sv_point(lx, ly);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                    DragMode::Hue => {
                        update_from_hue_point(lx);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                    DragMode::None => {}
                }
                let hit = hit_test(lx, ly, i18n::is_rtl());
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let diff = st.hover != hit;
                    st.hover = hit;
                    diff
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.hover.take().is_some()
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let scale = STATE.with(|s| s.borrow().scale.max(0.5));
                let lx = px / scale;
                let ly = py / scale;
                let hit = hit_test(lx, ly, i18n::is_rtl());
                match hit {
                    Some(Hit::SvCanvas) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.drag = DragMode::Sv;
                            st.focus = None;
                        });
                        SetCapture(hwnd);
                        update_from_sv_point(lx, ly);
                    }
                    Some(Hit::HueBar) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.drag = DragMode::Hue;
                            st.focus = None;
                        });
                        SetCapture(hwnd);
                        update_from_hue_point(lx);
                    }
                    Some(Hit::HexBox) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.focus = Some(FocusTarget::HexBox);
                            st.hex_select_all = true;
                            st.hex_caret = st.hex_text.len();
                            st.pressed = None;
                        });
                    }
                    other => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.pressed = other;
                            if other.is_some() {
                                st.focus = match other {
                                    Some(Hit::SystemBtn) => Some(FocusTarget::SystemBtn),
                                    Some(Hit::Swatch(i)) => Some(FocusTarget::Swatch(i)),
                                    Some(Hit::ApplyBtn) => Some(FocusTarget::ApplyBtn),
                                    Some(Hit::DoneBtn) => Some(FocusTarget::DoneBtn),
                                    _ => None,
                                };
                            }
                        });
                        if other.is_some() {
                            SetCapture(hwnd);
                        }
                    }
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let px = (lparam.0 & 0xFFFF) as i16 as f32;
                let py = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let (scale, drag, pressed) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.drag;
                    st.drag = DragMode::None;
                    (st.scale.max(0.5), d, st.pressed.take())
                });
                release_capture_if_owned(hwnd);
                if drag != DragMode::None {
                    commit_if_dirty();
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                let hit = hit_test(px / scale, py / scale, i18n::is_rtl());
                if pressed.is_some() && pressed == hit {
                    match hit {
                        Some(Hit::SystemBtn) => apply_system_choice(),
                        Some(Hit::Swatch(i)) => {
                            if let Some(&rgb) = menu::PRESET_ACCENTS.get(i) {
                                apply_rgb_choice(rgb, true, false);
                            }
                        }
                        Some(Hit::ApplyBtn) => {
                            let _ = apply_hex_input(true);
                        }
                        Some(Hit::DoneBtn) => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        _ => {}
                    }
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.drag = DragMode::None;
                    st.pressed = None;
                });
                commit_if_dirty();
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CHAR => {
                let focused_hex = STATE.with(|s| s.borrow().focus == Some(FocusTarget::HexBox));
                if focused_hex {
                    let code = wparam.0 as u32;
                    if let Some(ch) = char::from_u32(code)
                        && handle_hex_char(ch)
                    {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wparam.0 as u16);
                let ctrl = (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0;
                let shift = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                let focus = STATE.with(|s| s.borrow().focus);
                if vk == VK_ESCAPE {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if vk == VK_TAB {
                    let next = next_focus(focus, shift);
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.focus = Some(next);
                        if next == FocusTarget::HexBox {
                            st.hex_select_all = true;
                            st.hex_caret = st.hex_text.len();
                        }
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                if focus == Some(FocusTarget::HexBox) {
                    if ctrl {
                        match wparam.0 as u8 {
                            b'A' => {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.hex_select_all = true;
                                    st.hex_caret = st.hex_text.len();
                                });
                                let _ = InvalidateRect(Some(hwnd), None, false);
                                return LRESULT(0);
                            }
                            b'C' => {
                                let txt = STATE.with(|s| s.borrow().hex_text.clone());
                                copy_hex_to_clipboard(hwnd, &txt);
                                return LRESULT(0);
                            }
                            b'V' => {
                                if let Some(pasted) = read_clipboard_ascii_hex(hwnd) {
                                    let filtered: String = pasted
                                        .trim()
                                        .chars()
                                        .filter(|&c| c == '#' || c.is_ascii_hexdigit())
                                        .take(7)
                                        .map(|c| c.to_ascii_uppercase())
                                        .collect();
                                    if !filtered.is_empty() {
                                        STATE.with(|s| {
                                            let mut st = s.borrow_mut();
                                            st.hex_caret = filtered.len();
                                            st.hex_text = filtered;
                                            st.hex_select_all = false;
                                            st.hex_invalid = false;
                                        });
                                        let _ = apply_hex_input(false);
                                        let _ = InvalidateRect(Some(hwnd), None, false);
                                    }
                                }
                                return LRESULT(0);
                            }
                            _ => {}
                        }
                    }
                    match vk {
                        VK_BACK => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                if st.hex_select_all {
                                    st.hex_text.clear();
                                    st.hex_caret = 0;
                                    st.hex_select_all = false;
                                } else if st.hex_caret > 0 && st.hex_caret <= st.hex_text.len() {
                                    let idx = st.hex_caret - 1;
                                    st.hex_text.remove(idx);
                                    st.hex_caret = idx;
                                }
                                st.hex_invalid = false;
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        VK_DELETE => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                if st.hex_select_all {
                                    st.hex_text.clear();
                                    st.hex_caret = 0;
                                    st.hex_select_all = false;
                                } else if st.hex_caret < st.hex_text.len() {
                                    let idx = st.hex_caret;
                                    st.hex_text.remove(idx);
                                }
                                st.hex_invalid = false;
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        VK_LEFT => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.hex_select_all = false;
                                st.hex_caret = st.hex_caret.saturating_sub(1);
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        VK_RIGHT => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.hex_select_all = false;
                                st.hex_caret = (st.hex_caret + 1).min(st.hex_text.len());
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        VK_HOME => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.hex_select_all = false;
                                st.hex_caret = 0;
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        VK_END => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.hex_select_all = false;
                                st.hex_caret = st.hex_text.len();
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        VK_RETURN => {
                            let _ = apply_hex_input(true);
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        _ => {}
                    }
                } else {
                    match focus {
                        Some(FocusTarget::Swatch(idx)) => {
                            let rtl = i18n::is_rtl();
                            let next_idx = match vk {
                                VK_LEFT => Some(if rtl {
                                    (idx + 1).min(menu::PRESET_ACCENTS.len() - 1)
                                } else {
                                    idx.saturating_sub(1)
                                }),
                                VK_RIGHT => Some(if rtl {
                                    idx.saturating_sub(1)
                                } else {
                                    (idx + 1).min(menu::PRESET_ACCENTS.len() - 1)
                                }),
                                VK_UP => Some(idx.saturating_sub(6)),
                                VK_DOWN => Some((idx + 6).min(menu::PRESET_ACCENTS.len() - 1)),
                                VK_RETURN | VK_SPACE => {
                                    if let Some(&rgb) = menu::PRESET_ACCENTS.get(idx) {
                                        apply_rgb_choice(rgb, true, false);
                                    }
                                    None
                                }
                                _ => None,
                            };
                            if let Some(ni) = next_idx {
                                STATE
                                    .with(|s| s.borrow_mut().focus = Some(FocusTarget::Swatch(ni)));
                            }
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        Some(FocusTarget::SystemBtn) if matches!(vk, VK_RETURN | VK_SPACE) => {
                            apply_system_choice();
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        Some(FocusTarget::ApplyBtn) if matches!(vk, VK_RETURN | VK_SPACE) => {
                            let _ = apply_hex_input(true);
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        Some(FocusTarget::DoneBtn) if matches!(vk, VK_RETURN | VK_SPACE) => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        _ => {}
                    }
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                commit_if_dirty();
                release_capture_if_owned(hwnd);
                DIALOG.with(|slot| slot.set(HWND(std::ptr::null_mut())));
                PAINTER.with(|slot| *slot.borrow_mut() = None);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

struct DialogPainter {
    factory: ID2D1Factory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke: ID2D1StrokeStyle,
    title_fmt: IDWriteTextFormat,
    label_fmt: IDWriteTextFormat,
    mono_fmt: IDWriteTextFormat,
    center_fmt: IDWriteTextFormat,
    muted_fmt: IDWriteTextFormat,
    sv_bitmap: Option<ID2D1Bitmap>,
    sv_cached_hue: f32,
    hue_bitmap: Option<ID2D1Bitmap>,
    buffer: DibBuffer,
    recreate_streak: u8,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        // SAFETY: Direct2D/DirectWrite resources stay strictly on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let stroke = create_round_stroke_style(&factory)?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let locale = i18n::bcp47_wide();
            let rtl = i18n::is_rtl();
            let dir = if rtl {
                DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
            } else {
                DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
            };
            let leading = if rtl {
                DWRITE_TEXT_ALIGNMENT_TRAILING
            } else {
                DWRITE_TEXT_ALIGNMENT_LEADING
            };
            let title_fmt = write.CreateTextFormat(
                w!("Segoe UI Variable"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                16.0,
                PCWSTR(locale.as_ptr()),
            )?;
            let _ = title_fmt.SetReadingDirection(dir);
            let _ = title_fmt.SetTextAlignment(leading);
            let _ = title_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = title_fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);

            let label_fmt = write.CreateTextFormat(
                w!("Segoe UI Variable"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                12.5,
                PCWSTR(locale.as_ptr()),
            )?;
            let _ = label_fmt.SetReadingDirection(dir);
            let _ = label_fmt.SetTextAlignment(leading);
            let _ = label_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);

            let mono_fmt = write.CreateTextFormat(
                w!("Consolas"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                15.0,
                w!("en-US"),
            )?;
            let _ = mono_fmt.SetReadingDirection(DWRITE_READING_DIRECTION_LEFT_TO_RIGHT);
            let _ = mono_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
            let _ = mono_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = mono_fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);

            let center_fmt = write.CreateTextFormat(
                w!("Segoe UI Variable"),
                None,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                12.5,
                PCWSTR(locale.as_ptr()),
            )?;
            let _ = center_fmt.SetReadingDirection(dir);
            let _ = center_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER);
            let _ = center_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = center_fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);

            let muted_fmt = write.CreateTextFormat(
                w!("Segoe UI Variable"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                11.5,
                PCWSTR(locale.as_ptr()),
            )?;
            let _ = muted_fmt.SetReadingDirection(dir);
            let _ = muted_fmt.SetTextAlignment(leading);
            let _ = muted_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = muted_fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);

            Ok(Self {
                factory,
                target,
                brush,
                stroke,
                title_fmt,
                label_fmt,
                mono_fmt,
                center_fmt,
                muted_fmt,
                sv_bitmap: None,
                sv_cached_hue: -1.0,
                hue_bitmap: None,
                buffer: DibBuffer::new()?,
                recreate_streak: 0,
            })
        }
    }

    unsafe fn ensure_bitmaps(&mut self, hue: f32) {
        let bmp_props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        // SAFETY: Generates bounded BGRA pixel buffers and uploads them to the live D2D target.
        unsafe {
            if self.hue_bitmap.is_none() {
                let mut pixels = vec![0_u8; (HUE_BMP_W * HUE_BMP_H * 4) as usize];
                for x in 0..HUE_BMP_W {
                    let h = (x as f32 / HUE_BMP_W as f32) * 360.0;
                    let (r, g, b) = hsv_to_rgb(h, 1.0, 1.0);
                    let off = (x * 4) as usize;
                    pixels[off] = b;
                    pixels[off + 1] = g;
                    pixels[off + 2] = r;
                    pixels[off + 3] = 255;
                }
                self.hue_bitmap = self
                    .target
                    .CreateBitmap(
                        D2D_SIZE_U {
                            width: HUE_BMP_W,
                            height: HUE_BMP_H,
                        },
                        Some(pixels.as_ptr().cast()),
                        HUE_BMP_W * 4,
                        &bmp_props,
                    )
                    .ok();
            }
            if self.sv_bitmap.is_none() || (self.sv_cached_hue - hue).abs() > 0.25 {
                let mut pixels = vec![0_u8; (SV_BMP_W * SV_BMP_H * 4) as usize];
                for y in 0..SV_BMP_H {
                    let v = 1.0 - (y as f32 / (SV_BMP_H - 1) as f32);
                    for x in 0..SV_BMP_W {
                        let s = x as f32 / (SV_BMP_W - 1) as f32;
                        let (r, g, b) = hsv_to_rgb(hue, s, v);
                        let off = ((y * SV_BMP_W + x) * 4) as usize;
                        pixels[off] = b;
                        pixels[off + 1] = g;
                        pixels[off + 2] = r;
                        pixels[off + 3] = 255;
                    }
                }
                self.sv_bitmap = self
                    .target
                    .CreateBitmap(
                        D2D_SIZE_U {
                            width: SV_BMP_W,
                            height: SV_BMP_H,
                        },
                        Some(pixels.as_ptr().cast()),
                        SV_BMP_W * 4,
                        &bmp_props,
                    )
                    .ok();
                self.sv_cached_hue = hue;
            }
        }
    }

    fn render(&mut self, dc: HDC, client: RECT) -> bool {
        let width = (client.right - client.left).max(1);
        let height = (client.bottom - client.top).max(1);
        if !self.buffer.ensure_exact(width, height) {
            return false;
        }
        let (
            scale,
            hue,
            sat,
            val,
            use_system,
            hex_text,
            hex_caret,
            hex_sel,
            hex_invalid,
            hover,
            pressed,
            focus,
        ) = STATE.with(|s| {
            let st = s.borrow();
            (
                st.scale.max(0.5),
                st.hue,
                st.sat,
                st.val,
                st.use_system,
                st.hex_text.clone(),
                st.hex_caret,
                st.hex_select_all,
                st.hex_invalid,
                st.hover,
                st.pressed,
                st.focus,
            )
        });
        let rtl = i18n::is_rtl();
        let hc = high_contrast_enabled();
        let active_rgb = if use_system {
            menu::system_accent_rgb()
        } else {
            hsv_to_rgb(hue, sat, val)
        };
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        // SAFETY: buffer.dc() holds a live 32-bit DIBSection of at least width x height pixels.
        unsafe {
            let accent = colorref_to_d2d(
                if hc {
                    COLORREF(GetSysColor(COLOR_HIGHLIGHT))
                } else {
                    menu::effective_accent_colorref()
                },
                1.0,
            );
            let accent_text = colorref_to_d2d(
                if hc {
                    COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT))
                } else {
                    menu::effective_accent_text_colorref()
                },
                1.0,
            );
            let bg = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOW)), 1.0)
            } else {
                rgba(0, 0, 0, 1.0)
            };
            let card_bg = if hc { bg } else { rgba(10, 10, 13, 1.0) };
            let text_main = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0)
            } else {
                rgba(245, 245, 247, 1.0)
            };
            let text_muted = if hc {
                text_main
            } else {
                rgba(146, 148, 162, 1.0)
            };
            let card_border = if hc { text_main } else { rgba(34, 34, 42, 1.0) };

            if self.target.BindDC(self.buffer.dc(), &local).is_err() {
                return false;
            }
            self.ensure_bitmaps(hue);
            self.target.BeginDraw();
            self.target.SetTransform(&Matrix3x2 {
                M11: scale,
                M22: scale,
                ..Default::default()
            });
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.Clear(Some(&bg));

            // Header title + System Default toggle button
            i18n::with_wide("accent-picker-heading", |w| {
                self.draw_wide(w, &self.title_fmt, heading_rect(rtl), text_main);
            });
            i18n::with_wide("accent-picker-system", |w| {
                self.draw_pill(
                    system_btn_rect(rtl),
                    w,
                    use_system,
                    hover == Some(Hit::SystemBtn),
                    pressed == Some(Hit::SystemBtn),
                    focus == Some(FocusTarget::SystemBtn),
                    true,
                    hc,
                    accent,
                    accent_text,
                    bg,
                    text_main,
                );
            });

            // 2D HSV Saturation / Value square
            let sv_rc = sv_rect();
            if let Some(bmp) = &self.sv_bitmap {
                self.target.DrawBitmap(
                    bmp,
                    Some(&sv_rc),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
            self.brush
                .SetColor(&if hc { text_main } else { rgba(48, 48, 60, 1.0) });
            self.target.DrawRectangle(&sv_rc, &self.brush, 1.0, None);
            let cx = sv_rc.left + sat * (sv_rc.right - sv_rc.left);
            let cy = sv_rc.top + (1.0 - val) * (sv_rc.bottom - sv_rc.top);
            let ring = D2D1_ELLIPSE {
                point: Vector2 { X: cx, Y: cy },
                radiusX: 7.0,
                radiusY: 7.0,
            };
            self.brush.SetColor(&rgba(0, 0, 0, 0.85));
            self.target.DrawEllipse(&ring, &self.brush, 3.0, None);
            self.brush.SetColor(&rgba(255, 255, 255, 1.0));
            self.target.DrawEllipse(&ring, &self.brush, 1.6, None);

            // Horizontal Rainbow Hue slider
            let hue_rc = hue_rect();
            if let Some(bmp) = &self.hue_bitmap {
                self.target.DrawBitmap(
                    bmp,
                    Some(&hue_rc),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
            self.brush
                .SetColor(&if hc { text_main } else { rgba(48, 48, 60, 1.0) });
            self.target.DrawRectangle(&hue_rc, &self.brush, 1.0, None);
            let hx = hue_rc.left + (hue / 360.0).clamp(0.0, 1.0) * (hue_rc.right - hue_rc.left);
            let hy = (hue_rc.top + hue_rc.bottom) * 0.5;
            let hue_rgb = hsv_to_rgb(hue, 1.0, 1.0);
            let thumb = D2D1_ELLIPSE {
                point: Vector2 { X: hx, Y: hy },
                radiusX: 9.0,
                radiusY: 9.0,
            };
            self.brush
                .SetColor(&rgba(hue_rgb.0, hue_rgb.1, hue_rgb.2, 1.0));
            self.target.FillEllipse(&thumb, &self.brush);
            self.brush.SetColor(&rgba(0, 0, 0, 0.85));
            self.target.DrawEllipse(&thumb, &self.brush, 2.8, None);
            self.brush.SetColor(&rgba(255, 255, 255, 1.0));
            self.target.DrawEllipse(&thumb, &self.brush, 1.5, None);

            // Preset swatches section
            i18n::with_wide("accent-picker-presets", |w| {
                self.draw_wide(
                    w,
                    &self.label_fmt,
                    rect(
                        SV_LEFT + 2.0,
                        PRESETS_LABEL_TOP,
                        SV_RIGHT - 2.0,
                        PRESETS_TOP - 2.0,
                    ),
                    text_muted,
                );
            });
            for (i, &rgb) in menu::PRESET_ACCENTS.iter().enumerate() {
                let r = swatch_rect(i, rtl);
                let is_active = !use_system && active_rgb == rgb;
                let hovered = hover == Some(Hit::Swatch(i));
                let focused = focus == Some(FocusTarget::Swatch(i));
                let fill = rgba(rgb.0, rgb.1, rgb.2, 1.0);
                let border = if is_active || focused {
                    rgba(255, 255, 255, 0.95)
                } else if hovered {
                    rgba(255, 255, 255, 0.65)
                } else {
                    rgba(255, 255, 255, 0.16)
                };
                self.fill_round(r, 8.0, fill, border);
                if is_active {
                    let check_rgb = menu::accent_text_rgb(rgb);
                    self.brush
                        .SetColor(&rgba(check_rgb.0, check_rgb.1, check_rgb.2, 1.0));
                    let cx = (r.left + r.right) * 0.5;
                    let cy = (r.top + r.bottom) * 0.5;
                    self.target.DrawLine(
                        Vector2 {
                            X: cx - 5.0,
                            Y: cy + 0.5,
                        },
                        Vector2 {
                            X: cx - 1.4,
                            Y: cy + 4.2,
                        },
                        &self.brush,
                        2.1,
                        Some(&self.stroke),
                    );
                    self.target.DrawLine(
                        Vector2 {
                            X: cx - 1.4,
                            Y: cy + 4.2,
                        },
                        Vector2 {
                            X: cx + 5.5,
                            Y: cy - 3.6,
                        },
                        &self.brush,
                        2.1,
                        Some(&self.stroke),
                    );
                }
            }

            // HEX input card
            self.fill_round(
                rect(SV_LEFT, HEX_CARD_TOP, SV_RIGHT, HEX_CARD_BOTTOM),
                10.0,
                card_bg,
                card_border,
            );
            let (swatch_rc, input_rc, apply_rc) = hex_row_rects(rtl);
            // Live swatch preview with contrast-tested "Aa"
            let sw_fill = rgba(active_rgb.0, active_rgb.1, active_rgb.2, 1.0);
            let sw_ink_rgb = menu::accent_text_rgb(active_rgb);
            self.fill_round(swatch_rc, 7.0, sw_fill, rgba(255, 255, 255, 0.22));
            let aa_w: [u16; 2] = [b'A' as u16, b'a' as u16];
            self.draw_wide(
                &aa_w,
                &self.center_fmt,
                swatch_rc,
                rgba(sw_ink_rgb.0, sw_ink_rgb.1, sw_ink_rgb.2, 1.0),
            );

            // HEX text field
            let hex_focused = focus == Some(FocusTarget::HexBox);
            let input_border = if hex_invalid {
                rgba(240, 96, 106, 1.0)
            } else if hex_focused {
                accent
            } else if hover == Some(Hit::HexBox) {
                rgba(76, 76, 92, 1.0)
            } else if hc {
                text_main
            } else {
                rgba(46, 46, 58, 1.0)
            };
            self.fill_round(
                input_rc,
                7.0,
                if hc { bg } else { rgba(16, 16, 21, 1.0) },
                input_border,
            );
            let text_rc = rect(
                input_rc.left + 10.0,
                input_rc.top,
                input_rc.right - 10.0,
                input_rc.bottom,
            );
            if hex_focused && hex_sel && !hex_text.is_empty() {
                let sel_w = (hex_text.len() as f32 * 8.6).min(text_rc.right - text_rc.left);
                self.fill_round(
                    rect(
                        text_rc.left - 2.0,
                        text_rc.top + 6.0,
                        text_rc.left + sel_w + 2.0,
                        text_rc.bottom - 6.0,
                    ),
                    3.0,
                    rgba(accent.r_u8(), accent.g_u8(), accent.b_u8(), 0.35),
                    rgba(0, 0, 0, 0.0),
                );
            }
            let hex_w: Vec<u16> = hex_text.encode_utf16().collect();
            self.draw_wide(&hex_w, &self.mono_fmt, text_rc, text_main);
            if hex_focused && !hex_sel {
                let caret_x = (text_rc.left + (hex_caret.min(hex_text.len()) as f32) * 8.25)
                    .min(text_rc.right - 2.0);
                self.brush.SetColor(&text_main);
                self.target.DrawLine(
                    Vector2 {
                        X: caret_x,
                        Y: input_rc.top + 8.0,
                    },
                    Vector2 {
                        X: caret_x,
                        Y: input_rc.bottom - 8.0,
                    },
                    &self.brush,
                    1.4,
                    None,
                );
            }

            // Apply button
            let hex_valid = menu::parse_hex_color(&hex_text).is_some();
            i18n::with_wide("accent-picker-apply", |w| {
                self.draw_pill(
                    apply_rc,
                    w,
                    false,
                    hover == Some(Hit::ApplyBtn),
                    pressed == Some(Hit::ApplyBtn),
                    focus == Some(FocusTarget::ApplyBtn),
                    hex_valid,
                    hc,
                    accent,
                    accent_text,
                    bg,
                    text_main,
                );
            });

            // Hint or invalid notice
            let hint_key = if hex_invalid {
                "accent-picker-invalid"
            } else {
                "accent-picker-hint"
            };
            let hint_ink = if hex_invalid && !hc {
                rgba(244, 114, 124, 1.0)
            } else {
                text_muted
            };
            i18n::with_wide(hint_key, |w| {
                self.draw_wide(
                    w,
                    &self.muted_fmt,
                    rect(SV_LEFT + 2.0, HINT_TOP, SV_RIGHT - 2.0, HINT_TOP + 22.0),
                    hint_ink,
                );
            });

            // Footer: active summary + Done button
            let (status_rc, done_rc) = footer_rects(rtl);
            if use_system {
                i18n::with_wide("accent-picker-status-system", |w| {
                    self.draw_wide(w, &self.muted_fmt, status_rc, text_muted);
                });
            } else {
                let code = menu::format_hex_color(active_rgb);
                let code_w: Vec<u16> = code.encode_utf16().collect();
                self.draw_wide(&code_w, &self.mono_fmt, status_rc, text_muted);
            }
            i18n::with_wide("picker-done", |w| {
                self.draw_pill(
                    done_rc,
                    w,
                    false,
                    hover == Some(Hit::DoneBtn),
                    pressed == Some(Hit::DoneBtn),
                    focus == Some(FocusTarget::DoneBtn),
                    true,
                    hc,
                    accent,
                    accent_text,
                    bg,
                    text_main,
                );
            });

            let finish = self.target.EndDraw(None, None);
            if let Err(err) = finish {
                if err.code() == D2DERR_RECREATE_TARGET && self.recreate_streak < 2 {
                    self.recreate_streak += 1;
                    if let Ok((target, brush)) = create_bgra_dc_target(&self.factory) {
                        self.target = target;
                        self.brush = brush;
                        self.sv_bitmap = None;
                        self.hue_bitmap = None;
                        return true;
                    }
                }
                return false;
            }
            self.recreate_streak = 0;
            let _ = BitBlt(
                dc,
                0,
                0,
                width,
                height,
                Some(self.buffer.dc()),
                0,
                0,
                SRCCOPY,
            );
            false
        }
    }

    unsafe fn fill_round(
        &self,
        r: D2D_RECT_F,
        radius: f32,
        fill: D2D1_COLOR_F,
        border: D2D1_COLOR_F,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            if fill.a > 0.0 {
                self.brush.SetColor(&fill);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: radius,
                        radiusY: radius,
                    },
                    &self.brush,
                );
            }
            if border.a > 0.0 {
                self.brush.SetColor(&border);
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 0.5),
                        radiusX: (radius - 0.5).max(0.0),
                        radiusY: (radius - 0.5).max(0.0),
                    },
                    &self.brush,
                    1.0,
                    None,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_pill(
        &self,
        r: D2D_RECT_F,
        wide: &[u16],
        active: bool,
        hovered: bool,
        pressed: bool,
        focused: bool,
        enabled: bool,
        hc: bool,
        accent: D2D1_COLOR_F,
        accent_text: D2D1_COLOR_F,
        bg: D2D1_COLOR_F,
        text_main: D2D1_COLOR_F,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if hc {
                let dis = colorref_to_d2d(COLORREF(GetSysColor(COLOR_GRAYTEXT)), 1.0);
                if !enabled {
                    (bg, dis, dis)
                } else if active || hovered || pressed {
                    (accent, text_main, accent_text)
                } else {
                    (bg, if focused { accent } else { text_main }, text_main)
                }
            } else if !enabled {
                (
                    rgba(12, 12, 16, 1.0),
                    rgba(28, 28, 36, 1.0),
                    rgba(92, 92, 106, 1.0),
                )
            } else if active {
                (accent, accent, accent_text)
            } else if pressed {
                (rgba(14, 14, 18, 1.0), rgba(66, 66, 80, 1.0), text_main)
            } else if hovered {
                (rgba(30, 30, 38, 1.0), rgba(74, 74, 88, 1.0), text_main)
            } else {
                (
                    rgba(18, 18, 23, 1.0),
                    if focused {
                        accent
                    } else {
                        rgba(42, 42, 52, 1.0)
                    },
                    text_main,
                )
            };
            self.fill_round(r, 8.0, fill, border);
            self.draw_wide(wide, &self.center_fmt, r, ink);
        }
    }

    unsafe fn draw_wide(
        &self,
        wide: &[u16],
        fmt: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw with a live DirectWrite format.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                wide,
                fmt,
                &bounds,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

trait ColorU8Ext {
    fn r_u8(self) -> u8;
    fn g_u8(self) -> u8;
    fn b_u8(self) -> u8;
}

impl ColorU8Ext for D2D1_COLOR_F {
    fn r_u8(self) -> u8 {
        (self.r * 255.0).round().clamp(0.0, 255.0) as u8
    }
    fn g_u8(self) -> u8 {
        (self.g * 255.0).round().clamp(0.0, 255.0) as u8
    }
    fn b_u8(self) -> u8 {
        (self.b * 255.0).round().clamp(0.0, 255.0) as u8
    }
}

fn paint(dc: HDC, client: RECT) -> bool {
    PAINTER.with(|slot| {
        let mut guard = slot.borrow_mut();
        if guard.is_none() {
            *guard = DialogPainter::new().ok();
        }
        guard
            .as_mut()
            .is_some_and(|painter| painter.render(dc, client))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_rgb_round_trip_preserves_primaries_and_presets() {
        let samples = [
            (255, 0, 0),
            (0, 255, 0),
            (0, 0, 255),
            (255, 255, 0),
            (0, 255, 255),
            (255, 0, 255),
            (0, 0, 0),
            (255, 255, 255),
            (128, 128, 128),
        ];
        for rgb in samples.into_iter().chain(menu::PRESET_ACCENTS) {
            let (h, s, v) = rgb_to_hsv(rgb);
            let out = hsv_to_rgb(h, s, v);
            assert!(
                out.0.abs_diff(rgb.0) <= 1
                    && out.1.abs_diff(rgb.1) <= 1
                    && out.2.abs_diff(rgb.2) <= 1,
                "HSV round-trip drifted for {rgb:?} -> ({h:.1}, {s:.3}, {v:.3}) -> {out:?}"
            );
        }
    }

    #[test]
    fn accent_picker_rtl_mirrors_header_swatches_and_footer() {
        assert!(system_btn_rect(false).left > heading_rect(false).left);
        assert!(system_btn_rect(true).left < heading_rect(true).left);
        assert!(swatch_rect(0, false).left < swatch_rect(5, false).left);
        assert!(swatch_rect(0, true).left > swatch_rect(5, true).left);
        let (ltr_sw, _, ltr_ap) = hex_row_rects(false);
        let (rtl_sw, _, rtl_ap) = hex_row_rects(true);
        assert!(ltr_sw.left < ltr_ap.left);
        assert!(rtl_sw.left > rtl_ap.left);
        let (_, ltr_done) = footer_rects(false);
        let (_, rtl_done) = footer_rects(true);
        assert!(ltr_done.left > rtl_done.left);
    }
}
