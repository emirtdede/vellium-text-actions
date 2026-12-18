//! AMOLED black Clipboard History configuration dialog with live animated memory budget gauge,
//! retention duration, item limit, content type filters, and security controls.
//! Full RTL, DPI scaling, keyboard navigation, and Windows High Contrast support.

use super::{
    clipboard_history::{
        self, ALL_CONTENT_TYPES, BudgetLevel, ClipboardHistoryConfig, LIMIT_OPTIONS,
        TTL_OPTIONS_SECS, TYPE_CODE_SLUG, TYPE_EMAIL, TYPE_PATH, TYPE_PLAIN_TEXT, TYPE_URL,
    },
    i18n, menu,
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_RADIUS, DIALOG_PRIMARY_BTN_W,
        DialogPalette, DibBuffer, animations_enabled, apply_amoled_chrome, blit_dialog_buffer,
        client_mouse_xy, compute_clamped_dialog_scale, create_bgra_dc_target,
        create_round_stroke_style, dialog_ex_style, format_dialog_title, handle_dialog_dpi_changed,
        high_contrast_enabled, release_capture_if_owned, rgba_u8 as rgba,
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
                VK_DOWN, VK_ESCAPE, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB,
                VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 524;
const LOGICAL_H: i32 = 590;
const PAD: f32 = 16.0;
const INNER_W: f32 = LOGICAL_W as f32 - PAD * 2.0;
const BAR_ANIM_TIMER: usize = 1;
const BAR_ANIM_TICK_MS: u32 = 16;
const BAR_ANIM_MS: f32 = 185.0;
const MEM_REFRESH_TIMER: usize = 2;
const MEM_REFRESH_MS: u32 = 1500;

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
    Limit(usize),
    ContentType(usize),
    SkipSensitive,
    ClearOnLock,
    ClearNow,
    Reset,
    Done,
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
        }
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
        let title = menu::wide(&format_dialog_title(&i18n::t("clipboard-title")));
        let initial_pct = clipboard_history::config().memory_budget().percent as f32;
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
        // SAFETY: Requests repaint of our own Clipboard History dialog HWND.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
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
    let count = TTL_OPTIONS_SECS.len();
    let gap = 6.0;
    let w = (INNER_W - gap * (count as f32 - 1.0)) / count as f32;
    let left = PAD + idx as f32 * (w + gap);
    mirror_rect(rect(left, 202.0, left + w, 232.0), rtl)
}

fn limit_pill_rect(idx: usize, rtl: bool) -> D2D_RECT_F {
    let count = LIMIT_OPTIONS.len();
    let gap = 8.0;
    let w = (INNER_W - gap * (count as f32 - 1.0)) / count as f32;
    let left = PAD + idx as f32 * (w + gap);
    mirror_rect(rect(left, 264.0, left + w, 294.0), rtl)
}

fn types_card_rect() -> D2D_RECT_F {
    rect(PAD, 306.0, PAD + INNER_W, 416.0)
}

fn type_row_rect(idx: usize, rtl: bool) -> D2D_RECT_F {
    let col = idx % 2;
    let row = idx / 2;
    let inner_left = PAD + 10.0;
    let col_gap = 12.0;
    let col_w = (INNER_W - 20.0 - col_gap) * 0.5;
    let left = inner_left + col as f32 * (col_w + col_gap);
    let top = 333.0 + row as f32 * 26.0;
    mirror_rect(rect(left, top, left + col_w, top + 24.0), rtl)
}

fn security_card_rect() -> D2D_RECT_F {
    rect(PAD, 426.0, PAD + INNER_W, 532.0)
}

fn security_row_rect(row: usize) -> D2D_RECT_F {
    let top = 452.0 + row as f32 * 27.0;
    rect(PAD + 10.0, top, PAD + INNER_W - 10.0, top + 24.0)
}

fn clear_btn_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(PAD, 544.0, PAD + 144.0, 544.0 + DIALOG_PRIMARY_BTN_H),
        rtl,
    )
}

fn reset_btn_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            PAD + 152.0,
            544.0,
            PAD + 268.0,
            544.0 + DIALOG_PRIMARY_BTN_H,
        ),
        rtl,
    )
}

fn done_btn_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            PAD + INNER_W - DIALOG_PRIMARY_BTN_W,
            544.0,
            PAD + INNER_W,
            544.0 + DIALOG_PRIMARY_BTN_H,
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

fn sanitize_interactive_state(st: &mut State, can_clear: bool, can_reset: bool) {
    if st
        .hover
        .is_some_and(|h| !hit_is_enabled(h, can_clear, can_reset))
    {
        st.hover = None;
    }
    if st
        .pressed
        .is_some_and(|h| !hit_is_enabled(h, can_clear, can_reset))
    {
        st.pressed = None;
    }
    if st
        .focus
        .is_some_and(|h| !hit_is_enabled(h, can_clear, can_reset))
    {
        st.focus = Some(Hit::Done);
    }
}

fn hit_test(lx: f32, ly: f32, rtl: bool, can_clear: bool, can_reset: bool) -> Option<Hit> {
    if contains(enable_card_rect(), lx, ly) {
        return Some(Hit::ToggleEnabled);
    }
    for idx in 0..TTL_OPTIONS_SECS.len() {
        if contains(ttl_pill_rect(idx, rtl), lx, ly) {
            return Some(Hit::Ttl(idx));
        }
    }
    for idx in 0..LIMIT_OPTIONS.len() {
        if contains(limit_pill_rect(idx, rtl), lx, ly) {
            return Some(Hit::Limit(idx));
        }
    }
    for idx in 0..TYPE_FLAGS.len() {
        if contains(type_row_rect(idx, rtl), lx, ly) {
            return Some(Hit::ContentType(idx));
        }
    }
    if contains(security_row_rect(0), lx, ly) {
        return Some(Hit::SkipSensitive);
    }
    if contains(security_row_rect(1), lx, ly) {
        return Some(Hit::ClearOnLock);
    }
    if can_clear && contains(clear_btn_rect(rtl), lx, ly) {
        return Some(Hit::ClearNow);
    }
    if can_reset && contains(reset_btn_rect(rtl), lx, ly) {
        return Some(Hit::Reset);
    }
    if contains(done_btn_rect(rtl), lx, ly) {
        return Some(Hit::Done);
    }
    None
}

fn focus_order(can_clear: bool, can_reset: bool) -> Vec<Hit> {
    let mut order = Vec::with_capacity(22);
    order.push(Hit::ToggleEnabled);
    for idx in 0..TTL_OPTIONS_SECS.len() {
        order.push(Hit::Ttl(idx));
    }
    for idx in 0..LIMIT_OPTIONS.len() {
        order.push(Hit::Limit(idx));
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

fn live_inner_bar_rect(
    track_r: D2D_RECT_F,
    fill_r: D2D_RECT_F,
    live_w: f32,
    rtl: bool,
) -> D2D_RECT_F {
    if rtl {
        let right = (track_r.right - 2.0).max(fill_r.left + 2.0);
        let left = (track_r.right - live_w)
            .max(fill_r.left + 2.0)
            .min((right - 2.0).max(fill_r.left + 2.0));
        rect(left, track_r.top + 2.0, right, track_r.bottom - 2.0)
    } else {
        let left = (track_r.left + 2.0).min(fill_r.right - 2.0);
        let right = (track_r.left + live_w)
            .min(fill_r.right - 2.0)
            .max((left + 2.0).min(fill_r.right - 2.0));
        rect(left, track_r.top + 2.0, right, track_r.bottom - 2.0)
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let c = t.clamp(0.0, 1.0);
    let inv = 1.0 - c;
    1.0 - inv * inv * inv
}

/// Smoothly interpolates the budget gauge color across Green (0..45%), Amber (46..75%), and Red (76..100%).
fn budget_bar_color(pct: f32, pal: &DialogPalette) -> D2D1_COLOR_F {
    if pal.hc {
        return pal.accent;
    }
    let p = pct.clamp(0.0, 100.0);
    let green = (34.0_f32, 197.0_f32, 94.0_f32);
    let amber = (245.0_f32, 158.0_f32, 11.0_f32);
    let red = (239.0_f32, 68.0_f32, 68.0_f32);
    let (r, g, b) = if p <= 45.0 {
        green
    } else if p <= 75.0 {
        let t = ((p - 45.0) / 30.0).clamp(0.0, 1.0);
        (
            green.0 + (amber.0 - green.0) * t,
            green.1 + (amber.1 - green.1) * t,
            green.2 + (amber.2 - green.2) * t,
        )
    } else {
        let t = ((p - 75.0) / 25.0).clamp(0.0, 1.0);
        (
            amber.0 + (red.0 - amber.0) * t,
            amber.1 + (red.1 - amber.1) * t,
            amber.2 + (red.2 - amber.2) * t,
        )
    };
    rgba(r.round() as u8, g.round() as u8, b.round() as u8, 1.0)
}

fn budget_text_color(level: BudgetLevel, pal: &DialogPalette) -> D2D1_COLOR_F {
    if pal.hc {
        return pal.text;
    }
    match level {
        BudgetLevel::Off => pal.muted,
        BudgetLevel::Low => rgba(74, 222, 128, 1.0),
        BudgetLevel::Moderate => rgba(251, 191, 36, 1.0),
        BudgetLevel::High => rgba(248, 113, 113, 1.0),
    }
}

fn start_bar_animation(hwnd: HWND, target_pct: f32) {
    let animate = animations_enabled();
    let need_timer = STATE.with(|s| {
        let mut st = s.borrow_mut();
        if !animate || (st.bar_cur_pct - target_pct).abs() < 0.2 {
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
    // SAFETY: Manages animation timer strictly on our owned dialog HWND.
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

fn apply_config_update(hwnd: HWND, next: ClipboardHistoryConfig) {
    if clipboard_history::save_config(next) {
        start_bar_animation(hwnd, next.memory_budget().percent as f32);
        let (can_clear, can_reset) = footer_button_states();
        STATE.with(|s| sanitize_interactive_state(&mut s.borrow_mut(), can_clear, can_reset));
        notify_owner();
    } else {
        menu::notify_save_failed(hwnd);
    }
    // SAFETY: Requests repaint of our own dialog HWND.
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

fn activate_hit(hwnd: HWND, hit: Hit) {
    let mut cfg = clipboard_history::config();
    match hit {
        Hit::ToggleEnabled => {
            cfg.enabled = !cfg.enabled;
            if cfg.enabled && cfg.type_mask == 0 {
                cfg.type_mask = ALL_CONTENT_TYPES;
            }
            apply_config_update(hwnd, cfg);
        }
        Hit::Ttl(idx) => {
            if idx < TTL_OPTIONS_SECS.len() {
                cfg.ttl_index = idx as u8;
                apply_config_update(hwnd, cfg);
            }
        }
        Hit::Limit(idx) => {
            if idx < LIMIT_OPTIONS.len() {
                cfg.limit_index = idx as u8;
                apply_config_update(hwnd, cfg);
            }
        }
        Hit::ContentType(idx) => {
            if let Some(&(flag, _)) = TYPE_FLAGS.get(idx) {
                cfg.type_mask ^= flag;
                apply_config_update(hwnd, cfg);
            }
        }
        Hit::SkipSensitive => {
            cfg.skip_sensitive = !cfg.skip_sensitive;
            apply_config_update(hwnd, cfg);
        }
        Hit::ClearOnLock => {
            cfg.clear_on_lock = !cfg.clear_on_lock;
            apply_config_update(hwnd, cfg);
        }
        Hit::ClearNow => {
            let (live_count, _) = clipboard_history::live_stats();
            if live_count > 0 {
                clipboard_history::clear_all();
                let (can_clear, can_reset) = footer_button_states();
                STATE.with(|s| {
                    sanitize_interactive_state(&mut s.borrow_mut(), can_clear, can_reset);
                });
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
                    start_bar_animation(hwnd, after.memory_budget().percent as f32);
                    let (can_clear, can_reset) = footer_button_states();
                    STATE.with(|s| {
                        sanitize_interactive_state(&mut s.borrow_mut(), can_clear, can_reset);
                    });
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
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke_round: ID2D1StrokeStyle,
    title_fmt: IDWriteTextFormat,
    section_fmt: IDWriteTextFormat,
    body_fmt: IDWriteTextFormat,
    muted_fmt: IDWriteTextFormat,
    pill_fmt: IDWriteTextFormat,
    btn_fmt: IDWriteTextFormat,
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
                            align: DWRITE_TEXT_ALIGNMENT|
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
                let _ = fmt.SetReadingDirection(if rtl {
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
            )?;
            let section_fmt = make_fmt(
                12.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;
            let body_fmt = make_fmt(
                12.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;
            let muted_fmt = make_fmt(
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;
            let pill_fmt = make_fmt(
                12.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?;
            let btn_fmt = make_fmt(
                12.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?;
            let buffer = DibBuffer::new()?;
            Ok(Self {
                factory,
                target,
                brush,
                stroke_round,
                title_fmt,
                section_fmt,
                body_fmt,
                muted_fmt,
                pill_fmt,
                btn_fmt,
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
                self.brush.SetColor(&pal.accent);
                self.target.FillRoundedRectangle(&rr, &self.brush);
                if pal.hc {
                    self.brush.SetColor(&pal.border);
                    self.target
                        .DrawRoundedRectangle(&rr, &self.brush, 1.2, None);
                }
                let cx = (box_rect.left + box_rect.right) * 0.5;
                let cy = (box_rect.top + box_rect.bottom) * 0.5;
                self.brush.SetColor(&pal.accent_text);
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
                self.brush
                    .SetColor(&if hovered { pal.accent } else { pal.border });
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
                    radiusX: (radius - 1.0).max(0.0),
                    radiusY: (radius - 1.0).max(0.0),
                },
                &self.brush,
                1.6,
                None,
            );
        }
    }

    fn paint(&mut self, dc: HDC, width: i32, height: i32, st: &State) {
        if width <= 0 || height <= 0 || !self.buffer.ensure_at_least(width, height) {
            return;
        }
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        let rtl = i18n::is_rtl();
        let hc = high_contrast_enabled();
        let pal = DialogPalette::current(hc);
        let cfg = clipboard_history::config();
        let budget = cfg.memory_budget();
        let (live_count, live_bytes) = clipboard_history::live_stats();
        let bar_pct = st.bar_cur_pct.clamp(0.0, 100.0);

        // SAFETY: Paints offscreen BGRA DIB via Direct2D and blits into WM_PAINT DC.
        unsafe {
            for attempt in 0..2 {
                if self.target.BindDC(self.buffer.dc(), &local).is_err() {
                    return;
                }
                self.target.BeginDraw();
                self.target.SetTransform(&Matrix3x2 {
                    M11: st.scale,
                    M22: st.scale,
                    ..Default::default()
                });
                self.target
                    .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                self.target.Clear(Some(&pal.bg));

                // 1. Master Enable Card
                let enable_r = enable_card_rect();
                let enable_hot = st.hover == Some(Hit::ToggleEnabled);
                let enable_pressed = st.pressed == Some(Hit::ToggleEnabled);
                let enable_fill = if enable_pressed {
                    pal.ctrl_pressed
                } else if enable_hot {
                    pal.row_hover
                } else {
                    pal.card_bg
                };
                self.brush.SetColor(&enable_fill);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: enable_r,
                        radiusX: 10.0,
                        radiusY: 10.0,
                    },
                    &self.brush,
                );
                self.brush.SetColor(&if cfg.enabled && !pal.hc {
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

                // 2. Live Memory Budget Card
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
                    mirror_rect(rect(PAD + 14.0, 86.0, PAD + INNER_W * 0.52, 105.0), rtl);
                let mem_head_r = mirror_rect(
                    rect(PAD + INNER_W * 0.48, 86.0, PAD + INNER_W - 14.0, 105.0),
                    rtl,
                );
                self.draw_text(
                    &i18n::t("clipboard-memory-label"),
                    &self.section_fmt,
                    mem_head_l,
                    pal.text,
                    false,
                );
                let budget_str = if !cfg.enabled {
                    i18n::t("clipboard-memory-off")
                } else {
                    let max_str = clipboard_history::format_bytes(budget.ceiling_bytes);
                    i18n::t_args(
                        "clipboard-memory-budget",
                        &[
                            ("pct", FluentValue::from(budget.percent)),
                            ("max", FluentValue::from(max_str)),
                        ],
                    )
                };
                self.draw_text(
                    &budget_str,
                    &self.section_fmt,
                    mem_head_r,
                    budget_text_color(budget.level, &pal),
                    true,
                );

                // Animated Green -> Amber -> Red memory budget progress bar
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
                    self.brush.SetColor(&budget_bar_color(bar_pct, &pal));
                    self.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: fill_r,
                            radiusX: 5.0,
                            radiusY: 5.0,
                        },
                        &self.brush,
                    );
                    // Subtle bright inner marker reflecting real-time occupied RAM bytes
                    if !pal.hc && live_bytes > 0 {
                        let used_frac = (live_bytes as f32
                            / clipboard_history::MAX_CEILING_BYTES as f32)
                            .clamp(0.0, bar_pct / 100.0);
                        let live_w = (track_w * used_frac).max(6.0).min(fill_w);
                        let live_r = live_inner_bar_rect(track_r, fill_r, live_w, rtl);
                        self.brush.SetColor(&rgba(255, 255, 255, 0.38));
                        self.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: live_r,
                                radiusX: 3.0,
                                radiusY: 3.0,
                            },
                            &self.brush,
                        );
                    }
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
                            FluentValue::from(clipboard_history::format_bytes(live_bytes)),
                        ),
                        ("count", FluentValue::from(live_count)),
                        ("limit", FluentValue::from(cfg.max_items())),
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
                                    sys_mem.process_working_set_bytes,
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

                // 3. Retention Duration Pills
                self.draw_text(
                    &i18n::t("clipboard-ttl-label"),
                    &self.section_fmt,
                    rect(PAD + 2.0, 180.0, PAD + INNER_W - 2.0, 198.0),
                    if cfg.enabled { pal.text } else { pal.muted },
                    false,
                );
                for idx in 0..TTL_OPTIONS_SECS.len() {
                    let r = ttl_pill_rect(idx, rtl);
                    let selected = usize::from(cfg.ttl_index) == idx;
                    let hot = st.hover == Some(Hit::Ttl(idx));
                    let pressed = st.pressed == Some(Hit::Ttl(idx));
                    let label = clipboard_history::format_ttl_label(idx);
                    self.draw_choice_pill(
                        r,
                        &label,
                        selected,
                        hot,
                        pressed,
                        st.focus == Some(Hit::Ttl(idx)),
                        cfg.enabled,
                        &pal,
                    );
                }

                // 4. Maximum Items Pills
                self.draw_text(
                    &i18n::t("clipboard-limit-label"),
                    &self.section_fmt,
                    rect(PAD + 2.0, 242.0, PAD + INNER_W - 2.0, 260.0),
                    if cfg.enabled { pal.text } else { pal.muted },
                    false,
                );
                for (idx, &count) in LIMIT_OPTIONS.iter().enumerate() {
                    let r = limit_pill_rect(idx, rtl);
                    let selected = usize::from(cfg.limit_index) == idx;
                    let hot = st.hover == Some(Hit::Limit(idx));
                    let pressed = st.pressed == Some(Hit::Limit(idx));
                    let label = count.to_string();
                    self.draw_choice_pill(
                        r,
                        &label,
                        selected,
                        hot,
                        pressed,
                        st.focus == Some(Hit::Limit(idx)),
                        cfg.enabled,
                        &pal,
                    );
                }

                // 5. Content Types Card
                let types_r = types_card_rect();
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
                    rect(PAD + 14.0, 312.0, PAD + INNER_W - 14.0, 330.0),
                    if cfg.enabled { pal.text } else { pal.muted },
                    false,
                );
                for (idx, &(flag, key)) in TYPE_FLAGS.iter().enumerate() {
                    let r = type_row_rect(idx, rtl);
                    let checked = (cfg.type_mask & flag) != 0;
                    let hot = st.hover == Some(Hit::ContentType(idx));
                    let focused = st.focus == Some(Hit::ContentType(idx));
                    self.draw_check_row(
                        r,
                        &i18n::t(key),
                        checked,
                        hot,
                        focused,
                        cfg.enabled,
                        rtl,
                        &pal,
                    );
                }

                // 6. Security & Privacy Card
                let sec_r = security_card_rect();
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
                    rect(PAD + 14.0, 432.0, PAD + INNER_W - 14.0, 450.0),
                    pal.text,
                    false,
                );
                self.draw_check_row(
                    security_row_rect(0),
                    &i18n::t("clipboard-skip-sensitive"),
                    cfg.skip_sensitive,
                    st.hover == Some(Hit::SkipSensitive),
                    st.focus == Some(Hit::SkipSensitive),
                    true,
                    rtl,
                    &pal,
                );
                self.draw_check_row(
                    security_row_rect(1),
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
                    rect(PAD + 14.0, 508.0, PAD + INNER_W - 14.0, 526.0),
                    pal.muted,
                    false,
                );

                // 7. Footer Buttons
                self.draw_footer_btn(
                    clear_btn_rect(rtl),
                    &i18n::t("clipboard-clear-now"),
                    false,
                    live_count > 0,
                    st.hover == Some(Hit::ClearNow),
                    st.pressed == Some(Hit::ClearNow),
                    st.focus == Some(Hit::ClearNow),
                    &pal,
                );
                self.draw_footer_btn(
                    reset_btn_rect(rtl),
                    &i18n::t("clipboard-reset"),
                    false,
                    !cfg.is_default_settings(),
                    st.hover == Some(Hit::Reset),
                    st.pressed == Some(Hit::Reset),
                    st.focus == Some(Hit::Reset),
                    &pal,
                );
                self.draw_footer_btn(
                    done_btn_rect(rtl),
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
        let fill = if selected {
            if active_group || pal.hc {
                pal.accent
            } else {
                rgba(40, 42, 54, 1.0)
            }
        } else if pressed {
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
        } else if pal.hc && hot {
            pal.accent_text
        } else if active_group {
            pal.btn_text
        } else {
            pal.muted
        };
        let border = if selected {
            if pal.hc { pal.border } else { fill }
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
        let fill = if !enabled {
            pal.ctrl_disabled
        } else if primary {
            pal.accent
        } else if pressed {
            pal.ctrl_pressed
        } else if hot {
            pal.ctrl_hover
        } else {
            pal.ctrl_bg
        };
        let ink = if !enabled {
            pal.disabled
        } else if primary || (pal.hc && hot) {
            pal.accent_text
        } else {
            pal.btn_text
        };
        let border = if !enabled {
            pal.border_muted
        } else if primary {
            if pal.hc { pal.border } else { pal.accent }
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
                let (can_clear, can_reset) = footer_button_states();
                STATE.with(|s| {
                    sanitize_interactive_state(&mut s.borrow_mut(), can_clear, can_reset);
                });
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let (can_clear, can_reset) = footer_button_states();
                let mut need_track = false;
                let mut dirty = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    if !st.tracking_mouse {
                        st.tracking_mouse = true;
                        need_track = true;
                    }
                    let next = hit_test(px / st.scale, py / st.scale, rtl, can_clear, can_reset);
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
            WM_LBUTTONDOWN => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let (can_clear, can_reset) = footer_button_states();
                let hit = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let h = hit_test(px / st.scale, py / st.scale, rtl, can_clear, can_reset);
                    st.pressed = h;
                    st.hover = h;
                    if h.is_some() {
                        st.focus = h;
                    }
                    h
                });
                if hit.is_some() {
                    SetCapture(hwnd);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let (can_clear, can_reset) = footer_button_states();
                // Must read and take `st.pressed` BEFORE `release_capture_if_owned(hwnd)` because
                // Win32 `ReleaseCapture()` synchronously dispatches `WM_CAPTURECHANGED`, which
                // clears `st.pressed`.
                let (had_pressed, invoked) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let h = hit_test(px / st.scale, py / st.scale, rtl, can_clear, can_reset);
                    let prev = st.pressed.take();
                    st.hover = h;
                    let clicked = if prev.is_some() && prev == h { h } else { None };
                    (prev.is_some(), clicked)
                });
                if had_pressed {
                    release_capture_if_owned(hwnd);
                }
                if let Some(hit) = invoked {
                    activate_hit(hwnd, hit);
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
            WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                match vk {
                    VK_ESCAPE => {
                        let _ = DestroyWindow(hwnd);
                        return LRESULT(0);
                    }
                    VK_TAB | VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT => {
                        let shift = GetKeyState(i32::from(VK_SHIFT.0)) < 0;
                        let rtl = i18n::is_rtl();
                        let backward = match vk {
                            VK_UP => true,
                            VK_DOWN => false,
                            VK_LEFT => !rtl,
                            VK_RIGHT => rtl,
                            _ => shift,
                        };
                        let (can_clear, can_reset) = footer_button_states();
                        let order = focus_order(can_clear, can_reset);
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
                        let (can_clear, can_reset) = footer_button_states();
                        let target = STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            sanitize_interactive_state(&mut st, can_clear, can_reset);
                            st.focus
                        });
                        if let Some(hit) = target {
                            activate_hit(hwnd, hit);
                        } else if vk == VK_RETURN {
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
                if let Some((_, scale)) = handle_dialog_dpi_changed(
                    hwnd,
                    wp,
                    lp,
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
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CLOSE => {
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
        let h = LOGICAL_H as f32;
        for rtl in [false, true] {
            for idx in 0..TTL_OPTIONS_SECS.len() {
                let r = ttl_pill_rect(idx, rtl);
                assert!(r.left >= PAD - 0.5 && r.right <= w - PAD + 0.5);
                assert!(r.right > r.left && r.bottom < h);
            }
            for idx in 0..LIMIT_OPTIONS.len() {
                let r = limit_pill_rect(idx, rtl);
                assert!(r.left >= PAD - 0.5 && r.right <= w - PAD + 0.5);
                assert!(r.right > r.left);
            }
            for idx in 0..TYPE_FLAGS.len() {
                let r = type_row_rect(idx, rtl);
                assert!(r.left > PAD && r.right < w - PAD);
                assert!(r.bottom <= types_card_rect().bottom);
            }
            let done = done_btn_rect(rtl);
            let clear = clear_btn_rect(rtl);
            let reset = reset_btn_rect(rtl);
            assert!(done.bottom <= h - 10.0);
            if rtl {
                assert!(done.right < reset.left && reset.right < clear.left);
            } else {
                assert!(clear.right < reset.left && reset.right < done.left);
            }
        }
    }

    #[test]
    fn budget_bar_color_transitions_green_to_amber_to_red() {
        let pal = DialogPalette::current(false);
        let low = budget_bar_color(20.0, &pal);
        let mid = budget_bar_color(75.0, &pal);
        let high = budget_bar_color(100.0, &pal);
        // Green dominates at 20%, Red+Green (Amber) at 75%, Red dominates at 100%.
        assert!(low.g > low.r);
        assert!(mid.r > 0.9 && mid.g > 0.5);
        assert!(high.r > 0.9 && high.g < 0.35);
    }

    #[test]
    fn disabled_footer_buttons_are_excluded_from_hit_test_and_focus_order() {
        for rtl in [false, true] {
            let clear_r = clear_btn_rect(rtl);
            let reset_r = reset_btn_rect(rtl);
            let done_r = done_btn_rect(rtl);
            let cx = (clear_r.left + clear_r.right) * 0.5;
            let cy = (clear_r.top + clear_r.bottom) * 0.5;
            let rx = (reset_r.left + reset_r.right) * 0.5;
            let ry = (reset_r.top + reset_r.bottom) * 0.5;
            let dx = (done_r.left + done_r.right) * 0.5;
            let dy = (done_r.top + done_r.bottom) * 0.5;

            assert_eq!(hit_test(cx, cy, rtl, false, false), None);
            assert_eq!(hit_test(rx, ry, rtl, false, false), None);
            assert_eq!(hit_test(dx, dy, rtl, false, false), Some(Hit::Done));

            assert_eq!(hit_test(cx, cy, rtl, true, false), Some(Hit::ClearNow));
            assert_eq!(hit_test(rx, ry, rtl, false, true), Some(Hit::Reset));
        }

        let disabled_order = focus_order(false, false);
        assert!(!disabled_order.contains(&Hit::ClearNow));
        assert!(!disabled_order.contains(&Hit::Reset));
        assert!(disabled_order.contains(&Hit::Done));

        let enabled_order = focus_order(true, true);
        assert!(enabled_order.contains(&Hit::ClearNow));
        assert!(enabled_order.contains(&Hit::Reset));
    }

    #[test]
    fn live_inner_bar_rect_stays_inset_symmetrically_in_ltr_and_rtl() {
        let track_r = rect(30.0, 111.0, 494.0, 121.0);
        for fill_w in [10.0_f32, 100.0, 464.0] {
            let fill_ltr = rect(
                track_r.left,
                track_r.top,
                track_r.left + fill_w,
                track_r.bottom,
            );
            let fill_rtl = rect(
                track_r.right - fill_w,
                track_r.top,
                track_r.right,
                track_r.bottom,
            );
            for live_w in [6.0_f32, fill_w * 0.5, fill_w] {
                let inner_ltr = live_inner_bar_rect(track_r, fill_ltr, live_w, false);
                let inner_rtl = live_inner_bar_rect(track_r, fill_rtl, live_w, true);
                assert!(inner_ltr.left >= fill_ltr.left + 2.0 - 0.01);
                assert!(inner_ltr.right <= fill_ltr.right - 2.0 + 0.01);
                assert!(inner_ltr.right > inner_ltr.left);

                assert!(inner_rtl.left >= fill_rtl.left + 2.0 - 0.01);
                assert!(inner_rtl.right <= fill_rtl.right - 2.0 + 0.01);
                assert!(inner_rtl.right > inner_rtl.left);
            }
        }
    }

    #[test]
    fn mouse_up_invokes_hit_even_when_release_capture_triggers_wm_capturechanged() {
        // Simulate WM_LBUTTONDOWN -> WM_LBUTTONUP order where ReleaseCapture() synchronously
        // dispatches WM_CAPTURECHANGED (which clears st.pressed).
        let mut st = State {
            scale: 1.0,
            ..State::default()
        };
        let r = done_btn_rect(false);
        let cx = (r.left + r.right) * 0.5;
        let cy = (r.top + r.bottom) * 0.5;

        let down_hit = hit_test(cx, cy, false, false, false);
        assert_eq!(down_hit, Some(Hit::Done));
        st.pressed = down_hit;

        // Take `st.pressed` BEFORE simulating synchronous WM_CAPTURECHANGED from ReleaseCapture().
        let up_hit = hit_test(cx, cy, false, false, false);
        let prev = st.pressed.take();
        let invoked = if prev.is_some() && prev == up_hit {
            up_hit
        } else {
            None
        };
        // Synchronous WM_CAPTURECHANGED runs after taking `prev`:
        let _ = st.pressed.take();

        assert_eq!(invoked, Some(Hit::Done));
        assert_eq!(st.pressed, None);
    }
}
