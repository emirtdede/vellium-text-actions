//! AMOLED black Translation Service, Source Language & Multi-Language Target Picker dialog.
//! Uses clean Settings-style dropdown selectors (Translation service with built-ins + custom HTTPS
//! templates, Source language with Auto-detect + 73 languages, Target filter dropdown) and minimal
//! borderless controls to eliminate button density while keeping full keyboard, RTL, DPI, and High
//! Contrast support.
use super::{
    i18n::{self, Continent, SUPPORTED_LOCALES},
    menu::{self, ActiveTranslator, TRANSLATE_AUTO_TAG, TranslateService},
    text::{self, CustomTranslator, TRANSLATE_PROVIDERS},
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_W, DialogPalette, DibBuffer,
        TextInput, TextInputDrawCtx, animations_enabled, apply_amoled_chrome, blit_dialog_buffer,
        client_mouse_xy, compute_clamped_dialog_scale, create_bgra_dc_target,
        create_round_stroke_style, dialog_ex_style, draw_dialog_scrollbar, draw_dialog_text_input,
        format_dialog_title, handle_dialog_dpi_changed, high_contrast_enabled,
        hit_test_text_input_caret, isolate_ltr_tokens, release_capture_if_owned, rgba_u8 as rgba,
    },
};
use fluent_bundle::FluentValue;
use std::cell::{Cell, RefCell};
use std::time::Instant;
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
                VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_MENU,
                VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 584;
const LOGICAL_H: i32 = 592;
const LIST_LEFT: f32 = 16.0;
const LIST_RIGHT: f32 = 568.0;
const LIST_BOTTOM: f32 = 530.0;
const ROW_H: f32 = 34.0;
const POPUP_ROW_H: f32 = 32.0;
const SOURCE_POPUP_H: f32 = 9.0 * POPUP_ROW_H + 12.0;
const SCROLLBAR_W: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FilterMode {
    All,
    SelectedOnly,
    Continent(Continent),
}

const FILTER_OPTIONS: [FilterMode; 7] = [
    FilterMode::All,
    FilterMode::SelectedOnly,
    FilterMode::Continent(Continent::Europe),
    FilterMode::Continent(Continent::Americas),
    FilterMode::Continent(Continent::Asia),
    FilterMode::Continent(Continent::Africa),
    FilterMode::Continent(Continent::Oceania),
];

fn filter_label(mode: FilterMode, selected_count: usize) -> String {
    match mode {
        FilterMode::All => i18n::t("continent-all"),
        FilterMode::SelectedOnly => format!(
            "{} \u{200E}({selected_count})\u{200E}",
            i18n::t("translate-picker-selected-tab")
        ),
        FilterMode::Continent(c) => i18n::continent_label(c),
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowKind {
    Auto,
    Locale(usize),
}

impl RowKind {
    fn tag(self) -> &'static str {
        match self {
            Self::Auto => TRANSLATE_AUTO_TAG,
            Self::Locale(idx) => SUPPORTED_LOCALES[idx].tag,
        }
    }

    fn resolved_bcp47(self) -> &'static str {
        match self {
            Self::Auto => i18n::active().tag,
            Self::Locale(idx) => SUPPORTED_LOCALES[idx].tag,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum OpenDropdown {
    Service,
    Source,
    Filter,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit {
    ServiceDrop,
    SourceDrop,
    FilterDrop,
    Reset,
    CustomName,
    CustomUrl,
    CustomAdd,
    CustomCancel,
    RowToggle(usize),
    RowUp(usize),
    RowDown(usize),
    Thumb,
    Track,
    FooterHint,
    Done,
    // Floating dropdown popover targets
    DropServiceBuiltin(usize),
    DropServiceCustom(usize),
    DropServiceDelete(usize),
    DropServiceAddCustom,
    DropSourceItem(usize),
    DropSourceThumb,
    DropSourceTrack,
    DropFilterItem(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FocusTarget {
    ServiceDrop,
    SourceDrop,
    CustomName,
    CustomUrl,
    CustomAdd,
    CustomCancel,
    FilterDrop,
    Reset,
    List(usize),
    Done,
}

struct State {
    owner: HWND,
    scale: f32,
    filter: FilterMode,
    scroll: f32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    focus: Option<FocusTarget>,
    last_row: usize,
    dragging: bool,
    drag_offset_y: f32,
    tracking_mouse: bool,
    on_change_msg: u32,
    active: ActiveTranslator,
    customs: Vec<CustomTranslator>,
    source: &'static str,
    targets: Vec<&'static str>,
    rows: Vec<RowKind>,
    effective_count: usize,
    unsupported_selected: usize,
    is_default: bool,
    open_dropdown: Option<OpenDropdown>,
    drop_visual: Option<OpenDropdown>,
    drop_anim: f32,
    drop_anim_from: f32,
    drop_anim_at: Option<Instant>,
    drop_timer_active: bool,
    drop_hover_idx: Option<usize>,
    source_scroll: f32,
    source_dragging: bool,
    source_drag_offset_y: f32,
    show_add_custom: bool,
    custom_anim: f32,
    custom_anim_from: f32,
    custom_anim_at: Option<Instant>,
    name_input: TextInput,
    url_input: TextInput,
    pending_surrogate: Option<u16>,
    error_key: Option<&'static str>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            owner: HWND::default(),
            scale: 1.0,
            filter: FilterMode::All,
            scroll: 0.0,
            hover: None,
            pressed: None,
            focus: None,
            last_row: 0,
            dragging: false,
            drag_offset_y: 0.0,
            tracking_mouse: false,
            on_change_msg: 0,
            active: ActiveTranslator::Builtin(text::TranslateProvider::Google),
            customs: Vec::new(),
            source: TRANSLATE_AUTO_TAG,
            targets: Vec::new(),
            rows: Vec::new(),
            effective_count: 0,
            unsupported_selected: 0,
            is_default: true,
            open_dropdown: None,
            drop_visual: None,
            drop_anim: 0.0,
            drop_anim_from: 0.0,
            drop_anim_at: None,
            drop_timer_active: false,
            drop_hover_idx: None,
            source_scroll: 0.0,
            source_dragging: false,
            source_drag_offset_y: 0.0,
            show_add_custom: false,
            custom_anim: 0.0,
            custom_anim_from: 0.0,
            custom_anim_at: None,
            name_input: TextInput::default(),
            url_input: TextInput::default(),
            pending_surrogate: None,
            error_key: None,
        }
    }
}

impl State {
    fn refresh_cache(&mut self) {
        self.active = menu::active_translator();
        self.customs = menu::custom_translators();
        self.source = menu::translate_source();
        self.targets = menu::translate_targets();
        self.rows = build_rows_from(self.filter, &self.targets);
        self.effective_count = menu::effective_translate_count();
        self.unsupported_selected = menu::unsupported_selected_translate_count();
        self.is_default = menu::is_default_translate_config();
        let lt = list_top(self.show_add_custom);
        self.scroll = self.scroll.clamp(0.0, max_scroll(self.rows.len(), lt));
        self.source_scroll = self.source_scroll.clamp(0.0, source_max_scroll());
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
        let class = w!("VelliumTextActionsTranslate");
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
        let ex_style = dialog_ex_style();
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
        let title = menu::wide(&format_dialog_title(&i18n::t("translate-picker-title")));
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            *st = State {
                owner,
                scale,
                on_change_msg: notify_msg,
                ..State::default()
            };
            st.refresh_cache();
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
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub(super) fn close() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Closes only our owned dialog HWND on the UI thread.
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

pub(super) fn invalidate() {
    STATE.with(|s| s.borrow_mut().refresh_cache());
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Requests repaint of our owned translation picker HWND on the UI thread.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn build_rows_from(filter: FilterMode, targets: &[&'static str]) -> Vec<RowKind> {
    match filter {
        FilterMode::All => {
            let mut rows = Vec::with_capacity(SUPPORTED_LOCALES.len() + 1);
            rows.push(RowKind::Auto);
            for i in 0..SUPPORTED_LOCALES.len() {
                rows.push(RowKind::Locale(i));
            }
            rows
        }
        FilterMode::SelectedOnly => targets
            .iter()
            .filter_map(|&tag| {
                if tag == TRANSLATE_AUTO_TAG {
                    Some(RowKind::Auto)
                } else {
                    SUPPORTED_LOCALES
                        .iter()
                        .position(|loc| loc.tag == tag)
                        .map(RowKind::Locale)
                }
            })
            .collect(),
        FilterMode::Continent(c) => SUPPORTED_LOCALES
            .iter()
            .enumerate()
            .filter(|(_, loc)| loc.continent == c)
            .map(|(idx, _)| RowKind::Locale(idx))
            .collect(),
    }
}

#[cfg(test)]
fn build_rows(filter: FilterMode) -> Vec<RowKind> {
    let targets = menu::translate_targets();
    build_rows_from(filter, &targets)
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

fn mirror_rect(r: D2D_RECT_F, rtl: bool) -> D2D_RECT_F {
    if rtl {
        let w = LOGICAL_W as f32;
        rect(w - r.right, r.top, w - r.left, r.bottom)
    } else {
        r
    }
}

fn service_label_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(18.0, 14.0, 286.0, 30.0), rtl)
}

fn service_drop_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(16.0, 32.0, 286.0, 62.0), rtl)
}

fn source_label_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(300.0, 14.0, 566.0, 30.0), rtl)
}

fn source_drop_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(298.0, 32.0, 568.0, 62.0), rtl)
}

fn custom_card_rect() -> D2D_RECT_F {
    rect(LIST_LEFT, 74.0, LIST_RIGHT, 206.0)
}

fn custom_heading_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(28.0, 82.0, 480.0, 100.0), rtl)
}

fn custom_count_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(486.0, 82.0, 556.0, 100.0), rtl)
}

fn custom_name_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(28.0, 106.0, 224.0, 134.0), rtl)
}

fn custom_url_hint_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(234.0, 106.0, 556.0, 134.0), rtl)
}

fn custom_url_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(28.0, 142.0, 384.0, 170.0), rtl)
}

fn custom_cancel_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(392.0, 142.0, 476.0, 170.0), rtl)
}

fn custom_add_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(482.0, 142.0, 556.0, 170.0), rtl)
}

fn custom_status_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(28.0, 176.0, 556.0, 198.0), rtl)
}

fn targets_bar_y_at(custom_p: f32) -> f32 {
    76.0 + (212.0 - 76.0) * custom_p.clamp(0.0, 1.0)
}

fn targets_bar_y(show_add_custom: bool) -> f32 {
    targets_bar_y_at(if show_add_custom { 1.0 } else { 0.0 })
}

fn list_top(show_add_custom: bool) -> f32 {
    targets_bar_y(show_add_custom) + 34.0
}

fn targets_label_rect_at(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(18.0, y, 272.0, y + 28.0), rtl)
}

fn filter_drop_rect_at(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(280.0, y, 444.0, y + 28.0), rtl)
}

fn reset_rect_at(y: f32, rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(452.0, y, 568.0, y + 28.0), rtl)
}

fn filter_drop_rect(show_add_custom: bool, rtl: bool) -> D2D_RECT_F {
    filter_drop_rect_at(targets_bar_y(show_add_custom), rtl)
}

fn reset_rect(show_add_custom: bool, rtl: bool) -> D2D_RECT_F {
    reset_rect_at(targets_bar_y(show_add_custom), rtl)
}

fn hint_rect(rtl: bool) -> D2D_RECT_F {
    let right = LIST_RIGHT - DIALOG_PRIMARY_BTN_W - 10.0;
    mirror_rect(rect(18.0, 544.0, right, 544.0 + DIALOG_PRIMARY_BTN_H), rtl)
}

fn done_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            LIST_RIGHT - DIALOG_PRIMARY_BTN_W,
            544.0,
            LIST_RIGHT,
            544.0 + DIALOG_PRIMARY_BTN_H,
        ),
        rtl,
    )
}

fn service_popup_rect(custom_count: usize, rtl: bool) -> D2D_RECT_F {
    let trigger = service_drop_rect(rtl);
    let item_rows = TRANSLATE_PROVIDERS.len() + custom_count + 1;
    let h = item_rows as f32 * POPUP_ROW_H + 17.0; // 6px top + 6px bottom + 5px divider pad
    rect(
        trigger.left,
        trigger.bottom + 4.0,
        trigger.right,
        trigger.bottom + 4.0 + h,
    )
}

fn source_popup_rect(rtl: bool) -> D2D_RECT_F {
    let trigger = source_drop_rect(rtl);
    rect(
        trigger.left,
        trigger.bottom + 4.0,
        trigger.right,
        trigger.bottom + 4.0 + SOURCE_POPUP_H,
    )
}

fn filter_popup_rect(show_add_custom: bool, rtl: bool) -> D2D_RECT_F {
    let trigger = filter_drop_rect(show_add_custom, rtl);
    let h = FILTER_OPTIONS.len() as f32 * POPUP_ROW_H + 12.0;
    let top = trigger.bottom + 4.0;
    let max_bottom = (LOGICAL_H as f32) - 12.0;
    if top + h <= max_bottom {
        rect(trigger.left, top, trigger.right, top + h)
    } else {
        rect(
            trigger.left,
            (trigger.top - 4.0 - h).max(8.0),
            trigger.right,
            trigger.top - 4.0,
        )
    }
}

fn source_row_count() -> usize {
    SUPPORTED_LOCALES.len() + 1
}

fn source_max_scroll() -> f32 {
    let content = source_row_count() as f32 * POPUP_ROW_H + 12.0;
    (content - SOURCE_POPUP_H).max(0.0)
}

fn source_thumb_metrics(scroll: f32, popup: D2D_RECT_F) -> (f32, f32, f32, f32) {
    let track_top = popup.top + 6.0;
    let track_bottom = popup.bottom - 6.0;
    let track_h = (track_bottom - track_top).max(1.0);
    let content_h = source_row_count() as f32 * POPUP_ROW_H + 12.0;
    let view_h = popup.bottom - popup.top;
    let thumb_h = ((view_h / content_h.max(1.0)) * track_h).clamp(26.0, track_h);
    let max_s = source_max_scroll();
    let ratio = if max_s > 0.0 {
        (scroll / max_s).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_top = track_top + ratio * (track_h - thumb_h);
    (track_top, track_bottom, thumb_top, thumb_h)
}

fn ensure_source_visible(scroll: f32, idx: usize) -> f32 {
    let max_s = source_max_scroll();
    let row_top = idx as f32 * POPUP_ROW_H;
    let row_bottom = row_top + POPUP_ROW_H;
    let inner_h = SOURCE_POPUP_H - 12.0;
    if row_top < scroll {
        row_top.clamp(0.0, max_s)
    } else if row_bottom > scroll + inner_h {
        (row_bottom - inner_h).clamp(0.0, max_s)
    } else {
        scroll.clamp(0.0, max_s)
    }
}

fn max_scroll(count: usize, lt: f32) -> f32 {
    let content_h = count as f32 * ROW_H + 12.0;
    let viewport_h = (LIST_BOTTOM - lt).max(1.0);
    (content_h - viewport_h).max(0.0)
}

fn ensure_row_visible(scroll: f32, pos: usize, count: usize, lt: f32) -> f32 {
    let max_s = max_scroll(count, lt);
    let row_top = pos as f32 * ROW_H;
    let row_bottom = row_top + ROW_H;
    let view_h = (LIST_BOTTOM - lt - 12.0).max(1.0);
    if row_top < scroll {
        row_top.clamp(0.0, max_s)
    } else if row_bottom > scroll + view_h {
        (row_bottom - view_h).clamp(0.0, max_s)
    } else {
        scroll.clamp(0.0, max_s)
    }
}

fn thumb_metrics(scroll: f32, count: usize, lt: f32) -> (f32, f32, f32, f32) {
    let track_top = lt + 6.0;
    let track_bottom = LIST_BOTTOM - 6.0;
    let track_h = (track_bottom - track_top).max(1.0);
    let content_h = count as f32 * ROW_H + 12.0;
    let viewport_h = (LIST_BOTTOM - lt).max(1.0);
    let thumb_h = ((viewport_h / content_h.max(1.0)) * track_h).clamp(28.0, track_h);
    let max_s = max_scroll(count, lt);
    let ratio = if max_s > 0.0 {
        (scroll / max_s).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_top = track_top + ratio * (track_h - thumb_h);
    (track_top, track_bottom, thumb_top, thumb_h)
}

fn row_rects(pos: usize, scroll: f32, lt: f32, rtl: bool) -> (D2D_RECT_F, D2D_RECT_F, D2D_RECT_F) {
    let top = lt + 6.0 + pos as f32 * ROW_H - scroll;
    let bottom = top + ROW_H;
    let btn_size = 24.0;
    let btn_top = top + (ROW_H - btn_size) * 0.5;
    if rtl {
        let row = rect(LIST_LEFT + SCROLLBAR_W + 4.0, top, LIST_RIGHT - 6.0, bottom);
        let down = rect(
            row.left + 4.0,
            btn_top,
            row.left + 4.0 + btn_size,
            btn_top + btn_size,
        );
        let up = rect(
            down.right + 4.0,
            btn_top,
            down.right + 4.0 + btn_size,
            btn_top + btn_size,
        );
        (row, up, down)
    } else {
        let row = rect(LIST_LEFT + 6.0, top, LIST_RIGHT - SCROLLBAR_W - 4.0, bottom);
        let down = rect(
            row.right - btn_size - 4.0,
            btn_top,
            row.right - 4.0,
            btn_top + btn_size,
        );
        let up = rect(
            down.left - btn_size - 4.0,
            btn_top,
            down.left - 4.0,
            btn_top + btn_size,
        );
        (row, up, down)
    }
}

fn service_popup_row_rects(
    popup: D2D_RECT_F,
    custom_count: usize,
    rtl: bool,
) -> (Vec<D2D_RECT_F>, Vec<(D2D_RECT_F, D2D_RECT_F)>, D2D_RECT_F) {
    let mut y = popup.top + 6.0;
    let mut builtins = Vec::with_capacity(TRANSLATE_PROVIDERS.len());
    for _ in 0..TRANSLATE_PROVIDERS.len() {
        builtins.push(rect(
            popup.left + 5.0,
            y,
            popup.right - 5.0,
            y + POPUP_ROW_H,
        ));
        y += POPUP_ROW_H;
    }
    let mut customs = Vec::with_capacity(custom_count);
    for _ in 0..custom_count {
        let row = rect(popup.left + 5.0, y, popup.right - 5.0, y + POPUP_ROW_H);
        let del_size = 22.0;
        let del_top = y + (POPUP_ROW_H - del_size) * 0.5;
        let del = if rtl {
            rect(
                row.left + 4.0,
                del_top,
                row.left + 4.0 + del_size,
                del_top + del_size,
            )
        } else {
            rect(
                row.right - del_size - 4.0,
                del_top,
                row.right - 4.0,
                del_top + del_size,
            )
        };
        customs.push((row, del));
        y += POPUP_ROW_H;
    }
    y += 5.0; // divider spacing
    let add = rect(popup.left + 5.0, y, popup.right - 5.0, y + POPUP_ROW_H);
    (builtins, customs, add)
}

fn hit_test_state(lx: f32, ly: f32, st: &State, rtl: bool) -> Option<Hit> {
    if let Some(open) = st.open_dropdown {
        match open {
            OpenDropdown::Service => {
                let popup = service_popup_rect(st.customs.len(), rtl);
                if contains(popup, lx, ly) {
                    let (builtins, customs, add) =
                        service_popup_row_rects(popup, st.customs.len(), rtl);
                    for (i, r) in builtins.into_iter().enumerate() {
                        if contains(r, lx, ly) {
                            return Some(Hit::DropServiceBuiltin(i));
                        }
                    }
                    for (i, (r, del)) in customs.into_iter().enumerate() {
                        if contains(del, lx, ly) {
                            return Some(Hit::DropServiceDelete(i));
                        }
                        if contains(r, lx, ly) {
                            return Some(Hit::DropServiceCustom(i));
                        }
                    }
                    if contains(add, lx, ly) {
                        return Some(Hit::DropServiceAddCustom);
                    }
                }
                if contains(service_drop_rect(rtl), lx, ly) {
                    return Some(Hit::ServiceDrop);
                }
                return None;
            }
            OpenDropdown::Source => {
                let popup = source_popup_rect(rtl);
                if contains(popup, lx, ly) {
                    let (track_top, track_bottom, thumb_top, thumb_h) =
                        source_thumb_metrics(st.source_scroll, popup);
                    let sb_rect = if rtl {
                        rect(
                            popup.left,
                            track_top,
                            popup.left + SCROLLBAR_W,
                            track_bottom,
                        )
                    } else {
                        rect(
                            popup.right - SCROLLBAR_W,
                            track_top,
                            popup.right,
                            track_bottom,
                        )
                    };
                    if contains(sb_rect, lx, ly) {
                        if ly >= thumb_top && ly <= thumb_top + thumb_h {
                            return Some(Hit::DropSourceThumb);
                        }
                        return Some(Hit::DropSourceTrack);
                    }
                    if ly >= popup.top + 6.0 && ly <= popup.bottom - 6.0 {
                        let rel_y = ly - (popup.top + 6.0) + st.source_scroll;
                        let idx = (rel_y / POPUP_ROW_H) as usize;
                        if idx < source_row_count() {
                            return Some(Hit::DropSourceItem(idx));
                        }
                    }
                }
                if contains(source_drop_rect(rtl), lx, ly) {
                    return Some(Hit::SourceDrop);
                }
                return None;
            }
            OpenDropdown::Filter => {
                let popup = filter_popup_rect(st.show_add_custom, rtl);
                if contains(popup, lx, ly) {
                    let rel_y = ly - (popup.top + 6.0);
                    if rel_y >= 0.0 {
                        let idx = (rel_y / POPUP_ROW_H) as usize;
                        if idx < FILTER_OPTIONS.len() {
                            return Some(Hit::DropFilterItem(idx));
                        }
                    }
                }
                if contains(filter_drop_rect(st.show_add_custom, rtl), lx, ly) {
                    return Some(Hit::FilterDrop);
                }
                return None;
            }
        }
    }

    if contains(service_drop_rect(rtl), lx, ly) {
        return Some(Hit::ServiceDrop);
    }
    if contains(source_drop_rect(rtl), lx, ly) {
        return Some(Hit::SourceDrop);
    }
    if st.show_add_custom {
        if contains(custom_name_rect(rtl), lx, ly) {
            return Some(Hit::CustomName);
        }
        if contains(custom_url_rect(rtl), lx, ly) {
            return Some(Hit::CustomUrl);
        }
        if contains(custom_cancel_rect(rtl), lx, ly) {
            return Some(Hit::CustomCancel);
        }
        if contains(custom_add_rect(rtl), lx, ly) {
            return Some(Hit::CustomAdd);
        }
    }
    if contains(filter_drop_rect(st.show_add_custom, rtl), lx, ly) {
        return Some(Hit::FilterDrop);
    }
    if contains(reset_rect(st.show_add_custom, rtl), lx, ly) {
        return Some(Hit::Reset);
    }
    if contains(done_rect(rtl), lx, ly) {
        return Some(Hit::Done);
    }
    if st.active.uses_target()
        && st.unsupported_selected > 0
        && st.filter != FilterMode::SelectedOnly
        && contains(hint_rect(rtl), lx, ly)
    {
        return Some(Hit::FooterHint);
    }
    let lt = list_top(st.show_add_custom);
    if !st.active.uses_target() || !contains(rect(LIST_LEFT, lt, LIST_RIGHT, LIST_BOTTOM), lx, ly) {
        return None;
    }
    if max_scroll(st.rows.len(), lt) > 0.0 {
        let (track_top, track_bottom, thumb_top, thumb_h) =
            thumb_metrics(st.scroll, st.rows.len(), lt);
        let sb_rect = if rtl {
            rect(LIST_LEFT, track_top, LIST_LEFT + SCROLLBAR_W, track_bottom)
        } else {
            rect(
                LIST_RIGHT - SCROLLBAR_W,
                track_top,
                LIST_RIGHT,
                track_bottom,
            )
        };
        if contains(sb_rect, lx, ly) {
            if ly >= thumb_top && ly <= thumb_top + thumb_h {
                return Some(Hit::Thumb);
            }
            return Some(Hit::Track);
        }
    }
    let rel_y = ly - (lt + 6.0) + st.scroll;
    if rel_y < 0.0 {
        return None;
    }
    let pos = (rel_y / ROW_H) as usize;
    if pos >= st.rows.len() {
        return None;
    }
    let (row_rc, up_rc, down_rc) = row_rects(pos, st.scroll, lt, rtl);
    if !contains(row_rc, lx, ly) {
        return None;
    }
    let tag = st.rows[pos].tag();
    let is_selected = st.targets.contains(&tag);
    if is_selected && st.targets.len() > 1 {
        if contains(up_rc, lx, ly) {
            return Some(Hit::RowUp(pos));
        }
        if contains(down_rc, lx, ly) {
            return Some(Hit::RowDown(pos));
        }
    }
    Some(Hit::RowToggle(pos))
}

fn source_item_supported(idx: usize, active: &ActiveTranslator) -> bool {
    if idx == 0 {
        true
    } else {
        SUPPORTED_LOCALES
            .get(idx - 1)
            .is_some_and(|loc| active.supports_source(loc.tag))
    }
}

fn source_item_tag(idx: usize) -> &'static str {
    if idx == 0 {
        TRANSLATE_AUTO_TAG
    } else {
        SUPPORTED_LOCALES
            .get(idx - 1)
            .map_or(TRANSLATE_AUTO_TAG, |loc| loc.tag)
    }
}

fn source_label(tag: &str) -> String {
    if tag == TRANSLATE_AUTO_TAG {
        i18n::t("translate-source-auto")
    } else {
        SUPPORTED_LOCALES
            .iter()
            .find(|loc| loc.tag == tag)
            .map_or_else(
                || i18n::t("translate-source-auto"),
                |l| l.autonym.to_owned(),
            )
    }
}

fn hit_is_enabled(hit: Hit, st: &State) -> bool {
    match hit {
        Hit::ServiceDrop | Hit::Done | Hit::CustomName | Hit::CustomUrl | Hit::CustomCancel => true,
        Hit::SourceDrop => st.active.uses_source(),
        Hit::FilterDrop => st.active.uses_target(),
        Hit::Reset => !st.is_default,
        Hit::CustomAdd => st.customs.len() < text::MAX_CUSTOM_TRANSLATORS,
        Hit::DropServiceBuiltin(i) => i < TRANSLATE_PROVIDERS.len(),
        Hit::DropServiceCustom(i) | Hit::DropServiceDelete(i) => i < st.customs.len(),
        Hit::DropServiceAddCustom => st.customs.len() < text::MAX_CUSTOM_TRANSLATORS,
        Hit::DropSourceItem(i) => source_item_supported(i, &st.active),
        Hit::DropSourceThumb | Hit::DropSourceTrack => source_max_scroll() > 0.0,
        Hit::DropFilterItem(i) => i < FILTER_OPTIONS.len(),
        Hit::RowToggle(pos) => st.rows.get(pos).is_some_and(|row| {
            st.targets.contains(&row.tag()) || st.active.supports(row.resolved_bcp47())
        }),
        Hit::RowUp(pos) => st.rows.get(pos).is_some_and(|row| {
            st.targets
                .iter()
                .position(|&t| t == row.tag())
                .is_some_and(|rank| rank > 0)
        }),
        Hit::RowDown(pos) => st.rows.get(pos).is_some_and(|row| {
            st.targets
                .iter()
                .position(|&t| t == row.tag())
                .is_some_and(|rank| rank + 1 < st.targets.len())
        }),
        Hit::Thumb | Hit::Track => max_scroll(st.rows.len(), list_top(st.show_add_custom)) > 0.0,
        Hit::FooterHint => {
            st.active.uses_target()
                && st.unsupported_selected > 0
                && st.filter != FilterMode::SelectedOnly
        }
    }
}

fn notify_owner() {
    let (owner, msg) = STATE.with(|s| {
        let st = s.borrow();
        (st.owner, st.on_change_msg)
    });
    if !owner.is_invalid() && msg != 0 {
        // SAFETY: Posts our private WM_APP notification to the live Settings owner HWND.
        unsafe {
            let _ = PostMessageW(Some(owner), msg, WPARAM(0), LPARAM(0));
        }
    }
}

fn notify_save_failed_owner() {
    let owner = STATE.with(|s| s.borrow().owner);
    if !owner.is_invalid() {
        menu::notify_save_failed(owner);
    }
}

fn clear_capture_state(st: &mut State) -> bool {
    let was_d = st.dragging || st.source_dragging;
    let was_p = st.pressed.take().is_some();
    st.dragging = false;
    st.source_dragging = false;
    was_d || was_p
}

fn domain_hint(template: &str) -> &str {
    if template
        .as_bytes()
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"https://"))
    {
        template[8..].split(['/', '?', '#']).next().unwrap_or("")
    } else {
        ""
    }
}

fn isolate_translate_tokens(text: &str) -> String {
    isolate_ltr_tokens(text, &["{text}", "{from}", "{to}", "https://"])
}

fn submit_custom_translator(hwnd: HWND) {
    let (name, template, can_add) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.name_input.value.clone(),
            st.url_input.value.clone(),
            st.customs.len() < text::MAX_CUSTOM_TRANSLATORS,
        )
    });
    if !can_add {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.error_key = Some("translate-err-limit");
        });
        // SAFETY: Invalidates only our live dialog HWND.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        return;
    }
    match menu::add_custom_translator(&name, &template) {
        Ok(_) => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.name_input.clear();
                st.url_input.clear();
                st.pending_surrogate = None;
                st.error_key = None;
                set_show_add_custom(&mut st, false);
                st.focus = Some(FocusTarget::ServiceDrop);
                st.refresh_cache();
            });
            notify_owner();
            // SAFETY: Syncs accordion close animation timer on our owned dialog HWND.
            unsafe { sync_dropdown_timer(hwnd) };
        }
        Err(err) => {
            if err == text::CustomTranslateError::SaveFailed {
                notify_save_failed_owner();
            }
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.refresh_cache();
                st.error_key = Some(err.i18n_key());
                st.focus = match err {
                    text::CustomTranslateError::EmptyName
                    | text::CustomTranslateError::NameTooLong => Some(FocusTarget::CustomName),
                    text::CustomTranslateError::LimitReached => Some(FocusTarget::ServiceDrop),
                    text::CustomTranslateError::SaveFailed => st.focus,
                    _ => Some(FocusTarget::CustomUrl),
                };
            });
        }
    }
    // SAFETY: Invalidates only our live dialog HWND.
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

fn active_source_index(tag: &str) -> usize {
    if tag == TRANSLATE_AUTO_TAG {
        0
    } else {
        SUPPORTED_LOCALES
            .iter()
            .position(|l| l.tag == tag)
            .map_or(0, |i| i + 1)
    }
}

fn step_supported_source(
    cur: usize,
    delta: isize,
    count: usize,
    active: &ActiveTranslator,
) -> usize {
    if count == 0 {
        return 0;
    }
    let cur = cur.min(count - 1);
    if delta == 0 {
        return cur;
    }
    let step = delta.signum();
    let mut candidate = cur as isize + step;
    while candidate >= 0 && (candidate as usize) < count {
        let idx = candidate as usize;
        if source_item_supported(idx, active) {
            return idx;
        }
        candidate += step;
    }
    cur
}

fn nearest_supported_source(
    target: usize,
    dir: isize,
    count: usize,
    active: &ActiveTranslator,
) -> usize {
    if count == 0 {
        return 0;
    }
    let target = target.min(count - 1);
    if source_item_supported(target, active) {
        return target;
    }
    let step = if dir < 0 { -1 } else { 1 };
    let mut candidate = target as isize + step;
    while candidate >= 0 && (candidate as usize) < count {
        let idx = candidate as usize;
        if source_item_supported(idx, active) {
            return idx;
        }
        candidate += step;
    }
    candidate = target as isize - step;
    while candidate >= 0 && (candidate as usize) < count {
        let idx = candidate as usize;
        if source_item_supported(idx, active) {
            return idx;
        }
        candidate -= step;
    }
    0
}

const DROP_ANIM_TIMER: usize = 1;
const DROP_OPEN_MS: f32 = 185.0;
const DROP_CLOSE_MS: f32 = 145.0;
const CUSTOM_CARD_OPEN_MS: f32 = 195.0;
const CUSTOM_CARD_CLOSE_MS: f32 = 165.0;

fn custom_anim_value(st: &State, now: Instant) -> f32 {
    let target = if st.show_add_custom { 1.0 } else { 0.0 };
    let Some(started) = st.custom_anim_at else {
        return target;
    };
    let dur = if target > 0.5 {
        CUSTOM_CARD_OPEN_MS
    } else {
        CUSTOM_CARD_CLOSE_MS
    };
    let raw = (now.saturating_duration_since(started).as_secs_f32() * 1000.0 / dur).clamp(0.0, 1.0);
    let eased = if target > 0.5 {
        1.0 - (1.0 - raw).powi(3)
    } else if raw < 0.5 {
        4.0 * raw * raw * raw
    } else {
        1.0 - (-2.0 * raw + 2.0).powi(3) * 0.5
    };
    (st.custom_anim_from + (target - st.custom_anim_from) * eased).clamp(0.0, 1.0)
}

fn set_show_add_custom(st: &mut State, show: bool) {
    if st.show_add_custom == show {
        return;
    }
    let now = Instant::now();
    let cur = custom_anim_value(st, now);
    st.show_add_custom = show;
    if animations_enabled() {
        st.custom_anim_from = cur;
        st.custom_anim = cur;
        st.custom_anim_at = Some(now);
    } else {
        let val = if show { 1.0 } else { 0.0 };
        st.custom_anim_from = val;
        st.custom_anim = val;
        st.custom_anim_at = None;
    }
}

fn dropdown_anim_value(st: &State, now: Instant) -> f32 {
    let target = if st.open_dropdown.is_some() { 1.0 } else { 0.0 };
    let Some(started) = st.drop_anim_at else {
        return target;
    };
    let dur = if target > 0.5 {
        DROP_OPEN_MS
    } else {
        DROP_CLOSE_MS
    };
    let raw = (now.saturating_duration_since(started).as_secs_f32() * 1000.0 / dur).clamp(0.0, 1.0);
    let eased = if target > 0.5 {
        1.0 - (1.0 - raw).powi(3)
    } else {
        raw.powi(3)
    };
    (st.drop_anim_from + (target - st.drop_anim_from) * eased).clamp(0.0, 1.0)
}

fn close_dropdown(st: &mut State) {
    if st.open_dropdown.is_none() {
        return;
    }
    let now = Instant::now();
    let cur = dropdown_anim_value(st, now);
    let prev = st.open_dropdown.take();
    st.drop_hover_idx = None;
    if animations_enabled() && cur > 0.001 && prev.is_some() {
        st.drop_visual = prev;
        st.drop_anim_from = cur;
        st.drop_anim = cur;
        st.drop_anim_at = Some(now);
    } else {
        st.drop_visual = None;
        st.drop_anim_from = 0.0;
        st.drop_anim = 0.0;
        st.drop_anim_at = None;
    }
}

fn open_dropdown(st: &mut State, which: OpenDropdown) {
    if st.open_dropdown == Some(which) {
        close_dropdown(st);
        return;
    }
    let now = Instant::now();
    let switching = st.drop_visual != Some(which);
    let cur = if switching {
        0.0
    } else {
        dropdown_anim_value(st, now)
    };
    st.open_dropdown = Some(which);
    st.drop_visual = Some(which);
    if animations_enabled() {
        st.drop_anim_from = cur;
        st.drop_anim = cur;
        st.drop_anim_at = Some(now);
    } else {
        st.drop_anim_from = 1.0;
        st.drop_anim = 1.0;
        st.drop_anim_at = None;
    }
    match which {
        OpenDropdown::Service => {
            st.drop_hover_idx = match st.active.service_id() {
                TranslateService::Builtin(p) => {
                    TRANSLATE_PROVIDERS.iter().position(|&item| item == p)
                }
                TranslateService::Custom(i) => Some(TRANSLATE_PROVIDERS.len() + i),
            };
        }
        OpenDropdown::Source => {
            let idx = active_source_index(st.source);
            st.drop_hover_idx = Some(idx);
            st.source_scroll = ensure_source_visible(0.0, idx);
        }
        OpenDropdown::Filter => {
            st.drop_hover_idx = FILTER_OPTIONS.iter().position(|&m| m == st.filter);
        }
    }
}

unsafe fn sync_dropdown_timer(hwnd: HWND) {
    let (need, was_active) = STATE.with(|s| {
        let mut st = s.borrow_mut();
        let need = st.drop_anim_at.is_some() || st.custom_anim_at.is_some();
        let was = st.drop_timer_active;
        st.drop_timer_active = need;
        (need, was)
    });
    // SAFETY: Manages the dropdown animation timer solely on our owned dialog HWND.
    unsafe {
        if need && !was_active {
            let _ = SetTimer(Some(hwnd), DROP_ANIM_TIMER, 16, None);
        } else if !need && was_active {
            let _ = KillTimer(Some(hwnd), DROP_ANIM_TIMER);
        }
    }
}

extern "system" fn dialog_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Handles messages strictly for our owned translation picker HWND.
    unsafe {
        match message {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let mut bounds = RECT::default();
                let mut recreated = false;
                if GetClientRect(hwnd, &mut bounds).is_ok() {
                    let scale = ((bounds.right - bounds.left) as f32 / LOGICAL_W as f32)
                        .min((bounds.bottom - bounds.top) as f32 / LOGICAL_H as f32)
                        .max(0.5);
                    STATE.with(|s| s.borrow_mut().scale = scale);
                    recreated = paint(dc, bounds, scale);
                }
                let _ = EndPaint(hwnd, &ps);
                if recreated {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR => {
                if (lp.0 & 0xFFFF) as u32 == HTCLIENT {
                    let cursor_id = STATE.with(|s| {
                        let st = s.borrow();
                        match st.hover {
                            Some(Hit::CustomName | Hit::CustomUrl) => IDC_IBEAM,
                            Some(Hit::Thumb | Hit::DropSourceThumb) => IDC_HAND,
                            Some(h) if hit_is_enabled(h, &st) => IDC_HAND,
                            _ => IDC_ARROW,
                        }
                    });
                    if let Ok(cursor) = LoadCursorW(None, cursor_id) {
                        SetCursor(Some(cursor));
                    }
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, message, wp, lp)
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
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    if st.source_dragging {
                        let popup = source_popup_rect(rtl);
                        let (track_top, track_bottom, _, thumb_h) =
                            source_thumb_metrics(st.source_scroll, popup);
                        let usable = (track_bottom - track_top - thumb_h).max(1.0);
                        let ratio =
                            ((ly - st.source_drag_offset_y - track_top) / usable).clamp(0.0, 1.0);
                        let next = ratio * source_max_scroll();
                        let diff = (next - st.source_scroll).abs() > 0.01;
                        st.source_scroll = next;
                        return diff;
                    }
                    if st.dragging {
                        let lt = list_top(st.show_add_custom);
                        let (track_top, track_bottom, _, thumb_h) =
                            thumb_metrics(st.scroll, st.rows.len(), lt);
                        let usable = (track_bottom - track_top - thumb_h).max(1.0);
                        let ratio = ((ly - st.drag_offset_y - track_top) / usable).clamp(0.0, 1.0);
                        let next = ratio * max_scroll(st.rows.len(), lt);
                        let diff = (next - st.scroll).abs() > 0.01;
                        st.scroll = next;
                        return diff;
                    }
                    let next = hit_test_state(lx, ly, &st, rtl).filter(|&h| {
                        matches!(h, Hit::Thumb | Hit::DropSourceThumb) || hit_is_enabled(h, &st)
                    });
                    let diff = st.hover != next;
                    st.hover = next;
                    if let Some(h) = next {
                        match h {
                            Hit::DropServiceBuiltin(i) => st.drop_hover_idx = Some(i),
                            Hit::DropServiceCustom(i) => {
                                st.drop_hover_idx = Some(TRANSLATE_PROVIDERS.len() + i);
                            }
                            Hit::DropServiceAddCustom => {
                                if st.customs.len() < text::MAX_CUSTOM_TRANSLATORS {
                                    st.drop_hover_idx =
                                        Some(TRANSLATE_PROVIDERS.len() + st.customs.len());
                                }
                            }
                            Hit::DropSourceItem(i) | Hit::DropFilterItem(i) => {
                                st.drop_hover_idx = Some(i);
                            }
                            _ => {}
                        }
                    }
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
                    if st.dragging || st.source_dragging {
                        return false;
                    }
                    st.hover.take().is_some()
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) as u16 as i16) as f32;
                if delta == 0.0 {
                    return LRESULT(0);
                }
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    if st.open_dropdown == Some(OpenDropdown::Source) {
                        let next = (st.source_scroll - (delta / 120.0) * POPUP_ROW_H * 2.5)
                            .clamp(0.0, source_max_scroll());
                        let diff = (next - st.source_scroll).abs() > 0.01;
                        st.source_scroll = next;
                        return diff;
                    }
                    if st.open_dropdown.is_some() {
                        return false;
                    }
                    let lt = list_top(st.show_add_custom);
                    let max_s = max_scroll(st.rows.len(), lt);
                    let next = (st.scroll - (delta / 120.0) * ROW_H * 2.0).clamp(0.0, max_s);
                    let diff = (next - st.scroll).abs() > 0.01;
                    st.scroll = next;
                    diff
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let mut capture = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    let hit = hit_test_state(lx, ly, &st, rtl);
                    st.pending_surrogate = None;
                    // Clicking outside an open dropdown cleanly dismisses it.
                    if st.open_dropdown.is_some() && hit.is_none() {
                        close_dropdown(&mut st);
                        st.pressed = None;
                        return;
                    }
                    match hit {
                        Some(Hit::DropSourceThumb) => {
                            let popup = source_popup_rect(rtl);
                            let (_, _, thumb_top, _) =
                                source_thumb_metrics(st.source_scroll, popup);
                            st.source_dragging = true;
                            st.source_drag_offset_y = ly - thumb_top;
                            capture = true;
                        }
                        Some(Hit::DropSourceTrack) => {
                            let popup = source_popup_rect(rtl);
                            let (track_top, track_bottom, _, thumb_h) =
                                source_thumb_metrics(st.source_scroll, popup);
                            let usable = (track_bottom - track_top - thumb_h).max(1.0);
                            let ratio = ((ly - track_top - thumb_h * 0.5) / usable).clamp(0.0, 1.0);
                            st.source_scroll = ratio * source_max_scroll();
                        }
                        Some(Hit::Thumb) => {
                            let lt = list_top(st.show_add_custom);
                            let (_, _, thumb_top, _) = thumb_metrics(st.scroll, st.rows.len(), lt);
                            st.dragging = true;
                            st.drag_offset_y = ly - thumb_top;
                            capture = true;
                        }
                        Some(Hit::Track) => {
                            let lt = list_top(st.show_add_custom);
                            let (track_top, track_bottom, _, thumb_h) =
                                thumb_metrics(st.scroll, st.rows.len(), lt);
                            let usable = (track_bottom - track_top - thumb_h).max(1.0);
                            let ratio = ((ly - track_top - thumb_h * 0.5) / usable).clamp(0.0, 1.0);
                            st.scroll = ratio * max_scroll(st.rows.len(), lt);
                        }
                        Some(Hit::CustomName) => {
                            let was_focused = st.focus == Some(FocusTarget::CustomName);
                            let caret = PAINTER.with(|pc| {
                                let pb = pc.borrow();
                                if let Some(p) = pb.as_ref() {
                                    hit_test_text_input_caret(
                                        &p.write,
                                        &p.row_edit_fmt,
                                        custom_name_rect(rtl),
                                        &st.name_input,
                                        lx,
                                        was_focused,
                                        rtl,
                                        false,
                                    )
                                } else {
                                    st.name_input.char_len()
                                }
                            });
                            st.focus = Some(FocusTarget::CustomName);
                            st.name_input.caret = caret;
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                            st.pressed = None;
                        }
                        Some(Hit::CustomUrl) => {
                            let was_focused = st.focus == Some(FocusTarget::CustomUrl);
                            let caret = PAINTER.with(|pc| {
                                let pb = pc.borrow();
                                if let Some(p) = pb.as_ref() {
                                    hit_test_text_input_caret(
                                        &p.write,
                                        &p.url_edit_fmt,
                                        custom_url_rect(rtl),
                                        &st.url_input,
                                        lx,
                                        was_focused,
                                        rtl,
                                        true,
                                    )
                                } else {
                                    st.url_input.char_len()
                                }
                            });
                            st.focus = Some(FocusTarget::CustomUrl);
                            st.url_input.caret = caret;
                            st.url_input.select_all = false;
                            st.name_input.select_all = false;
                            st.pressed = None;
                        }
                        Some(h) if hit_is_enabled(h, &st) => {
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                            st.pressed = Some(h);
                            match h {
                                Hit::ServiceDrop => st.focus = Some(FocusTarget::ServiceDrop),
                                Hit::SourceDrop => st.focus = Some(FocusTarget::SourceDrop),
                                Hit::FilterDrop => st.focus = Some(FocusTarget::FilterDrop),
                                Hit::Reset => st.focus = Some(FocusTarget::Reset),
                                Hit::CustomAdd => st.focus = Some(FocusTarget::CustomAdd),
                                Hit::CustomCancel => st.focus = Some(FocusTarget::CustomCancel),
                                Hit::RowToggle(p) | Hit::RowUp(p) | Hit::RowDown(p) => {
                                    st.last_row = p;
                                    st.focus = Some(FocusTarget::List(p));
                                }
                                Hit::Done => st.focus = Some(FocusTarget::Done),
                                _ => {}
                            }
                            capture = true;
                        }
                        _ => {
                            st.pressed = None;
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                        }
                    }
                });
                if capture {
                    SetCapture(hwnd);
                }
                sync_dropdown_timer(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let (was_dragging, pressed, lx, ly, released, row_hit) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.dragging || st.source_dragging;
                    st.dragging = false;
                    st.source_dragging = false;
                    let p = st.pressed.take();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    let rel = hit_test_state(lx, ly, &st, rtl);
                    if d {
                        st.hover = rel.filter(|&h| {
                            matches!(h, Hit::Thumb | Hit::DropSourceThumb) || hit_is_enabled(h, &st)
                        });
                    }
                    let row_tag = match p {
                        Some(Hit::RowToggle(i) | Hit::RowUp(i) | Hit::RowDown(i)) => {
                            st.rows.get(i).map(|r| r.tag())
                        }
                        _ => None,
                    };
                    (d, p, lx, ly, rel, row_tag)
                });
                release_capture_if_owned(hwnd);
                if was_dragging {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                if let Some(hit) = pressed
                    && Some(hit) == released
                {
                    let mut save_failed = false;
                    let mut changed = false;
                    match hit {
                        Hit::ServiceDrop => {
                            STATE.with(|s| {
                                open_dropdown(&mut s.borrow_mut(), OpenDropdown::Service)
                            });
                        }
                        Hit::SourceDrop => {
                            STATE
                                .with(|s| open_dropdown(&mut s.borrow_mut(), OpenDropdown::Source));
                        }
                        Hit::FilterDrop => {
                            STATE
                                .with(|s| open_dropdown(&mut s.borrow_mut(), OpenDropdown::Filter));
                        }
                        Hit::DropServiceBuiltin(idx) => {
                            if let Some(&prov) = TRANSLATE_PROVIDERS.get(idx) {
                                if menu::set_translate_service(TranslateService::Builtin(prov)) {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        close_dropdown(&mut st);
                                        st.refresh_cache();
                                    });
                                    changed = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::DropServiceCustom(idx) => {
                            if menu::set_translate_service(TranslateService::Custom(idx)) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    close_dropdown(&mut st);
                                    st.refresh_cache();
                                });
                                changed = true;
                            } else {
                                save_failed = true;
                            }
                        }
                        Hit::DropServiceDelete(idx) => {
                            if menu::remove_custom_translator(idx) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.refresh_cache();
                                    let builtin_len = TRANSLATE_PROVIDERS.len();
                                    let add_row = usize::from(
                                        st.customs.len() < text::MAX_CUSTOM_TRANSLATORS,
                                    );
                                    let max_idx = (builtin_len + st.customs.len() + add_row)
                                        .saturating_sub(1);
                                    st.drop_hover_idx =
                                        st.drop_hover_idx.map(|cur| cur.min(max_idx));
                                });
                                changed = true;
                            } else {
                                save_failed = true;
                            }
                        }
                        Hit::DropServiceAddCustom => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                close_dropdown(&mut st);
                                set_show_add_custom(&mut st, true);
                                st.error_key = None;
                                st.name_input.clear();
                                st.url_input.clear();
                                st.focus = Some(FocusTarget::CustomName);
                                st.refresh_cache();
                            });
                        }
                        Hit::DropSourceItem(idx) => {
                            let tag = source_item_tag(idx);
                            if menu::set_translate_source(tag) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    close_dropdown(&mut st);
                                    st.refresh_cache();
                                });
                                changed = true;
                            } else {
                                save_failed = true;
                            }
                        }
                        Hit::DropFilterItem(idx) => {
                            if let Some(&mode) = FILTER_OPTIONS.get(idx) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    close_dropdown(&mut st);
                                    st.filter = mode;
                                    st.scroll = 0.0;
                                    st.last_row = 0;
                                    st.refresh_cache();
                                });
                            }
                        }
                        Hit::CustomCancel => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                set_show_add_custom(&mut st, false);
                                st.error_key = None;
                                st.name_input.clear();
                                st.url_input.clear();
                                st.focus = Some(FocusTarget::ServiceDrop);
                                st.refresh_cache();
                            });
                        }
                        Hit::CustomAdd => {
                            submit_custom_translator(hwnd);
                            return LRESULT(0);
                        }
                        Hit::Reset => {
                            if !menu::is_default_translate_config() {
                                if menu::reset_translate_config() {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.filter = FilterMode::All;
                                        st.scroll = 0.0;
                                        st.last_row = 0;
                                        st.refresh_cache();
                                        if st.focus == Some(FocusTarget::Reset) {
                                            st.focus = Some(FocusTarget::ServiceDrop);
                                        }
                                    });
                                    changed = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::Done => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        Hit::FooterHint => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                if st.active.uses_target() && st.unsupported_selected > 0 {
                                    close_dropdown(&mut st);
                                    st.filter = FilterMode::SelectedOnly;
                                    st.refresh_cache();
                                    let lt = list_top(st.show_add_custom);
                                    let first_bad = st
                                        .rows
                                        .iter()
                                        .position(|r| !st.active.supports(r.resolved_bcp47()))
                                        .unwrap_or(0);
                                    st.scroll =
                                        ensure_row_visible(0.0, first_bad, st.rows.len(), lt);
                                    st.last_row = first_bad;
                                    if !st.rows.is_empty() {
                                        st.focus = Some(FocusTarget::List(first_bad));
                                    } else {
                                        st.focus = Some(FocusTarget::FilterDrop);
                                    }
                                }
                            });
                        }
                        Hit::RowToggle(_) => {
                            if let Some(tag) = row_hit {
                                if menu::toggle_translate_target(tag) {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.refresh_cache();
                                        if st.rows.is_empty()
                                            && matches!(st.focus, Some(FocusTarget::List(_)))
                                        {
                                            st.focus = Some(FocusTarget::FilterDrop);
                                            st.last_row = 0;
                                        } else if let Some(FocusTarget::List(r)) = st.focus
                                            && r >= st.rows.len()
                                        {
                                            let clamped = st.rows.len() - 1;
                                            st.focus = Some(FocusTarget::List(clamped));
                                            st.last_row = clamped;
                                        }
                                    });
                                    changed = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::RowUp(_) => {
                            if let Some(tag) = row_hit {
                                if menu::move_translate_target(tag, -1).is_some() {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.refresh_cache();
                                        if let Some(new_pos) =
                                            st.rows.iter().position(|r| r.tag() == tag)
                                        {
                                            let lt = list_top(st.show_add_custom);
                                            st.last_row = new_pos;
                                            st.focus = Some(FocusTarget::List(new_pos));
                                            st.scroll = ensure_row_visible(
                                                st.scroll,
                                                new_pos,
                                                st.rows.len(),
                                                lt,
                                            );
                                        }
                                    });
                                    changed = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::RowDown(_) => {
                            if let Some(tag) = row_hit {
                                if menu::move_translate_target(tag, 1).is_some() {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.refresh_cache();
                                        if let Some(new_pos) =
                                            st.rows.iter().position(|r| r.tag() == tag)
                                        {
                                            let lt = list_top(st.show_add_custom);
                                            st.last_row = new_pos;
                                            st.focus = Some(FocusTarget::List(new_pos));
                                            st.scroll = ensure_row_visible(
                                                st.scroll,
                                                new_pos,
                                                st.rows.len(),
                                                lt,
                                            );
                                        }
                                    });
                                    changed = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::CustomName
                        | Hit::CustomUrl
                        | Hit::Thumb
                        | Hit::Track
                        | Hit::DropSourceThumb
                        | Hit::DropSourceTrack => {}
                    }
                    if changed {
                        notify_owner();
                    }
                    if save_failed {
                        notify_save_failed_owner();
                    }
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.hover = hit_test_state(lx, ly, &st, rtl).filter(|&h| {
                            matches!(h, Hit::Thumb | Hit::DropSourceThumb) || hit_is_enabled(h, &st)
                        });
                    });
                }
                sync_dropdown_timer(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CHAR => {
                let code = wp.0 as u32;
                let focused_input = STATE.with(|s| match s.borrow().focus {
                    Some(FocusTarget::CustomName) => Some(0_u8),
                    Some(FocusTarget::CustomUrl) => Some(1_u8),
                    _ => None,
                });
                let Some(which) = focused_input else {
                    return LRESULT(0);
                };
                if code == 0x08 {
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.pending_surrogate = None;
                        st.error_key = None;
                        if which == 0 {
                            st.name_input.backspace();
                        } else {
                            st.url_input.backspace();
                        }
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                } else if (0xD800..=0xDBFF).contains(&code) {
                    STATE.with(|s| s.borrow_mut().pending_surrogate = Some(code as u16));
                } else if (0xDC00..=0xDFFF).contains(&code) {
                    let high = STATE.with(|s| s.borrow_mut().pending_surrogate.take());
                    if let Some(hi) = high
                        && let Some(Ok(ch)) = char::decode_utf16([hi, code as u16]).next()
                    {
                        let mut buf = [0_u8; 4];
                        let slice = ch.encode_utf8(&mut buf);
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.error_key = None;
                            if which == 0 {
                                st.name_input.insert_str(slice, 40);
                            } else {
                                st.url_input.insert_str_max_bytes(slice, 300);
                            }
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                } else if code >= 0x20
                    && let Some(ch) = char::from_u32(code)
                {
                    let mut buf = [0_u8; 4];
                    let slice = ch.encode_utf8(&mut buf);
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.pending_surrogate = None;
                        st.error_key = None;
                        if which == 0 {
                            st.name_input.insert_str(slice, 40);
                        } else {
                            st.url_input.insert_str_max_bytes(slice, 300);
                        }
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let key = VIRTUAL_KEY(wp.0 as u16);
                if message == WM_SYSKEYDOWN && !matches!(key, VK_UP | VK_DOWN) {
                    return DefWindowProcW(hwnd, message, wp, lp);
                }
                let ctrl = GetKeyState(i32::from(VK_CONTROL.0)) < 0;
                let shift = GetKeyState(i32::from(VK_SHIFT.0)) < 0;
                let alt =
                    (message == WM_SYSKEYDOWN || GetKeyState(i32::from(VK_MENU.0)) < 0) && !ctrl;

                // Handle open dropdown keyboard navigation first.
                let open_dd = STATE.with(|s| s.borrow().open_dropdown);
                if let Some(dd) = open_dd {
                    if key == VK_ESCAPE || key == VK_TAB {
                        STATE.with(|s| {
                            close_dropdown(&mut s.borrow_mut());
                        });
                        sync_dropdown_timer(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                    let mut changed = false;
                    let mut save_failed = false;
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        let count = match dd {
                            OpenDropdown::Service => {
                                let add_row =
                                    usize::from(st.customs.len() < text::MAX_CUSTOM_TRANSLATORS);
                                TRANSLATE_PROVIDERS.len() + st.customs.len() + add_row
                            }
                            OpenDropdown::Source => source_row_count(),
                            OpenDropdown::Filter => FILTER_OPTIONS.len(),
                        };
                        match key {
                            VK_UP | VK_DOWN if count > 0 => {
                                let delta: isize = if key == VK_UP { -1 } else { 1 };
                                let cur = st.drop_hover_idx.unwrap_or(0);
                                let next = if dd == OpenDropdown::Source {
                                    step_supported_source(cur, delta, count, &st.active)
                                } else {
                                    cur.saturating_add_signed(delta).min(count - 1)
                                };
                                st.drop_hover_idx = Some(next);
                                if dd == OpenDropdown::Source {
                                    st.source_scroll =
                                        ensure_source_visible(st.source_scroll, next);
                                }
                            }
                            VK_PRIOR | VK_NEXT if dd == OpenDropdown::Source => {
                                let cur = st.drop_hover_idx.unwrap_or(0);
                                let delta: isize = if key == VK_PRIOR { -1 } else { 1 };
                                let target = if key == VK_PRIOR {
                                    cur.saturating_sub(8)
                                } else {
                                    (cur + 8).min(count - 1)
                                };
                                let next =
                                    nearest_supported_source(target, delta, count, &st.active);
                                st.drop_hover_idx = Some(next);
                                st.source_scroll = ensure_source_visible(st.source_scroll, next);
                            }
                            VK_HOME | VK_END if count > 0 => {
                                let next = if dd == OpenDropdown::Source {
                                    if key == VK_HOME {
                                        nearest_supported_source(0, 1, count, &st.active)
                                    } else {
                                        nearest_supported_source(count - 1, -1, count, &st.active)
                                    }
                                } else if key == VK_HOME {
                                    0
                                } else {
                                    count - 1
                                };
                                st.drop_hover_idx = Some(next);
                                if dd == OpenDropdown::Source {
                                    st.source_scroll =
                                        ensure_source_visible(st.source_scroll, next);
                                }
                            }
                            VK_DELETE if dd == OpenDropdown::Service => {
                                let builtin_len = TRANSLATE_PROVIDERS.len();
                                let idx = st.drop_hover_idx.unwrap_or(0);
                                if idx >= builtin_len && idx < builtin_len + st.customs.len() {
                                    let cidx = idx - builtin_len;
                                    if menu::remove_custom_translator(cidx) {
                                        st.refresh_cache();
                                        let add_row = usize::from(
                                            st.customs.len() < text::MAX_CUSTOM_TRANSLATORS,
                                        );
                                        let max_idx = (builtin_len + st.customs.len() + add_row)
                                            .saturating_sub(1);
                                        st.drop_hover_idx = Some(idx.min(max_idx));
                                        changed = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            }
                            VK_RETURN | VK_SPACE => {
                                let idx = st.drop_hover_idx.unwrap_or(0);
                                match dd {
                                    OpenDropdown::Service => {
                                        let builtin_len = TRANSLATE_PROVIDERS.len();
                                        if idx < builtin_len {
                                            if menu::set_translate_service(
                                                TranslateService::Builtin(TRANSLATE_PROVIDERS[idx]),
                                            ) {
                                                close_dropdown(&mut st);
                                                st.refresh_cache();
                                                changed = true;
                                            } else {
                                                save_failed = true;
                                            }
                                        } else if idx < builtin_len + st.customs.len() {
                                            let cidx = idx - builtin_len;
                                            if menu::set_translate_service(
                                                TranslateService::Custom(cidx),
                                            ) {
                                                close_dropdown(&mut st);
                                                st.refresh_cache();
                                                changed = true;
                                            } else {
                                                save_failed = true;
                                            }
                                        } else if st.customs.len() < text::MAX_CUSTOM_TRANSLATORS {
                                            close_dropdown(&mut st);
                                            set_show_add_custom(&mut st, true);
                                            st.error_key = None;
                                            st.name_input.clear();
                                            st.url_input.clear();
                                            st.focus = Some(FocusTarget::CustomName);
                                            st.refresh_cache();
                                        }
                                    }
                                    OpenDropdown::Source => {
                                        if source_item_supported(idx, &st.active) {
                                            if menu::set_translate_source(source_item_tag(idx)) {
                                                close_dropdown(&mut st);
                                                st.refresh_cache();
                                                changed = true;
                                            } else {
                                                save_failed = true;
                                            }
                                        }
                                    }
                                    OpenDropdown::Filter => {
                                        if let Some(&mode) = FILTER_OPTIONS.get(idx) {
                                            close_dropdown(&mut st);
                                            st.filter = mode;
                                            st.scroll = 0.0;
                                            st.last_row = 0;
                                            st.refresh_cache();
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                    });
                    if changed {
                        notify_owner();
                    }
                    if save_failed {
                        notify_save_failed_owner();
                    }
                    sync_dropdown_timer(hwnd);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }

                if key == VK_ESCAPE {
                    let dismissed_form = STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        if st.show_add_custom {
                            set_show_add_custom(&mut st, false);
                            st.error_key = None;
                            st.name_input.clear();
                            st.url_input.clear();
                            st.focus = Some(FocusTarget::ServiceDrop);
                            st.refresh_cache();
                            true
                        } else {
                            false
                        }
                    });
                    if dismissed_form {
                        sync_dropdown_timer(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    } else {
                        let _ = DestroyWindow(hwnd);
                    }
                    return LRESULT(0);
                }

                // Inline custom service text inputs (with strict !raw_alt AltGr guard).
                let focus_now = STATE.with(|s| s.borrow().focus);
                let in_text = matches!(
                    focus_now,
                    Some(FocusTarget::CustomName | FocusTarget::CustomUrl)
                );
                if in_text && key != VK_TAB {
                    if message == WM_SYSKEYDOWN {
                        return LRESULT(0);
                    }
                    let is_name = focus_now == Some(FocusTarget::CustomName);
                    let raw_alt = GetKeyState(i32::from(VK_MENU.0)) < 0;
                    if ctrl && !raw_alt {
                        match wp.0 as u8 {
                            b'A' => {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    let inp = if is_name {
                                        &mut st.name_input
                                    } else {
                                        &mut st.url_input
                                    };
                                    inp.select_all = !inp.value.is_empty();
                                    inp.caret = inp.char_len();
                                });
                                let _ = InvalidateRect(Some(hwnd), None, false);
                                return LRESULT(0);
                            }
                            b'V' => {
                                if let Some(units) = crate::read_clipboard_text(hwnd) {
                                    let pasted = String::from_utf16_lossy(&units);
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.pending_surrogate = None;
                                        st.error_key = None;
                                        if is_name {
                                            st.name_input.insert_str(&pasted, 40);
                                        } else {
                                            st.url_input.insert_str_max_bytes(&pasted, 300);
                                        }
                                    });
                                    let _ = InvalidateRect(Some(hwnd), None, false);
                                }
                                return LRESULT(0);
                            }
                            b'C' | b'X' => {
                                let is_cut = wp.0 as u8 == b'X';
                                let (text_val, select_all) = STATE.with(|s| {
                                    let st = s.borrow();
                                    let inp = if is_name {
                                        &st.name_input
                                    } else {
                                        &st.url_input
                                    };
                                    (inp.value.clone(), inp.select_all)
                                });
                                if is_cut && !select_all {
                                    return LRESULT(0);
                                }
                                if !text_val.is_empty() {
                                    let units: Vec<u16> = text_val.encode_utf16().collect();
                                    let copied = crate::copy(hwnd, &units);
                                    if is_cut && copied {
                                        STATE.with(|s| {
                                            let mut st = s.borrow_mut();
                                            st.pending_surrogate = None;
                                            st.error_key = None;
                                            if is_name {
                                                st.name_input.clear();
                                            } else {
                                                st.url_input.clear();
                                            }
                                        });
                                        let _ = InvalidateRect(Some(hwnd), None, false);
                                    }
                                }
                                return LRESULT(0);
                            }
                            _ => {}
                        }
                    }
                    let rtl_name = is_name && i18n::is_rtl();
                    match key {
                        VK_LEFT => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.pending_surrogate = None;
                                if is_name {
                                    st.name_input.move_visual_left(rtl_name);
                                } else {
                                    st.url_input.move_left();
                                }
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                        VK_RIGHT => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.pending_surrogate = None;
                                if is_name {
                                    st.name_input.move_visual_right(rtl_name);
                                } else {
                                    st.url_input.move_right();
                                }
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                        VK_HOME => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.pending_surrogate = None;
                                if is_name {
                                    st.name_input.move_home();
                                } else {
                                    st.url_input.move_home();
                                }
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                        VK_END => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.pending_surrogate = None;
                                if is_name {
                                    st.name_input.move_end();
                                } else {
                                    st.url_input.move_end();
                                }
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                        VK_DELETE => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.pending_surrogate = None;
                                st.error_key = None;
                                if is_name {
                                    st.name_input.delete();
                                } else {
                                    st.url_input.delete();
                                }
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                        VK_RETURN => {
                            if is_name {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.pending_surrogate = None;
                                    st.focus = Some(FocusTarget::CustomUrl);
                                    st.name_input.select_all = false;
                                    st.url_input.caret = st.url_input.char_len();
                                });
                                let _ = InvalidateRect(Some(hwnd), None, false);
                            } else {
                                submit_custom_translator(hwnd);
                            }
                        }
                        _ => {}
                    }
                    return LRESULT(0);
                }

                let mut repaint = false;
                let mut changed = false;
                let mut save_failed = false;
                let mut close_now = false;
                let mut do_add = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let count = st.rows.len();
                    let lt = list_top(st.show_add_custom);
                    match key {
                        VK_TAB => {
                            let mut order = Vec::with_capacity(12);
                            order.push(FocusTarget::ServiceDrop);
                            if st.active.uses_source() {
                                order.push(FocusTarget::SourceDrop);
                            }
                            if st.show_add_custom {
                                order.push(FocusTarget::CustomName);
                                order.push(FocusTarget::CustomUrl);
                                order.push(FocusTarget::CustomCancel);
                                if st.customs.len() < text::MAX_CUSTOM_TRANSLATORS {
                                    order.push(FocusTarget::CustomAdd);
                                }
                            }
                            if st.active.uses_target() {
                                order.push(FocusTarget::FilterDrop);
                            }
                            if !st.is_default {
                                order.push(FocusTarget::Reset);
                            }
                            if st.active.uses_target() && count > 0 {
                                order.push(FocusTarget::List(st.last_row.min(count - 1)));
                            }
                            order.push(FocusTarget::Done);
                            let idx = st.focus.and_then(|f| {
                                order.iter().position(|t| {
                                    matches!((f, *t), (FocusTarget::List(_), FocusTarget::List(_)))
                                        || f == *t
                                })
                            });
                            let next = match idx {
                                Some(i) if shift => {
                                    if i == 0 {
                                        order.len() - 1
                                    } else {
                                        i - 1
                                    }
                                }
                                Some(i) => (i + 1) % order.len(),
                                None if shift => order.len() - 1,
                                None => 0,
                            };
                            let target = order[next];
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                            st.focus = Some(target);
                            if let FocusTarget::List(row) = target {
                                st.scroll = ensure_row_visible(st.scroll, row, count, lt);
                            }
                            repaint = true;
                        }
                        VK_UP | VK_DOWN if st.active.uses_target() && count > 0 => {
                            let delta: isize = if key == VK_UP { -1 } else { 1 };
                            let row = match st.focus {
                                Some(FocusTarget::List(r)) => r.min(count - 1),
                                _ => st.last_row.min(count - 1),
                            };
                            if alt {
                                let tag = st.rows[row].tag();
                                let pos = st.targets.iter().position(|t| *t == tag);
                                let can_move = match (pos, delta) {
                                    (Some(p), d) if d < 0 => p > 0,
                                    (Some(p), d) if d > 0 => p + 1 < st.targets.len(),
                                    _ => false,
                                };
                                if menu::move_translate_target(tag, delta).is_some() {
                                    st.refresh_cache();
                                    if let Some(new_pos) =
                                        st.rows.iter().position(|r| r.tag() == tag)
                                    {
                                        st.last_row = new_pos;
                                        st.focus = Some(FocusTarget::List(new_pos));
                                        st.scroll = ensure_row_visible(
                                            st.scroll,
                                            new_pos,
                                            st.rows.len(),
                                            lt,
                                        );
                                    }
                                    changed = true;
                                    repaint = true;
                                } else if can_move {
                                    save_failed = true;
                                }
                            } else {
                                let next = row.saturating_add_signed(delta).min(count - 1);
                                st.last_row = next;
                                st.focus = Some(FocusTarget::List(next));
                                st.scroll = ensure_row_visible(st.scroll, next, count, lt);
                                repaint = true;
                            }
                        }
                        VK_PRIOR | VK_NEXT if st.active.uses_target() && count > 0 => {
                            let row = match st.focus {
                                Some(FocusTarget::List(r)) => r.min(count - 1),
                                _ => st.last_row.min(count - 1),
                            };
                            let next = if key == VK_PRIOR {
                                row.saturating_sub(8)
                            } else {
                                (row + 8).min(count - 1)
                            };
                            st.last_row = next;
                            st.focus = Some(FocusTarget::List(next));
                            st.scroll = ensure_row_visible(st.scroll, next, count, lt);
                            repaint = true;
                        }
                        VK_HOME | VK_END if st.active.uses_target() && count > 0 => {
                            let next = if key == VK_HOME { 0 } else { count - 1 };
                            st.last_row = next;
                            st.focus = Some(FocusTarget::List(next));
                            st.scroll = ensure_row_visible(st.scroll, next, count, lt);
                            repaint = true;
                        }
                        VK_SPACE | VK_RETURN => match st.focus {
                            Some(FocusTarget::ServiceDrop) => {
                                open_dropdown(&mut st, OpenDropdown::Service);
                                repaint = true;
                            }
                            Some(FocusTarget::SourceDrop) if st.active.uses_source() => {
                                open_dropdown(&mut st, OpenDropdown::Source);
                                repaint = true;
                            }
                            Some(FocusTarget::FilterDrop) if st.active.uses_target() => {
                                open_dropdown(&mut st, OpenDropdown::Filter);
                                repaint = true;
                            }
                            Some(FocusTarget::CustomCancel) => {
                                set_show_add_custom(&mut st, false);
                                st.error_key = None;
                                st.name_input.clear();
                                st.url_input.clear();
                                st.focus = Some(FocusTarget::ServiceDrop);
                                st.refresh_cache();
                                repaint = true;
                            }
                            Some(FocusTarget::CustomAdd)
                                if st.customs.len() < text::MAX_CUSTOM_TRANSLATORS =>
                            {
                                do_add = true;
                            }
                            Some(FocusTarget::Reset) => {
                                if !st.is_default {
                                    if menu::reset_translate_config() {
                                        st.filter = FilterMode::All;
                                        st.scroll = 0.0;
                                        st.last_row = 0;
                                        st.refresh_cache();
                                        st.focus = Some(FocusTarget::ServiceDrop);
                                        changed = true;
                                        repaint = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            }
                            Some(FocusTarget::List(row))
                                if st.active.uses_target() && row < count =>
                            {
                                let item = st.rows[row];
                                let can_toggle = st.targets.contains(&item.tag())
                                    || st.active.supports(item.resolved_bcp47());
                                if can_toggle {
                                    if menu::toggle_translate_target(item.tag()) {
                                        st.refresh_cache();
                                        if st.rows.is_empty() {
                                            st.focus = Some(FocusTarget::FilterDrop);
                                            st.last_row = 0;
                                        } else if row >= st.rows.len() {
                                            let clamped = st.rows.len() - 1;
                                            st.focus = Some(FocusTarget::List(clamped));
                                            st.last_row = clamped;
                                        }
                                        changed = true;
                                        repaint = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            }
                            Some(FocusTarget::Done) => {
                                close_now = true;
                            }
                            _ if key == VK_RETURN => {
                                close_now = true;
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                });
                if save_failed {
                    notify_save_failed_owner();
                }
                if do_add {
                    submit_custom_translator(hwnd);
                    return LRESULT(0);
                }
                if changed {
                    notify_owner();
                }
                if close_now {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if repaint {
                    sync_dropdown_timer(hwnd);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == DROP_ANIM_TIMER => {
                let now = Instant::now();
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    if st.drop_anim_at.is_some() {
                        let val = dropdown_anim_value(&st, now);
                        st.drop_anim = val;
                        let settled = if st.open_dropdown.is_some() {
                            val >= 0.999
                        } else {
                            val <= 0.001
                        };
                        if settled {
                            st.drop_anim = if st.open_dropdown.is_some() { 1.0 } else { 0.0 };
                            st.drop_anim_from = st.drop_anim;
                            st.drop_anim_at = None;
                            if st.open_dropdown.is_none() {
                                st.drop_visual = None;
                            }
                        }
                    }
                    if st.custom_anim_at.is_some() {
                        let cval = custom_anim_value(&st, now);
                        st.custom_anim = cval;
                        let settled = if st.show_add_custom {
                            cval >= 0.999
                        } else {
                            cval <= 0.001
                        };
                        if settled {
                            st.custom_anim = if st.show_add_custom { 1.0 } else { 0.0 };
                            st.custom_anim_from = st.custom_anim;
                            st.custom_anim_at = None;
                        }
                    }
                });
                sync_dropdown_timer(hwnd);
                let _ = InvalidateRect(Some(hwnd), None, false);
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
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                if STATE.with(|s| clear_capture_state(&mut s.borrow_mut())) {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), DROP_ANIM_TIMER);
                release_capture_if_owned(hwnd);
                DIALOG.with(|slot| {
                    if slot.get() == hwnd {
                        slot.set(HWND(std::ptr::null_mut()));
                    }
                });
                PAINTER.with(|slot| *slot.borrow_mut() = None);
                STATE.with(|s| *s.borrow_mut() = State::default());
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wp, lp),
        }
    }
}

struct DialogPainter {
    factory: ID2D1Factory,
    write: IDWriteFactory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    drop_layer: Option<ID2D1Layer>,
    stroke_round: ID2D1StrokeStyle,
    field_fmt: IDWriteTextFormat,
    pill_fmt: IDWriteTextFormat,
    row_fmt: IDWriteTextFormat,
    row_edit_fmt: IDWriteTextFormat,
    url_fmt: IDWriteTextFormat,
    url_edit_fmt: IDWriteTextFormat,
    tag_fmt: IDWriteTextFormat,
    badge_fmt: IDWriteTextFormat,
    hint_fmt: IDWriteTextFormat,
    hint_end_fmt: IDWriteTextFormat,
    center_muted_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
    recreate_streak: u8,
    wide_buf: Vec<u16>,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        // SAFETY: Direct2D/DirectWrite resources stay strictly on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let drop_layer = target.CreateLayer(None).ok();
            let stroke_round = create_round_stroke_style(&factory)?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let locale_w = i18n::bcp47_wide();
            let rtl = i18n::is_rtl();
            let make = |size: f32,
                        weight: DWRITE_FONT_WEIGHT,
                        align: DWRITE_TEXT_ALIGNMENT,
                        force_ltr: bool,
                        ellipsis: bool| {
                let fmt = write.CreateTextFormat(
                    w!("Segoe UI Variable"),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale_w.as_ptr()),
                )?;
                fmt.SetTextAlignment(align)?;
                fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                if rtl && !force_ltr {
                    let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
                }
                if ellipsis {
                    let sign = write.CreateEllipsisTrimmingSign(&fmt)?;
                    fmt.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            delimiter: 0,
                            delimiterCount: 0,
                        },
                        &sign,
                    )?;
                }
                Ok::<IDWriteTextFormat, windows::core::Error>(fmt)
            };
            Ok(Self {
                factory,
                target,
                brush,
                drop_layer,
                stroke_round,
                field_fmt: make(
                    12.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    false,
                    true,
                )?,
                pill_fmt: make(
                    12.0,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    false,
                    true,
                )?,
                row_fmt: make(
                    13.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    false,
                    true,
                )?,
                row_edit_fmt: make(
                    13.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    false,
                    false,
                )?,
                url_fmt: make(
                    12.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    true,
                    true,
                )?,
                url_edit_fmt: make(
                    12.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    true,
                    false,
                )?,
                tag_fmt: make(
                    11.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                    false,
                    true,
                )?,
                badge_fmt: make(
                    10.5,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    false,
                    true,
                )?,
                hint_fmt: make(
                    11.5,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    false,
                    true,
                )?,
                hint_end_fmt: make(
                    11.5,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                    false,
                    true,
                )?,
                center_muted_fmt: {
                    let fmt = make(
                        12.5,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_TEXT_ALIGNMENT_CENTER,
                        false,
                        false,
                    )?;
                    fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
                    fmt
                },
                write,
                buffer: DibBuffer::new()?,
                recreate_streak: 0,
                wide_buf: Vec::with_capacity(256),
            })
        }
    }

    fn recreate_target(&mut self) -> Result<()> {
        // SAFETY: Rebuilds only device-dependent DC render target & brush on the UI thread.
        unsafe {
            let (target, brush) = create_bgra_dc_target(&self.factory)?;
            self.drop_layer = target.CreateLayer(None).ok();
            self.target = target;
            self.brush = brush;
            Ok(())
        }
    }
}

fn fill_wide<'a>(buf: &'a mut Vec<u16>, text: &str) -> &'a [u16] {
    buf.clear();
    buf.extend(text.encode_utf16());
    buf
}

fn paint(dc: HDC, bounds: RECT, scale: f32) -> bool {
    let width = bounds.right - bounds.left;
    let height = bounds.bottom - bounds.top;
    if width <= 0 || height <= 0 {
        return false;
    }
    let hc = high_contrast_enabled();
    let pal = DialogPalette::current(hc);
    let rtl = i18n::is_rtl();

    STATE.with(|s| {
        let st = s.borrow();
        let lt = list_top(st.show_add_custom);
        let scroll = st.scroll.clamp(0.0, max_scroll(st.rows.len(), lt));
        let hover = st.hover;
        let pressed = st.pressed;
        let focus = st.focus;
        let dragging = st.dragging;

        PAINTER.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                *slot = DialogPainter::new().ok();
            }
            let Some(p) = slot.as_mut() else {
                return false;
            };
            if !p.buffer.ensure_at_least(width, height) {
                return false;
            }
            // SAFETY: Direct2D calls operate on our live DC render target bound to our DIB section.
            unsafe {
                let local = RECT {
                    left: 0,
                    top: 0,
                    right: width,
                    bottom: height,
                };
                if p.target.BindDC(p.buffer.dc(), &local).is_err() {
                    return false;
                }
                let focus_ring = if hc {
                    pal.accent
                } else {
                    let (r, g, b) = menu::effective_amoled_accent_rgb();
                    rgba(r, g, b, 0.92)
                };
                let warn_ink = if hc {
                    pal.text
                } else {
                    rgba(240, 184, 90, 1.0)
                };

                p.target.BeginDraw();
                p.target
                    .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                p.target.SetTransform(&Matrix3x2 {
                    M11: scale,
                    M12: 0.0,
                    M21: 0.0,
                    M22: scale,
                    M31: 0.0,
                    M32: 0.0,
                });
                p.target.Clear(Some(&pal.bg));

                // Helper: draw Settings-style sleek dropdown trigger
                let draw_dropdown = |p: &mut DialogPainter,
                                     r: D2D_RECT_F,
                                     label: &str,
                                     hit_id: Hit,
                                     enabled: bool,
                                     is_open: bool,
                                     focused: bool| {
                    let is_h = enabled && hover == Some(hit_id);
                    let is_p = enabled && pressed == Some(hit_id) && is_h;
                    let fill = if !enabled {
                        pal.ctrl_disabled
                    } else if is_p {
                        pal.ctrl_pressed
                    } else if is_h || is_open {
                        pal.ctrl_hover
                    } else {
                        pal.ctrl_bg
                    };
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: 7.0,
                        radiusY: 7.0,
                    };
                    p.brush.SetColor(&fill);
                    p.target.FillRoundedRectangle(&rr, &p.brush);
                    let border = if focused || is_open {
                        if hc && (is_h || is_p || is_open) {
                            pal.text
                        } else {
                            focus_ring
                        }
                    } else if !enabled {
                        pal.border_muted
                    } else if is_h {
                        if hc { pal.text } else { rgba(72, 72, 86, 1.0) }
                    } else {
                        pal.card_border
                    };
                    p.brush.SetColor(&border);
                    p.target.DrawRoundedRectangle(
                        &rr,
                        &p.brush,
                        if focused || is_open { 1.5 } else { 1.0 },
                        None,
                    );
                    let ink = if !enabled {
                        pal.disabled
                    } else if hc && (is_h || is_p || is_open) {
                        pal.accent_text
                    } else {
                        pal.btn_text
                    };
                    let text_rc = if rtl {
                        rect(r.left + 26.0, r.top, r.right - 10.0, r.bottom)
                    } else {
                        rect(r.left + 10.0, r.top, r.right - 26.0, r.bottom)
                    };
                    p.brush.SetColor(&ink);
                    let lw = fill_wide(&mut p.wide_buf, label);
                    p.target.DrawText(
                        lw,
                        &p.row_fmt,
                        &text_rc,
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                    let cx = if rtl { r.left + 13.0 } else { r.right - 13.0 };
                    let cy = (r.top + r.bottom) * 0.5;
                    let dy = if is_open { -2.0 } else { 2.0 };
                    p.target.DrawLine(
                        Vector2 { X: cx - 3.5, Y: cy - dy },
                        Vector2 { X: cx, Y: cy + dy },
                        &p.brush,
                        1.4,
                        Some(&p.stroke_round),
                    );
                    p.target.DrawLine(
                        Vector2 { X: cx, Y: cy + dy },
                        Vector2 { X: cx + 3.5, Y: cy - dy },
                        &p.brush,
                        1.4,
                        Some(&p.stroke_round),
                    );
                };

                // Helper: draw calm borderless ghost text button via zero-alloc i18n wide lookup
                let draw_ghost_key = |p: &mut DialogPainter,
                                      r: D2D_RECT_F,
                                      key: &str,
                                      hit_id: Hit,
                                      enabled: bool,
                                      focused: bool| {
                    let is_h = enabled && hover == Some(hit_id);
                    let is_p = enabled && pressed == Some(hit_id) && is_h;
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: 6.0,
                        radiusY: 6.0,
                    };
                    if is_h || is_p || hc {
                        let fill = if !enabled {
                            if hc { pal.bg } else { rgba(0, 0, 0, 0.0) }
                        } else if is_p {
                            pal.ctrl_pressed
                        } else if is_h {
                            pal.ctrl_hover
                        } else {
                            pal.bg
                        };
                        if fill.a > 0.0 {
                            p.brush.SetColor(&fill);
                            p.target.FillRoundedRectangle(&rr, &p.brush);
                        }
                    }
                    if focused || hc {
                        p.brush.SetColor(&if focused {
                            if hc && (is_h || is_p) {
                                pal.accent_text
                            } else {
                                focus_ring
                            }
                        } else if enabled {
                            pal.text
                        } else {
                            pal.disabled
                        });
                        p.target.DrawRoundedRectangle(
                            &rr,
                            &p.brush,
                            if focused { 1.5 } else { 1.0 },
                            None,
                        );
                    }
                    p.brush.SetColor(&if !enabled {
                        pal.disabled
                    } else if hc && (is_h || is_p) {
                        pal.accent_text
                    } else if is_h || is_p {
                        pal.text
                    } else {
                        pal.muted
                    });
                    i18n::with_wide(key, |lw| {
                        p.target.DrawText(
                            lw,
                            &p.pill_fmt,
                            &r,
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
                };

                // Helper: draw primary/standard pill button (Add / Done) via zero-alloc i18n lookup
                let draw_pill_key = |p: &mut DialogPainter,
                                     r: D2D_RECT_F,
                                     key: &str,
                                     hit_id: Hit,
                                     enabled: bool,
                                     primary: bool,
                                     focused: bool| {
                    let is_h = enabled && hover == Some(hit_id);
                    let is_p = enabled && pressed == Some(hit_id) && is_h;
                    let fill = if !enabled {
                        pal.ctrl_disabled
                    } else if primary {
                        if hc {
                            pal.accent
                        } else if is_p {
                            rgba(
                                (pal.accent.r * 215.0) as u8,
                                (pal.accent.g * 215.0) as u8,
                                (pal.accent.b * 215.0) as u8,
                                1.0,
                            )
                        } else if is_h {
                            rgba(
                                (pal.accent.r * 235.0) as u8,
                                (pal.accent.g * 235.0) as u8,
                                (pal.accent.b * 235.0) as u8,
                                1.0,
                            )
                        } else {
                            pal.accent
                        }
                    } else if is_p {
                        pal.ctrl_pressed
                    } else if is_h {
                        pal.ctrl_hover
                    } else {
                        pal.ctrl_bg
                    };
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: 7.0,
                        radiusY: 7.0,
                    };
                    p.brush.SetColor(&fill);
                    p.target.FillRoundedRectangle(&rr, &p.brush);
                    let on_hl = enabled && (primary || is_h || is_p);
                    p.brush.SetColor(&if focused {
                        if hc && on_hl { pal.text } else { focus_ring }
                    } else if !enabled {
                        pal.border_muted
                    } else if primary {
                        if hc { pal.text } else { pal.accent }
                    } else if is_h {
                        if hc { pal.text } else { rgba(72, 72, 86, 1.0) }
                    } else {
                        pal.card_border
                    });
                    p.target.DrawRoundedRectangle(
                        &rr,
                        &p.brush,
                        if focused { 1.6 } else { 1.0 },
                        None,
                    );
                    p.brush.SetColor(&if !enabled {
                        pal.disabled
                    } else if primary || (hc && (is_h || is_p)) {
                        pal.accent_text
                    } else {
                        pal.btn_text
                    });
                    i18n::with_wide(key, |lw| {
                        p.target.DrawText(
                            lw,
                            &p.pill_fmt,
                            &r,
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
                };

                // Row 1: Service selector + Source language selector (NO duplicate page heading!)
                p.brush.SetColor(&pal.muted);
                i18n::with_wide("translate-field-service", |w| {
                    p.target.DrawText(
                        w,
                        &p.field_fmt,
                        &service_label_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                });
                i18n::with_wide("translate-field-source", |w| {
                    p.target.DrawText(
                        w,
                        &p.field_fmt,
                        &source_label_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                });

                draw_dropdown(
                    p,
                    service_drop_rect(rtl),
                    st.active.label(),
                    Hit::ServiceDrop,
                    true,
                    st.open_dropdown == Some(OpenDropdown::Service),
                    focus == Some(FocusTarget::ServiceDrop),
                );
                let eff_source = if st.active.uses_source() && st.active.supports_source(st.source) {
                    st.source
                } else {
                    TRANSLATE_AUTO_TAG
                };
                let src_text = source_label(eff_source);
                draw_dropdown(
                    p,
                    source_drop_rect(rtl),
                    &src_text,
                    Hit::SourceDrop,
                    st.active.uses_source(),
                    st.open_dropdown == Some(OpenDropdown::Source),
                    focus == Some(FocusTarget::SourceDrop),
                );

                // Optional inline Add Custom Service card (smooth accordion expand/collapse)
                let custom_p = custom_anim_value(&st, Instant::now());
                let vis_bar_y = targets_bar_y_at(custom_p);
                let lt = vis_bar_y + 34.0;
                if custom_p > 0.001 {
                    let cr = custom_card_rect();
                    let card_animating = custom_p < 0.999;
                    let card_clip = rect(
                        cr.left - 2.0,
                        cr.top - 1.0,
                        cr.right + 2.0,
                        cr.top + (cr.bottom - cr.top) * custom_p + 2.0,
                    );
                    if card_animating {
                        p.target
                            .PushAxisAlignedClip(&card_clip, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                    }
                    let card_layer = if card_animating
                        && let Some(lay) = p.drop_layer.as_ref()
                    {
                        let params = D2D1_LAYER_PARAMETERS {
                            contentBounds: card_clip,
                            geometricMask: std::mem::ManuallyDrop::new(None),
                            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                            maskTransform: Matrix3x2::identity(),
                            opacity: (0.2 + 0.8 * custom_p).clamp(0.0, 1.0),
                            opacityBrush: std::mem::ManuallyDrop::new(None),
                            layerOptions: D2D1_LAYER_OPTIONS_NONE,
                        };
                        p.target.PushLayer(&params, lay);
                        true
                    } else {
                        false
                    };
                    let card_rr = D2D1_ROUNDED_RECT {
                        rect: cr,
                        radiusX: 10.0,
                        radiusY: 10.0,
                    };
                    p.brush.SetColor(&pal.card_bg);
                    p.target.FillRoundedRectangle(&card_rr, &p.brush);
                    p.brush.SetColor(&pal.card_border);
                    p.target.DrawRoundedRectangle(&card_rr, &p.brush, 1.0, None);

                    p.brush.SetColor(&pal.text);
                    i18n::with_wide("translate-add-custom", |w| {
                        p.target.DrawText(
                            w,
                            &p.row_fmt,
                            &custom_heading_rect(rtl),
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
                    p.brush.SetColor(&pal.muted);
                    let cnt_str = format!(
                        "\u{200E}{} / {}\u{200E}",
                        st.customs.len(),
                        text::MAX_CUSTOM_TRANSLATORS
                    );
                    let cnt_w = fill_wide(&mut p.wide_buf, &cnt_str);
                    p.target.DrawText(
                        cnt_w,
                        &p.hint_end_fmt,
                        &custom_count_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );

                    // Shared DirectWrite text input renderer (identical caret/RTL/HC behavior)
                    let draw_input = |p: &mut DialogPainter,
                                      r: D2D_RECT_F,
                                      input: &TextInput,
                                      placeholder: &str,
                                      focused: bool,
                                      hovered: bool,
                                      is_url: bool| {
                        let mut ctx = TextInputDrawCtx {
                            target: &p.target,
                            brush: &p.brush,
                            write: &p.write,
                            display_fmt: if is_url { &p.url_fmt } else { &p.row_fmt },
                            edit_fmt: if is_url {
                                &p.url_edit_fmt
                            } else {
                                &p.row_edit_fmt
                            },
                            wide_buf: &mut p.wide_buf,
                            pal: &pal,
                            focus_ring,
                        };
                        draw_dialog_text_input(
                            &mut ctx,
                            r,
                            input,
                            placeholder,
                            focused,
                            hovered,
                            rtl,
                            is_url,
                        );
                    };

                    let name_ph = i18n::t("translate-custom-name-placeholder");
                    draw_input(
                        p,
                        custom_name_rect(rtl),
                        &st.name_input,
                        &name_ph,
                        focus == Some(FocusTarget::CustomName),
                        hover == Some(Hit::CustomName),
                        false,
                    );
                    p.brush.SetColor(&pal.muted);
                    let url_hint = isolate_translate_tokens(&i18n::t("translate-custom-url-hint"));
                    let uh_w = fill_wide(&mut p.wide_buf, &url_hint);
                    p.target.DrawText(
                        uh_w,
                        &p.hint_fmt,
                        &custom_url_hint_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                    draw_input(
                        p,
                        custom_url_rect(rtl),
                        &st.url_input,
                        "https://example.com/?from={from}&to={to}&text={text}",
                        focus == Some(FocusTarget::CustomUrl),
                        hover == Some(Hit::CustomUrl),
                        true,
                    );
                    draw_ghost_key(
                        p,
                        custom_cancel_rect(rtl),
                        "installer-cancel-btn",
                        Hit::CustomCancel,
                        true,
                        focus == Some(FocusTarget::CustomCancel),
                    );
                    draw_pill_key(
                        p,
                        custom_add_rect(rtl),
                        "search-picker-add",
                        Hit::CustomAdd,
                        st.customs.len() < text::MAX_CUSTOM_TRANSLATORS,
                        true,
                        focus == Some(FocusTarget::CustomAdd),
                    );
                    let (status_str, status_color) = if let Some(ek) = st.error_key {
                        (isolate_translate_tokens(&i18n::t(ek)), pal.error_text)
                    } else {
                        (
                            isolate_translate_tokens(&i18n::t("search-picker-https-note")),
                            pal.muted,
                        )
                    };
                    p.brush.SetColor(&status_color);
                    let sw = fill_wide(&mut p.wide_buf, &status_str);
                    p.target.DrawText(
                        sw,
                        &p.hint_fmt,
                        &custom_status_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                    if card_layer {
                        p.target.PopLayer();
                    }
                    if card_animating {
                        p.target.PopAxisAlignedClip();
                    }
                }

                // Row 2: Calm Target Languages bar (Label + 1 Filter Dropdown + Borderless Reset)
                p.brush.SetColor(&pal.muted);
                let tgt_label = if st.active.uses_target() {
                    format!(
                        "{} \u{200E}({})\u{200E}",
                        i18n::t("translate-field-targets"),
                        st.targets.len()
                    )
                } else {
                    i18n::t("translate-field-targets")
                };
                let tl_w = fill_wide(&mut p.wide_buf, &tgt_label);
                p.target.DrawText(
                    tl_w,
                    &p.field_fmt,
                    &targets_label_rect_at(vis_bar_y, rtl),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                let flt_lbl = filter_label(st.filter, st.targets.len());
                draw_dropdown(
                    p,
                    filter_drop_rect_at(vis_bar_y, rtl),
                    &flt_lbl,
                    Hit::FilterDrop,
                    st.active.uses_target(),
                    st.open_dropdown == Some(OpenDropdown::Filter),
                    focus == Some(FocusTarget::FilterDrop),
                );
                draw_ghost_key(
                    p,
                    reset_rect_at(vis_bar_y, rtl),
                    "picker-reset-order",
                    Hit::Reset,
                    !st.is_default,
                    focus == Some(FocusTarget::Reset),
                );

                // Target Languages List Card
                let list_rr = D2D1_ROUNDED_RECT {
                    rect: rect(LIST_LEFT, lt, LIST_RIGHT, LIST_BOTTOM),
                    radiusX: 10.0,
                    radiusY: 10.0,
                };
                p.brush.SetColor(&pal.card_bg);
                p.target.FillRoundedRectangle(&list_rr, &p.brush);
                p.brush.SetColor(&pal.card_border);
                p.target.DrawRoundedRectangle(&list_rr, &p.brush, 1.0, None);

                if !st.active.uses_target() {
                    p.brush.SetColor(&pal.muted);
                    i18n::with_wide("translate-custom-no-target-hint", |w| {
                        p.target.DrawText(
                            w,
                            &p.center_muted_fmt,
                            &rect(LIST_LEFT + 24.0, lt + 20.0, LIST_RIGHT - 24.0, LIST_BOTTOM - 20.0),
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
                } else {
                    p.target.PushAxisAlignedClip(
                        &rect(LIST_LEFT + 2.0, lt + 6.0, LIST_RIGHT - 2.0, LIST_BOTTOM - 6.0),
                        D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    );
                    let multi_selected = st.targets.len() > 1;
                    for (pos, &row_kind) in st.rows.iter().enumerate() {
                        let (row, up, down) = row_rects(pos, scroll, lt, rtl);
                        if row.bottom < lt || row.top > LIST_BOTTOM {
                            continue;
                        }
                        let tag = row_kind.tag();
                        let resolved = row_kind.resolved_bcp47();
                        let supported = st.active.supports(resolved);
                        let rank = st.targets.iter().position(|&t| t == tag);
                        let is_selected = rank.is_some();
                        let row_hovered = st.open_dropdown.is_none()
                            && matches!(
                                hover,
                                Some(Hit::RowToggle(i) | Hit::RowUp(i) | Hit::RowDown(i)) if i == pos
                            );
                        let row_focused = focus == Some(FocusTarget::List(pos));

                        if row_hovered && (supported || is_selected) {
                            p.brush.SetColor(&pal.row_hover);
                            p.target.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: row,
                                    radiusX: 7.0,
                                    radiusY: 7.0,
                                },
                                &p.brush,
                            );
                        }
                        if row_focused {
                            p.brush.SetColor(&if hc && row_hovered {
                                pal.accent_text
                            } else {
                                focus_ring
                            });
                            p.target.DrawRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: rect(
                                        row.left + 0.8,
                                        row.top + 0.8,
                                        row.right - 0.8,
                                        row.bottom - 0.8,
                                    ),
                                    radiusX: 7.0,
                                    radiusY: 7.0,
                                },
                                &p.brush,
                                1.5,
                                None,
                            );
                        }

                        // Checkbox
                        let cb_size = 16.0;
                        let cb_top = row.top + (ROW_H - cb_size) * 0.5;
                        let cb_left = if rtl {
                            row.right - 10.0 - cb_size
                        } else {
                            row.left + 10.0
                        };
                        let cb_rr = D2D1_ROUNDED_RECT {
                            rect: rect(cb_left, cb_top, cb_left + cb_size, cb_top + cb_size),
                            radiusX: 4.0,
                            radiusY: 4.0,
                        };
                        if is_selected {
                            let (cb_fill, cb_mark) = if hc && row_hovered {
                                (pal.bg, pal.text)
                            } else if supported {
                                (pal.accent, pal.accent_text)
                            } else if hc {
                                (pal.disabled, pal.bg)
                            } else {
                                (rgba(140, 102, 42, 1.0), rgba(16, 16, 20, 1.0))
                            };
                            p.brush.SetColor(&cb_fill);
                            p.target.FillRoundedRectangle(&cb_rr, &p.brush);
                            if hc {
                                p.brush.SetColor(&if row_hovered {
                                    pal.accent_text
                                } else {
                                    pal.text
                                });
                                p.target.DrawRoundedRectangle(&cb_rr, &p.brush, 1.0, None);
                            }
                            p.brush.SetColor(&cb_mark);
                            p.target.DrawLine(
                                Vector2 { X: cb_left + 3.5, Y: cb_top + 8.3 },
                                Vector2 { X: cb_left + 6.8, Y: cb_top + 11.6 },
                                &p.brush,
                                1.8,
                                Some(&p.stroke_round),
                            );
                            p.target.DrawLine(
                                Vector2 { X: cb_left + 6.8, Y: cb_top + 11.6 },
                                Vector2 { X: cb_left + 12.6, Y: cb_top + 4.8 },
                                &p.brush,
                                1.8,
                                Some(&p.stroke_round),
                            );
                        } else {
                            p.brush
                                .SetColor(&if hc { pal.bg } else { rgba(16, 16, 22, 1.0) });
                            p.target.FillRoundedRectangle(&cb_rr, &p.brush);
                            p.brush.SetColor(&if hc {
                                if !supported {
                                    pal.disabled
                                } else if row_hovered {
                                    pal.accent_text
                                } else {
                                    pal.text
                                }
                            } else if !supported {
                                rgba(40, 40, 48, 1.0)
                            } else if row_hovered {
                                rgba(116, 116, 130, 1.0)
                            } else {
                                rgba(64, 64, 76, 1.0)
                            });
                            p.target.DrawRoundedRectangle(&cb_rr, &p.brush, 1.1, None);
                        }

                        // Minimal borderless reorder chevrons (pill ONLY on hover/press or HC)
                        let show_arrows = is_selected && multi_selected;
                        let mut trailing_bound = if rtl { row.left + 8.0 } else { row.right - 8.0 };
                        if show_arrows {
                            let rank_idx = rank.unwrap_or(0);
                            for (btn_rect, is_up, enabled, hit_id) in [
                                (up, true, rank_idx > 0, Hit::RowUp(pos)),
                                (down, false, rank_idx + 1 < st.targets.len(), Hit::RowDown(pos)),
                            ] {
                                let is_h = enabled && st.open_dropdown.is_none() && hover == Some(hit_id);
                                let is_p = enabled && pressed == Some(hit_id) && is_h;
                                if is_h || is_p || hc {
                                    let btn_rr = D2D1_ROUNDED_RECT {
                                        rect: btn_rect,
                                        radiusX: 5.0,
                                        radiusY: 5.0,
                                    };
                                    let fill = if hc {
                                        if enabled && (is_h || is_p) && !row_hovered {
                                            pal.accent
                                        } else {
                                            pal.bg
                                        }
                                    } else if is_p {
                                        pal.ctrl_pressed
                                    } else {
                                        pal.ctrl_hover
                                    };
                                    p.brush.SetColor(&fill);
                                    p.target.FillRoundedRectangle(&btn_rr, &p.brush);
                                    if hc {
                                        p.brush.SetColor(&if !enabled {
                                            pal.disabled
                                        } else if row_hovered {
                                            pal.accent_text
                                        } else {
                                            pal.text
                                        });
                                        p.target.DrawRoundedRectangle(&btn_rr, &p.brush, 1.0, None);
                                    }
                                }
                                p.brush.SetColor(&if !enabled {
                                    if hc { pal.disabled } else { rgba(52, 52, 62, 1.0) }
                                } else if hc {
                                    if is_h && !row_hovered {
                                        pal.accent_text
                                    } else {
                                        pal.text
                                    }
                                } else if is_h {
                                    pal.text
                                } else {
                                    pal.muted
                                });
                                let cx = (btn_rect.left + btn_rect.right) * 0.5;
                                let cy = (btn_rect.top + btn_rect.bottom) * 0.5;
                                let dy = if is_up { -2.2 } else { 2.2 };
                                p.target.DrawLine(
                                    Vector2 { X: cx - 3.8, Y: cy - dy },
                                    Vector2 { X: cx, Y: cy + dy },
                                    &p.brush,
                                    1.45,
                                    Some(&p.stroke_round),
                                );
                                p.target.DrawLine(
                                    Vector2 { X: cx, Y: cy + dy },
                                    Vector2 { X: cx + 3.8, Y: cy - dy },
                                    &p.brush,
                                    1.45,
                                    Some(&p.stroke_round),
                                );
                            }
                            trailing_bound = if rtl { up.right + 6.0 } else { up.left - 6.0 };
                        }

                        // Unsupported badge or Order rank badge
                        if !supported {
                            let badge_w = 124.0;
                            let badge_h = 20.0;
                            let badge_top = row.top + (ROW_H - badge_h) * 0.5;
                            let badge_rc = if rtl {
                                rect(trailing_bound, badge_top, trailing_bound + badge_w, badge_top + badge_h)
                            } else {
                                rect(trailing_bound - badge_w, badge_top, trailing_bound, badge_top + badge_h)
                            };
                            let badge_rr = D2D1_ROUNDED_RECT {
                                rect: badge_rc,
                                radiusX: 5.0,
                                radiusY: 5.0,
                            };
                            p.brush.SetColor(&if hc {
                                pal.badge_bg
                            } else if is_selected {
                                rgba(62, 42, 16, 1.0)
                            } else {
                                rgba(24, 24, 30, 1.0)
                            });
                            p.target.FillRoundedRectangle(&badge_rr, &p.brush);
                            if hc {
                                p.brush.SetColor(&if is_selected { pal.text } else { pal.disabled });
                                p.target.DrawRoundedRectangle(&badge_rr, &p.brush, 1.0, None);
                            }
                            p.brush.SetColor(&if hc {
                                if is_selected { pal.text } else { pal.disabled }
                            } else if is_selected {
                                warn_ink
                            } else {
                                pal.muted
                            });
                            i18n::with_wide("translate-picker-unsupported", |uw| {
                                p.target.DrawText(
                                    uw,
                                    &p.badge_fmt,
                                    &badge_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            });
                            trailing_bound = if rtl {
                                badge_rc.right + 6.0
                            } else {
                                badge_rc.left - 6.0
                            };
                        } else if let Some(rank_idx) = rank
                            && multi_selected
                        {
                            let badge_w = 24.0;
                            let badge_h = 20.0;
                            let badge_top = row.top + (ROW_H - badge_h) * 0.5;
                            let badge_rc = if rtl {
                                rect(trailing_bound, badge_top, trailing_bound + badge_w, badge_top + badge_h)
                            } else {
                                rect(trailing_bound - badge_w, badge_top, trailing_bound, badge_top + badge_h)
                            };
                            let badge_rr = D2D1_ROUNDED_RECT {
                                rect: badge_rc,
                                radiusX: 5.0,
                                radiusY: 5.0,
                            };
                            p.brush.SetColor(&pal.badge_bg);
                            p.target.FillRoundedRectangle(&badge_rr, &p.brush);
                            if hc {
                                p.brush.SetColor(&pal.text);
                                p.target.DrawRoundedRectangle(&badge_rr, &p.brush, 1.0, None);
                            }
                            p.brush.SetColor(&if hc { pal.text } else { pal.muted });
                            let num_str = (rank_idx + 1).to_string();
                            let nw = fill_wide(&mut p.wide_buf, &num_str);
                            p.target.DrawText(
                                nw,
                                &p.badge_fmt,
                                &badge_rc,
                                &p.brush,
                                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                DWRITE_MEASURING_MODE_NATURAL,
                            );
                            trailing_bound = if rtl {
                                badge_rc.right + 6.0
                            } else {
                                badge_rc.left - 6.0
                            };
                        }

                        // Tag / resolved locale hint (zero heap allocation for Locale rows)
                        let tag_w = if matches!(row_kind, RowKind::Auto) { 108.0 } else { 64.0 };
                        let tag_rc = if rtl {
                            rect(trailing_bound, row.top, trailing_bound + tag_w, row.bottom)
                        } else {
                            rect(trailing_bound - tag_w, row.top, trailing_bound, row.bottom)
                        };
                        p.brush.SetColor(&if !supported {
                            if hc { pal.disabled } else { rgba(74, 74, 86, 1.0) }
                        } else if hc && row_hovered {
                            pal.accent_text
                        } else {
                            pal.muted
                        });
                        match row_kind {
                            RowKind::Auto => {
                                let act = i18n::active();
                                p.wide_buf.clear();
                                p.wide_buf.extend(act.autonym.encode_utf16());
                                p.wide_buf.extend(" · ".encode_utf16());
                                p.wide_buf.extend(act.tag.encode_utf16());
                                p.target.DrawText(
                                    &p.wide_buf,
                                    &p.tag_fmt,
                                    &tag_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            }
                            RowKind::Locale(idx) => {
                                let tw = fill_wide(&mut p.wide_buf, SUPPORTED_LOCALES[idx].tag);
                                p.target.DrawText(
                                    tw,
                                    &p.tag_fmt,
                                    &tag_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            }
                        }

                        // Language name (zero heap allocation on every visible row)
                        let (lbl_left, lbl_right) = if rtl {
                            (tag_rc.right + 6.0, cb_left - 10.0)
                        } else {
                            (cb_left + cb_size + 10.0, tag_rc.left - 6.0)
                        };
                        p.brush.SetColor(&if !supported {
                            if hc { pal.disabled } else { rgba(96, 96, 108, 1.0) }
                        } else if hc && row_hovered {
                            pal.accent_text
                        } else if is_selected || hc {
                            pal.text
                        } else {
                            rgba(210, 210, 220, 1.0)
                        });
                        let name_rc = rect(lbl_left, row.top, lbl_right, row.bottom);
                        match row_kind {
                            RowKind::Auto => {
                                i18n::with_wide("translate-target-auto", |nw| {
                                    p.target.DrawText(
                                        nw,
                                        &p.row_fmt,
                                        &name_rc,
                                        &p.brush,
                                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                        DWRITE_MEASURING_MODE_NATURAL,
                                    );
                                });
                            }
                            RowKind::Locale(idx) => {
                                let nw = fill_wide(&mut p.wide_buf, SUPPORTED_LOCALES[idx].autonym);
                                p.target.DrawText(
                                    nw,
                                    &p.row_fmt,
                                    &name_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            }
                        }
                    }
                    p.target.PopAxisAlignedClip();

                    // Minimal Direct2D scrollbar
                    if max_scroll(st.rows.len(), lt) > 0.0 {
                        let (_, _, thumb_top, thumb_h) = thumb_metrics(scroll, st.rows.len(), lt);
                        let sb_x = if rtl { LIST_LEFT + 5.0 } else { LIST_RIGHT - 9.0 };
                        let thumb_active = hover == Some(Hit::Thumb) || dragging;
                        draw_dialog_scrollbar(
                            &p.target,
                            &p.brush,
                            sb_x,
                            thumb_top,
                            thumb_h,
                            thumb_active,
                            &pal,
                        );
                    }
                }

                // Footer hint + Done button
                let hint_clickable = st.active.uses_target()
                    && st.unsupported_selected > 0
                    && st.filter != FilterMode::SelectedOnly;
                let (hint_text, hint_color) = if !st.active.uses_target() {
                    let summary = match &st.active {
                        ActiveTranslator::Custom { custom, .. } => {
                            let host = domain_hint(&custom.template);
                            if host.is_empty() {
                                custom.name.clone()
                            } else {
                                format!("{} · \u{2066}{host}\u{2069}", custom.name)
                            }
                        }
                        ActiveTranslator::Builtin(bp) => bp.label().to_owned(),
                    };
                    (summary, pal.muted)
                } else if st.unsupported_selected > 0 {
                    (
                        i18n::t_args(
                            "translate-picker-hint-unsupported",
                            &[("count", FluentValue::from(st.unsupported_selected))],
                        ),
                        if hover == Some(Hit::FooterHint) && !hc {
                            rgba(255, 212, 128, 1.0)
                        } else {
                            warn_ink
                        },
                    )
                } else if st.effective_count == 0 {
                    (i18n::t("translate-picker-hint-none"), pal.muted)
                } else if st.effective_count == 1 {
                    (i18n::t("translate-picker-hint-direct"), pal.muted)
                } else {
                    (
                        i18n::t_args(
                            "translate-picker-hint-menu",
                            &[("count", FluentValue::from(st.effective_count))],
                        ),
                        pal.muted,
                    )
                };
                let hr = hint_rect(rtl);
                if hint_clickable && hover == Some(Hit::FooterHint) {
                    p.brush.SetColor(&if hc { pal.accent } else { pal.row_hover });
                    p.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect(hr.left - 4.0, hr.top + 2.0, hr.right, hr.bottom - 2.0),
                            radiusX: 6.0,
                            radiusY: 6.0,
                        },
                        &p.brush,
                    );
                }
                p.brush.SetColor(&if hint_clickable && hc && hover == Some(Hit::FooterHint) {
                    pal.accent_text
                } else {
                    hint_color
                });
                let hw = fill_wide(&mut p.wide_buf, &hint_text);
                p.target.DrawText(
                    hw,
                    &p.hint_fmt,
                    &hr,
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                draw_pill_key(
                    p,
                    done_rect(rtl),
                    "picker-done",
                    Hit::Done,
                    true,
                    false,
                    focus == Some(FocusTarget::Done),
                );

                // Floating dropdown overlay (rendered LAST with smooth height expand/collapse + fade)
                if let Some(open) = st.drop_visual {
                    let anim_p = dropdown_anim_value(&st, Instant::now());
                    let animating = anim_p < 0.999;
                    let target_popup = match open {
                        OpenDropdown::Service => service_popup_rect(st.customs.len(), rtl),
                        OpenDropdown::Source => source_popup_rect(rtl),
                        OpenDropdown::Filter => filter_popup_rect(st.show_add_custom, rtl),
                    };
                    let mut pushed_clip = false;
                    let pushed_layer = if animating {
                        let reveal_h = ((target_popup.bottom - target_popup.top) * anim_p).max(1.0);
                        let clip_rc = rect(
                            target_popup.left - 4.0,
                            target_popup.top - 2.0,
                            target_popup.right + 4.0,
                            target_popup.top + reveal_h + 6.0,
                        );
                        p.target
                            .PushAxisAlignedClip(&clip_rc, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                        pushed_clip = true;
                        let slide_y = -6.0 * (1.0 - anim_p);
                        p.target.SetTransform(&Matrix3x2 {
                            M11: scale,
                            M22: scale,
                            M32: slide_y * scale,
                            ..Default::default()
                        });
                        if let Some(lay) = p.drop_layer.as_ref() {
                            let params = D2D1_LAYER_PARAMETERS {
                                contentBounds: rect(0.0, 0.0, LOGICAL_W as f32, LOGICAL_H as f32),
                                geometricMask: std::mem::ManuallyDrop::new(None),
                                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                                maskTransform: Matrix3x2::identity(),
                                opacity: (0.25 + 0.75 * anim_p).clamp(0.0, 1.0),
                                opacityBrush: std::mem::ManuallyDrop::new(None),
                                layerOptions: D2D1_LAYER_OPTIONS_NONE,
                            };
                            p.target.PushLayer(&params, lay);
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    let draw_popup_frame = |p: &mut DialogPainter, popup: D2D_RECT_F| {
                        // Subtle outer shadow halo
                        if !hc {
                            p.brush.SetColor(&rgba(0, 0, 0, 0.55));
                            p.target.FillRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: rect(
                                        popup.left - 2.0,
                                        popup.top + 2.0,
                                        popup.right + 2.0,
                                        popup.bottom + 4.0,
                                    ),
                                    radiusX: 10.0,
                                    radiusY: 10.0,
                                },
                                &p.brush,
                            );
                        }
                        let rr = D2D1_ROUNDED_RECT {
                            rect: popup,
                            radiusX: 8.0,
                            radiusY: 8.0,
                        };
                        p.brush.SetColor(&if hc { pal.bg } else { rgba(18, 18, 24, 1.0) });
                        p.target.FillRoundedRectangle(&rr, &p.brush);
                        p.brush.SetColor(&if hc { pal.text } else { rgba(56, 56, 70, 1.0) });
                        p.target.DrawRoundedRectangle(&rr, &p.brush, 1.0, None);
                    };

                    let draw_check_mark = |p: &mut DialogPainter, r: D2D_RECT_F, color: D2D1_COLOR_F| {
                        let cx = if rtl { r.right - 14.0 } else { r.left + 14.0 };
                        let cy = (r.top + r.bottom) * 0.5;
                        p.brush.SetColor(&color);
                        p.target.DrawLine(
                            Vector2 { X: cx - 4.0, Y: cy + 0.5 },
                            Vector2 { X: cx - 1.2, Y: cy + 3.4 },
                            &p.brush,
                            1.7,
                            Some(&p.stroke_round),
                        );
                        p.target.DrawLine(
                            Vector2 { X: cx - 1.2, Y: cy + 3.4 },
                            Vector2 { X: cx + 4.2, Y: cy - 3.2 },
                            &p.brush,
                            1.7,
                            Some(&p.stroke_round),
                        );
                    };

                    match open {
                        OpenDropdown::Service => {
                            let popup = service_popup_rect(st.customs.len(), rtl);
                            draw_popup_frame(p, popup);
                            let (builtins, customs, add_rc) =
                                service_popup_row_rects(popup, st.customs.len(), rtl);
                            let active_svc = st.active.service_id();

                            for (i, r) in builtins.into_iter().enumerate() {
                                let prov = TRANSLATE_PROVIDERS[i];
                                let is_cur = active_svc == TranslateService::Builtin(prov);
                                let is_hl = hover == Some(Hit::DropServiceBuiltin(i))
                                    || st.drop_hover_idx == Some(i);
                                if is_hl {
                                    p.brush.SetColor(&pal.row_hover);
                                    p.target.FillRoundedRectangle(
                                        &D2D1_ROUNDED_RECT { rect: r, radiusX: 6.0, radiusY: 6.0 },
                                        &p.brush,
                                    );
                                }
                                let ink = if hc && is_hl {
                                    pal.accent_text
                                } else if is_cur || hc {
                                    pal.text
                                } else {
                                    rgba(218, 218, 228, 1.0)
                                };
                                if is_cur {
                                    draw_check_mark(
                                        p,
                                        r,
                                        if hc && is_hl { pal.accent_text } else { pal.accent },
                                    );
                                }
                                let text_rc = if rtl {
                                    rect(r.left + 8.0, r.top, r.right - 26.0, r.bottom)
                                } else {
                                    rect(r.left + 26.0, r.top, r.right - 8.0, r.bottom)
                                };
                                p.brush.SetColor(&ink);
                                let lw = fill_wide(&mut p.wide_buf, prov.label());
                                p.target.DrawText(
                                    lw,
                                    &p.row_fmt,
                                    &text_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            }

                            for (i, (r, del_rc)) in customs.into_iter().enumerate() {
                                let item = &st.customs[i];
                                let is_cur = active_svc == TranslateService::Custom(i);
                                let del_hover = hover == Some(Hit::DropServiceDelete(i));
                                let is_hl = hover == Some(Hit::DropServiceCustom(i))
                                    || del_hover
                                    || st.drop_hover_idx == Some(TRANSLATE_PROVIDERS.len() + i);
                                if is_hl {
                                    p.brush.SetColor(&pal.row_hover);
                                    p.target.FillRoundedRectangle(
                                        &D2D1_ROUNDED_RECT { rect: r, radiusX: 6.0, radiusY: 6.0 },
                                        &p.brush,
                                    );
                                }
                                if is_cur {
                                    draw_check_mark(
                                        p,
                                        r,
                                        if hc && is_hl { pal.accent_text } else { pal.accent },
                                    );
                                }
                                let label = {
                                    let host = domain_hint(&item.template);
                                    if host.is_empty() {
                                        item.name.clone()
                                    } else {
                                        format!("{} · {host}", item.name)
                                    }
                                };
                                let text_rc = if rtl {
                                    rect(del_rc.right + 4.0, r.top, r.right - 26.0, r.bottom)
                                } else {
                                    rect(r.left + 26.0, r.top, del_rc.left - 4.0, r.bottom)
                                };
                                p.brush.SetColor(&if hc && is_hl {
                                    pal.accent_text
                                } else {
                                    pal.text
                                });
                                let lw = fill_wide(&mut p.wide_buf, &label);
                                p.target.DrawText(
                                    lw,
                                    &p.row_fmt,
                                    &text_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                                // Delete × icon on custom service row
                                if del_hover {
                                    p.brush.SetColor(&if hc {
                                        pal.bg
                                    } else {
                                        rgba(96, 28, 32, 1.0)
                                    });
                                    p.target.FillRoundedRectangle(
                                        &D2D1_ROUNDED_RECT {
                                            rect: del_rc,
                                            radiusX: 4.0,
                                            radiusY: 4.0,
                                        },
                                        &p.brush,
                                    );
                                }
                                p.brush.SetColor(&if hc {
                                    if del_hover { pal.text } else if is_hl { pal.accent_text } else { pal.text }
                                } else if del_hover {
                                    rgba(255, 165, 165, 1.0)
                                } else {
                                    pal.muted
                                });
                                let cx = (del_rc.left + del_rc.right) * 0.5;
                                let cy = (del_rc.top + del_rc.bottom) * 0.5;
                                p.target.DrawLine(
                                    Vector2 { X: cx - 3.2, Y: cy - 3.2 },
                                    Vector2 { X: cx + 3.2, Y: cy + 3.2 },
                                    &p.brush,
                                    1.35,
                                    Some(&p.stroke_round),
                                );
                                p.target.DrawLine(
                                    Vector2 { X: cx + 3.2, Y: cy - 3.2 },
                                    Vector2 { X: cx - 3.2, Y: cy + 3.2 },
                                    &p.brush,
                                    1.35,
                                    Some(&p.stroke_round),
                                );
                            }

                            // Divider + Add custom service row
                            let div_y = add_rc.top - 2.5;
                            p.brush.SetColor(&pal.card_border);
                            p.target.DrawLine(
                                Vector2 { X: popup.left + 8.0, Y: div_y },
                                Vector2 { X: popup.right - 8.0, Y: div_y },
                                &p.brush,
                                1.0,
                                None,
                            );
                            let can_add = st.customs.len() < text::MAX_CUSTOM_TRANSLATORS;
                            let add_hl = can_add
                                && (hover == Some(Hit::DropServiceAddCustom)
                                    || st.drop_hover_idx
                                        == Some(TRANSLATE_PROVIDERS.len() + st.customs.len()));
                            if add_hl {
                                p.brush.SetColor(&pal.row_hover);
                                p.target.FillRoundedRectangle(
                                    &D2D1_ROUNDED_RECT { rect: add_rc, radiusX: 6.0, radiusY: 6.0 },
                                    &p.brush,
                                );
                            }
                            let add_ink = if !can_add {
                                pal.disabled
                            } else if hc && add_hl {
                                pal.accent_text
                            } else if hc {
                                pal.text
                            } else {
                                pal.accent
                            };
                            // Crisp vector + icon
                            let px_c = if rtl { add_rc.right - 14.0 } else { add_rc.left + 14.0 };
                            let py_c = (add_rc.top + add_rc.bottom) * 0.5;
                            p.brush.SetColor(&add_ink);
                            p.target.DrawLine(
                                Vector2 { X: px_c - 4.0, Y: py_c },
                                Vector2 { X: px_c + 4.0, Y: py_c },
                                &p.brush,
                                1.5,
                                Some(&p.stroke_round),
                            );
                            p.target.DrawLine(
                                Vector2 { X: px_c, Y: py_c - 4.0 },
                                Vector2 { X: px_c, Y: py_c + 4.0 },
                                &p.brush,
                                1.5,
                                Some(&p.stroke_round),
                            );
                            let add_text_rc = if rtl {
                                rect(add_rc.left + 8.0, add_rc.top, add_rc.right - 26.0, add_rc.bottom)
                            } else {
                                rect(add_rc.left + 26.0, add_rc.top, add_rc.right - 8.0, add_rc.bottom)
                            };
                            i18n::with_wide("translate-add-custom", |w| {
                                p.target.DrawText(
                                    w,
                                    &p.row_fmt,
                                    &add_text_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            });
                        }
                        OpenDropdown::Source => {
                            let popup = source_popup_rect(rtl);
                            draw_popup_frame(p, popup);
                            p.target.PushAxisAlignedClip(
                                &rect(
                                    popup.left + 1.0,
                                    popup.top + 6.0,
                                    popup.right - 1.0,
                                    popup.bottom - 6.0,
                                ),
                                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                            );
                            let total = source_row_count();
                            for idx in 0..total {
                                let top = popup.top + 6.0 + idx as f32 * POPUP_ROW_H - st.source_scroll;
                                let bot = top + POPUP_ROW_H;
                                if bot < popup.top || top > popup.bottom {
                                    continue;
                                }
                                let r = if rtl {
                                    rect(popup.left + SCROLLBAR_W + 2.0, top, popup.right - 5.0, bot)
                                } else {
                                    rect(popup.left + 5.0, top, popup.right - SCROLLBAR_W - 2.0, bot)
                                };
                                let tag = source_item_tag(idx);
                                let supported = source_item_supported(idx, &st.active);
                                let is_cur = st.source == tag;
                                let is_hl = supported
                                    && (hover == Some(Hit::DropSourceItem(idx))
                                        || st.drop_hover_idx == Some(idx));
                                if is_hl {
                                    p.brush.SetColor(&pal.row_hover);
                                    p.target.FillRoundedRectangle(
                                        &D2D1_ROUNDED_RECT { rect: r, radiusX: 6.0, radiusY: 6.0 },
                                        &p.brush,
                                    );
                                }
                                if is_cur {
                                    draw_check_mark(
                                        p,
                                        r,
                                        if hc && is_hl { pal.accent_text } else { pal.accent },
                                    );
                                }
                                let name = source_label(tag);
                                let tag_w = if idx == 0 { 0.0 } else { 52.0 };
                                let (lbl_rc, tag_rc) = if rtl {
                                    (
                                        rect(r.left + tag_w + 6.0, r.top, r.right - 26.0, r.bottom),
                                        rect(r.left + 6.0, r.top, r.left + tag_w + 4.0, r.bottom),
                                    )
                                } else {
                                    (
                                        rect(r.left + 26.0, r.top, r.right - tag_w - 6.0, r.bottom),
                                        rect(r.right - tag_w - 4.0, r.top, r.right - 6.0, r.bottom),
                                    )
                                };
                                p.brush.SetColor(&if !supported {
                                    if hc { pal.disabled } else { rgba(92, 92, 104, 1.0) }
                                } else if hc && is_hl {
                                    pal.accent_text
                                } else if is_cur || hc {
                                    pal.text
                                } else {
                                    rgba(218, 218, 228, 1.0)
                                });
                                let nw = fill_wide(&mut p.wide_buf, &name);
                                p.target.DrawText(
                                    nw,
                                    &p.row_fmt,
                                    &lbl_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                                if idx > 0 {
                                    p.brush.SetColor(&if !supported {
                                        if hc { pal.disabled } else { rgba(70, 70, 82, 1.0) }
                                    } else if hc && is_hl {
                                        pal.accent_text
                                    } else {
                                        pal.muted
                                    });
                                    let tw = fill_wide(&mut p.wide_buf, tag);
                                    p.target.DrawText(
                                        tw,
                                        &p.tag_fmt,
                                        &tag_rc,
                                        &p.brush,
                                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                        DWRITE_MEASURING_MODE_NATURAL,
                                    );
                                }
                            }
                            p.target.PopAxisAlignedClip();
                            if source_max_scroll() > 0.0 {
                                let (_, _, thumb_top, thumb_h) =
                                    source_thumb_metrics(st.source_scroll, popup);
                                let sb_x = if rtl { popup.left + 5.0 } else { popup.right - 9.0 };
                                let active_sb = hover == Some(Hit::DropSourceThumb) || st.source_dragging;
                                draw_dialog_scrollbar(
                                    &p.target,
                                    &p.brush,
                                    sb_x,
                                    thumb_top,
                                    thumb_h,
                                    active_sb,
                                    &pal,
                                );
                            }
                        }
                        OpenDropdown::Filter => {
                            let popup = filter_popup_rect(st.show_add_custom, rtl);
                            draw_popup_frame(p, popup);
                            for (i, &mode) in FILTER_OPTIONS.iter().enumerate() {
                                let y = popup.top + 6.0 + i as f32 * POPUP_ROW_H;
                                let r = rect(popup.left + 5.0, y, popup.right - 5.0, y + POPUP_ROW_H);
                                let is_cur = st.filter == mode;
                                let is_hl = hover == Some(Hit::DropFilterItem(i))
                                    || st.drop_hover_idx == Some(i);
                                if is_hl {
                                    p.brush.SetColor(&pal.row_hover);
                                    p.target.FillRoundedRectangle(
                                        &D2D1_ROUNDED_RECT { rect: r, radiusX: 6.0, radiusY: 6.0 },
                                        &p.brush,
                                    );
                                }
                                if is_cur {
                                    draw_check_mark(
                                        p,
                                        r,
                                        if hc && is_hl { pal.accent_text } else { pal.accent },
                                    );
                                }
                                let text_rc = if rtl {
                                    rect(r.left + 8.0, r.top, r.right - 26.0, r.bottom)
                                } else {
                                    rect(r.left + 26.0, r.top, r.right - 8.0, r.bottom)
                                };
                                p.brush.SetColor(&if hc && is_hl {
                                    pal.accent_text
                                } else if is_cur || hc {
                                    pal.text
                                } else {
                                    rgba(218, 218, 228, 1.0)
                                });
                                let lbl = filter_label(mode, st.targets.len());
                                let lw = fill_wide(&mut p.wide_buf, &lbl);
                                p.target.DrawText(
                                    lw,
                                    &p.row_fmt,
                                    &text_rc,
                                    &p.brush,
                                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                    DWRITE_MEASURING_MODE_NATURAL,
                                );
                            }
                        }
                    }
                    if pushed_layer {
                        p.target.PopLayer();
                    }
                    if animating {
                        p.target.SetTransform(&Matrix3x2 {
                            M11: scale,
                            M22: scale,
                            ..Default::default()
                        });
                    }
                    if pushed_clip {
                        p.target.PopAxisAlignedClip();
                    }
                }

                let hr = p.target.EndDraw(None, None);
                if hr
                    .as_ref()
                    .err()
                    .is_some_and(|e| e.code() == D2DERR_RECREATE_TARGET)
                {
                    if p.recreate_streak < 2 {
                        p.recreate_streak += 1;
                        if p.recreate_target().is_ok() {
                            return true;
                        }
                    }
                    return false;
                }
                if hr.is_ok() {
                    p.recreate_streak = 0;
                    blit_dialog_buffer(dc, width, height, p.buffer.dc());
                }
                false
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translate_picker_covers_all_73_locales_and_mirrors_rtl_geometry() {
        let all_rows = build_rows(FilterMode::All);
        assert_eq!(all_rows.len(), SUPPORTED_LOCALES.len() + 1);
        assert_eq!(all_rows[0], RowKind::Auto);
        let continent_total: usize = FILTER_OPTIONS[2..]
            .iter()
            .map(|&m| build_rows(m).len())
            .sum();
        assert_eq!(continent_total, SUPPORTED_LOCALES.len());
        assert_eq!(source_row_count(), SUPPORTED_LOCALES.len() + 1);

        let svc_ltr = service_drop_rect(false);
        let src_ltr = source_drop_rect(false);
        assert!(svc_ltr.right < src_ltr.left);
        let svc_rtl = service_drop_rect(true);
        let src_rtl = source_drop_rect(true);
        assert!(svc_rtl.left > src_rtl.right);

        let flt_ltr = filter_drop_rect(false, false);
        let rst_ltr = reset_rect(false, false);
        assert!(flt_ltr.right < rst_ltr.left);
        let flt_rtl = filter_drop_rect(false, true);
        let rst_rtl = reset_rect(false, true);
        assert!(flt_rtl.left > rst_rtl.right);

        let (row_ltr, up_ltr, down_ltr) = row_rects(0, 0.0, list_top(false), false);
        let (row_rtl, up_rtl, down_rtl) = row_rects(0, 0.0, list_top(false), true);
        assert!(up_ltr.right < down_ltr.left);
        assert!(down_ltr.right <= row_ltr.right);
        assert!(down_rtl.right < up_rtl.left);
        assert!(down_rtl.left >= row_rtl.left);

        let mut st = State {
            active: ActiveTranslator::Builtin(text::TranslateProvider::DeepL),
            targets: vec!["tr", "am"],
            rows: vec![RowKind::Locale(0)],
            ..Default::default()
        };
        assert!(source_item_supported(0, &st.active));
        // Unsupported language cannot be toggled on for DeepL, but an already selected one can be unchecked.
        let am_idx = SUPPORTED_LOCALES
            .iter()
            .position(|l| l.tag == "am")
            .expect("am locale");
        st.rows = vec![RowKind::Locale(am_idx)];
        assert!(hit_is_enabled(Hit::RowToggle(0), &st));
        st.targets = vec!["tr"];
        assert!(!hit_is_enabled(Hit::RowToggle(0), &st));
        // Custom translator supports all 73 source & target languages.
        st.active = ActiveTranslator::Custom {
            index: 0,
            custom: text::CustomTranslator {
                name: "Kagi".into(),
                template: "https://translate.kagi.com/?from={from}&to={to}&text={text}".into(),
            },
        };
        assert!(hit_is_enabled(Hit::RowToggle(0), &st));
        assert!(source_item_supported(am_idx + 1, &st.active));
        // Both normal and custom-form list viewports snap to exact integer ROW_H multiples.
        for show_custom in [false, true] {
            let inner_h = LIST_BOTTOM - list_top(show_custom) - 12.0;
            assert!(
                (inner_h % ROW_H).abs() < 0.01,
                "translate list inner height {inner_h} must be exact multiple of ROW_H (custom={show_custom})"
            );
        }
        // Unsupported footer hint jumps to Selected filter when active in non-Selected views.
        let mut st_bad = State {
            active: ActiveTranslator::Builtin(text::TranslateProvider::DeepL),
            unsupported_selected: 1,
            filter: FilterMode::All,
            ..Default::default()
        };
        assert!(hit_is_enabled(Hit::FooterHint, &st_bad));
        st_bad.filter = FilterMode::SelectedOnly;
        assert!(!hit_is_enabled(Hit::FooterHint, &st_bad));
        // Case-insensitive domain hint & LRI-isolated RTL placeholders
        assert_eq!(
            domain_hint("HTTPS://translate.kagi.com/?text={text}"),
            "translate.kagi.com"
        );
        let isolated = isolate_translate_tokens("استخدم https:// مع {from} و {to} و {text}");
        assert!(isolated.contains("\u{2066}\u{200E}https://\u{200E}\u{2069}"));
        assert!(isolated.contains("\u{2066}\u{200E}{from}\u{200E}\u{2069}"));
        assert!(isolated.contains("\u{2066}\u{200E}{to}\u{200E}\u{2069}"));
        assert!(isolated.contains("\u{2066}\u{200E}{text}\u{200E}\u{2069}"));

        // Dropdown open/close animation eases smoothly from 0 -> 1 and 1 -> 0.
        let t0 = Instant::now();
        let mut st_anim = State {
            open_dropdown: Some(OpenDropdown::Service),
            drop_visual: Some(OpenDropdown::Service),
            drop_anim_from: 0.0,
            drop_anim_at: Some(t0),
            ..Default::default()
        };
        let mid_open = dropdown_anim_value(&st_anim, t0 + std::time::Duration::from_millis(60));
        assert!(mid_open > 0.5 && mid_open < 1.0);
        let end_open = dropdown_anim_value(&st_anim, t0 + std::time::Duration::from_millis(200));
        assert!((end_open - 1.0).abs() < 0.001);
        st_anim.open_dropdown = None;
        st_anim.drop_anim_from = 1.0;
        st_anim.drop_anim_at = Some(t0);
        let mid_close = dropdown_anim_value(&st_anim, t0 + std::time::Duration::from_millis(50));
        assert!(mid_close > 0.0 && mid_close < 1.0);
        let end_close = dropdown_anim_value(&st_anim, t0 + std::time::Duration::from_millis(150));
        assert!(end_close <= 0.001);

        // Source dropdown keyboard navigation skips unsupported languages (e.g. DeepL).
        let deepl = ActiveTranslator::Builtin(text::TranslateProvider::DeepL);
        let total = source_row_count();
        let last_supported = nearest_supported_source(total - 1, -1, total, &deepl);
        assert!(source_item_supported(last_supported, &deepl));
        let mut idx = 0_usize;
        for _ in 0..total {
            let next = step_supported_source(idx, 1, total, &deepl);
            assert!(source_item_supported(next, &deepl));
            if next == idx {
                break;
            }
            idx = next;
        }
        assert_eq!(idx, last_supported);
    }
}
