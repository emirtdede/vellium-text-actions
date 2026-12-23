//! AMOLED black Clipboard History configuration dialog with live real-time slot occupancy gauge,
//! actual Windows Private Working Set & physical RAM telemetry, preset and custom retention / item
//! limits, content type filters, and security controls.
//! Full RTL, DPI scaling, keyboard navigation, and Windows High Contrast support.

use super::{
    clipboard_history::{
        self, ALL_CONTENT_TYPES, CUSTOM_LIMIT_INDEX, CUSTOM_TTL_INDEX, ClipboardHistoryConfig,
        LIMIT_OPTIONS, MAX_CUSTOM_LIMIT, MAX_ITEM_BYTES, MIN_CUSTOM_LIMIT, OccupancyLevel,
        TTL_OPTIONS_SECS, TYPE_CODE_SLUG, TYPE_EMAIL, TYPE_PATH, TYPE_PLAIN_TEXT, TYPE_URL,
        TtlUnit,
    },
    i18n, menu,
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_RADIUS, DIALOG_PRIMARY_BTN_W,
        DialogPalette, DibBuffer, TextInput, TextInputDrawCtx, animations_enabled,
        apply_amoled_chrome, blit_dialog_buffer, client_mouse_xy, compute_clamped_dialog_scale,
        create_bgra_dc_target, create_round_stroke_style, dialog_ex_style, draw_dialog_text_input,
        format_dialog_title, handle_dialog_dpi_changed_with_max, high_contrast_enabled,
        hit_test_text_input_caret, release_capture_if_owned, rgba_u8 as rgba,
    },
};
use fluent_bundle::FluentValue;
use std::{
    cell::{Cell, RefCell},
    time::Instant,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::*,
            Input::KeyboardAndMouse::{
                GetKeyState, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
                VK_A, VK_BACK, VK_C, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME,
                VK_LEFT, VK_MENU, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP, VK_V,
                VK_X,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 544;
const BASE_LOGICAL_H: f32 = 590.0;
const CUSTOM_ROW_EXTRA: f32 = 36.0;
const MAX_LOGICAL_H: f32 = BASE_LOGICAL_H + CUSTOM_ROW_EXTRA * 2.0;
const PAD: f32 = 16.0;
const INNER_W: f32 = LOGICAL_W as f32 - PAD * 2.0;
const BAR_ANIM_TIMER: usize = 1;
const BAR_ANIM_TICK_MS: u32 = 16;
const BAR_ANIM_MS: f32 = 185.0;
const MEM_REFRESH_TIMER: usize = 2;
const MEM_REFRESH_MS: u32 = 1500;

/// Weighted pill widths across INNER_W (512 DIP) with 7 x 5 DIP gaps = 477 DIP total.
/// Gives localized "Session" and "Custom" pills extra breathing room across all 73 languages.
const TTL_PILL_WIDTHS: [f32; 8] = [54.0, 54.0, 54.0, 58.0, 52.0, 52.0, 74.0, 79.0];

const TYPE_FLAGS: [(u8, &str); 5] = [
    (TYPE_PLAIN_TEXT, "clipboard-type-text"),
    (TYPE_URL, "clipboard-type-url"),
    (TYPE_PATH, "clipboard-type-path"),
    (TYPE_EMAIL, "clipboard-type-email"),
    (TYPE_CODE_SLUG, "clipboard-type-code"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit {
    ToggleEnabled,
    Ttl(usize),
    TtlCustom,
    TtlDec,
    TtlInput,
    TtlInc,
    TtlUnit(usize),
    Limit(usize),
    LimitCustom,
    LimitDec,
    LimitInput,
    LimitInc,
    ContentType(usize),
    SkipSensitive,
    ClearOnLock,
    ClearNow,
    Reset,
    Done,
}

#[derive(Clone, Copy, Debug)]
struct Layout {
    ttl_custom_y: Option<f32>,
    limit_label_y: f32,
    limit_pills_y: f32,
    limit_custom_y: Option<f32>,
    types_card_y: f32,
    sec_card_y: f32,
    footer_y: f32,
    logical_h: f32,
}

fn compute_layout(custom_ttl: bool, custom_limit: bool) -> Layout {
    let ttl_extra = if custom_ttl { CUSTOM_ROW_EXTRA } else { 0.0 };
    let lim_extra = if custom_limit { CUSTOM_ROW_EXTRA } else { 0.0 };
    let limit_label_y = 242.0 + ttl_extra;
    let limit_pills_y = 264.0 + ttl_extra;
    Layout {
        ttl_custom_y: custom_ttl.then_some(238.0),
        limit_label_y,
        limit_pills_y,
        limit_custom_y: custom_limit.then_some(limit_pills_y + 36.0),
        types_card_y: 306.0 + ttl_extra + lim_extra,
        sec_card_y: 426.0 + ttl_extra + lim_extra,
        footer_y: 544.0 + ttl_extra + lim_extra,
        logical_h: BASE_LOGICAL_H + ttl_extra + lim_extra,
    }
}

struct State {
    owner: HWND,
    scale: f32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    focus: Option<Hit>,
    tracking_mouse: bool,
    on_change_msg: u32,
    bar_from_pct: f32,
    bar_to_pct: f32,
    bar_cur_pct: f32,
    bar_anim_start: Option<Instant>,
    ttl_input: TextInput,
    limit_input: TextInput,
}

impl Default for State {
    fn default() -> Self {
        Self {
            owner: HWND::default(),
            scale: 1.0,
            hover: None,
            pressed: None,
            focus: None,
            tracking_mouse: false,
            on_change_msg: 0,
            bar_from_pct: 0.0,
            bar_to_pct: 0.0,
            bar_cur_pct: 0.0,
            bar_anim_start: None,
            ttl_input: TextInput::default(),
            limit_input: TextInput::default(),
        }
    }
}

impl State {
    fn sync_inputs_from_config(&mut self, cfg: ClipboardHistoryConfig) {
        let ttl_val = cfg
            .custom_ttl_unit
            .display_value(cfg.custom_ttl_secs)
            .to_string();
        self.ttl_input.value = ttl_val;
        self.ttl_input.caret = self.ttl_input.char_len();
        self.ttl_input.select_all = false;

        let lim_val = cfg.custom_limit.to_string();
        self.limit_input.value = lim_val;
        self.limit_input.caret = self.limit_input.char_len();
        self.limit_input.select_all = false;
    }
}

thread_local! {
    static DIALOG: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<State> = RefCell::new(State::default());
    static PAINTER: RefCell<Option<DialogPainter>> = const { RefCell::new(None) };
}

pub(super) fn open(owner: HWND, notify_msg: u32) {
    // SAFETY: All Win32 handles stay strictly on the UI thread.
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
        let class = w!("VelliumTextActionsClipboardHistory");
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
        let cfg = clipboard_history::config();
        let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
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
        // Clamp against maximum expanded height so toggling custom rows never overflows the work area.
        let scale = compute_clamped_dialog_scale(
            (work.right - work.left, work.bottom - work.top),
            (chrome_w, chrome_h),
            (LOGICAL_W as f32, MAX_LOGICAL_H),
            240,
            dpi,
        );
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: (LOGICAL_W as f32 * scale).round() as i32,
            bottom: (layout.logical_h * scale).round() as i32,
        };
        let _ = AdjustWindowRectExForDpi(&mut frame, style, false, ex_style, dpi);
        let win_w = frame.right - frame.left;
        let win_h = frame.bottom - frame.top;
        let x = (owner_rc.left + ((owner_rc.right - owner_rc.left - win_w) / 2))
            .clamp(work.left, (work.right - win_w).max(work.left));
        let y = (owner_rc.top + ((owner_rc.bottom - owner_rc.top - win_h) / 2))
            .clamp(work.top, (work.bottom - win_h).max(work.top));
        let title = menu::wide(&format_dialog_title(&i18n::t("clipboard-title")));
        let initial_pct = f32::from(clipboard_history::live_occupancy().percent);
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.owner = owner;
            st.scale = scale;
            st.hover = None;
            st.pressed = None;
            st.focus = None;
            st.tracking_mouse = false;
            st.on_change_msg = notify_msg;
            st.bar_from_pct = initial_pct;
            st.bar_to_pct = initial_pct;
            st.bar_cur_pct = initial_pct;
            st.bar_anim_start = None;
            st.sync_inputs_from_config(cfg);
        });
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
        let _ = SetTimer(Some(hwnd), MEM_REFRESH_TIMER, MEM_REFRESH_MS, None);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub(super) fn close() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Closes only our owned Clipboard History dialog HWND on the UI thread.
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

pub(super) fn invalidate() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        let occ = clipboard_history::live_occupancy();
        start_bar_animation(hwnd, f32::from(occ.percent));
        // SAFETY: Requests repaint of our own Clipboard History dialog HWND.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn sync_dialog_height(hwnd: HWND, cfg: ClipboardHistoryConfig) {
    let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
    // SAFETY: Resizes our owned dialog window cleanly to match active inline custom rows while
    // re-clamping scale against the maximum expanded height on the current monitor work area.
    unsafe {
        let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
        let ex_style = WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
        let dpi = GetDpiForWindow(hwnd).max(96);
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(monitor, &mut mi).as_bool() {
            Some(mi.rcWork)
        } else {
            None
        };
        let mut chrome = RECT::default();
        let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, ex_style, dpi);
        let chrome_w = (chrome.right - chrome.left).max(0);
        let chrome_h = (chrome.bottom - chrome.top).max(0);
        let scale = if let Some(w) = work {
            let next = compute_clamped_dialog_scale(
                (w.right - w.left, w.bottom - w.top),
                (chrome_w, chrome_h),
                (LOGICAL_W as f32, MAX_LOGICAL_H),
                240,
                dpi,
            );
            STATE.with(|s| s.borrow_mut().scale = next);
            next
        } else {
            STATE.with(|s| s.borrow().scale.max(0.5))
        };
        let win_w = (LOGICAL_W as f32 * scale).round() as i32 + chrome_w;
        let win_h = (layout.logical_h * scale).round() as i32 + chrome_h;
        let mut cur = RECT::default();
        if GetWindowRect(hwnd, &mut cur).is_ok() {
            if cur.right - cur.left == win_w && cur.bottom - cur.top == win_h {
                return;
            }
            let (x, y) = if let Some(w) = work {
                (
                    cur.left.clamp(w.left, (w.right - win_w).max(w.left)),
                    cur.top.clamp(w.top, (w.bottom - win_h).max(w.top)),
                )
            } else {
                (cur.left, cur.top)
            };
            let _ = SetWindowPos(
                hwnd,
                None,
                x,
                y,
                win_w,
                win_h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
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

fn mirror_rect(r: D2D_RECT_F, rtl: bool) -> D2D_RECT_F {
    if rtl {
        let w = LOGICAL_W as f32;
        rect(w - r.right, r.top, w - r.left, r.bottom)
    } else {
        r
    }
}

fn contains(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn enable_card_rect() -> D2D_RECT_F {
    rect(PAD, 14.0, PAD + INNER_W, 68.0)
}

fn memory_card_rect() -> D2D_RECT_F {
    rect(PAD, 78.0, PAD + INNER_W, 170.0)
}

fn ttl_pill_rect(idx: usize, rtl: bool) -> D2D_RECT_F {
    let gap = 5.0;
    let mut left = PAD;
    for &w in TTL_PILL_WIDTHS.iter().take(idx) {
        left += w + gap;
    }
    let w = TTL_PILL_WIDTHS[idx.min(TTL_PILL_WIDTHS.len() - 1)];
    mirror_rect(rect(left, 202.0, left + w, 232.0), rtl)
}

fn ttl_dec_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD, y, PAD + 32.0, y + 30.0), rtl)
}

fn ttl_input_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD + 38.0, y, PAD + 114.0, y + 30.0), rtl)
}

fn ttl_inc_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD + 120.0, y, PAD + 152.0, y + 30.0), rtl)
}

fn ttl_unit_rect(y: f32, unit_idx: usize, rtl: bool) -> D2D_RECT_F {
    let start = PAD + 162.0;
    let w = 50.0;
    let gap = 4.0;
    let left = start + unit_idx as f32 * (w + gap);
    mirror_rect(rect(left, y, left + w, y + 30.0), rtl)
}

fn ttl_hint_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD + 326.0, y, PAD + INNER_W, y + 30.0), rtl)
}

fn limit_pill_rect(y: f32, idx: usize, rtl: bool) -> D2D_RECT_F {
    let count = LIMIT_OPTIONS.len() + 1;
    let gap = 7.0;
    let w = (INNER_W - gap * (count as f32 - 1.0)) / count as f32;
    let left = PAD + idx as f32 * (w + gap);
    mirror_rect(rect(left, y, left + w, y + 30.0), rtl)
}

fn limit_dec_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD, y, PAD + 32.0, y + 30.0), rtl)
}

fn limit_input_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD + 38.0, y, PAD + 114.0, y + 30.0), rtl)
}

fn limit_inc_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD + 120.0, y, PAD + 152.0, y + 30.0), rtl)
}

fn limit_hint_rect(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(PAD + 162.0, y, PAD + INNER_W, y + 30.0), rtl)
}

fn types_card_rect(layout: Layout) -> D2D_RECT_F {
    rect(
        PAD,
        layout.types_card_y,
        PAD + INNER_W,
        layout.types_card_y + 110.0,
    )
}

fn type_row_rect(layout: Layout, idx: usize, rtl: bool) -> D2D_RECT_F {
    let col = idx % 2;
    let row = idx / 2;
    let inner_left = PAD + 10.0;
    let col_gap = 12.0;
    let col_w = (INNER_W - 20.0 - col_gap) * 0.5;
    let left = inner_left + col as f32 * (col_w + col_gap);
    let top = layout.types_card_y + 27.0 + row as f32 * 26.0;
    mirror_rect(rect(left, top, left + col_w, top + 24.0), rtl)
}

fn security_card_rect(layout: Layout) -> D2D_RECT_F {
    rect(
        PAD,
        layout.sec_card_y,
        PAD + INNER_W,
        layout.sec_card_y + 106.0,
    )
}

fn security_row_rect(layout: Layout, row: usize) -> D2D_RECT_F {
    let top = layout.sec_card_y + 26.0 + row as f32 * 27.0;
    rect(PAD + 10.0, top, PAD + INNER_W - 10.0, top + 24.0)
}

fn clear_btn_rect(layout: Layout, rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            PAD,
            layout.footer_y,
            PAD + 148.0,
            layout.footer_y + DIALOG_PRIMARY_BTN_H,
        ),
        rtl,
    )
}

fn reset_btn_rect(layout: Layout, rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            PAD + 156.0,
            layout.footer_y,
            PAD + 274.0,
            layout.footer_y + DIALOG_PRIMARY_BTN_H,
        ),
        rtl,
    )
}

fn done_btn_rect(layout: Layout, rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            PAD + INNER_W - DIALOG_PRIMARY_BTN_W,
            layout.footer_y,
            PAD + INNER_W,
            layout.footer_y + DIALOG_PRIMARY_BTN_H,
        ),
        rtl,
    )
}

fn footer_button_states() -> (bool, bool) {
    let cfg = clipboard_history::config();
    let (live_count, _) = clipboard_history::live_stats();
    (live_count > 0, !cfg.is_default_settings())
}

fn hit_is_enabled(hit: Hit, can_clear: bool, can_reset: bool) -> bool {
    match hit {
        Hit::ClearNow => can_clear,
        Hit::Reset => can_reset,
        _ => true,
    }
}

fn hit_is_cursor_interactive(
    hit: Hit,
    cfg: ClipboardHistoryConfig,
    can_clear: bool,
    can_reset: bool,
) -> bool {
    if !hit_is_enabled(hit, can_clear, can_reset) {
        return false;
    }
    if let Hit::ContentType(idx) = hit
        && cfg.enabled
        && let Some(&(flag, _)) = TYPE_FLAGS.get(idx)
    {
        let active_types = cfg.type_mask & ALL_CONTENT_TYPES;
        if (active_types & flag) != 0 && active_types.count_ones() <= 1 {
            return false;
        }
    }
    true
}

fn is_text_input_hit(hit: Option<Hit>) -> bool {
    matches!(hit, Some(Hit::TtlInput | Hit::LimitInput))
}

fn sanitize_interactive_state(
    st: &mut State,
    cfg: ClipboardHistoryConfig,
    can_clear: bool,
    can_reset: bool,
) -> bool {
    let valid_custom = |h: Hit| match h {
        Hit::TtlDec | Hit::TtlInput | Hit::TtlInc | Hit::TtlUnit(_) => cfg.is_custom_ttl(),
        Hit::LimitDec | Hit::LimitInput | Hit::LimitInc => cfg.is_custom_limit(),
        _ => true,
    };
    if st
        .hover
        .is_some_and(|h| !hit_is_enabled(h, can_clear, can_reset) || !valid_custom(h))
    {
        st.hover = None;
    }
    let mut pressed_cleared = false;
    if st
        .pressed
        .is_some_and(|h| !hit_is_enabled(h, can_clear, can_reset) || !valid_custom(h))
    {
        st.pressed = None;
        pressed_cleared = true;
    }
    if st
        .focus
        .is_some_and(|h| !hit_is_enabled(h, can_clear, can_reset) || !valid_custom(h))
    {
        st.focus = Some(Hit::Done);
    }
    pressed_cleared
}

fn hit_test(
    lx: f32,
    ly: f32,
    rtl: bool,
    layout: Layout,
    can_clear: bool,
    can_reset: bool,
) -> Option<Hit> {
    if contains(enable_card_rect(), lx, ly) {
        return Some(Hit::ToggleEnabled);
    }
    for idx in 0..TTL_OPTIONS_SECS.len() {
        if contains(ttl_pill_rect(idx, rtl), lx, ly) {
            return Some(Hit::Ttl(idx));
        }
    }
    if contains(ttl_pill_rect(TTL_OPTIONS_SECS.len(), rtl), lx, ly) {
        return Some(Hit::TtlCustom);
    }
    if let Some(y) = layout.ttl_custom_y {
        if contains(ttl_dec_rect(y, rtl), lx, ly) {
            return Some(Hit::TtlDec);
        }
        if contains(ttl_input_rect(y, rtl), lx, ly) {
            return Some(Hit::TtlInput);
        }
        if contains(ttl_inc_rect(y, rtl), lx, ly) {
            return Some(Hit::TtlInc);
        }
        for unit_idx in 0..TtlUnit::ALL.len() {
            if contains(ttl_unit_rect(y, unit_idx, rtl), lx, ly) {
                return Some(Hit::TtlUnit(unit_idx));
            }
        }
    }
    for idx in 0..LIMIT_OPTIONS.len() {
        if contains(limit_pill_rect(layout.limit_pills_y, idx, rtl), lx, ly) {
            return Some(Hit::Limit(idx));
        }
    }
    if contains(
        limit_pill_rect(layout.limit_pills_y, LIMIT_OPTIONS.len(), rtl),
        lx,
        ly,
    ) {
        return Some(Hit::LimitCustom);
    }
    if let Some(y) = layout.limit_custom_y {
        if contains(limit_dec_rect(y, rtl), lx, ly) {
            return Some(Hit::LimitDec);
        }
        if contains(limit_input_rect(y, rtl), lx, ly) {
            return Some(Hit::LimitInput);
        }
        if contains(limit_inc_rect(y, rtl), lx, ly) {
            return Some(Hit::LimitInc);
        }
    }
    for idx in 0..TYPE_FLAGS.len() {
        if contains(type_row_rect(layout, idx, rtl), lx, ly) {
            return Some(Hit::ContentType(idx));
        }
    }
    if contains(security_row_rect(layout, 0), lx, ly) {
        return Some(Hit::SkipSensitive);
    }
    if contains(security_row_rect(layout, 1), lx, ly) {
        return Some(Hit::ClearOnLock);
    }
    if can_clear && contains(clear_btn_rect(layout, rtl), lx, ly) {
        return Some(Hit::ClearNow);
    }
    if can_reset && contains(reset_btn_rect(layout, rtl), lx, ly) {
        return Some(Hit::Reset);
    }
    if contains(done_btn_rect(layout, rtl), lx, ly) {
        return Some(Hit::Done);
    }
    None
}

fn focus_order(custom_ttl: bool, custom_limit: bool, can_clear: bool, can_reset: bool) -> Vec<Hit> {
    let mut order = Vec::with_capacity(32);
    order.push(Hit::ToggleEnabled);
    for idx in 0..TTL_OPTIONS_SECS.len() {
        order.push(Hit::Ttl(idx));
    }
    order.push(Hit::TtlCustom);
    if custom_ttl {
        order.push(Hit::TtlDec);
        order.push(Hit::TtlInput);
        order.push(Hit::TtlInc);
        for unit_idx in 0..TtlUnit::ALL.len() {
            order.push(Hit::TtlUnit(unit_idx));
        }
    }
    for idx in 0..LIMIT_OPTIONS.len() {
        order.push(Hit::Limit(idx));
    }
    order.push(Hit::LimitCustom);
    if custom_limit {
        order.push(Hit::LimitDec);
        order.push(Hit::LimitInput);
        order.push(Hit::LimitInc);
    }
    for idx in 0..TYPE_FLAGS.len() {
        order.push(Hit::ContentType(idx));
    }
    order.push(Hit::SkipSensitive);
    order.push(Hit::ClearOnLock);
    if can_clear {
        order.push(Hit::ClearNow);
    }
    if can_reset {
        order.push(Hit::Reset);
    }
    order.push(Hit::Done);
    order
}

fn ease_out_cubic(t: f32) -> f32 {
    let c = t.clamp(0.0, 1.0);
    let inv = 1.0 - c;
    1.0 - inv * inv * inv
}

/// Maps real clipboard occupancy level to identical color tokens for both the status label and bar
/// so text and progress bar never contradict each other.
fn occupancy_color(level: OccupancyLevel, pal: &DialogPalette) -> D2D1_COLOR_F {
    if pal.hc {
        return match level {
            OccupancyLevel::Off | OccupancyLevel::Empty => pal.muted,
            _ => pal.accent,
        };
    }
    match level {
        OccupancyLevel::Off | OccupancyLevel::Empty => pal.muted,
        OccupancyLevel::Low => rgba(34, 197, 94, 1.0),
        OccupancyLevel::Moderate => rgba(245, 158, 11, 1.0),
        OccupancyLevel::High => rgba(239, 68, 68, 1.0),
    }
}

fn occupancy_level_for_pct(pct: f32, enabled: bool) -> OccupancyLevel {
    if !enabled {
        OccupancyLevel::Off
    } else if pct < 0.5 {
        OccupancyLevel::Empty
    } else if pct < 60.0 {
        OccupancyLevel::Low
    } else if pct < 85.0 {
        OccupancyLevel::Moderate
    } else {
        OccupancyLevel::High
    }
}

fn start_bar_animation(hwnd: HWND, target_pct: f32) {
    let animate = animations_enabled();
    let need_timer = STATE.with(|s| {
        let mut st = s.borrow_mut();
        if !animate || (st.bar_cur_pct - target_pct).abs() < 0.25 {
            st.bar_from_pct = target_pct;
            st.bar_to_pct = target_pct;
            st.bar_cur_pct = target_pct;
            st.bar_anim_start = None;
            false
        } else {
            st.bar_from_pct = st.bar_cur_pct;
            st.bar_to_pct = target_pct;
            st.bar_anim_start = Some(Instant::now());
            true
        }
    });
    // SAFETY: Manages our own dialog animation timer on the UI thread.
    unsafe {
        if need_timer {
            let _ = SetTimer(Some(hwnd), BAR_ANIM_TIMER, BAR_ANIM_TICK_MS, None);
        } else {
            let _ = KillTimer(Some(hwnd), BAR_ANIM_TIMER);
        }
    }
}

fn notify_owner() {
    let (owner, msg) = STATE.with(|s| {
        let st = s.borrow();
        (st.owner, st.on_change_msg)
    });
    if !owner.is_invalid() && msg != 0 {
        // SAFETY: Posts a lightweight change notification to our owned Settings/Main window.
        unsafe {
            let _ = PostMessageW(Some(owner), msg, WPARAM(0), LPARAM(0));
        }
    }
}

fn apply_config_update(hwnd: HWND, next: ClipboardHistoryConfig, resync_inputs: bool) {
    let prev = clipboard_history::config();
    let layout_changed = prev.is_custom_ttl() != next.is_custom_ttl()
        || prev.is_custom_limit() != next.is_custom_limit();
    if clipboard_history::save_config(next) {
        let after = clipboard_history::config();
        let occ = clipboard_history::live_occupancy();
        start_bar_animation(hwnd, f32::from(occ.percent));
        let (can_clear, can_reset) = footer_button_states();
        let release_cap = STATE.with(|s| {
            let mut st = s.borrow_mut();
            if resync_inputs {
                st.sync_inputs_from_config(after);
            }
            sanitize_interactive_state(&mut st, after, can_clear, can_reset)
        });
        if release_cap {
            // SAFETY: Releases mouse capture only when owned by our dialog HWND.
            unsafe { release_capture_if_owned(hwnd) };
        }
        if layout_changed {
            sync_dialog_height(hwnd, after);
        }
        notify_owner();
    } else {
        menu::notify_save_failed(hwnd);
    }
    // SAFETY: Requests repaint of our own dialog HWND.
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

/// Applies valid in-range custom numeric edits live without interrupting incomplete typing.
fn try_apply_live_custom_input(hwnd: HWND, which: Hit) {
    let mut cfg = clipboard_history::config();
    match which {
        Hit::TtlInput if cfg.is_custom_ttl() => {
            let raw = STATE.with(|s| s.borrow().ttl_input.value.clone());
            if let Ok(val) = raw.trim().parse::<u64>() {
                let unit = cfg.custom_ttl_unit;
                if val >= unit.min_value() && val <= unit.max_value() {
                    let secs = unit.to_clamped_secs(val);
                    if secs != cfg.custom_ttl_secs {
                        cfg.custom_ttl_secs = secs;
                        apply_config_update(hwnd, cfg, false);
                    }
                }
            }
        }
        Hit::LimitInput if cfg.is_custom_limit() => {
            let raw = STATE.with(|s| s.borrow().limit_input.value.clone());
            if let Ok(val) = raw.trim().parse::<usize>()
                && (MIN_CUSTOM_LIMIT..=MAX_CUSTOM_LIMIT).contains(&val)
                && val != cfg.custom_limit
            {
                cfg.custom_limit = val;
                apply_config_update(hwnd, cfg, false);
            }
        }
        _ => {}
    }
}

/// Clamps and persists any in-progress custom numeric text inputs (called on Enter, focus change,
/// or Done so empty/out-of-range drafts always settle cleanly inside valid bounds).
fn commit_custom_inputs(hwnd: HWND) {
    let mut cfg = clipboard_history::config();
    let mut changed = false;
    let (ttl_raw, lim_raw) = STATE.with(|s| {
        let st = s.borrow();
        (st.ttl_input.value.clone(), st.limit_input.value.clone())
    });
    if cfg.is_custom_ttl() {
        let unit = cfg.custom_ttl_unit;
        let clamped_secs = ttl_raw
            .trim()
            .parse::<u64>()
            .ok()
            .filter(|&v| v > 0)
            .map_or(cfg.custom_ttl_secs, |v| unit.to_clamped_secs(v));
        if clamped_secs != cfg.custom_ttl_secs {
            cfg.custom_ttl_secs = clamped_secs;
            changed = true;
        }
    }
    if cfg.is_custom_limit() {
        let clamped_lim = lim_raw
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|&v| v > 0)
            .map_or(cfg.custom_limit, |v| {
                v.clamp(MIN_CUSTOM_LIMIT, MAX_CUSTOM_LIMIT)
            });
        if clamped_lim != cfg.custom_limit {
            cfg.custom_limit = clamped_lim;
            changed = true;
        }
    }
    if changed {
        apply_config_update(hwnd, cfg, true);
    } else {
        STATE.with(|s| s.borrow_mut().sync_inputs_from_config(cfg));
    }
}

fn format_ttl_range_hint() -> String {
    let min_s = i18n::t_args(
        "clipboard-age-sec",
        &[(
            "n",
            FluentValue::from(clipboard_history::MIN_CUSTOM_TTL_SECS),
        )],
    );
    let max_h = i18n::t_args(
        "clipboard-age-hour",
        &[(
            "n",
            FluentValue::from(clipboard_history::MAX_CUSTOM_TTL_SECS / 3600),
        )],
    );
    format!("{min_s} - {max_h}")
}

fn format_limit_range_hint(limit: usize) -> String {
    let cap = clipboard_history::format_bytes(limit * MAX_ITEM_BYTES);
    format!("{MIN_CUSTOM_LIMIT} - {MAX_CUSTOM_LIMIT} · {cap}")
}

fn activate_hit(hwnd: HWND, hit: Hit) {
    if !matches!(
        hit,
        Hit::TtlDec
            | Hit::TtlInput
            | Hit::TtlInc
            | Hit::TtlUnit(_)
            | Hit::LimitDec
            | Hit::LimitInput
            | Hit::LimitInc
    ) {
        commit_custom_inputs(hwnd);
    }
    let mut cfg = clipboard_history::config();
    match hit {
        Hit::ToggleEnabled => {
            cfg.enabled = !cfg.enabled;
            if cfg.enabled && cfg.type_mask == 0 {
                cfg.type_mask = ALL_CONTENT_TYPES;
            }
            apply_config_update(hwnd, cfg, false);
        }
        Hit::Ttl(idx) => {
            if idx < TTL_OPTIONS_SECS.len() {
                cfg.ttl_index = idx as u8;
                apply_config_update(hwnd, cfg, false);
            }
        }
        Hit::TtlCustom => {
            cfg.ttl_index = CUSTOM_TTL_INDEX;
            apply_config_update(hwnd, cfg, true);
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.focus = Some(Hit::TtlInput);
                st.ttl_input.select_all = true;
                st.ttl_input.caret = st.ttl_input.char_len();
            });
            // SAFETY: Repaints newly focused numeric input immediately.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
        Hit::TtlDec => {
            let unit = cfg.custom_ttl_unit;
            let raw = STATE.with(|s| s.borrow().ttl_input.value.clone());
            let current = raw
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|&v| v > 0)
                .unwrap_or_else(|| unit.display_value(cfg.custom_ttl_secs));
            let next_val = current
                .saturating_sub(1)
                .clamp(unit.min_value(), unit.max_value());
            cfg.ttl_index = CUSTOM_TTL_INDEX;
            cfg.custom_ttl_secs = unit.to_clamped_secs(next_val);
            apply_config_update(hwnd, cfg, true);
        }
        Hit::TtlInput => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.focus = Some(Hit::TtlInput);
                st.ttl_input.move_end();
            });
            // SAFETY: Repaints focused text input caret.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
        Hit::TtlInc => {
            let unit = cfg.custom_ttl_unit;
            let raw = STATE.with(|s| s.borrow().ttl_input.value.clone());
            let current = raw
                .trim()
                .parse::<u64>()
                .ok()
                .filter(|&v| v > 0)
                .unwrap_or_else(|| unit.display_value(cfg.custom_ttl_secs));
            let next_val = current
                .saturating_add(1)
                .clamp(unit.min_value(), unit.max_value());
            cfg.ttl_index = CUSTOM_TTL_INDEX;
            cfg.custom_ttl_secs = unit.to_clamped_secs(next_val);
            apply_config_update(hwnd, cfg, true);
        }
        Hit::TtlUnit(unit_idx) => {
            if let Some(&unit) = TtlUnit::ALL.get(unit_idx) {
                let raw = STATE.with(|s| s.borrow().ttl_input.value.clone());
                let numeric = raw
                    .trim()
                    .parse::<u64>()
                    .ok()
                    .filter(|&v| v > 0)
                    .unwrap_or_else(|| unit.display_value(cfg.custom_ttl_secs));
                cfg.ttl_index = CUSTOM_TTL_INDEX;
                cfg.custom_ttl_unit = unit;
                cfg.custom_ttl_secs = unit.to_clamped_secs(numeric);
                apply_config_update(hwnd, cfg, true);
            }
        }
        Hit::Limit(idx) => {
            if idx < LIMIT_OPTIONS.len() {
                cfg.limit_index = idx as u8;
                apply_config_update(hwnd, cfg, false);
            }
        }
        Hit::LimitCustom => {
            cfg.limit_index = CUSTOM_LIMIT_INDEX;
            apply_config_update(hwnd, cfg, true);
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.focus = Some(Hit::LimitInput);
                st.limit_input.select_all = true;
                st.limit_input.caret = st.limit_input.char_len();
            });
            // SAFETY: Repaints newly focused numeric input immediately.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
        Hit::LimitDec => {
            let raw = STATE.with(|s| s.borrow().limit_input.value.clone());
            let current = raw
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|&v| v > 0)
                .unwrap_or(cfg.custom_limit);
            cfg.limit_index = CUSTOM_LIMIT_INDEX;
            cfg.custom_limit = current
                .saturating_sub(1)
                .clamp(MIN_CUSTOM_LIMIT, MAX_CUSTOM_LIMIT);
            apply_config_update(hwnd, cfg, true);
        }
        Hit::LimitInput => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.focus = Some(Hit::LimitInput);
                st.limit_input.move_end();
            });
            // SAFETY: Repaints focused text input caret.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
        Hit::LimitInc => {
            let raw = STATE.with(|s| s.borrow().limit_input.value.clone());
            let current = raw
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|&v| v > 0)
                .unwrap_or(cfg.custom_limit);
            cfg.limit_index = CUSTOM_LIMIT_INDEX;
            cfg.custom_limit = current
                .saturating_add(1)
                .clamp(MIN_CUSTOM_LIMIT, MAX_CUSTOM_LIMIT);
            apply_config_update(hwnd, cfg, true);
        }
        Hit::ContentType(idx) => {
            if let Some(&(flag, _)) = TYPE_FLAGS.get(idx) {
                let next = cfg.type_mask ^ flag;
                if cfg.enabled && (next & ALL_CONTENT_TYPES) == 0 {
                    return;
                }
                cfg.type_mask = next;
                apply_config_update(hwnd, cfg, false);
            }
        }
        Hit::SkipSensitive => {
            cfg.skip_sensitive = !cfg.skip_sensitive;
            apply_config_update(hwnd, cfg, false);
        }
        Hit::ClearOnLock => {
            cfg.clear_on_lock = !cfg.clear_on_lock;
            apply_config_update(hwnd, cfg, false);
        }
        Hit::ClearNow => {
            let (live_count, _) = clipboard_history::live_stats();
            if live_count > 0 {
                clipboard_history::clear_all();
                let occ = clipboard_history::live_occupancy();
                start_bar_animation(hwnd, f32::from(occ.percent));
                let (can_clear, can_reset) = footer_button_states();
                let release_cap = STATE.with(|s| {
                    sanitize_interactive_state(&mut s.borrow_mut(), cfg, can_clear, can_reset)
                });
                if release_cap {
                    // SAFETY: Releases mouse capture only when owned by our dialog HWND.
                    unsafe { release_capture_if_owned(hwnd) };
                }
                notify_owner();
                // SAFETY: Repaints live usage line immediately after clearing RAM history.
                unsafe {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            }
        }
        Hit::Reset => {
            if !cfg.is_default_settings() {
                if clipboard_history::reset_to_defaults(cfg.enabled) {
                    let after = clipboard_history::config();
                    let occ = clipboard_history::live_occupancy();
                    start_bar_animation(hwnd, f32::from(occ.percent));
                    let (can_clear, can_reset) = footer_button_states();
                    let release_cap = STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.sync_inputs_from_config(after);
                        sanitize_interactive_state(&mut st, after, can_clear, can_reset)
                    });
                    if release_cap {
                        // SAFETY: Releases mouse capture only when owned by our dialog HWND.
                        unsafe { release_capture_if_owned(hwnd) };
                    }
                    sync_dialog_height(hwnd, after);
                    notify_owner();
                } else {
                    menu::notify_save_failed(hwnd);
                }
                // SAFETY: Repaints dialog controls after restoring defaults.
                unsafe {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            }
        }
        Hit::Done => {
            // SAFETY: Closes our owned dialog HWND cleanly.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
    }
}

struct DialogPainter {
    factory: ID2D1Factory,
    write: IDWriteFactory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke_round: ID2D1StrokeStyle,
    title_fmt: IDWriteTextFormat,
    section_fmt: IDWriteTextFormat,
    body_fmt: IDWriteTextFormat,
    muted_fmt: IDWriteTextFormat,
    pill_fmt: IDWriteTextFormat,
    btn_fmt: IDWriteTextFormat,
    input_fmt: IDWriteTextFormat,
    wide_buf: RefCell<Vec<u16>>,
    buffer: DibBuffer,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        let locale_w = menu::wide(i18n::active().tag);
        let rtl = i18n::is_rtl();
        // SAFETY: Creates UI-thread Direct2D and DirectWrite resources owned by this dialog.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let stroke_round = create_round_stroke_style(&factory)?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let make_fmt = |size: f32,
                            weight: DWRITE_FONT_WEIGHT,
                            align: DWRITE_TEXT_ALIGNMENT,
                            force_ltr: bool|
             -> Result<IDWriteTextFormat> {
                let fmt = write.CreateTextFormat(
                    w!("Segoe UI Variable"),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale_w.as_ptr()),
                )?;
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = fmt.SetReadingDirection(if rtl && !force_ltr {
                    DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
                } else {
                    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
                });
                let _ = fmt.SetTextAlignment(align);
                if let Ok(ellipsis) = write.CreateEllipsisTrimmingSign(&fmt) {
                    let _ = fmt.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            delimiter: 0,
                            delimiterCount: 0,
                        },
                        &ellipsis,
                    );
                }
                Ok(fmt)
            };
            let title_fmt = make_fmt(
                13.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let section_fmt = make_fmt(
                12.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let body_fmt = make_fmt(
                12.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let muted_fmt = make_fmt(
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let pill_fmt = make_fmt(
                11.8,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let btn_fmt = make_fmt(
                12.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let input_fmt = make_fmt(
                12.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            let buffer = DibBuffer::new()?;
            Ok(Self {
                factory,
                write,
                target,
                brush,
                stroke_round,
                title_fmt,
                section_fmt,
                body_fmt,
                muted_fmt,
                pill_fmt,
                btn_fmt,
                input_fmt,
                wide_buf: RefCell::new(Vec::with_capacity(96)),
                buffer,
            })
        }
    }

    fn draw_text(
        &self,
        text: &str,
        fmt: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
        trailing: bool,
    ) {
        let mut wide = self.wide_buf.borrow_mut();
        wide.clear();
        wide.extend(text.encode_utf16());
        // SAFETY: Active BeginDraw..EndDraw block on UI thread.
        unsafe {
            let align = if trailing {
                DWRITE_TEXT_ALIGNMENT_TRAILING
            } else {
                DWRITE_TEXT_ALIGNMENT_LEADING
            };
            let _ = fmt.SetTextAlignment(align);
            self.brush.SetColor(&color);
            self.target.DrawText(
                &wide,
                fmt,
                &bounds,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn draw_centered_text(
        &self,
        text: &str,
        fmt: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        let mut wide = self.wide_buf.borrow_mut();
        wide.clear();
        wide.extend(text.encode_utf16());
        // SAFETY: Active BeginDraw..EndDraw block on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                &wide,
                fmt,
                &bounds,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn draw_checkbox(
        &self,
        box_rect: D2D_RECT_F,
        checked: bool,
        hovered: bool,
        pal: &DialogPalette,
    ) {
        let rr = D2D1_ROUNDED_RECT {
            rect: box_rect,
            radiusX: 4.0,
            radiusY: 4.0,
        };
        // SAFETY: Active BeginDraw..EndDraw block on UI thread.
        unsafe {
            if checked {
                let (box_fill, box_border, check_ink) = if pal.hc && hovered {
                    (pal.bg, pal.accent_text, pal.text)
                } else {
                    (pal.accent, pal.border, pal.accent_text)
                };
                self.brush.SetColor(&box_fill);
                self.target.FillRoundedRectangle(&rr, &self.brush);
                if pal.hc {
                    self.brush.SetColor(&box_border);
                    self.target
                        .DrawRoundedRectangle(&rr, &self.brush, 1.4, None);
                }
                let cx = (box_rect.left + box_rect.right) * 0.5;
                let cy = (box_rect.top + box_rect.bottom) * 0.5;
                self.brush.SetColor(&check_ink);
                let p0 = Vector2 {
                    X: cx - 3.6,
                    Y: cy + 0.1,
                };
                let p1 = Vector2 {
                    X: cx - 0.9,
                    Y: cy + 2.9,
                };
                let p2 = Vector2 {
                    X: cx + 3.9,
                    Y: cy - 2.6,
                };
                self.target
                    .DrawLine(p0, p1, &self.brush, 1.8, Some(&self.stroke_round));
                self.target
                    .DrawLine(p1, p2, &self.brush, 1.8, Some(&self.stroke_round));
            } else {
                self.brush.SetColor(&if pal.hc {
                    pal.bg
                } else {
                    rgba(16, 16, 22, 1.0)
                });
                self.target.FillRoundedRectangle(&rr, &self.brush);
                self.brush.SetColor(&if pal.hc && hovered {
                    pal.accent_text
                } else if hovered {
                    pal.accent
                } else {
                    pal.border
                });
                self.target.DrawRoundedRectangle(
                    &rr,
                    &self.brush,
                    if pal.hc { 1.4 } else { 1.1 },
                    None,
                );
            }
        }
    }

    fn draw_focus_outline(
        &self,
        r: D2D_RECT_F,
        radius: f32,
        on_highlight: bool,
        pal: &DialogPalette,
    ) {
        // SAFETY: Active BeginDraw..EndDraw block on UI thread.
        unsafe {
            self.brush.SetColor(&pal.focus_ring(on_highlight));
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(r.left + 1.0, r.top + 1.0, r.right - 1.0, r.bottom - 1.0),
                    radiusX: (radius - 1.0).max(1.0),
                    radiusY: (radius - 1.0).max(1.0),
                },
                &self.brush,
                1.5,
                None,
            );
        }
    }

    fn paint(&mut self, dc: HDC, width: i32, height: i32, st: &State) {
        if width <= 0 || height <= 0 || !self.buffer.ensure_exact(width, height) {
            return;
        }
        let scale = st.scale.max(0.5);
        let rtl = i18n::is_rtl();
        let pal = DialogPalette::current(high_contrast_enabled());
        let cfg = clipboard_history::config();
        let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
        let occ = clipboard_history::live_occupancy();
        let bar_pct = if st.bar_anim_start.is_some() {
            st.bar_cur_pct
        } else {
            f32::from(occ.percent)
        };
        let visual_level = if st.bar_anim_start.is_some() {
            occupancy_level_for_pct(bar_pct, cfg.enabled)
        } else {
            occ.level
        };
        let status_color = occupancy_color(visual_level, &pal);
        let rc = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };

        // SAFETY: Direct2D DC render target bound exclusively to our UI-thread offscreen DIB.
        unsafe {
            for attempt in 0..2 {
                if self.target.BindDC(self.buffer.dc(), &rc).is_err() {
                    return;
                }
                self.target.BeginDraw();
                self.target.SetTransform(&Matrix3x2 {
                    M11: scale,
                    M12: 0.0,
                    M21: 0.0,
                    M22: scale,
                    M31: 0.0,
                    M32: 0.0,
                });
                self.target.Clear(Some(&pal.bg));

                // 1. Master Enable Card
                let enable_r = enable_card_rect();
                let enable_hot = st.hover == Some(Hit::ToggleEnabled);
                self.brush.SetColor(&if enable_hot {
                    pal.row_hover
                } else {
                    pal.card_bg
                });
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: enable_r,
                        radiusX: 10.0,
                        radiusY: 10.0,
                    },
                    &self.brush,
                );
                self.brush.SetColor(&if cfg.enabled || enable_hot {
                    pal.accent
                } else {
                    pal.card_border
                });
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            enable_r.left + 0.5,
                            enable_r.top + 0.5,
                            enable_r.right - 0.5,
                            enable_r.bottom - 0.5,
                        ),
                        radiusX: 9.5,
                        radiusY: 9.5,
                    },
                    &self.brush,
                    1.0,
                    None,
                );
                let master_box = mirror_rect(rect(PAD + 14.0, 32.0, PAD + 32.0, 50.0), rtl);
                self.draw_checkbox(master_box, cfg.enabled, enable_hot, &pal);
                let master_text_r =
                    mirror_rect(rect(PAD + 44.0, 20.0, PAD + INNER_W - 14.0, 40.0), rtl);
                let master_sub_r =
                    mirror_rect(rect(PAD + 44.0, 40.0, PAD + INNER_W - 14.0, 58.0), rtl);
                let master_ink = if pal.hc && enable_hot {
                    pal.accent_text
                } else {
                    pal.text
                };
                let master_sub_ink = if pal.hc && enable_hot {
                    pal.accent_text
                } else {
                    pal.muted
                };
                self.draw_text(
                    &i18n::t("clipboard-enable"),
                    &self.title_fmt,
                    master_text_r,
                    master_ink,
                    false,
                );
                self.draw_text(
                    &i18n::t("clipboard-ram-note"),
                    &self.muted_fmt,
                    master_sub_r,
                    master_sub_ink,
                    false,
                );
                if st.focus == Some(Hit::ToggleEnabled) {
                    self.draw_focus_outline(enable_r, 10.0, enable_hot, &pal);
                }

                // 2. Real-Time Clipboard Occupancy & Hardware RAM Card
                let mem_r = memory_card_rect();
                self.brush.SetColor(&pal.card_bg);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: mem_r,
                        radiusX: 10.0,
                        radiusY: 10.0,
                    },
                    &self.brush,
                );
                self.brush.SetColor(&pal.card_border);
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            mem_r.left + 0.5,
                            mem_r.top + 0.5,
                            mem_r.right - 0.5,
                            mem_r.bottom - 0.5,
                        ),
                        radiusX: 9.5,
                        radiusY: 9.5,
                    },
                    &self.brush,
                    1.0,
                    None,
                );
                let mem_head_l =
                    mirror_rect(rect(PAD + 14.0, 86.0, PAD + INNER_W * 0.46, 105.0), rtl);
                let mem_head_r = mirror_rect(
                    rect(PAD + INNER_W * 0.46, 86.0, PAD + INNER_W - 14.0, 105.0),
                    rtl,
                );
                self.draw_text(
                    &i18n::t("clipboard-memory-label"),
                    &self.section_fmt,
                    mem_head_l,
                    pal.text,
                    false,
                );
                let status_str = if !cfg.enabled {
                    i18n::t("clipboard-memory-off")
                } else {
                    i18n::t_args(
                        "clipboard-memory-budget",
                        &[
                            ("count", FluentValue::from(occ.live_count)),
                            ("limit", FluentValue::from(occ.max_items)),
                            ("pct", FluentValue::from(occ.percent)),
                        ],
                    )
                };
                self.draw_text(
                    &status_str,
                    &self.section_fmt,
                    mem_head_r,
                    status_color,
                    true,
                );

                // Real-time occupancy bar (empty at 0%, Green 1..59%, Amber 60..84%, Red 85..100%)
                let track_r = rect(PAD + 14.0, 111.0, PAD + INNER_W - 14.0, 121.0);
                let track_w = track_r.right - track_r.left;
                self.brush.SetColor(&if pal.hc {
                    pal.bg
                } else {
                    rgba(26, 26, 34, 1.0)
                });
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: track_r,
                        radiusX: 5.0,
                        radiusY: 5.0,
                    },
                    &self.brush,
                );
                if bar_pct > 0.5 {
                    let fill_w = (track_w * (bar_pct / 100.0)).max(10.0).min(track_w);
                    let fill_r = if rtl {
                        rect(
                            track_r.right - fill_w,
                            track_r.top,
                            track_r.right,
                            track_r.bottom,
                        )
                    } else {
                        rect(
                            track_r.left,
                            track_r.top,
                            track_r.left + fill_w,
                            track_r.bottom,
                        )
                    };
                    self.brush.SetColor(&status_color);
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: fill_r,
                            radiusX: 5.0,
                            radiusY: 5.0,
                        },
                        &self.brush,
                    );
                }
                if pal.hc {
                    self.brush.SetColor(&pal.border);
                    self.target.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: track_r,
                            radiusX: 5.0,
                            radiusY: 5.0,
                        },
                        &self.brush,
                        1.0,
                        None,
                    );
                }

                let live_str = i18n::t_args(
                    "clipboard-memory-live",
                    &[
                        (
                            "used",
                            FluentValue::from(clipboard_history::format_bytes(occ.live_bytes)),
                        ),
                        (
                            "max",
                            FluentValue::from(clipboard_history::format_bytes(occ.ceiling_bytes)),
                        ),
                        (
                            "per",
                            FluentValue::from(clipboard_history::format_bytes(MAX_ITEM_BYTES)),
                        ),
                    ],
                );
                self.draw_text(
                    &live_str,
                    &self.muted_fmt,
                    rect(PAD + 14.0, 127.0, PAD + INNER_W - 14.0, 145.0),
                    pal.muted,
                    false,
                );
                if let Some(sys_mem) = clipboard_history::query_system_memory() {
                    let sys_str = i18n::t_args(
                        "clipboard-memory-system",
                        &[
                            (
                                "app",
                                FluentValue::from(clipboard_history::format_bytes_u64(
                                    sys_mem.process_private_bytes,
                                )),
                            ),
                            (
                                "avail",
                                FluentValue::from(clipboard_history::format_bytes_u64(
                                    sys_mem.phys_avail_bytes,
                                )),
                            ),
                            (
                                "total",
                                FluentValue::from(clipboard_history::format_bytes_u64(
                                    sys_mem.phys_total_bytes,
                                )),
                            ),
                        ],
                    );
                    self.draw_text(
                        &sys_str,
                        &self.muted_fmt,
                        rect(PAD + 14.0, 146.0, PAD + INNER_W - 14.0, 164.0),
                        pal.muted,
                        false,
                    );
                }

                // 3. Retention Duration Pills + Optional Custom Row
                self.draw_text(
                    &i18n::t("clipboard-ttl-label"),
                    &self.section_fmt,
                    rect(PAD + 2.0, 180.0, PAD + INNER_W - 2.0, 198.0),
                    if cfg.enabled { pal.text } else { pal.muted },
                    false,
                );
                for idx in 0..TTL_OPTIONS_SECS.len() {
                    let r = ttl_pill_rect(idx, rtl);
                    let selected = !cfg.is_custom_ttl() && usize::from(cfg.ttl_index) == idx;
                    let label = clipboard_history::format_ttl_label(idx);
                    self.draw_choice_pill(
                        r,
                        &label,
                        selected,
                        st.hover == Some(Hit::Ttl(idx)),
                        st.pressed == Some(Hit::Ttl(idx)),
                        st.focus == Some(Hit::Ttl(idx)),
                        cfg.enabled,
                        &pal,
                    );
                }
                self.draw_choice_pill(
                    ttl_pill_rect(TTL_OPTIONS_SECS.len(), rtl),
                    &i18n::t("clipboard-custom"),
                    cfg.is_custom_ttl(),
                    st.hover == Some(Hit::TtlCustom),
                    st.pressed == Some(Hit::TtlCustom),
                    st.focus == Some(Hit::TtlCustom),
                    cfg.enabled,
                    &pal,
                );
                if let Some(cy) = layout.ttl_custom_y {
                    self.draw_choice_pill(
                        ttl_dec_rect(cy, rtl),
                        "-",
                        false,
                        st.hover == Some(Hit::TtlDec),
                        st.pressed == Some(Hit::TtlDec),
                        st.focus == Some(Hit::TtlDec),
                        cfg.enabled,
                        &pal,
                    );
                    let focus_ring = pal.focus_ring(false);
                    {
                        let mut wide = self.wide_buf.borrow_mut();
                        let mut ctx = TextInputDrawCtx {
                            target: &self.target,
                            brush: &self.brush,
                            write: &self.write,
                            display_fmt: &self.input_fmt,
                            edit_fmt: &self.input_fmt,
                            wide_buf: &mut wide,
                            pal: &pal,
                            focus_ring,
                        };
                        draw_dialog_text_input(
                            &mut ctx,
                            ttl_input_rect(cy, rtl),
                            &st.ttl_input,
                            "10",
                            st.focus == Some(Hit::TtlInput),
                            st.hover == Some(Hit::TtlInput),
                            rtl,
                            true,
                        );
                    }
                    self.draw_choice_pill(
                        ttl_inc_rect(cy, rtl),
                        "+",
                        false,
                        st.hover == Some(Hit::TtlInc),
                        st.pressed == Some(Hit::TtlInc),
                        st.focus == Some(Hit::TtlInc),
                        cfg.enabled,
                        &pal,
                    );
                    for (u_idx, &unit) in TtlUnit::ALL.iter().enumerate() {
                        self.draw_choice_pill(
                            ttl_unit_rect(cy, u_idx, rtl),
                            &unit.label(),
                            cfg.custom_ttl_unit == unit,
                            st.hover == Some(Hit::TtlUnit(u_idx)),
                            st.pressed == Some(Hit::TtlUnit(u_idx)),
                            st.focus == Some(Hit::TtlUnit(u_idx)),
                            cfg.enabled,
                            &pal,
                        );
                    }
                    self.draw_text(
                        &format_ttl_range_hint(),
                        &self.muted_fmt,
                        ttl_hint_rect(cy, rtl),
                        pal.muted,
                        true,
                    );
                }

                // 4. Maximum Items Pills + Optional Custom Row
                self.draw_text(
                    &i18n::t("clipboard-limit-label"),
                    &self.section_fmt,
                    rect(
                        PAD + 2.0,
                        layout.limit_label_y,
                        PAD + INNER_W - 2.0,
                        layout.limit_label_y + 18.0,
                    ),
                    if cfg.enabled { pal.text } else { pal.muted },
                    false,
                );
                for (idx, &count) in LIMIT_OPTIONS.iter().enumerate() {
                    let r = limit_pill_rect(layout.limit_pills_y, idx, rtl);
                    let selected = !cfg.is_custom_limit() && usize::from(cfg.limit_index) == idx;
                    let label = count.to_string();
                    self.draw_choice_pill(
                        r,
                        &label,
                        selected,
                        st.hover == Some(Hit::Limit(idx)),
                        st.pressed == Some(Hit::Limit(idx)),
                        st.focus == Some(Hit::Limit(idx)),
                        cfg.enabled,
                        &pal,
                    );
                }
                self.draw_choice_pill(
                    limit_pill_rect(layout.limit_pills_y, LIMIT_OPTIONS.len(), rtl),
                    &i18n::t("clipboard-custom"),
                    cfg.is_custom_limit(),
                    st.hover == Some(Hit::LimitCustom),
                    st.pressed == Some(Hit::LimitCustom),
                    st.focus == Some(Hit::LimitCustom),
                    cfg.enabled,
                    &pal,
                );
                if let Some(cy) = layout.limit_custom_y {
                    self.draw_choice_pill(
                        limit_dec_rect(cy, rtl),
                        "-",
                        false,
                        st.hover == Some(Hit::LimitDec),
                        st.pressed == Some(Hit::LimitDec),
                        st.focus == Some(Hit::LimitDec),
                        cfg.enabled,
                        &pal,
                    );
                    let focus_ring = pal.focus_ring(false);
                    {
                        let mut wide = self.wide_buf.borrow_mut();
                        let mut ctx = TextInputDrawCtx {
                            target: &self.target,
                            brush: &self.brush,
                            write: &self.write,
                            display_fmt: &self.input_fmt,
                            edit_fmt: &self.input_fmt,
                            wide_buf: &mut wide,
                            pal: &pal,
                            focus_ring,
                        };
                        draw_dialog_text_input(
                            &mut ctx,
                            limit_input_rect(cy, rtl),
                            &st.limit_input,
                            "20",
                            st.focus == Some(Hit::LimitInput),
                            st.hover == Some(Hit::LimitInput),
                            rtl,
                            true,
                        );
                    }
                    self.draw_choice_pill(
                        limit_inc_rect(cy, rtl),
                        "+",
                        false,
                        st.hover == Some(Hit::LimitInc),
                        st.pressed == Some(Hit::LimitInc),
                        st.focus == Some(Hit::LimitInc),
                        cfg.enabled,
                        &pal,
                    );
                    let preview_limit = st
                        .limit_input
                        .value
                        .trim()
                        .parse::<usize>()
                        .ok()
                        .filter(|&v| (MIN_CUSTOM_LIMIT..=MAX_CUSTOM_LIMIT).contains(&v))
                        .unwrap_or(cfg.custom_limit);
                    self.draw_text(
                        &format_limit_range_hint(preview_limit),
                        &self.muted_fmt,
                        limit_hint_rect(cy, rtl),
                        pal.muted,
                        true,
                    );
                }

                // 5. Content Types Card
                let types_r = types_card_rect(layout);
                self.brush.SetColor(&pal.card_bg);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: types_r,
                        radiusX: 10.0,
                        radiusY: 10.0,
                    },
                    &self.brush,
                );
                self.brush.SetColor(&pal.card_border);
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            types_r.left + 0.5,
                            types_r.top + 0.5,
                            types_r.right - 0.5,
                            types_r.bottom - 0.5,
                        ),
                        radiusX: 9.5,
                        radiusY: 9.5,
                    },
                    &self.brush,
                    1.0,
                    None,
                );
                self.draw_text(
                    &i18n::t("clipboard-types-label"),
                    &self.section_fmt,
                    rect(
                        PAD + 14.0,
                        layout.types_card_y + 6.0,
                        PAD + INNER_W - 14.0,
                        layout.types_card_y + 24.0,
                    ),
                    if cfg.enabled { pal.text } else { pal.muted },
                    false,
                );
                let checked_type_count = (cfg.type_mask & ALL_CONTENT_TYPES).count_ones();
                for (idx, &(flag, key)) in TYPE_FLAGS.iter().enumerate() {
                    let r = type_row_rect(layout, idx, rtl);
                    let checked = (cfg.type_mask & flag) != 0;
                    let locked_last = cfg.enabled && checked && checked_type_count == 1;
                    self.draw_check_row(
                        r,
                        &i18n::t(key),
                        checked,
                        st.hover == Some(Hit::ContentType(idx)),
                        st.focus == Some(Hit::ContentType(idx)),
                        cfg.enabled && !locked_last,
                        rtl,
                        &pal,
                    );
                }

                // 6. Security & Privacy Card
                let sec_r = security_card_rect(layout);
                self.brush.SetColor(&pal.card_bg);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: sec_r,
                        radiusX: 10.0,
                        radiusY: 10.0,
                    },
                    &self.brush,
                );
                self.brush.SetColor(&pal.card_border);
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            sec_r.left + 0.5,
                            sec_r.top + 0.5,
                            sec_r.right - 0.5,
                            sec_r.bottom - 0.5,
                        ),
                        radiusX: 9.5,
                        radiusY: 9.5,
                    },
                    &self.brush,
                    1.0,
                    None,
                );
                self.draw_text(
                    &i18n::t("clipboard-security-label"),
                    &self.section_fmt,
                    rect(
                        PAD + 14.0,
                        layout.sec_card_y + 6.0,
                        PAD + INNER_W - 14.0,
                        layout.sec_card_y + 24.0,
                    ),
                    pal.text,
                    false,
                );
                self.draw_check_row(
                    security_row_rect(layout, 0),
                    &i18n::t("clipboard-skip-sensitive"),
                    cfg.skip_sensitive,
                    st.hover == Some(Hit::SkipSensitive),
                    st.focus == Some(Hit::SkipSensitive),
                    true,
                    rtl,
                    &pal,
                );
                self.draw_check_row(
                    security_row_rect(layout, 1),
                    &i18n::t("clipboard-clear-lock"),
                    cfg.clear_on_lock,
                    st.hover == Some(Hit::ClearOnLock),
                    st.focus == Some(Hit::ClearOnLock),
                    true,
                    rtl,
                    &pal,
                );
                self.draw_text(
                    &i18n::t("clipboard-pm-note"),
                    &self.muted_fmt,
                    rect(
                        PAD + 14.0,
                        layout.sec_card_y + 82.0,
                        PAD + INNER_W - 14.0,
                        layout.sec_card_y + 100.0,
                    ),
                    pal.muted,
                    false,
                );

                // 7. Footer Buttons
                self.draw_footer_btn(
                    clear_btn_rect(layout, rtl),
                    &i18n::t("clipboard-clear-now"),
                    false,
                    occ.live_count > 0,
                    st.hover == Some(Hit::ClearNow),
                    st.pressed == Some(Hit::ClearNow),
                    st.focus == Some(Hit::ClearNow),
                    &pal,
                );
                self.draw_footer_btn(
                    reset_btn_rect(layout, rtl),
                    &i18n::t("clipboard-reset"),
                    false,
                    !cfg.is_default_settings(),
                    st.hover == Some(Hit::Reset),
                    st.pressed == Some(Hit::Reset),
                    st.focus == Some(Hit::Reset),
                    &pal,
                );
                self.draw_footer_btn(
                    done_btn_rect(layout, rtl),
                    &i18n::t("picker-done"),
                    true,
                    true,
                    st.hover == Some(Hit::Done),
                    st.pressed == Some(Hit::Done),
                    st.focus == Some(Hit::Done),
                    &pal,
                );

                if let Err(err) = self.target.EndDraw(None, None) {
                    if err.code() == D2DERR_RECREATE_TARGET
                        && let Ok((target, brush)) = create_bgra_dc_target(&self.factory)
                    {
                        self.target = target;
                        self.brush = brush;
                        if attempt == 0 {
                            continue;
                        }
                    }
                    return;
                }
                break;
            }
            blit_dialog_buffer(dc, width, height, self.buffer.dc());
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_choice_pill(
        &self,
        r: D2D_RECT_F,
        label: &str,
        selected: bool,
        hot: bool,
        pressed: bool,
        focused: bool,
        active_group: bool,
        pal: &DialogPalette,
    ) {
        let rr = D2D1_ROUNDED_RECT {
            rect: r,
            radiusX: 7.0,
            radiusY: 7.0,
        };
        let show_pressed = pressed && hot;
        let fill = if selected {
            if active_group || pal.hc {
                pal.accent
            } else {
                rgba(40, 42, 54, 1.0)
            }
        } else if show_pressed {
            pal.ctrl_pressed
        } else if hot {
            pal.ctrl_hover
        } else {
            pal.ctrl_bg
        };
        let ink = if selected {
            if active_group || pal.hc {
                pal.accent_text
            } else {
                pal.text
            }
        } else if pal.hc && (hot || show_pressed) {
            pal.accent_text
        } else if active_group {
            pal.btn_text
        } else {
            pal.muted
        };
        let border = if selected {
            if pal.hc { pal.border } else { fill }
        } else if pal.hc && (hot || show_pressed) {
            pal.border
        } else if hot {
            pal.accent
        } else {
            pal.border
        };
        // SAFETY: Active BeginDraw..EndDraw block on UI thread.
        unsafe {
            self.brush.SetColor(&fill);
            self.target.FillRoundedRectangle(&rr, &self.brush);
            self.brush.SetColor(&border);
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 0.5),
                    radiusX: 6.5,
                    radiusY: 6.5,
                },
                &self.brush,
                1.0,
                None,
            );
        }
        self.draw_centered_text(label, &self.pill_fmt, r, ink);
        if focused {
            self.draw_focus_outline(r, 7.0, selected || hot, pal);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_check_row(
        &self,
        r: D2D_RECT_F,
        label: &str,
        checked: bool,
        hot: bool,
        focused: bool,
        active_group: bool,
        rtl: bool,
        pal: &DialogPalette,
    ) {
        // SAFETY: Active BeginDraw..EndDraw block on UI thread.
        unsafe {
            if hot {
                self.brush.SetColor(&pal.row_hover);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: 6.0,
                        radiusY: 6.0,
                    },
                    &self.brush,
                );
            }
        }
        let cy = (r.top + r.bottom) * 0.5;
        let box_r = if rtl {
            rect(r.right - 22.0, cy - 7.5, r.right - 7.0, cy + 7.5)
        } else {
            rect(r.left + 7.0, cy - 7.5, r.left + 22.0, cy + 7.5)
        };
        let text_r = if rtl {
            rect(r.left + 6.0, r.top, r.right - 29.0, r.bottom)
        } else {
            rect(r.left + 29.0, r.top, r.right - 6.0, r.bottom)
        };
        self.draw_checkbox(box_r, checked, hot, pal);
        let ink = if pal.hc && hot {
            pal.accent_text
        } else if active_group {
            pal.text
        } else {
            pal.muted
        };
        self.draw_text(label, &self.body_fmt, text_r, ink, false);
        if focused {
            self.draw_focus_outline(r, 6.0, hot, pal);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_footer_btn(
        &self,
        r: D2D_RECT_F,
        label: &str,
        primary: bool,
        enabled: bool,
        hot: bool,
        pressed: bool,
        focused: bool,
        pal: &DialogPalette,
    ) {
        let rr = D2D1_ROUNDED_RECT {
            rect: r,
            radiusX: DIALOG_PRIMARY_BTN_RADIUS,
            radiusY: DIALOG_PRIMARY_BTN_RADIUS,
        };
        let show_pressed = enabled && pressed && hot;
        let fill = if !enabled {
            pal.ctrl_disabled
        } else if primary {
            pal.accent
        } else if show_pressed {
            pal.ctrl_pressed
        } else if hot {
            pal.ctrl_hover
        } else {
            pal.ctrl_bg
        };
        let ink = if !enabled {
            pal.disabled
        } else if primary || (pal.hc && (hot || show_pressed)) {
            pal.accent_text
        } else {
            pal.btn_text
        };
        let border = if !enabled {
            pal.border_muted
        } else if primary {
            if pal.hc { pal.border } else { pal.accent }
        } else if pal.hc && (hot || show_pressed) {
            pal.border
        } else if hot {
            pal.accent
        } else {
            pal.border
        };
        // SAFETY: Active BeginDraw..EndDraw block on UI thread.
        unsafe {
            self.brush.SetColor(&fill);
            self.target.FillRoundedRectangle(&rr, &self.brush);
            self.brush.SetColor(&border);
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: rect(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 0.5),
                    radiusX: (DIALOG_PRIMARY_BTN_RADIUS - 0.5).max(0.0),
                    radiusY: (DIALOG_PRIMARY_BTN_RADIUS - 0.5).max(0.0),
                },
                &self.brush,
                1.0,
                None,
            );
        }
        self.draw_centered_text(label, &self.btn_fmt, r, ink);
        if enabled && focused {
            self.draw_focus_outline(r, DIALOG_PRIMARY_BTN_RADIUS, primary || hot, pal);
        }
    }
}

fn handle_input_keydown(hwnd: HWND, focus: Hit, vk: VIRTUAL_KEY, ctrl: bool, alt: bool) -> bool {
    let max_digits = if focus == Hit::TtlInput { 5 } else { 3 };
    // Strictly require `ctrl && !alt` so AltGr combinations on international keyboards never clash.
    if ctrl && !alt {
        match vk {
            VK_A => {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let inp = if focus == Hit::TtlInput {
                        &mut st.ttl_input
                    } else {
                        &mut st.limit_input
                    };
                    inp.select_all = true;
                    inp.caret = inp.char_len();
                });
                // SAFETY: Repaints selection highlight inside our dialog.
                unsafe {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                return true;
            }
            VK_C | VK_X => {
                let is_cut = vk == VK_X;
                let (text, select_all) = STATE.with(|s| {
                    let st = s.borrow();
                    let inp = if focus == Hit::TtlInput {
                        &st.ttl_input
                    } else {
                        &st.limit_input
                    };
                    (inp.value.clone(), inp.select_all)
                });
                if is_cut && !select_all {
                    return true;
                }
                if !text.is_empty() {
                    let wide: Vec<u16> = text.encode_utf16().collect();
                    // SAFETY: Copies user-requested numeric input text to clipboard.
                    let copied = unsafe { super::copy(hwnd, &wide) };
                    if is_cut && copied {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let inp = if focus == Hit::TtlInput {
                                &mut st.ttl_input
                            } else {
                                &mut st.limit_input
                            };
                            inp.clear();
                        });
                    }
                }
                // SAFETY: Repaints numeric input box.
                unsafe {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                return true;
            }
            VK_V => {
                // SAFETY: Reads plain Unicode text from clipboard and keeps ASCII digits only.
                if let Some(wide) = unsafe { super::read_clipboard_text(hwnd) } {
                    let digits: String = String::from_utf16_lossy(&wide)
                        .chars()
                        .filter(char::is_ascii_digit)
                        .take(max_digits)
                        .collect();
                    if !digits.is_empty() {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let inp = if focus == Hit::TtlInput {
                                &mut st.ttl_input
                            } else {
                                &mut st.limit_input
                            };
                            inp.insert_str(&digits, max_digits);
                        });
                        try_apply_live_custom_input(hwnd, focus);
                        // SAFETY: Repaints updated numeric input.
                        unsafe {
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                }
                return true;
            }
            _ => {}
        }
    }
    match vk {
        VK_BACK => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let inp = if focus == Hit::TtlInput {
                    &mut st.ttl_input
                } else {
                    &mut st.limit_input
                };
                inp.backspace();
            });
            try_apply_live_custom_input(hwnd, focus);
            // SAFETY: Repaints numeric input box.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            true
        }
        VK_DELETE => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let inp = if focus == Hit::TtlInput {
                    &mut st.ttl_input
                } else {
                    &mut st.limit_input
                };
                inp.delete();
            });
            try_apply_live_custom_input(hwnd, focus);
            // SAFETY: Repaints numeric input box.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            true
        }
        VK_LEFT => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let inp = if focus == Hit::TtlInput {
                    &mut st.ttl_input
                } else {
                    &mut st.limit_input
                };
                inp.move_left();
            });
            // SAFETY: Repaints caret movement.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            true
        }
        VK_RIGHT => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let inp = if focus == Hit::TtlInput {
                    &mut st.ttl_input
                } else {
                    &mut st.limit_input
                };
                inp.move_right();
            });
            // SAFETY: Repaints caret movement.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            true
        }
        VK_HOME => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let inp = if focus == Hit::TtlInput {
                    &mut st.ttl_input
                } else {
                    &mut st.limit_input
                };
                inp.move_home();
            });
            // SAFETY: Repaints caret movement.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            true
        }
        VK_END => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                let inp = if focus == Hit::TtlInput {
                    &mut st.ttl_input
                } else {
                    &mut st.limit_input
                };
                inp.move_end();
            });
            // SAFETY: Repaints caret movement.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            true
        }
        VK_RETURN => {
            commit_custom_inputs(hwnd);
            STATE.with(|s| s.borrow_mut().focus = Some(Hit::Done));
            // SAFETY: Repaints after committing custom input.
            unsafe {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
            true
        }
        _ => false,
    }
}

extern "system" fn dialog_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Processes Win32 messages exclusively for our owned Clipboard History dialog HWND.
    unsafe {
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let mut rc = RECT::default();
                if GetClientRect(hwnd, &mut rc).is_ok() {
                    let w = rc.right - rc.left;
                    let h = rc.bottom - rc.top;
                    PAINTER.with(|p_cell| {
                        let mut p_slot = p_cell.borrow_mut();
                        if p_slot.is_none() {
                            *p_slot = DialogPainter::new().ok();
                        }
                        if let Some(painter) = p_slot.as_mut() {
                            STATE.with(|s| painter.paint(dc, w, h, &s.borrow()));
                        }
                    });
                }
                let _ = EndPaint(hwnd, &ps);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == BAR_ANIM_TIMER => {
                let done = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let Some(started) = st.bar_anim_start else {
                        return true;
                    };
                    let t =
                        (started.elapsed().as_secs_f32() * 1000.0 / BAR_ANIM_MS).clamp(0.0, 1.0);
                    let e = ease_out_cubic(t);
                    st.bar_cur_pct = st.bar_from_pct + (st.bar_to_pct - st.bar_from_pct) * e;
                    if t >= 1.0 {
                        st.bar_cur_pct = st.bar_to_pct;
                        st.bar_anim_start = None;
                        true
                    } else {
                        false
                    }
                });
                if done {
                    let _ = KillTimer(Some(hwnd), BAR_ANIM_TIMER);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == MEM_REFRESH_TIMER => {
                let cfg = clipboard_history::config();
                let occ = clipboard_history::live_occupancy();
                let (can_clear, can_reset) = footer_button_states();
                let release_cap = STATE.with(|s| {
                    sanitize_interactive_state(&mut s.borrow_mut(), cfg, can_clear, can_reset)
                });
                if release_cap {
                    release_capture_if_owned(hwnd);
                }
                start_bar_animation(hwnd, f32::from(occ.percent));
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let cfg = clipboard_history::config();
                let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
                let (can_clear, can_reset) = footer_button_states();
                let mut need_track = false;
                let mut dirty = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    if !st.tracking_mouse {
                        st.tracking_mouse = true;
                        need_track = true;
                    }
                    let next = hit_test(
                        px / st.scale,
                        py / st.scale,
                        rtl,
                        layout,
                        can_clear,
                        can_reset,
                    );
                    if st.hover != next {
                        st.hover = next;
                        dirty = true;
                    }
                });
                if need_track {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                }
                if dirty {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let dirty = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.tracking_mouse = false;
                    st.hover.take().is_some()
                });
                if dirty {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                if (lp.0 as u32 & 0xffff) == HTCLIENT {
                    let mut pt = POINT::default();
                    let _ = GetCursorPos(&mut pt);
                    let _ = ScreenToClient(hwnd, &mut pt);
                    let rtl = i18n::is_rtl();
                    let cfg = clipboard_history::config();
                    let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
                    let (can_clear, can_reset) = footer_button_states();
                    let hit = STATE.with(|s| {
                        let scale = s.borrow().scale.max(0.5);
                        hit_test(
                            pt.x as f32 / scale,
                            pt.y as f32 / scale,
                            rtl,
                            layout,
                            can_clear,
                            can_reset,
                        )
                    });
                    let cursor_id = match hit {
                        Some(Hit::TtlInput | Hit::LimitInput) => IDC_IBEAM,
                        Some(h) if hit_is_cursor_interactive(h, cfg, can_clear, can_reset) => {
                            IDC_HAND
                        }
                        _ => IDC_ARROW,
                    };
                    if let Ok(cur) = LoadCursorW(None, cursor_id) {
                        SetCursor(Some(cur));
                        return LRESULT(1);
                    }
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_LBUTTONDOWN => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let cfg = clipboard_history::config();
                let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
                let (can_clear, can_reset) = footer_button_states();
                let prev_focus = STATE.with(|s| s.borrow().focus);
                let hit = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    let h = hit_test(lx, ly, rtl, layout, can_clear, can_reset);
                    st.pressed = h;
                    st.hover = h;
                    if h.is_some() {
                        if h == Some(Hit::TtlInput)
                            && let Some(cy) = layout.ttl_custom_y
                        {
                            let was_focused = st.focus == Some(Hit::TtlInput);
                            let caret = PAINTER.with(|pc| {
                                let pb = pc.borrow();
                                if let Some(p) = pb.as_ref() {
                                    hit_test_text_input_caret(
                                        &p.write,
                                        &p.input_fmt,
                                        ttl_input_rect(cy, rtl),
                                        &st.ttl_input,
                                        lx,
                                        was_focused,
                                        rtl,
                                        true,
                                    )
                                } else {
                                    st.ttl_input.char_len()
                                }
                            });
                            st.ttl_input.caret = caret;
                            st.ttl_input.select_all = false;
                        } else if h != Some(Hit::TtlInput) {
                            st.ttl_input.select_all = false;
                        }
                        if h == Some(Hit::LimitInput)
                            && let Some(cy) = layout.limit_custom_y
                        {
                            let was_focused = st.focus == Some(Hit::LimitInput);
                            let caret = PAINTER.with(|pc| {
                                let pb = pc.borrow();
                                if let Some(p) = pb.as_ref() {
                                    hit_test_text_input_caret(
                                        &p.write,
                                        &p.input_fmt,
                                        limit_input_rect(cy, rtl),
                                        &st.limit_input,
                                        lx,
                                        was_focused,
                                        rtl,
                                        true,
                                    )
                                } else {
                                    st.limit_input.char_len()
                                }
                            });
                            st.limit_input.caret = caret;
                            st.limit_input.select_all = false;
                        } else if h != Some(Hit::LimitInput) {
                            st.limit_input.select_all = false;
                        }
                        st.focus = h;
                    }
                    h
                });
                let same_custom_group = matches!(
                    (prev_focus, hit),
                    (
                        Some(Hit::TtlInput),
                        Some(Hit::TtlDec | Hit::TtlInput | Hit::TtlInc | Hit::TtlUnit(_))
                    ) | (
                        Some(Hit::LimitInput),
                        Some(Hit::LimitDec | Hit::LimitInput | Hit::LimitInc)
                    )
                );
                if is_text_input_hit(prev_focus) && !same_custom_group {
                    commit_custom_inputs(hwnd);
                }
                if hit.is_some() {
                    SetCapture(hwnd);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let cfg = clipboard_history::config();
                let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
                let (can_clear, can_reset) = footer_button_states();
                // Must read and take `st.pressed` BEFORE `release_capture_if_owned(hwnd)` because
                // Win32 `ReleaseCapture()` synchronously dispatches `WM_CAPTURECHANGED`, which
                // clears `st.pressed`.
                let invoked = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let h = hit_test(
                        px / st.scale,
                        py / st.scale,
                        rtl,
                        layout,
                        can_clear,
                        can_reset,
                    );
                    let prev = st.pressed.take();
                    st.hover = h;
                    if prev.is_some() && prev == h { h } else { None }
                });
                release_capture_if_owned(hwnd);
                if let Some(hit) = invoked {
                    if !matches!(hit, Hit::TtlInput | Hit::LimitInput) {
                        activate_hit(hwnd, hit);
                    } else {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                } else {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                let dirty = STATE.with(|s| s.borrow_mut().pressed.take().is_some());
                if dirty {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_CHAR => {
                let focus = STATE.with(|s| s.borrow().focus);
                if let Some(target @ (Hit::TtlInput | Hit::LimitInput)) = focus {
                    let ch_u32 = wp.0 as u32;
                    if let Some(ch) = char::from_u32(ch_u32)
                        && ch.is_ascii_digit()
                    {
                        let max_digits = if target == Hit::TtlInput { 5 } else { 3 };
                        let mut buf = [0_u8; 4];
                        let s_digit = ch.encode_utf8(&mut buf);
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let inp = if target == Hit::TtlInput {
                                &mut st.ttl_input
                            } else {
                                &mut st.limit_input
                            };
                            inp.insert_str(s_digit, max_digits);
                        });
                        try_apply_live_custom_input(hwnd, target);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                let ctrl = GetKeyState(i32::from(VK_CONTROL.0)) < 0;
                let alt = GetKeyState(i32::from(VK_MENU.0)) < 0;
                let cur_focus = STATE.with(|s| s.borrow().focus);
                if let Some(target @ (Hit::TtlInput | Hit::LimitInput)) = cur_focus
                    && handle_input_keydown(hwnd, target, vk, ctrl, alt)
                {
                    return LRESULT(0);
                }
                match vk {
                    VK_ESCAPE => {
                        commit_custom_inputs(hwnd);
                        let _ = DestroyWindow(hwnd);
                        return LRESULT(0);
                    }
                    VK_TAB | VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT => {
                        if is_text_input_hit(cur_focus) {
                            commit_custom_inputs(hwnd);
                        }
                        let shift = GetKeyState(i32::from(VK_SHIFT.0)) < 0;
                        let rtl = i18n::is_rtl();
                        let backward = match vk {
                            VK_UP => true,
                            VK_DOWN => false,
                            VK_LEFT => !rtl,
                            VK_RIGHT => rtl,
                            _ => shift,
                        };
                        let cfg = clipboard_history::config();
                        let (can_clear, can_reset) = footer_button_states();
                        let order = focus_order(
                            cfg.is_custom_ttl(),
                            cfg.is_custom_limit(),
                            can_clear,
                            can_reset,
                        );
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let next = match st
                                .focus
                                .and_then(|cur| order.iter().position(|&h| h == cur))
                            {
                                Some(idx) if backward => {
                                    order[if idx == 0 { order.len() - 1 } else { idx - 1 }]
                                }
                                Some(idx) => order[(idx + 1) % order.len()],
                                None if backward => order[order.len() - 1],
                                None => order[0],
                            };
                            st.focus = Some(next);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                    VK_RETURN | VK_SPACE => {
                        let cfg = clipboard_history::config();
                        let (can_clear, can_reset) = footer_button_states();
                        let target = STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            sanitize_interactive_state(&mut st, cfg, can_clear, can_reset);
                            st.focus
                        });
                        if let Some(hit) = target {
                            activate_hit(hwnd, hit);
                        } else if vk == VK_RETURN {
                            commit_custom_inputs(hwnd);
                            let _ = DestroyWindow(hwnd);
                        }
                        return LRESULT(0);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
                let ex_style = WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
                let cfg = clipboard_history::config();
                let layout = compute_layout(cfg.is_custom_ttl(), cfg.is_custom_limit());
                if let Some((_, scale)) = handle_dialog_dpi_changed_with_max(
                    hwnd,
                    wp,
                    lp,
                    (LOGICAL_W as f32, layout.logical_h),
                    (LOGICAL_W as f32, MAX_LOGICAL_H),
                    240,
                    style,
                    ex_style,
                ) {
                    STATE.with(|s| s.borrow_mut().scale = scale);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CLOSE => {
                commit_custom_inputs(hwnd);
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), BAR_ANIM_TIMER);
                let _ = KillTimer(Some(hwnd), MEM_REFRESH_TIMER);
                release_capture_if_owned(hwnd);
                if DIALOG.with(Cell::get) == hwnd {
                    DIALOG.with(|slot| slot.set(HWND(std::ptr::null_mut())));
                }
                PAINTER.with(|cell| *cell.borrow_mut() = None);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_picker_geometry_fits_inside_bounds_and_mirrors_cleanly_in_rtl() {
        let w = LOGICAL_W as f32;
        for (ct, cl) in [(false, false), (true, false), (false, true), (true, true)] {
            let layout = compute_layout(ct, cl);
            let h = layout.logical_h;
            for rtl in [false, true] {
                for idx in 0..=TTL_OPTIONS_SECS.len() {
                    let r = ttl_pill_rect(idx, rtl);
                    assert!(r.left >= PAD - 0.5 && r.right <= w - PAD + 0.5);
                    assert!(r.right > r.left && r.bottom < h);
                }
                if let Some(y) = layout.ttl_custom_y {
                    let dec = ttl_dec_rect(y, rtl);
                    let inp = ttl_input_rect(y, rtl);
                    let inc = ttl_inc_rect(y, rtl);
                    assert!(dec.left >= PAD - 0.5 && dec.right <= w - PAD + 0.5);
                    assert!(inp.left >= PAD - 0.5 && inp.right <= w - PAD + 0.5);
                    assert!(inc.left >= PAD - 0.5 && inc.right <= w - PAD + 0.5);
                    for u in 0..TtlUnit::ALL.len() {
                        let ur = ttl_unit_rect(y, u, rtl);
                        assert!(ur.left >= PAD - 0.5 && ur.right <= w - PAD + 0.5);
                    }
                }
                for idx in 0..=LIMIT_OPTIONS.len() {
                    let r = limit_pill_rect(layout.limit_pills_y, idx, rtl);
                    assert!(r.left >= PAD - 0.5 && r.right <= w - PAD + 0.5);
                    assert!(r.right > r.left);
                }
                if let Some(y) = layout.limit_custom_y {
                    let dec = limit_dec_rect(y, rtl);
                    let inp = limit_input_rect(y, rtl);
                    let inc = limit_inc_rect(y, rtl);
                    assert!(dec.left >= PAD - 0.5 && inc.right <= w - PAD + 0.5);
                    assert!(inp.right > inp.left);
                }
                for idx in 0..TYPE_FLAGS.len() {
                    let r = type_row_rect(layout, idx, rtl);
                    assert!(r.left > PAD && r.right < w - PAD);
                    assert!(r.bottom <= types_card_rect(layout).bottom);
                }
                let done = done_btn_rect(layout, rtl);
                let clear = clear_btn_rect(layout, rtl);
                let reset = reset_btn_rect(layout, rtl);
                assert!(done.bottom <= h - 10.0);
                if rtl {
                    assert!(done.right < reset.left && reset.right < clear.left);
                } else {
                    assert!(clear.right < reset.left && reset.right < done.left);
                }
            }
        }
    }

    #[test]
    fn occupancy_colors_match_levels_without_fake_empty_alarm() {
        let pal = DialogPalette::current(false);
        assert_eq!(occupancy_color(OccupancyLevel::Empty, &pal), pal.muted);
        let low = occupancy_color(OccupancyLevel::Low, &pal);
        let mid = occupancy_color(OccupancyLevel::Moderate, &pal);
        let high = occupancy_color(OccupancyLevel::High, &pal);
        assert!(low.g > low.r);
        assert!(mid.r > 0.9 && mid.g > 0.5);
        assert!(high.r > 0.9 && high.g < 0.35);
    }

    #[test]
    fn disabled_footer_buttons_are_excluded_from_hit_test_and_focus_order() {
        let layout = compute_layout(false, false);
        for rtl in [false, true] {
            let clear_r = clear_btn_rect(layout, rtl);
            let reset_r = reset_btn_rect(layout, rtl);
            let done_r = done_btn_rect(layout, rtl);
            let cx = (clear_r.left + clear_r.right) * 0.5;
            let cy = (clear_r.top + clear_r.bottom) * 0.5;
            let rx = (reset_r.left + reset_r.right) * 0.5;
            let ry = (reset_r.top + reset_r.bottom) * 0.5;
            let dx = (done_r.left + done_r.right) * 0.5;
            let dy = (done_r.top + done_r.bottom) * 0.5;

            assert_eq!(hit_test(cx, cy, rtl, layout, false, false), None);
            assert_eq!(hit_test(rx, ry, rtl, layout, false, false), None);
            assert_eq!(hit_test(dx, dy, rtl, layout, false, false), Some(Hit::Done));

            assert_eq!(
                hit_test(cx, cy, rtl, layout, true, false),
                Some(Hit::ClearNow)
            );
            assert_eq!(hit_test(rx, ry, rtl, layout, false, true), Some(Hit::Reset));
        }

        let disabled_order = focus_order(false, false, false, false);
        assert!(!disabled_order.contains(&Hit::ClearNow));
        assert!(!disabled_order.contains(&Hit::Reset));
        assert!(!disabled_order.contains(&Hit::TtlInput));
        assert!(!disabled_order.contains(&Hit::LimitInput));
        assert!(disabled_order.contains(&Hit::Done));

        let custom_order = focus_order(true, true, true, true);
        assert!(custom_order.contains(&Hit::TtlDec));
        assert!(custom_order.contains(&Hit::TtlInput));
        assert!(custom_order.contains(&Hit::TtlInc));
        assert!(custom_order.contains(&Hit::LimitInput));
        assert!(custom_order.contains(&Hit::ClearNow));
        assert!(custom_order.contains(&Hit::Reset));
    }

    #[test]
    fn mouse_up_invokes_hit_even_when_release_capture_triggers_wm_capturechanged() {
        let layout = compute_layout(false, false);
        let mut st = State {
            scale: 1.0,
            ..State::default()
        };
        let r = done_btn_rect(layout, false);
        let cx = (r.left + r.right) * 0.5;
        let cy = (r.top + r.bottom) * 0.5;

        let down_hit = hit_test(cx, cy, false, layout, false, false);
        assert_eq!(down_hit, Some(Hit::Done));
        st.pressed = down_hit;

        let up_hit = hit_test(cx, cy, false, layout, false, false);
        let prev = st.pressed.take();
        let invoked = if prev.is_some() && prev == up_hit {
            up_hit
        } else {
            None
        };
        let _ = st.pressed.take();

        assert_eq!(invoked, Some(Hit::Done));
        assert_eq!(st.pressed, None);
    }
}
