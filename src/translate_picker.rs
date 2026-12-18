//! AMOLED black Translation Service & Multi-Language Target Picker dialog covering 4 providers
//! (Google Translate, DeepL, Bing Translator, Yandex Translate) and all 73 supported languages
//! with continent filtering, selected-order management, provider compatibility badges, minimal
//! Direct2D scrollbar, keyboard navigation, RTL, DPI, and High Contrast support.
use super::{
    i18n::{self, Continent, SUPPORTED_LOCALES},
    menu::{self, TRANSLATE_AUTO_TAG},
    text::{TRANSLATE_PROVIDERS, TranslateProvider},
    ui_common::{
        AMOLED_BORDER_DARK, DialogPalette, DibBuffer, apply_amoled_chrome, blit_dialog_buffer,
        client_mouse_xy, compute_clamped_dialog_scale, create_bgra_dc_target,
        create_round_stroke_style, dialog_ex_style, format_dialog_title, handle_dialog_dpi_changed,
        high_contrast_enabled, release_capture_if_owned, rgba_u8 as rgba,
    },
};
use fluent_bundle::FluentValue;
use std::cell::{Cell, RefCell};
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
                VK_CONTROL, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_MENU, VK_NEXT,
                VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 584;
const LOGICAL_H: i32 = 592;
const PROVIDER_TOP: f32 = 52.0;
const PROVIDER_H: f32 = 30.0;
const TAB_Y: f32 = 94.0;
const TAB_H: f32 = 28.0;
const LIST_LEFT: f32 = 16.0;
const LIST_TOP: f32 = 132.0;
const LIST_RIGHT: f32 = 568.0;
const LIST_BOTTOM: f32 = 532.0;
const ROW_H: f32 = 36.0;
const SCROLLBAR_W: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FilterMode {
    All,
    SelectedOnly,
    Continent(Continent),
}

const CONTINENT_TABS: [FilterMode; 6] = [
    FilterMode::All,
    FilterMode::Continent(Continent::Europe),
    FilterMode::Continent(Continent::Americas),
    FilterMode::Continent(Continent::Asia),
    FilterMode::Continent(Continent::Africa),
    FilterMode::Continent(Continent::Oceania),
];

fn tab_label(mode: FilterMode) -> String {
    match mode {
        FilterMode::All => i18n::t("continent-all"),
        FilterMode::Continent(c) => i18n::continent_label(c),
        FilterMode::SelectedOnly => i18n::t("translate-picker-selected-tab"),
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
enum Hit {
    SelectedFilter,
    Reset,
    Provider(usize),
    Tab(usize),
    RowToggle(usize),
    RowUp(usize),
    RowDown(usize),
    Thumb,
    Track,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FocusTarget {
    SelectedFilter,
    Reset,
    Provider(usize),
    Tab(usize),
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
    provider: TranslateProvider,
    targets: Vec<&'static str>,
    rows: Vec<RowKind>,
    effective_count: usize,
    unsupported_selected: usize,
    is_default: bool,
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
            provider: TranslateProvider::Google,
            targets: Vec::new(),
            rows: Vec::new(),
            effective_count: 0,
            unsupported_selected: 0,
            is_default: true,
        }
    }
}

impl State {
    fn refresh_cache(&mut self) {
        self.provider = menu::translate_provider();
        self.targets = menu::translate_targets();
        self.rows = build_rows_from(self.filter, &self.targets);
        self.effective_count = menu::effective_translate_count();
        self.unsupported_selected = menu::unsupported_selected_translate_count();
        self.is_default = menu::is_default_translate_config();
        self.scroll = self.scroll.clamp(0.0, max_scroll(self.rows.len()));
    }
}

thread_local! {
    static DIALOG: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<State> = RefCell::new(State::default());
    static PAINTER: RefCell<Option<DialogPainter>> = const { RefCell::new(None) };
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
        let title = menu::wide(&format_dialog_title(&i18n::t("translate-picker-title")));
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.owner = owner;
            st.scale = scale;
            st.filter = FilterMode::All;
            st.scroll = 0.0;
            st.hover = None;
            st.pressed = None;
            st.focus = None;
            st.last_row = 0;
            st.dragging = false;
            st.tracking_mouse = false;
            st.on_change_msg = notify_msg;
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

fn max_scroll(count: usize) -> f32 {
    let content_h = count as f32 * ROW_H + 12.0;
    let viewport_h = LIST_BOTTOM - LIST_TOP;
    (content_h - viewport_h).max(0.0)
}

fn ensure_row_visible(scroll: f32, pos: usize, count: usize) -> f32 {
    let max_s = max_scroll(count);
    let row_top = 6.0 + pos as f32 * ROW_H;
    let row_bottom = row_top + ROW_H;
    let view_h = LIST_BOTTOM - LIST_TOP;
    if row_top < scroll {
        row_top.clamp(0.0, max_s)
    } else if row_bottom > scroll + view_h {
        (row_bottom - view_h).clamp(0.0, max_s)
    } else {
        scroll.clamp(0.0, max_s)
    }
}

fn thumb_metrics(scroll: f32, count: usize) -> (f32, f32, f32, f32) {
    let track_top = LIST_TOP + 6.0;
    let track_bottom = LIST_BOTTOM - 6.0;
    let track_h = (track_bottom - track_top).max(1.0);
    let content_h = count as f32 * ROW_H + 12.0;
    let viewport_h = LIST_BOTTOM - LIST_TOP;
    let thumb_h = ((viewport_h / content_h.max(1.0)) * track_h).clamp(28.0, track_h);
    let max_s = max_scroll(count);
    let ratio = if max_s > 0.0 {
        (scroll / max_s).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_top = track_top + ratio * (track_h - thumb_h);
    (track_top, track_bottom, thumb_top, thumb_h)
}

fn heading_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(18.0, 14.0, 266.0, 42.0), rtl)
}

fn selected_filter_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(274.0, 16.0, 434.0, 42.0), rtl)
}

fn reset_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(442.0, 16.0, 568.0, 42.0), rtl)
}

fn provider_rect(index: usize, rtl: bool) -> D2D_RECT_F {
    let count = TRANSLATE_PROVIDERS.len();
    let gap = 8.0;
    let total_w = LIST_RIGHT - LIST_LEFT;
    let w = (total_w - gap * (count - 1) as f32) / count as f32;
    let visual = if rtl { count - 1 - index } else { index };
    let left = LIST_LEFT + visual as f32 * (w + gap);
    rect(left, PROVIDER_TOP, left + w, PROVIDER_TOP + PROVIDER_H)
}

fn tab_rect(index: usize, rtl: bool) -> D2D_RECT_F {
    let count = CONTINENT_TABS.len();
    let gap = 6.0;
    let total_w = LIST_RIGHT - LIST_LEFT;
    let w = (total_w - gap * (count - 1) as f32) / count as f32;
    let visual = if rtl { count - 1 - index } else { index };
    let left = LIST_LEFT + visual as f32 * (w + gap);
    rect(left, TAB_Y, left + w, TAB_Y + TAB_H)
}

fn hint_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(18.0, 544.0, 460.0, 574.0), rtl)
}

fn done_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(470.0, 544.0, 568.0, 574.0), rtl)
}

fn row_rects(pos: usize, scroll: f32, rtl: bool) -> (D2D_RECT_F, D2D_RECT_F, D2D_RECT_F) {
    let top = LIST_TOP + 6.0 + pos as f32 * ROW_H - scroll;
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

fn hit_test_dir(
    lx: f32,
    ly: f32,
    scroll: f32,
    rows: &[RowKind],
    targets: &[&'static str],
    rtl: bool,
) -> Option<Hit> {
    if contains(selected_filter_rect(rtl), lx, ly) {
        return Some(Hit::SelectedFilter);
    }
    if contains(reset_rect(rtl), lx, ly) {
        return Some(Hit::Reset);
    }
    if contains(done_rect(rtl), lx, ly) {
        return Some(Hit::Done);
    }
    for i in 0..TRANSLATE_PROVIDERS.len() {
        if contains(provider_rect(i, rtl), lx, ly) {
            return Some(Hit::Provider(i));
        }
    }
    for i in 0..CONTINENT_TABS.len() {
        if contains(tab_rect(i, rtl), lx, ly) {
            return Some(Hit::Tab(i));
        }
    }
    if (LIST_LEFT..=LIST_RIGHT).contains(&lx) && (LIST_TOP..=LIST_BOTTOM).contains(&ly) {
        let on_sb = if rtl {
            lx <= LIST_LEFT + SCROLLBAR_W
        } else {
            lx >= LIST_RIGHT - SCROLLBAR_W
        };
        if on_sb && max_scroll(rows.len()) > 0.0 {
            let (_, _, thumb_top, thumb_h) = thumb_metrics(scroll, rows.len());
            if ly >= thumb_top && ly <= thumb_top + thumb_h {
                return Some(Hit::Thumb);
            }
            return Some(Hit::Track);
        }
        let multi = targets.len() > 1;
        for (pos, &row_kind) in rows.iter().enumerate() {
            let (row, up, down) = row_rects(pos, scroll, rtl);
            if row.bottom < LIST_TOP || row.top > LIST_BOTTOM {
                continue;
            }
            let sel_pos = targets.iter().position(|&t| t == row_kind.tag());
            if multi && sel_pos.is_some() {
                if contains(up, lx, ly) {
                    return Some(Hit::RowUp(pos));
                }
                if contains(down, lx, ly) {
                    return Some(Hit::RowDown(pos));
                }
            }
            if contains(row, lx, ly) {
                return Some(Hit::RowToggle(pos));
            }
        }
    }
    None
}

fn hit_is_enabled_from(
    hit: Hit,
    rows: &[RowKind],
    targets: &[&'static str],
    is_default: bool,
    provider: TranslateProvider,
) -> bool {
    match hit {
        Hit::SelectedFilter | Hit::Provider(_) | Hit::Tab(_) | Hit::Done => true,
        Hit::Reset => !is_default,
        Hit::RowToggle(pos) => rows.get(pos).is_some_and(|row| {
            let already_selected = targets.contains(&row.tag());
            already_selected || provider.supports(row.resolved_bcp47())
        }),
        Hit::RowUp(pos) => rows.get(pos).is_some_and(|row| {
            targets
                .iter()
                .position(|&t| t == row.tag())
                .is_some_and(|rank| rank > 0)
        }),
        Hit::RowDown(pos) => {
            let total = targets.len();
            rows.get(pos).is_some_and(|row| {
                targets
                    .iter()
                    .position(|&t| t == row.tag())
                    .is_some_and(|rank| rank + 1 < total)
            })
        }
        Hit::Thumb | Hit::Track => false,
    }
}

#[cfg(test)]
fn hit_is_enabled(hit: Hit, rows: &[RowKind], provider: TranslateProvider) -> bool {
    let targets = menu::translate_targets();
    hit_is_enabled_from(
        hit,
        rows,
        &targets,
        menu::is_default_translate_config(),
        provider,
    )
}

fn notify_owner() {
    STATE.with(|s| {
        let st = s.borrow();
        if !st.owner.is_invalid() && st.on_change_msg != 0 {
            // SAFETY: Posts notification message to our live Settings owner HWND.
            unsafe {
                let _ = PostMessageW(Some(st.owner), st.on_change_msg, WPARAM(0), LPARAM(0));
            }
        }
    });
}

fn notify_save_failed_owner() {
    let owner = STATE.with(|s| s.borrow().owner);
    if !owner.is_invalid() {
        menu::notify_save_failed(owner);
    }
}

fn clamp_after_row_toggle(st: &mut State, pos: usize) {
    let next_count = st.rows.len();
    if next_count > 0 {
        st.last_row = pos.min(next_count - 1);
        if matches!(st.focus, Some(FocusTarget::List(_))) {
            st.focus = Some(FocusTarget::List(st.last_row));
        }
    } else {
        st.last_row = 0;
        if matches!(st.focus, Some(FocusTarget::List(_))) {
            st.focus = Some(FocusTarget::SelectedFilter);
        }
    }
}

fn clear_capture_state(st: &mut State) -> bool {
    let was_d = st.dragging;
    let was_p = st.pressed.take().is_some();
    st.dragging = false;
    was_d || was_p
}

extern "system" fn dialog_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Handles messages solely for our owned translation picker HWND.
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
                            Some(Hit::Thumb) => IDC_HAND,
                            Some(h)
                                if hit_is_enabled_from(
                                    h,
                                    &st.rows,
                                    &st.targets,
                                    st.is_default,
                                    st.provider,
                                ) =>
                            {
                                IDC_HAND
                            }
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
                    if st.dragging {
                        let (track_top, track_bottom, _, thumb_h) =
                            thumb_metrics(st.scroll, st.rows.len());
                        let usable = (track_bottom - track_top - thumb_h).max(1.0);
                        let ratio = ((ly - st.drag_offset_y - track_top) / usable).clamp(0.0, 1.0);
                        let next_scroll = ratio * max_scroll(st.rows.len());
                        let diff = (next_scroll - st.scroll).abs() > 0.01;
                        st.scroll = next_scroll;
                        return diff;
                    }
                    let next =
                        hit_test_dir(lx, ly, st.scroll, &st.rows, &st.targets, rtl).filter(|&h| {
                            h == Hit::Thumb
                                || hit_is_enabled_from(
                                    h,
                                    &st.rows,
                                    &st.targets,
                                    st.is_default,
                                    st.provider,
                                )
                        });
                    let diff = st.hover != next;
                    st.hover = next;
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
                    if st.dragging {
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
                    let max_s = max_scroll(st.rows.len());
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
                    let hit = hit_test_dir(lx, ly, st.scroll, &st.rows, &st.targets, rtl);
                    match hit {
                        Some(Hit::Thumb) => {
                            let (_, _, thumb_top, _) = thumb_metrics(st.scroll, st.rows.len());
                            st.dragging = true;
                            st.drag_offset_y = ly - thumb_top;
                            capture = true;
                        }
                        Some(Hit::Track) => {
                            let (track_top, track_bottom, _, thumb_h) =
                                thumb_metrics(st.scroll, st.rows.len());
                            let usable = (track_bottom - track_top - thumb_h).max(1.0);
                            let ratio = ((ly - track_top - thumb_h * 0.5) / usable).clamp(0.0, 1.0);
                            st.scroll = ratio * max_scroll(st.rows.len());
                        }
                        Some(h)
                            if hit_is_enabled_from(
                                h,
                                &st.rows,
                                &st.targets,
                                st.is_default,
                                st.provider,
                            ) =>
                        {
                            st.pressed = Some(h);
                            st.focus = match h {
                                Hit::SelectedFilter => Some(FocusTarget::SelectedFilter),
                                Hit::Reset => Some(FocusTarget::Reset),
                                Hit::Provider(i) => Some(FocusTarget::Provider(i)),
                                Hit::Tab(i) => Some(FocusTarget::Tab(i)),
                                Hit::RowToggle(p) | Hit::RowUp(p) | Hit::RowDown(p) => {
                                    st.last_row = p;
                                    Some(FocusTarget::List(p))
                                }
                                Hit::Done => Some(FocusTarget::Done),
                                _ => st.focus,
                            };
                            capture = true;
                        }
                        _ => {
                            st.pressed = None;
                        }
                    }
                });
                if capture {
                    SetCapture(hwnd);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let (was_dragging, pressed, lx, ly, released, row_hit) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.dragging;
                    st.dragging = false;
                    let p = st.pressed.take();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    let rel = hit_test_dir(lx, ly, st.scroll, &st.rows, &st.targets, rtl);
                    if d {
                        st.hover = rel.filter(|&h| {
                            h == Hit::Thumb
                                || hit_is_enabled_from(
                                    h,
                                    &st.rows,
                                    &st.targets,
                                    st.is_default,
                                    st.provider,
                                )
                        });
                    }
                    let rk = match rel {
                        Some(Hit::RowToggle(pos) | Hit::RowUp(pos) | Hit::RowDown(pos)) => {
                            st.rows.get(pos).copied()
                        }
                        _ => None,
                    };
                    (d, p, lx, ly, rel, rk)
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
                    match hit {
                        Hit::SelectedFilter => {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.filter = if st.filter == FilterMode::SelectedOnly {
                                    FilterMode::All
                                } else {
                                    FilterMode::SelectedOnly
                                };
                                st.scroll = 0.0;
                                st.last_row = 0;
                                st.refresh_cache();
                            });
                        }
                        Hit::Reset => {
                            if !menu::is_default_translate_config() {
                                if menu::reset_translate_config() {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.scroll = 0.0;
                                        st.last_row = 0;
                                        st.refresh_cache();
                                        if st.focus == Some(FocusTarget::Reset) {
                                            st.focus = Some(FocusTarget::SelectedFilter);
                                        }
                                    });
                                    notify_owner();
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::Provider(idx) => {
                            if let Some(&provider) = TRANSLATE_PROVIDERS.get(idx) {
                                if menu::set_translate_provider(provider) {
                                    STATE.with(|s| s.borrow_mut().refresh_cache());
                                    notify_owner();
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::Tab(idx) => {
                            if let Some(&mode) = CONTINENT_TABS.get(idx) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.filter = mode;
                                    st.scroll = 0.0;
                                    st.last_row = 0;
                                    st.refresh_cache();
                                });
                            }
                        }
                        Hit::RowToggle(pos) => {
                            if let Some(row) = row_hit {
                                if menu::toggle_translate_target(row.tag()) {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.refresh_cache();
                                        clamp_after_row_toggle(&mut st, pos);
                                    });
                                    notify_owner();
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::RowUp(pos) => {
                            let _ = pos;
                            if let Some(row) = row_hit {
                                if let Some(next_rank) = menu::move_translate_target(row.tag(), -1)
                                {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.refresh_cache();
                                        if st.filter == FilterMode::SelectedOnly {
                                            let count = st.rows.len();
                                            st.last_row = next_rank.min(count.saturating_sub(1));
                                            st.focus = Some(FocusTarget::List(st.last_row));
                                            st.scroll =
                                                ensure_row_visible(st.scroll, st.last_row, count);
                                        }
                                    });
                                    notify_owner();
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::RowDown(pos) => {
                            let _ = pos;
                            if let Some(row) = row_hit {
                                if let Some(next_rank) = menu::move_translate_target(row.tag(), 1) {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.refresh_cache();
                                        if st.filter == FilterMode::SelectedOnly {
                                            let count = st.rows.len();
                                            st.last_row = next_rank.min(count.saturating_sub(1));
                                            st.focus = Some(FocusTarget::List(st.last_row));
                                            st.scroll =
                                                ensure_row_visible(st.scroll, st.last_row, count);
                                        }
                                    });
                                    notify_owner();
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        Hit::Done => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        Hit::Thumb | Hit::Track => {}
                    }
                    if save_failed {
                        notify_save_failed_owner();
                    }
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.hover = hit_test_dir(lx, ly, st.scroll, &st.rows, &st.targets, rtl)
                            .filter(|&h| {
                                h == Hit::Thumb
                                    || hit_is_enabled_from(
                                        h,
                                        &st.rows,
                                        &st.targets,
                                        st.is_default,
                                        st.provider,
                                    )
                            });
                    });
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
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
                if key == VK_ESCAPE {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                let mut changed = false;
                let mut save_failed = false;
                let mut close_now = false;
                let mut repaint = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let count = st.rows.len();
                    match key {
                        VK_TAB => {
                            let active_p = TRANSLATE_PROVIDERS
                                .iter()
                                .position(|&p| p == st.provider)
                                .unwrap_or(0);
                            let active_t = CONTINENT_TABS
                                .iter()
                                .position(|&m| m == st.filter)
                                .unwrap_or(0);
                            let mut order = vec![FocusTarget::SelectedFilter];
                            if !st.is_default {
                                order.push(FocusTarget::Reset);
                            }
                            order.push(FocusTarget::Provider(active_p));
                            order.push(FocusTarget::Tab(active_t));
                            if count > 0 {
                                order.push(FocusTarget::List(st.last_row.min(count - 1)));
                            }
                            order.push(FocusTarget::Done);
                            let idx = st.focus.and_then(|f| {
                                order.iter().position(|t| {
                                    matches!(
                                        (f, *t),
                                        (FocusTarget::Provider(_), FocusTarget::Provider(_))
                                            | (FocusTarget::Tab(_), FocusTarget::Tab(_))
                                            | (FocusTarget::List(_), FocusTarget::List(_))
                                    ) || f == *t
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
                            st.focus = Some(target);
                            if let FocusTarget::List(row) = target {
                                st.scroll = ensure_row_visible(st.scroll, row, count);
                            }
                            repaint = true;
                        }
                        VK_LEFT | VK_RIGHT => {
                            let dir: isize = if (key == VK_LEFT) ^ i18n::is_rtl() {
                                -1
                            } else {
                                1
                            };
                            match st.focus {
                                Some(FocusTarget::Provider(i)) => {
                                    let n = TRANSLATE_PROVIDERS.len();
                                    let next = (i as isize + dir).rem_euclid(n as isize) as usize;
                                    if menu::set_translate_provider(TRANSLATE_PROVIDERS[next]) {
                                        st.refresh_cache();
                                        st.focus = Some(FocusTarget::Provider(next));
                                        changed = true;
                                        repaint = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                                Some(FocusTarget::Tab(i)) => {
                                    let n = CONTINENT_TABS.len();
                                    let next = (i as isize + dir).rem_euclid(n as isize) as usize;
                                    st.filter = CONTINENT_TABS[next];
                                    st.scroll = 0.0;
                                    st.last_row = 0;
                                    st.refresh_cache();
                                    st.focus = Some(FocusTarget::Tab(next));
                                    repaint = true;
                                }
                                _ => {}
                            }
                        }
                        VK_UP | VK_DOWN if count > 0 => {
                            let delta: isize = if key == VK_UP { -1 } else { 1 };
                            let row = match st.focus {
                                Some(FocusTarget::List(r)) => r.min(count - 1),
                                _ => st.last_row.min(count - 1),
                            };
                            if alt {
                                if let Some(&rk) = st.rows.get(row) {
                                    let cur_rank = st.targets.iter().position(|&t| t == rk.tag());
                                    let can_move = cur_rank.is_some_and(|r| {
                                        (delta < 0 && r > 0)
                                            || (delta > 0 && r + 1 < st.targets.len())
                                    });
                                    if let Some(next_rank) =
                                        menu::move_translate_target(rk.tag(), delta)
                                    {
                                        st.refresh_cache();
                                        if st.filter == FilterMode::SelectedOnly {
                                            let c = st.rows.len();
                                            st.last_row = next_rank.min(c.saturating_sub(1));
                                            st.focus = Some(FocusTarget::List(st.last_row));
                                            st.scroll =
                                                ensure_row_visible(st.scroll, st.last_row, c);
                                        }
                                        changed = true;
                                        repaint = true;
                                    } else if can_move {
                                        save_failed = true;
                                    }
                                }
                            } else {
                                let next = row
                                    .saturating_add_signed(delta)
                                    .min(count.saturating_sub(1));
                                st.last_row = next;
                                st.focus = Some(FocusTarget::List(next));
                                st.scroll = ensure_row_visible(st.scroll, next, count);
                                repaint = true;
                            }
                        }
                        VK_PRIOR | VK_NEXT if count > 0 => {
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
                            st.scroll = ensure_row_visible(st.scroll, next, count);
                            repaint = true;
                        }
                        VK_HOME | VK_END if count > 0 => {
                            let next = if key == VK_HOME { 0 } else { count - 1 };
                            st.last_row = next;
                            st.focus = Some(FocusTarget::List(next));
                            st.scroll = ensure_row_visible(st.scroll, next, count);
                            repaint = true;
                        }
                        VK_SPACE | VK_RETURN => match st.focus {
                            Some(FocusTarget::SelectedFilter) => {
                                st.filter = if st.filter == FilterMode::SelectedOnly {
                                    FilterMode::All
                                } else {
                                    FilterMode::SelectedOnly
                                };
                                st.scroll = 0.0;
                                st.last_row = 0;
                                st.refresh_cache();
                                repaint = true;
                            }
                            Some(FocusTarget::Reset) => {
                                if !st.is_default {
                                    if menu::reset_translate_config() {
                                        st.scroll = 0.0;
                                        st.last_row = 0;
                                        st.refresh_cache();
                                        st.focus = Some(FocusTarget::SelectedFilter);
                                        changed = true;
                                        repaint = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            }
                            Some(FocusTarget::Provider(i)) => {
                                if let Some(&p) = TRANSLATE_PROVIDERS.get(i) {
                                    if menu::set_translate_provider(p) {
                                        st.refresh_cache();
                                        changed = true;
                                        repaint = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            }
                            Some(FocusTarget::Tab(i)) => {
                                if let Some(&m) = CONTINENT_TABS.get(i) {
                                    st.filter = m;
                                    st.scroll = 0.0;
                                    st.last_row = 0;
                                    st.refresh_cache();
                                    repaint = true;
                                }
                            }
                            Some(FocusTarget::List(pos)) => {
                                if let Some(&rk) = st.rows.get(pos) {
                                    let allowed = st.targets.contains(&rk.tag())
                                        || st.provider.supports(rk.resolved_bcp47());
                                    if allowed {
                                        if menu::toggle_translate_target(rk.tag()) {
                                            st.refresh_cache();
                                            clamp_after_row_toggle(&mut st, pos);
                                            changed = true;
                                            repaint = true;
                                        } else {
                                            save_failed = true;
                                        }
                                    }
                                }
                            }
                            Some(FocusTarget::Done) => {
                                close_now = true;
                            }
                            None if key == VK_RETURN => {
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
                if changed {
                    notify_owner();
                }
                if close_now {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                if repaint {
                    let _ = InvalidateRect(Some(hwnd), None, false);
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
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CAPTURECHANGED | WM_CANCELMODE => {
                if STATE.with(|s| clear_capture_state(&mut s.borrow_mut())) {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                release_capture_if_owned(hwnd);
                DIALOG.with(|slot| {
                    if slot.get() == hwnd {
                        slot.set(HWND(std::ptr::null_mut()));
                    }
                });
                PAINTER.with(|p| *p.borrow_mut() = None);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wp, lp),
        }
    }
}

struct DialogPainter {
    factory: ID2D1Factory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke_round: ID2D1StrokeStyle,
    heading_fmt: IDWriteTextFormat,
    pill_fmt: IDWriteTextFormat,
    row_fmt: IDWriteTextFormat,
    meta_fmt: IDWriteTextFormat,
    badge_fmt: IDWriteTextFormat,
    hint_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
    recreate_streak: u8,
    wide_buf: Vec<u16>,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        // SAFETY: Single-threaded Direct2D and DirectWrite resources stay on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let stroke_round = create_round_stroke_style(&factory)?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let locale_w = i18n::bcp47_wide();
            let rtl = i18n::is_rtl();
            let make = |size: f32, weight: DWRITE_FONT_WEIGHT, align: DWRITE_TEXT_ALIGNMENT| {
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
                if rtl {
                    let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
                }
                let ellipsis = write.CreateEllipsisTrimmingSign(&fmt)?;
                fmt.SetTrimming(
                    &DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    },
                    &ellipsis,
                )?;
                Ok::<IDWriteTextFormat, windows::core::Error>(fmt)
            };
            Ok(Self {
                factory,
                target,
                brush,
                stroke_round,
                heading_fmt: make(
                    15.5,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                )?,
                pill_fmt: make(
                    12.0,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                )?,
                row_fmt: make(
                    13.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                )?,
                meta_fmt: make(
                    11.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                )?,
                badge_fmt: make(
                    10.5,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                )?,
                hint_fmt: make(
                    11.5,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                )?,
                buffer: DibBuffer::new()?,
                recreate_streak: 0,
                wide_buf: Vec::with_capacity(128),
            })
        }
    }

    fn recreate_target(&mut self) -> Result<()> {
        // SAFETY: Rebuilds only device-dependent DC render target & brush on the UI thread.
        unsafe {
            let (target, brush) = create_bgra_dc_target(&self.factory)?;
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
    let active_locale = i18n::active();

    STATE.with(|s| {
        let st = s.borrow();
        let provider = st.provider;
        let effective_count = st.effective_count;
        let unsupported_selected = st.unsupported_selected;
        let is_default = st.is_default;
        let filter = st.filter;
        let hover = st.hover;
        let pressed = st.pressed;
        let focus = st.focus;
        let dragging = st.dragging;
        let clamped_scroll = st.scroll.clamp(0.0, max_scroll(st.rows.len()));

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
            // SAFETY: All Direct2D calls operate on our live DC render target bound to our DIB section.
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
                let warn_ink = if hc {
                    pal.text
                } else {
                    rgba(255, 194, 102, 1.0)
                };
                let focus_ring = if hc {
                    pal.accent
                } else {
                    let (r, g, b) = menu::effective_amoled_accent_rgb();
                    rgba(r, g, b, 0.92)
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

                // Header
                p.brush.SetColor(&pal.text);
                i18n::with_wide("translate-picker-heading", |title_w| {
                    p.target.DrawText(
                        title_w,
                        &p.heading_fmt,
                        &heading_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                });

                let draw_pill = |p: &mut DialogPainter,
                                 r: D2D_RECT_F,
                                 label: &str,
                                 hit_id: Hit,
                                 enabled: bool,
                                 selected: bool,
                                 focused: bool| {
                    let is_hover = enabled && hover == Some(hit_id);
                    let is_press = enabled && pressed == Some(hit_id) && is_hover;
                    let fill = if !enabled {
                        pal.ctrl_disabled
                    } else if selected {
                        pal.accent
                    } else if is_press {
                        pal.ctrl_pressed
                    } else if is_hover {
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
                    let on_hl = enabled && (selected || is_hover || is_press);
                    p.brush.SetColor(&if focused {
                        if hc && on_hl { pal.text } else { focus_ring }
                    } else if !enabled {
                        pal.border_muted
                    } else if selected {
                        if hc { pal.text } else { pal.accent }
                    } else if is_hover {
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
                    if hc && focused && on_hl {
                        let inner = D2D1_ROUNDED_RECT {
                            rect: rect(r.left + 2.0, r.top + 2.0, r.right - 2.0, r.bottom - 2.0),
                            radiusX: 5.0,
                            radiusY: 5.0,
                        };
                        p.brush.SetColor(&pal.accent_text);
                        p.target.DrawRoundedRectangle(&inner, &p.brush, 1.3, None);
                    }
                    p.brush.SetColor(&if !enabled {
                        pal.disabled
                    } else if selected || (hc && (is_hover || is_press)) {
                        pal.accent_text
                    } else {
                        pal.btn_text
                    });
                    let lw = fill_wide(&mut p.wide_buf, label);
                    p.target.DrawText(
                        lw,
                        &p.pill_fmt,
                        &r,
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                };

                let selected_pill_label = format!(
                    "{} ({})",
                    i18n::t("translate-picker-selected-tab"),
                    st.targets.len()
                );
                draw_pill(
                    p,
                    selected_filter_rect(rtl),
                    &selected_pill_label,
                    Hit::SelectedFilter,
                    true,
                    filter == FilterMode::SelectedOnly,
                    focus == Some(FocusTarget::SelectedFilter),
                );
                let reset_lbl = i18n::t("picker-reset-order");
                draw_pill(
                    p,
                    reset_rect(rtl),
                    &reset_lbl,
                    Hit::Reset,
                    !is_default,
                    false,
                    focus == Some(FocusTarget::Reset),
                );

                // 4 Translation service provider pills
                for (idx, &prov) in TRANSLATE_PROVIDERS.iter().enumerate() {
                    draw_pill(
                        p,
                        provider_rect(idx, rtl),
                        prov.label(),
                        Hit::Provider(idx),
                        true,
                        prov == provider,
                        focus == Some(FocusTarget::Provider(idx)),
                    );
                }

                // 6 Continent filter tabs
                for (idx, &tab_mode) in CONTINENT_TABS.iter().enumerate() {
                    let lbl = tab_label(tab_mode);
                    draw_pill(
                        p,
                        tab_rect(idx, rtl),
                        &lbl,
                        Hit::Tab(idx),
                        true,
                        filter == tab_mode,
                        focus == Some(FocusTarget::Tab(idx)),
                    );
                }

                // Language list card
                let list_rr = D2D1_ROUNDED_RECT {
                    rect: rect(LIST_LEFT, LIST_TOP, LIST_RIGHT, LIST_BOTTOM),
                    radiusX: 10.0,
                    radiusY: 10.0,
                };
                p.brush.SetColor(&pal.card_bg);
                p.target.FillRoundedRectangle(&list_rr, &p.brush);
                p.brush.SetColor(&pal.card_border);
                p.target.DrawRoundedRectangle(&list_rr, &p.brush, 1.0, None);

                p.target.PushAxisAlignedClip(
                    &rect(
                        LIST_LEFT + 1.0,
                        LIST_TOP + 1.0,
                        LIST_RIGHT - 1.0,
                        LIST_BOTTOM - 1.0,
                    ),
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );

                let multi_selected = st.targets.len() > 1;
                if st.rows.is_empty() {
                    p.brush.SetColor(&pal.muted);
                    i18n::with_wide("translate-picker-hint-none", |empty_w| {
                        p.target.DrawText(
                            empty_w,
                            &p.pill_fmt,
                            &rect(LIST_LEFT + 16.0, LIST_TOP, LIST_RIGHT - 16.0, LIST_BOTTOM),
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
                }

                for (pos, &row_kind) in st.rows.iter().enumerate() {
                    let (row, up, down) = row_rects(pos, clamped_scroll, rtl);
                    if row.bottom < LIST_TOP || row.top > LIST_BOTTOM {
                        continue;
                    }
                    let rank = st.targets.iter().position(|&t| t == row_kind.tag());
                    let is_selected = rank.is_some();
                    let supported = provider.supports(row_kind.resolved_bcp47());
                    let row_hovered = matches!(
                        hover,
                        Some(Hit::RowToggle(i) | Hit::RowUp(i) | Hit::RowDown(i)) if i == pos
                    );
                    let row_focused = focus == Some(FocusTarget::List(pos));

                    if row_hovered {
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
                        let cb_fill = if hc {
                            if row_hovered {
                                pal.accent_text
                            } else {
                                pal.accent
                            }
                        } else if supported {
                            pal.accent
                        } else {
                            rgba(116, 78, 24, 1.0)
                        };
                        let cb_mark = if hc {
                            if row_hovered {
                                pal.accent
                            } else {
                                pal.accent_text
                            }
                        } else if supported {
                            pal.accent_text
                        } else {
                            warn_ink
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
                            Vector2 {
                                X: cb_left + 3.5,
                                Y: cb_top + 8.3,
                            },
                            Vector2 {
                                X: cb_left + 6.8,
                                Y: cb_top + 11.6,
                            },
                            &p.brush,
                            1.8,
                            Some(&p.stroke_round),
                        );
                        p.target.DrawLine(
                            Vector2 {
                                X: cb_left + 6.8,
                                Y: cb_top + 11.6,
                            },
                            Vector2 {
                                X: cb_left + 12.6,
                                Y: cb_top + 4.8,
                            },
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

                    // Determine right/left trailing zone (reorder arrows + optional rank/unsupported pill)
                    let show_arrows = is_selected && multi_selected;
                    let mut trailing_bound = if rtl { row.left + 8.0 } else { row.right - 8.0 };
                    if show_arrows {
                        let rank_idx = rank.unwrap_or(0);
                        for (btn_rect, is_up, enabled, hit_id) in [
                            (up, true, rank_idx > 0, Hit::RowUp(pos)),
                            (
                                down,
                                false,
                                rank_idx + 1 < st.targets.len(),
                                Hit::RowDown(pos),
                            ),
                        ] {
                            let is_h = enabled && hover == Some(hit_id);
                            let is_p = enabled && pressed == Some(hit_id) && is_h;
                            let (btn_fill, btn_border, chevron_ink) = if hc {
                                if !enabled {
                                    (
                                        pal.bg,
                                        if row_hovered {
                                            pal.accent_text
                                        } else {
                                            pal.disabled
                                        },
                                        pal.disabled,
                                    )
                                } else if is_h || is_p {
                                    if row_hovered {
                                        (pal.bg, pal.text, pal.text)
                                    } else {
                                        (pal.accent, pal.text, pal.accent_text)
                                    }
                                } else {
                                    (
                                        pal.bg,
                                        if row_hovered {
                                            pal.accent_text
                                        } else {
                                            pal.text
                                        },
                                        pal.text,
                                    )
                                }
                            } else if !enabled {
                                (
                                    rgba(12, 12, 16, 1.0),
                                    rgba(24, 24, 30, 1.0),
                                    rgba(70, 70, 82, 1.0),
                                )
                            } else if is_p {
                                (pal.ctrl_pressed, rgba(84, 84, 100, 1.0), pal.text)
                            } else if is_h {
                                (rgba(36, 36, 46, 1.0), rgba(72, 72, 86, 1.0), pal.text)
                            } else {
                                (
                                    rgba(18, 18, 24, 1.0),
                                    rgba(36, 36, 46, 1.0),
                                    rgba(220, 222, 232, 1.0),
                                )
                            };
                            let btn_rr = D2D1_ROUNDED_RECT {
                                rect: btn_rect,
                                radiusX: 6.0,
                                radiusY: 6.0,
                            };
                            p.brush.SetColor(&btn_fill);
                            p.target.FillRoundedRectangle(&btn_rr, &p.brush);
                            p.brush.SetColor(&btn_border);
                            p.target.DrawRoundedRectangle(
                                &D2D1_ROUNDED_RECT {
                                    rect: rect(
                                        btn_rect.left + 0.5,
                                        btn_rect.top + 0.5,
                                        btn_rect.right - 0.5,
                                        btn_rect.bottom - 0.5,
                                    ),
                                    radiusX: 5.5,
                                    radiusY: 5.5,
                                },
                                &p.brush,
                                1.0,
                                None,
                            );
                            p.brush.SetColor(&chevron_ink);
                            let cx = (btn_rect.left + btn_rect.right) * 0.5;
                            let cy = (btn_rect.top + btn_rect.bottom) * 0.5;
                            let dy = if is_up { -2.2 } else { 2.2 };
                            p.target.DrawLine(
                                Vector2 {
                                    X: cx - 4.0,
                                    Y: cy - dy,
                                },
                                Vector2 { X: cx, Y: cy + dy },
                                &p.brush,
                                1.45,
                                Some(&p.stroke_round),
                            );
                            p.target.DrawLine(
                                Vector2 { X: cx, Y: cy + dy },
                                Vector2 {
                                    X: cx + 4.0,
                                    Y: cy - dy,
                                },
                                &p.brush,
                                1.45,
                                Some(&p.stroke_round),
                            );
                        }
                        trailing_bound = if rtl { up.right + 6.0 } else { up.left - 6.0 };
                    }

                    // Unsupported badge or Order rank badge
                    if !supported {
                        let badge_w = 104.0;
                        let badge_h = 20.0;
                        let badge_top = row.top + (ROW_H - badge_h) * 0.5;
                        let badge_rc = if rtl {
                            rect(
                                trailing_bound,
                                badge_top,
                                trailing_bound + badge_w,
                                badge_top + badge_h,
                            )
                        } else {
                            rect(
                                trailing_bound - badge_w,
                                badge_top,
                                trailing_bound,
                                badge_top + badge_h,
                            )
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
                            p.brush
                                .SetColor(&if is_selected { pal.text } else { pal.disabled });
                            p.target
                                .DrawRoundedRectangle(&badge_rr, &p.brush, 1.0, None);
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
                            badge_rc.right + 8.0
                        } else {
                            badge_rc.left - 8.0
                        };
                    } else if let Some(rank_idx) = rank
                        && multi_selected
                    {
                        let badge_w = 24.0;
                        let badge_h = 19.0;
                        let badge_top = row.top + (ROW_H - badge_h) * 0.5;
                        let badge_rc = if rtl {
                            rect(
                                trailing_bound,
                                badge_top,
                                trailing_bound + badge_w,
                                badge_top + badge_h,
                            )
                        } else {
                            rect(
                                trailing_bound - badge_w,
                                badge_top,
                                trailing_bound,
                                badge_top + badge_h,
                            )
                        };
                        let badge_rr = D2D1_ROUNDED_RECT {
                            rect: badge_rc,
                            radiusX: 5.0,
                            radiusY: 5.0,
                        };
                        p.brush.SetColor(&if hc {
                            pal.badge_bg
                        } else {
                            rgba(28, 30, 40, 1.0)
                        });
                        p.target.FillRoundedRectangle(&badge_rr, &p.brush);
                        if hc {
                            p.brush.SetColor(&pal.text);
                            p.target
                                .DrawRoundedRectangle(&badge_rr, &p.brush, 1.0, None);
                        }
                        p.brush.SetColor(&if hc { pal.text } else { pal.muted });
                        let rank_txt = format!("{}", rank_idx + 1);
                        let rw = fill_wide(&mut p.wide_buf, &rank_txt);
                        p.target.DrawText(
                            rw,
                            &p.badge_fmt,
                            &badge_rc,
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                        trailing_bound = if rtl {
                            badge_rc.right + 8.0
                        } else {
                            badge_rc.left - 8.0
                        };
                    }

                    // Language label + tag metadata
                    let (lbl_left, lbl_right) = if rtl {
                        (trailing_bound, cb_left - 10.0)
                    } else {
                        (cb_left + cb_size + 10.0, trailing_bound)
                    };
                    let meta_w = if matches!(row_kind, RowKind::Auto) {
                        132.0
                    } else {
                        68.0
                    };
                    let (name_rc, meta_rc) = if rtl {
                        (
                            rect(lbl_left + meta_w, row.top, lbl_right, row.bottom),
                            rect(lbl_left, row.top, lbl_left + meta_w - 6.0, row.bottom),
                        )
                    } else {
                        (
                            rect(
                                lbl_left,
                                row.top,
                                (lbl_right - meta_w).max(lbl_left),
                                row.bottom,
                            ),
                            rect(
                                (lbl_right - meta_w + 6.0).max(lbl_left),
                                row.top,
                                lbl_right,
                                row.bottom,
                            ),
                        )
                    };

                    p.brush.SetColor(&if hc && row_hovered {
                        pal.accent_text
                    } else if !supported {
                        if hc {
                            pal.disabled
                        } else {
                            rgba(96, 96, 108, 1.0)
                        }
                    } else if is_selected || hc {
                        pal.text
                    } else {
                        rgba(210, 210, 220, 1.0)
                    });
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
                            let loc = SUPPORTED_LOCALES[idx];
                            p.wide_buf.clear();
                            if rtl && !loc.rtl {
                                p.wide_buf.push(0x2066);
                                p.wide_buf.extend(loc.autonym.encode_utf16());
                                p.wide_buf.push(0x2069);
                            } else {
                                p.wide_buf.extend(loc.autonym.encode_utf16());
                            }
                            p.target.DrawText(
                                &p.wide_buf,
                                &p.row_fmt,
                                &name_rc,
                                &p.brush,
                                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                                DWRITE_MEASURING_MODE_NATURAL,
                            );
                        }
                    }

                    p.brush.SetColor(&if hc && row_hovered {
                        pal.accent_text
                    } else if !supported && hc {
                        pal.disabled
                    } else {
                        pal.muted
                    });
                    p.wide_buf.clear();
                    match row_kind {
                        RowKind::Auto => {
                            if rtl && !active_locale.rtl {
                                p.wide_buf.push(0x2066);
                                p.wide_buf.extend(active_locale.autonym.encode_utf16());
                                p.wide_buf.extend(" · ".encode_utf16());
                                p.wide_buf.extend(active_locale.tag.encode_utf16());
                                p.wide_buf.push(0x2069);
                            } else {
                                p.wide_buf.extend(active_locale.autonym.encode_utf16());
                                p.wide_buf.extend(" · ".encode_utf16());
                                p.wide_buf.push(0x2066);
                                p.wide_buf.extend(active_locale.tag.encode_utf16());
                                p.wide_buf.push(0x2069);
                            }
                        }
                        RowKind::Locale(idx) => {
                            let tag = SUPPORTED_LOCALES[idx].tag;
                            if rtl {
                                p.wide_buf.push(0x2066);
                                p.wide_buf.extend(tag.encode_utf16());
                                p.wide_buf.push(0x2069);
                            } else {
                                p.wide_buf.extend(tag.encode_utf16());
                            }
                        }
                    }
                    p.target.DrawText(
                        &p.wide_buf,
                        &p.meta_fmt,
                        &meta_rc,
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
                p.target.PopAxisAlignedClip();

                // Minimal Direct2D scrollbar
                if max_scroll(st.rows.len()) > 0.0 {
                    let (_, _, thumb_top, thumb_h) = thumb_metrics(clamped_scroll, st.rows.len());
                    let sb_x = if rtl {
                        LIST_LEFT + 6.0
                    } else {
                        LIST_RIGHT - 9.0
                    };
                    let thumb_active = hover == Some(Hit::Thumb) || dragging;
                    p.brush.SetColor(&if thumb_active {
                        pal.scroll_thumb_hover
                    } else {
                        pal.scroll_thumb
                    });
                    p.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect(sb_x, thumb_top, sb_x + 3.5, thumb_top + thumb_h),
                            radiusX: 1.75,
                            radiusY: 1.75,
                        },
                        &p.brush,
                    );
                }

                // Footer hint + Done pill
                let (footer_text, footer_color) = if unsupported_selected > 0 {
                    (
                        i18n::t_args(
                            "translate-picker-hint-unsupported",
                            &[("count", FluentValue::from(unsupported_selected))],
                        ),
                        warn_ink,
                    )
                } else if effective_count == 0 {
                    (i18n::t("translate-picker-hint-none"), pal.muted)
                } else if effective_count == 1 {
                    (i18n::t("translate-picker-hint-direct"), pal.muted)
                } else {
                    (
                        i18n::t_args(
                            "translate-picker-hint-menu",
                            &[("count", FluentValue::from(effective_count))],
                        ),
                        pal.muted,
                    )
                };
                p.brush.SetColor(&footer_color);
                let fw = fill_wide(&mut p.wide_buf, &footer_text);
                p.target.DrawText(
                    fw,
                    &p.hint_fmt,
                    &hint_rect(rtl),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                let done_lbl = i18n::t("picker-done");
                draw_pill(
                    p,
                    done_rect(rtl),
                    &done_lbl,
                    Hit::Done,
                    true,
                    false,
                    focus == Some(FocusTarget::Done),
                );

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
        let continent_total: usize = CONTINENT_TABS[1..]
            .iter()
            .map(|&mode| build_rows(mode).len())
            .sum();
        assert_eq!(continent_total, SUPPORTED_LOCALES.len());

        // Provider pills and continent tabs mirror cleanly in RTL.
        assert!(provider_rect(0, false).left < provider_rect(3, false).left);
        assert!(provider_rect(0, true).left > provider_rect(3, true).left);
        assert!(tab_rect(0, false).left < tab_rect(5, false).left);
        assert!(tab_rect(0, true).left > tab_rect(5, true).left);
        assert!(selected_filter_rect(false).left < reset_rect(false).left);
        assert!(selected_filter_rect(true).left > reset_rect(true).left);

        // Unsupported locale cannot be toggled on when provider lacks support.
        let am_idx = SUPPORTED_LOCALES
            .iter()
            .position(|l| l.tag == "am")
            .expect("amharic exists");
        let am_row = vec![RowKind::Locale(am_idx)];
        assert!(hit_is_enabled(
            Hit::RowToggle(0),
            &am_row,
            TranslateProvider::Google
        ));
        assert!(!hit_is_enabled(
            Hit::RowToggle(0),
            &am_row,
            TranslateProvider::DeepL
        ));
    }
}
