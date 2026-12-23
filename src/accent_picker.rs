//! AMOLED black Accent Color picker dialog with interactive 2D HSV palette, Hue slider,
//! editable HEX code input, live preview, RTL, DPI, and High Contrast support.
use super::{
    i18n, menu,
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_RADIUS, DIALOG_PRIMARY_BTN_W,
        DialogPalette, DibBuffer, apply_amoled_chrome, blit_dialog_buffer, client_mouse_xy,
        compute_clamped_dialog_scale, create_bgra_dc_target, dialog_ex_style, format_dialog_title,
        handle_dialog_dpi_changed, high_contrast_enabled, isolate_ltr_tokens,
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
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::*,
            Input::KeyboardAndMouse::{
                GetKeyState, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
                VK_BACK, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT,
                VK_MENU, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 468;
const LOGICAL_H: i32 = 400;
const MARGIN: f32 = 16.0;
const SV_LEFT: f32 = MARGIN;
const SV_TOP: f32 = 16.0;
const SV_RIGHT: f32 = 452.0;
const SV_BOTTOM: f32 = 206.0;
const HUE_TOP: f32 = 218.0;
const HUE_BOTTOM: f32 = 238.0;
const HEX_CARD_TOP: f32 = 252.0;
const HEX_CARD_BOTTOM: f32 = 316.0;
const HINT_TOP: f32 = 322.0;
const FOOTER_TOP: f32 = 352.0;
const FOOTER_BOTTOM: f32 = FOOTER_TOP + DIALOG_PRIMARY_BTN_H;

const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;
const SV_BMP_W: u32 = 180;
const SV_BMP_H: u32 = 90;
const HUE_BMP_W: u32 = 360;
const HUE_BMP_H: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    SystemBtn,
    SvCanvas,
    HueBar,
    HexBox,
    ApplyBtn,
    DoneBtn,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FocusTarget {
    SvCanvas,
    HueBar,
    SystemBtn,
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
    tracking_mouse: bool,
    dirty_registry: bool,
    persisted_choice: Option<(u8, u8, u8)>,
    last_notified: Option<Option<(u8, u8, u8)>>,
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
            tracking_mouse: false,
            dirty_registry: false,
            persisted_choice: None,
            last_notified: None,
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
        let ex_style = dialog_ex_style();
        let mut chrome = RECT::default();
        let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, ex_style, dpi);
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
        let _ = AdjustWindowRectExForDpi(&mut frame, style, false, ex_style, dpi);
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
            st.tracking_mouse = false;
            st.dirty_registry = false;
            st.persisted_choice = custom;
            st.last_notified = Some(custom);
        });

        let title = menu::wide(&format_dialog_title(&i18n::t("accent-picker-title")));
        let Ok(hwnd) = CreateWindowExW(
            ex_style,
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
        apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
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

pub(super) fn refresh_system_accent() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        if STATE.with(|s| s.borrow().use_system) {
            sync_state_to_choice(None);
        }
        // SAFETY: Repaints our owned Accent picker HWND on system accent color update.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

pub(super) fn discard_and_close() {
    STATE.with(|slot| slot.borrow_mut().dirty_registry = false);
    close();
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

fn sv_rect() -> D2D_RECT_F {
    rect(SV_LEFT, SV_TOP, SV_RIGHT, SV_BOTTOM)
}

fn hue_rect() -> D2D_RECT_F {
    rect(SV_LEFT, HUE_TOP, SV_RIGHT, HUE_BOTTOM)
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

fn footer_rects(rtl: bool) -> (D2D_RECT_F, D2D_RECT_F, D2D_RECT_F) {
    let done_w = DIALOG_PRIMARY_BTN_W;
    let sys_w = 124.0;
    let gap = 8.0;
    if rtl {
        let done = rect(SV_LEFT, FOOTER_TOP, SV_LEFT + done_w, FOOTER_BOTTOM);
        let sys = rect(
            done.right + gap,
            FOOTER_TOP,
            done.right + gap + sys_w,
            FOOTER_BOTTOM,
        );
        let status = rect(sys.right + gap, FOOTER_TOP, SV_RIGHT, FOOTER_BOTTOM);
        (status, sys, done)
    } else {
        let done = rect(SV_RIGHT - done_w, FOOTER_TOP, SV_RIGHT, FOOTER_BOTTOM);
        let sys = rect(
            done.left - gap - sys_w,
            FOOTER_TOP,
            done.left - gap,
            FOOTER_BOTTOM,
        );
        let status = rect(SV_LEFT, FOOTER_TOP, sys.left - gap, FOOTER_BOTTOM);
        (status, sys, done)
    }
}

fn hit_test(x: f32, y: f32, rtl: bool) -> Option<Hit> {
    if contains(sv_rect(), x, y) {
        return Some(Hit::SvCanvas);
    }
    if contains(hue_rect(), x, y) {
        return Some(Hit::HueBar);
    }
    let (_, input_rc, apply_rc) = hex_row_rects(rtl);
    if contains(input_rc, x, y) {
        return Some(Hit::HexBox);
    }
    if contains(apply_rc, x, y) {
        return Some(Hit::ApplyBtn);
    }
    let (_, sys_rc, done_rc) = footer_rects(rtl);
    if contains(sys_rc, x, y) {
        return Some(Hit::SystemBtn);
    }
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

fn sync_state_to_choice(choice: Option<(u8, u8, u8)>) {
    let rgb = choice.unwrap_or_else(menu::system_accent_rgb);
    let (h, s, v) = rgb_to_hsv(rgb);
    let hex = menu::format_hex_color(rgb);
    STATE.with(|cell| {
        let mut st = cell.borrow_mut();
        if s > 0.005 || choice.is_none() {
            st.hue = h;
        }
        st.sat = s;
        st.val = v;
        st.use_system = choice.is_none();
        st.hex_caret = hex.len();
        st.hex_text = hex;
        st.hex_select_all = false;
        st.hex_invalid = false;
        st.dirty_registry = false;
        st.last_notified = Some(choice);
    });
}

fn revert_failed_save() {
    let (prev, owner) = STATE.with(|cell| {
        let st = cell.borrow();
        (st.persisted_choice, st.owner)
    });
    menu::preview_custom_accent_rgb(prev);
    sync_state_to_choice(prev);
    if !owner.is_invalid() {
        menu::notify_save_failed(owner);
    }
    notify_owner();
}

fn apply_rgb_choice(rgb: (u8, u8, u8), persist: bool, keep_hue: bool) {
    let should_notify = STATE.with(|cell| {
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
        let changed = st.last_notified != Some(Some(rgb));
        if changed {
            st.last_notified = Some(Some(rgb));
        }
        changed
    });
    if persist {
        if menu::set_custom_accent_rgb(Some(rgb)) {
            STATE.with(|cell| cell.borrow_mut().persisted_choice = Some(rgb));
            notify_owner();
        } else {
            revert_failed_save();
        }
    } else {
        menu::preview_custom_accent_rgb(Some(rgb));
        if should_notify {
            notify_owner();
        }
    }
}

fn apply_system_choice() {
    if menu::set_custom_accent_rgb(None) {
        STATE.with(|cell| cell.borrow_mut().persisted_choice = None);
        sync_state_to_choice(None);
        notify_owner();
    } else {
        revert_failed_save();
    }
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
        if menu::set_custom_accent_rgb(choice) {
            STATE.with(|cell| cell.borrow_mut().persisted_choice = choice);
        } else {
            revert_failed_save();
        }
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

/// Extracts a valid `#RRGGBB` / `RRGGBB` / `#RGB` / `RGB` token from clipboard text such as
/// `"color: #0078D4;"` without swallowing stray hex letters (`c` from `"color"`).
fn extract_hex_paste_token(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(rgb) = menu::parse_hex_color(trimmed) {
        return Some(menu::format_hex_color(rgb));
    }
    let bytes = trimmed.as_bytes();
    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'#' {
            let rest = &trimmed[idx + 1..];
            let hex_len = rest.bytes().take_while(|c| c.is_ascii_hexdigit()).count();
            if hex_len == 6 || hex_len == 3 {
                let candidate = &trimmed[idx..idx + 1 + hex_len];
                if let Some(rgb) = menu::parse_hex_color(candidate) {
                    return Some(menu::format_hex_color(rgb));
                }
            }
        }
    }
    for token in trimmed.split(|c: char| !c.is_ascii_alphanumeric() && c != '#') {
        if matches!(token.len(), 3 | 6)
            && token.bytes().all(|c| c.is_ascii_hexdigit())
            && let Some(rgb) = menu::parse_hex_color(token)
        {
            return Some(menu::format_hex_color(rgb));
        }
    }
    None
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
        let max_len = if upper == '#' || st.hex_text.starts_with('#') {
            7
        } else {
            6
        };
        if st.hex_text.len() >= max_len {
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
        if menu::set_custom_accent_rgb(Some(rgb)) {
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
                st.persisted_choice = Some(rgb);
                st.last_notified = Some(Some(rgb));
            });
            notify_owner();
        } else {
            revert_failed_save();
        }
    }
    true
}

fn next_focus(current: Option<FocusTarget>, reverse: bool, apply_enabled: bool) -> FocusTarget {
    let mut order = Vec::with_capacity(6);
    order.push(FocusTarget::SvCanvas);
    order.push(FocusTarget::HueBar);
    order.push(FocusTarget::HexBox);
    if apply_enabled {
        order.push(FocusTarget::ApplyBtn);
    }
    order.push(FocusTarget::SystemBtn);
    order.push(FocusTarget::DoneBtn);
    let Some(cur) = current else {
        return if reverse {
            FocusTarget::DoneBtn
        } else {
            FocusTarget::SvCanvas
        };
    };
    let idx = order.iter().position(|&t| t == cur).unwrap_or(0);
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
                let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
                let ex_style = WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
                if let Some((_, scale)) = handle_dialog_dpi_changed(
                    hwnd,
                    wparam,
                    lparam,
                    (LOGICAL_W as f32, LOGICAL_H as f32),
                    240,
                    style,
                    ex_style,
                ) {
                    STATE.with(|s| s.borrow_mut().scale = scale);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                if STATE.with(|s| s.borrow().use_system) {
                    sync_state_to_choice(None);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            m if m == WM_DWMCOLORIZATIONCOLORCHANGED => {
                if STATE.with(|s| s.borrow().use_system) {
                    sync_state_to_choice(None);
                }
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
            WM_SETCURSOR => {
                if (lparam.0 & 0xFFFF) as u32 == HTCLIENT {
                    let cursor_id = STATE.with(|s| {
                        let st = s.borrow();
                        match st.hover {
                            Some(Hit::SvCanvas) => IDC_CROSS,
                            Some(Hit::HexBox) => IDC_IBEAM,
                            Some(Hit::ApplyBtn) => {
                                if menu::parse_hex_color(&st.hex_text).is_some() {
                                    IDC_HAND
                                } else {
                                    IDC_ARROW
                                }
                            }
                            Some(Hit::HueBar | Hit::SystemBtn | Hit::DoneBtn) => IDC_HAND,
                            None => IDC_ARROW,
                        }
                    });
                    if let Ok(cursor) = LoadCursorW(None, cursor_id) {
                        SetCursor(Some(cursor));
                    }
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_MOUSEMOVE => {
                let need_track = STATE.with(|s| !s.borrow().tracking_mouse);
                if need_track {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    if TrackMouseEvent(&mut tme).is_ok() {
                        STATE.with(|s| s.borrow_mut().tracking_mouse = true);
                    }
                }
                let (px, py) = client_mouse_xy(hwnd, lparam);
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
                    st.tracking_mouse = false;
                    st.hover.take().is_some()
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (px, py) = client_mouse_xy(hwnd, lparam);
                let scale = STATE.with(|s| s.borrow().scale.max(0.5));
                let lx = px / scale;
                let ly = py / scale;
                let hit = hit_test(lx, ly, i18n::is_rtl());
                match hit {
                    Some(Hit::SvCanvas) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.drag = DragMode::Sv;
                            st.focus = Some(FocusTarget::SvCanvas);
                        });
                        SetCapture(hwnd);
                        update_from_sv_point(lx, ly);
                    }
                    Some(Hit::HueBar) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.drag = DragMode::Hue;
                            st.focus = Some(FocusTarget::HueBar);
                        });
                        SetCapture(hwnd);
                        update_from_hue_point(lx);
                    }
                    Some(Hit::HexBox) => {
                        let (_, input_rc, _) = hex_row_rects(i18n::is_rtl());
                        let was_focused =
                            STATE.with(|s| s.borrow().focus == Some(FocusTarget::HexBox));
                        if was_focused {
                            let text_now = STATE.with(|s| s.borrow().hex_text.clone());
                            let caret = PAINTER
                                .with(|p| {
                                    let p_ref = p.borrow();
                                    let painter = p_ref.as_ref()?;
                                    let wide: Vec<u16> = text_now.encode_utf16().collect();
                                    let inner_w = (input_rc.right - input_rc.left - 20.0).max(1.0);
                                    let inner_h = (input_rc.bottom - input_rc.top).max(1.0);
                                    let layout = painter
                                        .write
                                        .CreateTextLayout(
                                            &wide,
                                            &painter.mono_fmt,
                                            inner_w,
                                            inner_h,
                                        )
                                        .ok()?;
                                    let mut trailing = windows::core::BOOL(0);
                                    let mut inside = windows::core::BOOL(0);
                                    let mut htm = DWRITE_HIT_TEST_METRICS::default();
                                    layout
                                        .HitTestPoint(
                                            lx - (input_rc.left + 10.0),
                                            inner_h * 0.5,
                                            &mut trailing,
                                            &mut inside,
                                            &mut htm,
                                        )
                                        .ok()?;
                                    let pos = if trailing.as_bool() {
                                        htm.textPosition.saturating_add(htm.length)
                                    } else {
                                        htm.textPosition
                                    } as usize;
                                    Some(pos.min(text_now.len()))
                                })
                                .unwrap_or(text_now.len());
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.hex_select_all = false;
                                st.hex_caret = caret;
                                st.pressed = None;
                            });
                        } else {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.focus = Some(FocusTarget::HexBox);
                                st.hex_select_all = true;
                                st.hex_caret = st.hex_text.len();
                                st.pressed = None;
                            });
                        }
                    }
                    other => {
                        let effective = STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let apply_enabled = menu::parse_hex_color(&st.hex_text).is_some();
                            let eff = match other {
                                Some(Hit::ApplyBtn) if !apply_enabled => None,
                                hit => hit,
                            };
                            st.pressed = eff;
                            if eff.is_some() {
                                st.focus = match eff {
                                    Some(Hit::SystemBtn) => Some(FocusTarget::SystemBtn),
                                    Some(Hit::ApplyBtn) => Some(FocusTarget::ApplyBtn),
                                    Some(Hit::DoneBtn) => Some(FocusTarget::DoneBtn),
                                    _ => None,
                                };
                            }
                            eff
                        });
                        if effective.is_some() {
                            SetCapture(hwnd);
                        }
                    }
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lparam);
                let (scale, drag, pressed) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.drag;
                    st.drag = DragMode::None;
                    (st.scale.max(0.5), d, st.pressed.take())
                });
                release_capture_if_owned(hwnd);
                let hit = hit_test(px / scale, py / scale, i18n::is_rtl());
                STATE.with(|s| s.borrow_mut().hover = hit);
                if drag != DragMode::None {
                    commit_if_dirty();
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                if pressed.is_some() && pressed == hit {
                    match hit {
                        Some(Hit::SystemBtn) => apply_system_choice(),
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
                let alt = (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0;
                let shift = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                let focus = STATE.with(|s| s.borrow().focus);
                if vk == VK_ESCAPE {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if vk == VK_TAB {
                    let apply_enabled =
                        STATE.with(|s| menu::parse_hex_color(&s.borrow().hex_text).is_some());
                    let next = next_focus(focus, shift, apply_enabled);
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
                    if ctrl && !alt {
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
                            b'C' | b'X' => {
                                let txt = STATE.with(|s| s.borrow().hex_text.clone());
                                if !txt.is_empty() {
                                    let units: Vec<u16> = txt.encode_utf16().collect();
                                    let copied = crate::copy(hwnd, &units);
                                    if wparam.0 as u8 == b'X' && copied {
                                        STATE.with(|s| {
                                            let mut st = s.borrow_mut();
                                            st.hex_text.clear();
                                            st.hex_caret = 0;
                                            st.hex_select_all = false;
                                            st.hex_invalid = false;
                                        });
                                        let _ = InvalidateRect(Some(hwnd), None, false);
                                    }
                                }
                                return LRESULT(0);
                            }
                            b'V' => {
                                if let Some(units) = crate::read_clipboard_text(hwnd) {
                                    let pasted = String::from_utf16_lossy(&units);
                                    if let Some(token) = extract_hex_paste_token(&pasted) {
                                        STATE.with(|s| {
                                            let mut st = s.borrow_mut();
                                            st.hex_caret = token.len();
                                            st.hex_text = token;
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
                        Some(FocusTarget::SvCanvas)
                            if matches!(vk, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) =>
                        {
                            let step = if shift { 0.08_f32 } else { 0.03_f32 };
                            let rgb = STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                match vk {
                                    VK_LEFT => st.sat = (st.sat - step).clamp(0.0, 1.0),
                                    VK_RIGHT => st.sat = (st.sat + step).clamp(0.0, 1.0),
                                    VK_UP => st.val = (st.val + step).clamp(0.0, 1.0),
                                    VK_DOWN => st.val = (st.val - step).clamp(0.0, 1.0),
                                    _ => {}
                                }
                                hsv_to_rgb(st.hue, st.sat, st.val)
                            });
                            apply_rgb_choice(rgb, true, true);
                            let _ = InvalidateRect(Some(hwnd), None, false);
                            return LRESULT(0);
                        }
                        Some(FocusTarget::HueBar)
                            if matches!(vk, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) =>
                        {
                            let step = if shift { 12.0_f32 } else { 3.0_f32 };
                            let rgb = STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                let delta = if matches!(vk, VK_RIGHT | VK_UP) {
                                    step
                                } else {
                                    -step
                                };
                                st.hue = (st.hue + delta).rem_euclid(360.0);
                                if st.sat < 0.02 && st.val < 0.02 {
                                    st.sat = 0.85;
                                    st.val = 0.85;
                                }
                                hsv_to_rgb(st.hue, st.sat, st.val)
                            });
                            apply_rgb_choice(rgb, true, true);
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
    write: IDWriteFactory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    mono_fmt: IDWriteTextFormat,
    mono_status_fmt: IDWriteTextFormat,
    center_fmt: IDWriteTextFormat,
    muted_fmt: IDWriteTextFormat,
    sv_bitmap: Option<ID2D1Bitmap>,
    sv_pixels: Vec<u8>,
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
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let locale = i18n::bcp47_wide();
            let rtl = i18n::is_rtl();
            let dir = if rtl {
                DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
            } else {
                DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
            };
            let make = |size: f32, weight: DWRITE_FONT_WEIGHT, align: DWRITE_TEXT_ALIGNMENT| {
                let fmt = write.CreateTextFormat(
                    w!("Segoe UI Variable"),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale.as_ptr()),
                )?;
                let _ = fmt.SetReadingDirection(dir);
                let _ = fmt.SetTextAlignment(align);
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                if let Ok(sign) = write.CreateEllipsisTrimmingSign(&fmt) {
                    let _ = fmt.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            delimiter: 0,
                            delimiterCount: 0,
                        },
                        &sign,
                    );
                }
                Ok::<IDWriteTextFormat, windows::core::Error>(fmt)
            };
            let center_fmt = make(
                12.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?;
            let muted_fmt = make(
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;

            let make_mono = |align: DWRITE_TEXT_ALIGNMENT| {
                let fmt = write.CreateTextFormat(
                    w!("Consolas"),
                    None,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    15.0,
                    w!("en-US"),
                )?;
                let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_LEFT_TO_RIGHT);
                let _ = fmt.SetTextAlignment(align);
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                Ok::<IDWriteTextFormat, windows::core::Error>(fmt)
            };
            let mono_fmt = make_mono(DWRITE_TEXT_ALIGNMENT_LEADING)?;
            let mono_status_fmt = make_mono(if rtl {
                DWRITE_TEXT_ALIGNMENT_TRAILING
            } else {
                DWRITE_TEXT_ALIGNMENT_LEADING
            })?;

            Ok(Self {
                factory,
                write,
                target,
                brush,
                mono_fmt,
                mono_status_fmt,
                center_fmt,
                muted_fmt,
                sv_bitmap: None,
                sv_pixels: vec![0_u8; (SV_BMP_W * SV_BMP_H * 4) as usize],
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
                let expected = (SV_BMP_W * SV_BMP_H * 4) as usize;
                if self.sv_pixels.len() != expected {
                    self.sv_pixels.resize(expected, 0);
                }
                for y in 0..SV_BMP_H {
                    let v = 1.0 - (y as f32 / (SV_BMP_H - 1) as f32);
                    for x in 0..SV_BMP_W {
                        let s = x as f32 / (SV_BMP_W - 1) as f32;
                        let (r, g, b) = hsv_to_rgb(hue, s, v);
                        let off = ((y * SV_BMP_W + x) * 4) as usize;
                        self.sv_pixels[off] = b;
                        self.sv_pixels[off + 1] = g;
                        self.sv_pixels[off + 2] = r;
                        self.sv_pixels[off + 3] = 255;
                    }
                }
                let updated = self.sv_bitmap.as_ref().is_some_and(|bmp| {
                    bmp.CopyFromMemory(None, self.sv_pixels.as_ptr().cast(), SV_BMP_W * 4)
                        .is_ok()
                });
                if !updated {
                    self.sv_bitmap = self
                        .target
                        .CreateBitmap(
                            D2D_SIZE_U {
                                width: SV_BMP_W,
                                height: SV_BMP_H,
                            },
                            Some(self.sv_pixels.as_ptr().cast()),
                            SV_BMP_W * 4,
                            &bmp_props,
                        )
                        .ok();
                }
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
        let pal = DialogPalette::current(hc);
        // SAFETY: buffer.dc() holds a live 32-bit DIBSection of at least width x height pixels.
        unsafe {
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
            self.target.Clear(Some(&pal.bg));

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
                .SetColor(&if focus == Some(FocusTarget::SvCanvas) {
                    pal.accent
                } else if hc {
                    pal.text
                } else {
                    rgba(48, 48, 60, 1.0)
                });
            self.target.DrawRectangle(
                &sv_rc,
                &self.brush,
                if focus == Some(FocusTarget::SvCanvas) {
                    2.0
                } else {
                    1.0
                },
                None,
            );
            let cx = (sv_rc.left + sat * (sv_rc.right - sv_rc.left))
                .clamp(sv_rc.left + 8.5, sv_rc.right - 8.5);
            let cy = (sv_rc.top + (1.0 - val) * (sv_rc.bottom - sv_rc.top))
                .clamp(sv_rc.top + 8.5, sv_rc.bottom - 8.5);
            let ring = D2D1_ELLIPSE {
                point: Vector2 { X: cx, Y: cy },
                radiusX: 6.5,
                radiusY: 6.5,
            };
            self.brush.SetColor(&rgba(0, 0, 0, 0.85));
            self.target.DrawEllipse(&ring, &self.brush, 2.8, None);
            self.brush.SetColor(&rgba(255, 255, 255, 1.0));
            self.target.DrawEllipse(&ring, &self.brush, 1.5, None);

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
            self.brush.SetColor(&if focus == Some(FocusTarget::HueBar) {
                pal.accent
            } else if hc {
                pal.text
            } else {
                rgba(48, 48, 60, 1.0)
            });
            self.target.DrawRectangle(
                &hue_rc,
                &self.brush,
                if focus == Some(FocusTarget::HueBar) {
                    2.0
                } else {
                    1.0
                },
                None,
            );
            let hx = (hue_rc.left + (hue / 360.0).clamp(0.0, 1.0) * (hue_rc.right - hue_rc.left))
                .clamp(hue_rc.left + 9.5, hue_rc.right - 9.5);
            let hy = (hue_rc.top + hue_rc.bottom) * 0.5;
            let hue_rgb = hsv_to_rgb(hue, 1.0, 1.0);
            let thumb = D2D1_ELLIPSE {
                point: Vector2 { X: hx, Y: hy },
                radiusX: 8.0,
                radiusY: 8.0,
            };
            self.brush
                .SetColor(&rgba(hue_rgb.0, hue_rgb.1, hue_rgb.2, 1.0));
            self.target.FillEllipse(&thumb, &self.brush);
            self.brush.SetColor(&rgba(0, 0, 0, 0.85));
            self.target.DrawEllipse(&thumb, &self.brush, 2.6, None);
            self.brush.SetColor(&rgba(255, 255, 255, 1.0));
            self.target.DrawEllipse(&thumb, &self.brush, 1.4, None);

            // HEX input card
            self.fill_round(
                rect(SV_LEFT, HEX_CARD_TOP, SV_RIGHT, HEX_CARD_BOTTOM),
                10.0,
                pal.card_bg,
                pal.card_border,
            );
            let (swatch_rc, input_rc, apply_rc) = hex_row_rects(rtl);
            // Live swatch preview with contrast-tested "Aa"
            let sw_fill = rgba(active_rgb.0, active_rgb.1, active_rgb.2, 1.0);
            let sw_ink_rgb = menu::accent_text_rgb(active_rgb);
            self.fill_round(
                swatch_rc,
                7.0,
                sw_fill,
                if hc {
                    pal.text
                } else {
                    rgba(255, 255, 255, 0.22)
                },
            );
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
                pal.error_border
            } else if hex_focused {
                pal.accent
            } else if hover == Some(Hit::HexBox) {
                if hc {
                    pal.accent
                } else {
                    rgba(76, 76, 92, 1.0)
                }
            } else if hc {
                pal.text
            } else {
                rgba(46, 46, 58, 1.0)
            };
            self.fill_round(
                input_rc,
                7.0,
                if hc { pal.bg } else { rgba(16, 16, 21, 1.0) },
                input_border,
            );
            let text_rc = rect(
                input_rc.left + 10.0,
                input_rc.top,
                input_rc.right - 10.0,
                input_rc.bottom,
            );
            let hex_w: Vec<u16> = hex_text.encode_utf16().collect();
            let inner_w = (text_rc.right - text_rc.left).max(1.0);
            let inner_h = (text_rc.bottom - text_rc.top).max(1.0);
            let hex_layout = self
                .write
                .CreateTextLayout(&hex_w, &self.mono_fmt, inner_w, inner_h)
                .ok();
            let measure_x = |utf16_pos: u32| -> f32 {
                if let Some(layout) = &hex_layout {
                    let mut px = 0.0_f32;
                    let mut py = 0.0_f32;
                    let mut htm = DWRITE_HIT_TEST_METRICS::default();
                    if layout
                        .HitTestTextPosition(utf16_pos, false, &mut px, &mut py, &mut htm)
                        .is_ok()
                    {
                        return px.clamp(0.0, inner_w);
                    }
                }
                (utf16_pos as f32 * 8.5).min(inner_w)
            };
            if hex_focused && hex_sel && !hex_w.is_empty() {
                let sel_w = measure_x(hex_w.len() as u32).min(inner_w);
                let sel_fill = if hc {
                    pal.accent
                } else {
                    D2D1_COLOR_F {
                        a: 0.35,
                        ..pal.accent
                    }
                };
                self.fill_round(
                    rect(
                        text_rc.left - 2.0,
                        text_rc.top + 6.0,
                        (text_rc.left + sel_w + 2.0).min(text_rc.right),
                        text_rc.bottom - 6.0,
                    ),
                    3.0,
                    sel_fill,
                    rgba(0, 0, 0, 0.0),
                );
            }
            let hex_ink = if hc && hex_focused && hex_sel && !hex_w.is_empty() {
                pal.accent_text
            } else {
                pal.text
            };
            if let Some(layout) = &hex_layout {
                self.brush.SetColor(&hex_ink);
                self.target.DrawTextLayout(
                    Vector2 {
                        X: text_rc.left,
                        Y: text_rc.top,
                    },
                    layout,
                    &self.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                );
            } else {
                self.draw_wide(&hex_w, &self.mono_fmt, text_rc, hex_ink);
            }
            if hex_focused && !hex_sel {
                let utf16_caret = hex_text
                    .chars()
                    .take(hex_caret)
                    .map(char::len_utf16)
                    .sum::<usize>() as u32;
                let caret_x =
                    (text_rc.left + measure_x(utf16_caret) + 1.0).min(text_rc.right - 1.5);
                self.brush.SetColor(&pal.text);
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
                    pressed == Some(Hit::ApplyBtn) && hover == Some(Hit::ApplyBtn),
                    focus == Some(FocusTarget::ApplyBtn),
                    hex_valid,
                    &pal,
                );
            });

            // Hint or invalid notice (isolate #RRGGBB / #0078D4 so BiDi never flips `#` in RTL)
            let hint_key = if hex_invalid {
                "accent-picker-invalid"
            } else {
                "accent-picker-hint"
            };
            let hint_ink = if hex_invalid {
                pal.error_text
            } else {
                pal.muted
            };
            let hint_isolated = isolate_ltr_tokens(&i18n::t(hint_key), &["#RRGGBB", "#0078D4"]);
            let hint_w: Vec<u16> = hint_isolated.encode_utf16().collect();
            self.draw_wide(
                &hint_w,
                &self.muted_fmt,
                rect(SV_LEFT + 2.0, HINT_TOP, SV_RIGHT - 2.0, HINT_TOP + 22.0),
                hint_ink,
            );

            // Footer: active summary + subtle System Default toggle + Done button
            let (status_rc, sys_rc, done_rc) = footer_rects(rtl);
            if use_system {
                i18n::with_wide("accent-picker-status-system", |w| {
                    self.draw_wide(w, &self.muted_fmt, status_rc, pal.muted);
                });
            } else {
                let code = menu::format_hex_color(active_rgb);
                let code_w: Vec<u16> = code.encode_utf16().collect();
                self.draw_wide(&code_w, &self.mono_status_fmt, status_rc, pal.muted);
            }
            i18n::with_wide("accent-picker-system", |w| {
                self.draw_ghost_toggle(
                    sys_rc,
                    w,
                    use_system,
                    hover == Some(Hit::SystemBtn),
                    pressed == Some(Hit::SystemBtn) && hover == Some(Hit::SystemBtn),
                    focus == Some(FocusTarget::SystemBtn),
                    &pal,
                );
            });
            i18n::with_wide("picker-done", |w| {
                self.draw_pill(
                    done_rc,
                    w,
                    false,
                    hover == Some(Hit::DoneBtn),
                    pressed == Some(Hit::DoneBtn) && hover == Some(Hit::DoneBtn),
                    focus == Some(FocusTarget::DoneBtn),
                    true,
                    &pal,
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
            blit_dialog_buffer(dc, width, height, self.buffer.dc());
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
    unsafe fn draw_ghost_toggle(
        &self,
        r: D2D_RECT_F,
        wide: &[u16],
        active: bool,
        hovered: bool,
        pressed: bool,
        focused: bool,
        pal: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if pal.hc {
                if active || hovered || pressed {
                    (pal.accent, pal.text, pal.accent_text)
                } else {
                    (
                        pal.bg,
                        if focused { pal.accent } else { pal.text },
                        pal.text,
                    )
                }
            } else if active {
                (
                    D2D1_COLOR_F {
                        a: 0.16,
                        ..pal.accent
                    },
                    if focused {
                        pal.accent
                    } else {
                        D2D1_COLOR_F {
                            a: 0.45,
                            ..pal.accent
                        }
                    },
                    pal.accent,
                )
            } else if pressed {
                (pal.ctrl_pressed, rgba(0, 0, 0, 0.0), pal.text)
            } else if hovered {
                (pal.ctrl_hover, rgba(0, 0, 0, 0.0), pal.text)
            } else {
                (
                    rgba(0, 0, 0, 0.0),
                    if focused {
                        pal.accent
                    } else {
                        rgba(0, 0, 0, 0.0)
                    },
                    pal.muted,
                )
            };
            if fill.a > 0.0 || border.a > 0.0 {
                self.fill_round(r, DIALOG_PRIMARY_BTN_RADIUS, fill, border);
            }
            if focused {
                let on_hl = pal.hc && (active || hovered || pressed);
                let ring_c = if on_hl { pal.accent_text } else { pal.accent };
                let inset = if on_hl { 2.0 } else { 1.0 };
                self.brush.SetColor(&ring_c);
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            r.left + inset,
                            r.top + inset,
                            r.right - inset,
                            r.bottom - inset,
                        ),
                        radiusX: (DIALOG_PRIMARY_BTN_RADIUS - inset).max(1.0),
                        radiusY: (DIALOG_PRIMARY_BTN_RADIUS - inset).max(1.0),
                    },
                    &self.brush,
                    1.8,
                    None,
                );
            }
            self.draw_wide(wide, &self.center_fmt, r, ink);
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
        pal: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if pal.hc {
                if !enabled {
                    (pal.bg, pal.disabled, pal.disabled)
                } else if active || hovered || pressed {
                    (pal.accent, pal.text, pal.accent_text)
                } else {
                    (
                        pal.bg,
                        if focused { pal.accent } else { pal.text },
                        pal.text,
                    )
                }
            } else if !enabled {
                (pal.ctrl_disabled, pal.border_muted, pal.disabled)
            } else if active {
                (pal.accent, pal.accent, pal.accent_text)
            } else if pressed {
                (pal.ctrl_pressed, rgba(66, 66, 80, 1.0), pal.text)
            } else if hovered {
                (pal.ctrl_hover, rgba(74, 74, 88, 1.0), pal.text)
            } else {
                (
                    pal.ctrl_bg,
                    if focused { pal.accent } else { pal.border },
                    pal.text,
                )
            };
            self.fill_round(r, DIALOG_PRIMARY_BTN_RADIUS, fill, border);
            if focused && enabled {
                let on_hl = pal.hc && (active || hovered || pressed);
                let ring_c = if on_hl { pal.accent_text } else { pal.accent };
                let inset = if on_hl { 2.0 } else { 1.0 };
                self.brush.SetColor(&ring_c);
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            r.left + inset,
                            r.top + inset,
                            r.right - inset,
                            r.bottom - inset,
                        ),
                        radiusX: (DIALOG_PRIMARY_BTN_RADIUS - inset).max(1.0),
                        radiusY: (DIALOG_PRIMARY_BTN_RADIUS - inset).max(1.0),
                    },
                    &self.brush,
                    1.8,
                    None,
                );
            }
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
    fn hsv_rgb_round_trip_preserves_primaries_and_samples() {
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
            (0x00, 0x78, 0xD4),
            (0x00, 0xB2, 0x94),
            (0xF7, 0x63, 0x0C),
            (0xE3, 0x00, 0x8C),
        ];
        for rgb in samples {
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
    fn accent_picker_rtl_mirrors_hex_and_footer() {
        let (ltr_sw, _, ltr_ap) = hex_row_rects(false);
        let (rtl_sw, _, rtl_ap) = hex_row_rects(true);
        assert!(ltr_sw.left < ltr_ap.left);
        assert!(rtl_sw.left > rtl_ap.left);
        let (ltr_status, ltr_sys, ltr_done) = footer_rects(false);
        let (rtl_status, rtl_sys, rtl_done) = footer_rects(true);
        assert!(ltr_status.right < ltr_sys.left && ltr_sys.right < ltr_done.left);
        assert!(rtl_done.right < rtl_sys.left && rtl_sys.right < rtl_status.left);
        assert!(ltr_done.left > rtl_done.left);
    }

    #[test]
    fn extract_hex_paste_token_handles_css_snippets_and_bare_hex() {
        assert_eq!(
            extract_hex_paste_token("color: #0078D4;"),
            Some("#0078D4".to_owned())
        );
        assert_eq!(
            extract_hex_paste_token("  #ff8800  "),
            Some("#FF8800".to_owned())
        );
        assert_eq!(
            extract_hex_paste_token("00b294"),
            Some("#00B294".to_owned())
        );
        assert_eq!(
            extract_hex_paste_token("background: rgb(0, 0, 0); /* #1a2b3c */"),
            Some("#1A2B3C".to_owned())
        );
        assert_eq!(extract_hex_paste_token("not-a-color"), None);
    }

    #[test]
    fn next_focus_skips_disabled_apply_button_in_both_directions() {
        assert_eq!(
            next_focus(Some(FocusTarget::HexBox), false, false),
            FocusTarget::SystemBtn
        );
        assert_eq!(
            next_focus(Some(FocusTarget::SystemBtn), true, false),
            FocusTarget::HexBox
        );
        assert_eq!(
            next_focus(Some(FocusTarget::HexBox), false, true),
            FocusTarget::ApplyBtn
        );
        assert_eq!(
            next_focus(Some(FocusTarget::SystemBtn), true, true),
            FocusTarget::ApplyBtn
        );
    }
}
