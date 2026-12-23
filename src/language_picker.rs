//! AMOLED black Global Language Picker dialog grouped by continent with minimal Direct2D
//! scrollbar, keyboard navigation, High Contrast support, and automatic restart notice.
use super::{
    i18n::{self, Continent, LocaleInfo, SUPPORTED_LOCALES, SYSTEM_PREF},
    menu,
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_RADIUS, DIALOG_PRIMARY_BTN_W,
        DialogPalette, DibBuffer, animations_enabled, apply_amoled_chrome, blit_dialog_buffer,
        client_mouse_xy, compute_clamped_dialog_scale, create_bgra_dc_target,
        create_round_stroke_style, dialog_ex_style, draw_dialog_scrollbar, format_dialog_title,
        handle_dialog_dpi_changed, high_contrast_enabled, release_capture_if_owned,
        rgba_u8 as rgba,
    },
};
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
                GetKeyState, SetCapture, SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent,
                VIRTUAL_KEY, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR,
                VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 648;
const LOGICAL_H: i32 = 548;
const PILL_Y: f32 = 12.0;
const PILL_H: f32 = 30.0;
const LIST_LEFT: f32 = 16.0;
const LIST_TOP: f32 = 50.0;
const LIST_RIGHT: f32 = 632.0;
const LIST_BOTTOM: f32 = 480.0;
const ROW_H: f32 = 38.0;
const SCROLLBAR_W: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ContinentFilter {
    All,
    Only(Continent),
}

impl ContinentFilter {
    const ALL_TABS: [Self; 6] = [
        Self::All,
        Self::Only(Continent::Europe),
        Self::Only(Continent::Americas),
        Self::Only(Continent::Asia),
        Self::Only(Continent::Africa),
        Self::Only(Continent::Oceania),
    ];

    fn label(self) -> String {
        match self {
            Self::All => i18n::t("continent-all"),
            Self::Only(c) => i18n::continent_label(c),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowChoice {
    System,
    Locale(usize), // index into SUPPORTED_LOCALES
}

impl RowChoice {
    fn pref_tag(self) -> &'static str {
        match self {
            Self::System => SYSTEM_PREF,
            Self::Locale(idx) => SUPPORTED_LOCALES[idx].tag,
        }
    }

    fn choice_wparam(self) -> usize {
        match self {
            Self::System => 0,
            Self::Locale(idx) => idx + 1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Tab(usize),
    Row(usize),
    Close,
    Thumb,
    Track,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusTarget {
    Tab(usize),
    List(usize),
    Close,
}

const TAB_ANIM_TIMER: usize = 1;
const TAB_SLIDE_MS: f32 = 165.0;

struct State {
    owner: HWND,
    scale: f32,
    filter: ContinentFilter,
    tab_anim_from: usize,
    tab_anim_at: Option<Instant>,
    scroll: f32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    focus: Option<FocusTarget>,
    last_row: usize,
    dragging: bool,
    drag_offset_y: f32,
    on_select_msg: u32,
    tracking_mouse: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            owner: HWND::default(),
            scale: 1.0,
            filter: ContinentFilter::All,
            tab_anim_from: 0,
            tab_anim_at: None,
            scroll: 0.0,
            hover: None,
            pressed: None,
            focus: None,
            last_row: 0,
            dragging: false,
            drag_offset_y: 0.0,
            on_select_msg: 0,
            tracking_mouse: false,
        }
    }
}

thread_local! {
    static DIALOG: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<State> = RefCell::new(State::default());
    static PAINTER: RefCell<Option<DialogPainter>> = const { RefCell::new(None) };
}

fn row_count_for(filter: ContinentFilter) -> usize {
    match filter {
        ContinentFilter::All => SUPPORTED_LOCALES.len() + 1,
        ContinentFilter::Only(c) => SUPPORTED_LOCALES
            .iter()
            .filter(|loc| loc.continent == c)
            .count(),
    }
}

fn row_choice_at(filter: ContinentFilter, pos: usize) -> Option<RowChoice> {
    match filter {
        ContinentFilter::All => {
            if pos == 0 {
                Some(RowChoice::System)
            } else {
                let idx = pos - 1;
                (idx < SUPPORTED_LOCALES.len()).then_some(RowChoice::Locale(idx))
            }
        }
        ContinentFilter::Only(c) => SUPPORTED_LOCALES
            .iter()
            .enumerate()
            .filter(|(_, loc)| loc.continent == c)
            .nth(pos)
            .map(|(idx, _)| RowChoice::Locale(idx)),
    }
}

fn visible_rows(filter: ContinentFilter) -> Vec<RowChoice> {
    let mut rows = Vec::with_capacity(row_count_for(filter));
    if matches!(filter, ContinentFilter::All) {
        rows.push(RowChoice::System);
    }
    for (idx, loc) in SUPPORTED_LOCALES.iter().enumerate() {
        let include = match filter {
            ContinentFilter::All => true,
            ContinentFilter::Only(c) => loc.continent == c,
        };
        if include {
            rows.push(RowChoice::Locale(idx));
        }
    }
    rows
}

pub(super) fn pref_from_wparam(raw: usize) -> Option<&'static str> {
    if raw == 0 {
        Some(SYSTEM_PREF)
    } else {
        SUPPORTED_LOCALES.get(raw - 1).map(|l| l.tag)
    }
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
        let class = w!("VelliumTextActionsLanguages");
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
            260,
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
        let title = menu::wide(&format_dialog_title(&i18n::t("lang-picker-title")));

        let active_pref = menu::language_preference();
        let initial_rows = visible_rows(ContinentFilter::All);
        let active_row = initial_rows
            .iter()
            .position(|r| r.pref_tag().eq_ignore_ascii_case(&active_pref))
            .unwrap_or(0);
        let initial_scroll = ensure_row_visible(0.0, active_row, initial_rows.len());

        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.owner = owner;
            st.scale = scale;
            st.filter = ContinentFilter::All;
            st.scroll = initial_scroll;
            st.hover = None;
            st.pressed = None;
            st.focus = None;
            st.last_row = active_row;
            st.dragging = false;
            st.on_select_msg = notify_msg;
            st.tracking_mouse = false;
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
        DIALOG.with(|d| d.set(hwnd));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

pub(super) fn close() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Destroys only our owned language picker HWND.
        let _ = unsafe { DestroyWindow(hwnd) };
    }
}

pub(super) fn invalidate() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Requests repaint of our own language picker HWND on the UI thread.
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

fn contains(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn tab_rect(index: usize, rtl: bool) -> D2D_RECT_F {
    let count = ContinentFilter::ALL_TABS.len() as f32;
    let gap = 5.0;
    let total_w = (LIST_RIGHT - LIST_LEFT) - gap * (count - 1.0);
    let w = total_w / count;
    let left = if rtl {
        LIST_RIGHT - w - index as f32 * (w + gap)
    } else {
        LIST_LEFT + index as f32 * (w + gap)
    };
    rect(left, PILL_Y, left + w, PILL_Y + PILL_H)
}

fn close_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(
            LIST_LEFT,
            498.0,
            LIST_LEFT + DIALOG_PRIMARY_BTN_W,
            498.0 + DIALOG_PRIMARY_BTN_H,
        )
    } else {
        rect(
            LIST_RIGHT - DIALOG_PRIMARY_BTN_W,
            498.0,
            LIST_RIGHT,
            498.0 + DIALOG_PRIMARY_BTN_H,
        )
    }
}

fn footer_note_rect(rtl: bool) -> D2D_RECT_F {
    let pad = DIALOG_PRIMARY_BTN_W + 12.0;
    if rtl {
        rect(LIST_LEFT + pad, 490.0, LIST_RIGHT - 2.0, 538.0)
    } else {
        rect(LIST_LEFT + 2.0, 490.0, LIST_RIGHT - pad, 538.0)
    }
}

fn scrollbar_hit_rect(track_top: f32, track_bottom: f32, rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(LIST_LEFT, track_top, LIST_LEFT + SCROLLBAR_W, track_bottom)
    } else {
        rect(
            LIST_RIGHT - SCROLLBAR_W,
            track_top,
            LIST_RIGHT,
            track_bottom,
        )
    }
}

fn scrollbar_bar_x(rtl: bool) -> f32 {
    if rtl {
        LIST_LEFT + 5.0
    } else {
        LIST_RIGHT - 9.0
    }
}

fn viewport_h() -> f32 {
    LIST_BOTTOM - LIST_TOP - 12.0
}

fn max_scroll(row_count: usize) -> f32 {
    (row_count as f32 * ROW_H - viewport_h()).max(0.0)
}

fn clamp_scroll(v: f32, row_count: usize) -> f32 {
    v.clamp(0.0, max_scroll(row_count))
}

fn ensure_row_visible(scroll: f32, pos: usize, row_count: usize) -> f32 {
    let row_top = pos as f32 * ROW_H;
    let row_bottom = row_top + ROW_H;
    let view = viewport_h();
    let next = if row_top < scroll {
        row_top
    } else if row_bottom > scroll + view {
        row_bottom - view
    } else {
        scroll
    };
    clamp_scroll(next, row_count)
}

fn row_rect(pos: usize, scroll: f32, has_scrollbar: bool, rtl: bool) -> D2D_RECT_F {
    let y = LIST_TOP + 6.0 + pos as f32 * ROW_H - scroll;
    let (left, right) = if rtl {
        let l = if has_scrollbar {
            LIST_LEFT + SCROLLBAR_W + 4.0
        } else {
            LIST_LEFT + 8.0
        };
        (l, LIST_RIGHT - 6.0)
    } else {
        let r = if has_scrollbar {
            LIST_RIGHT - SCROLLBAR_W - 4.0
        } else {
            LIST_RIGHT - 8.0
        };
        (LIST_LEFT + 6.0, r)
    };
    rect(left, y, right, y + ROW_H)
}

fn thumb_metrics(scroll: f32, row_count: usize) -> Option<(f32, f32, f32, f32)> {
    let max_s = max_scroll(row_count);
    if max_s <= 0.5 {
        return None;
    }
    let track_top = LIST_TOP + 6.0;
    let track_bottom = LIST_BOTTOM - 6.0;
    let track_h = (track_bottom - track_top).max(1.0);
    let content_h = (row_count as f32 * ROW_H).max(1.0);
    let thumb_h = ((viewport_h() / content_h) * track_h).clamp(28.0, track_h);
    let ratio = (scroll / max_s).clamp(0.0, 1.0);
    let thumb_top = track_top + ratio * (track_h - thumb_h);
    Some((track_top, track_bottom, thumb_top, thumb_h))
}

fn hit_test_dir(x: f32, y: f32, scroll: f32, filter: ContinentFilter, rtl: bool) -> Option<Hit> {
    for idx in 0..ContinentFilter::ALL_TABS.len() {
        if contains(tab_rect(idx, rtl), x, y) {
            return Some(Hit::Tab(idx));
        }
    }
    if contains(close_rect(rtl), x, y) {
        return Some(Hit::Close);
    }
    let count = row_count_for(filter);
    let sb = thumb_metrics(scroll, count);
    if let Some((track_top, track_bottom, thumb_top, thumb_h)) = sb {
        let sb_rect = scrollbar_hit_rect(track_top, track_bottom, rtl);
        if contains(sb_rect, x, y) {
            if y >= thumb_top && y <= thumb_top + thumb_h {
                return Some(Hit::Thumb);
            }
            return Some(Hit::Track);
        }
    }
    let (list_l, list_r) = if rtl {
        (
            LIST_LEFT + if sb.is_some() { SCROLLBAR_W } else { 0.0 },
            LIST_RIGHT,
        )
    } else {
        (
            LIST_LEFT,
            LIST_RIGHT - if sb.is_some() { SCROLLBAR_W } else { 0.0 },
        )
    };
    if (list_l..=list_r).contains(&x) && (LIST_TOP + 6.0..=LIST_BOTTOM - 6.0).contains(&y) {
        for pos in 0..count {
            let r = row_rect(pos, scroll, sb.is_some(), rtl);
            if r.bottom <= LIST_TOP + 6.0 || r.top >= LIST_BOTTOM - 6.0 {
                continue;
            }
            if contains(r, x, y) {
                return Some(Hit::Row(pos));
            }
        }
    }
    None
}

fn hit_test(x: f32, y: f32, scroll: f32, filter: ContinentFilter) -> Option<Hit> {
    hit_test_dir(x, y, scroll, filter, i18n::is_rtl())
}

fn select_row(hwnd: HWND, row_pos: usize) {
    let (owner, notify_msg, choice) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.owner,
            st.on_select_msg,
            row_choice_at(st.filter, row_pos),
        )
    });
    if let Some(choice) = choice {
        // SAFETY: Posts selected language choice to Settings HWND before closing picker.
        unsafe {
            let _ = PostMessageW(
                Some(owner),
                notify_msg,
                WPARAM(choice.choice_wparam()),
                LPARAM(0),
            );
            let _ = DestroyWindow(hwnd);
        }
    }
}

fn tab_index_of(filter: ContinentFilter) -> usize {
    ContinentFilter::ALL_TABS
        .iter()
        .position(|&t| t == filter)
        .unwrap_or(0)
}

fn tab_slide_progress(started: Option<Instant>, now: Instant) -> f32 {
    let Some(t0) = started else {
        return 1.0;
    };
    let raw =
        (now.saturating_duration_since(t0).as_secs_f32() * 1000.0 / TAB_SLIDE_MS).clamp(0.0, 1.0);
    1.0 - (1.0 - raw).powi(3)
}

fn activate_tab(hwnd: HWND, tab_idx: usize) {
    if let Some(&filter) = ContinentFilter::ALL_TABS.get(tab_idx) {
        let start_timer = STATE.with(|s| {
            let mut st = s.borrow_mut();
            let prev_idx = tab_index_of(st.filter);
            st.filter = filter;
            st.scroll = 0.0;
            st.last_row = 0;
            if prev_idx != tab_idx && animations_enabled() {
                st.tab_anim_from = prev_idx;
                st.tab_anim_at = Some(Instant::now());
                true
            } else {
                st.tab_anim_from = tab_idx;
                st.tab_anim_at = None;
                false
            }
        });
        // SAFETY: Manages the tab-slide timer and repaints our owned picker window.
        unsafe {
            if start_timer {
                let _ = SetTimer(Some(hwnd), TAB_ANIM_TIMER, 16, None);
            } else {
                let _ = KillTimer(Some(hwnd), TAB_ANIM_TIMER);
            }
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn clear_capture_state(st: &mut State) -> bool {
    let changed = st.dragging || st.pressed.is_some();
    st.dragging = false;
    st.pressed = None;
    changed
}

fn handle_keydown(hwnd: HWND, vk: VIRTUAL_KEY) -> bool {
    if vk == VK_ESCAPE {
        // SAFETY: Destroys only our owned dialog HWND on Escape.
        let _ = unsafe { DestroyWindow(hwnd) };
        return true;
    }
    let shift = (unsafe { GetKeyState(i32::from(VK_SHIFT.0)) } as u16 & 0x8000) != 0;
    let tab_count = ContinentFilter::ALL_TABS.len();
    let row_count = STATE.with(|s| row_count_for(s.borrow().filter));

    if vk == VK_TAB {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            let active_tab = ContinentFilter::ALL_TABS
                .iter()
                .position(|&t| t == st.filter)
                .unwrap_or(0);
            let clamped_row = st.last_row.min(row_count.saturating_sub(1));
            st.focus = Some(match (st.focus, shift) {
                (None, false) => FocusTarget::Tab(active_tab),
                (None, true) => FocusTarget::Close,
                (Some(FocusTarget::Tab(_)), false) => FocusTarget::List(clamped_row),
                (Some(FocusTarget::List(_)), false) => FocusTarget::Close,
                (Some(FocusTarget::Close), false) => FocusTarget::Tab(active_tab),
                (Some(FocusTarget::Tab(_)), true) => FocusTarget::Close,
                (Some(FocusTarget::List(_)), true) => FocusTarget::Tab(active_tab),
                (Some(FocusTarget::Close), true) => FocusTarget::List(clamped_row),
            });
            if let Some(FocusTarget::List(r)) = st.focus {
                st.scroll = ensure_row_visible(st.scroll, r, row_count);
            }
        });
        let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
        return true;
    }

    let focus = STATE.with(|s| s.borrow().focus);
    if matches!(vk, VK_LEFT | VK_RIGHT)
        && let Some(FocusTarget::Tab(idx)) = focus
    {
        let rtl = i18n::is_rtl();
        let move_prev = (vk == VK_LEFT) ^ rtl;
        let next = if move_prev {
            idx.checked_sub(1).unwrap_or(tab_count - 1)
        } else {
            (idx + 1) % tab_count
        };
        STATE.with(|s| s.borrow_mut().focus = Some(FocusTarget::Tab(next)));
        activate_tab(hwnd, next);
        return true;
    }

    if matches!(vk, VK_RETURN | VK_SPACE) {
        match focus {
            Some(FocusTarget::Tab(idx)) => {
                activate_tab(hwnd, idx);
                return true;
            }
            Some(FocusTarget::List(row)) => {
                select_row(hwnd, row);
                return true;
            }
            Some(FocusTarget::Close) => {
                let _ = unsafe { DestroyWindow(hwnd) };
                return true;
            }
            None => {}
        }
    }

    if matches!(vk, VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT | VK_HOME | VK_END) && row_count > 0 {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            let in_list = matches!(st.focus, Some(FocusTarget::List(_)));
            let cur = match st.focus {
                Some(FocusTarget::List(r)) => r.min(row_count - 1),
                _ => st.last_row.min(row_count - 1),
            };
            let next = match vk {
                VK_UP if !in_list => cur,
                VK_DOWN if !in_list => cur,
                VK_UP => cur.saturating_sub(1),
                VK_DOWN => (cur + 1).min(row_count - 1),
                VK_PRIOR => cur.saturating_sub(8),
                VK_NEXT => (cur + 8).min(row_count - 1),
                VK_HOME => 0,
                VK_END => row_count - 1,
                _ => cur,
            };
            st.last_row = next;
            st.focus = Some(FocusTarget::List(next));
            st.scroll = ensure_row_visible(st.scroll, next, row_count);
        });
        let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
        return true;
    }

    false
}

extern "system" fn dialog_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Handles messages strictly for our owned Global Language Picker HWND.
    unsafe {
        match message {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let mut client = RECT::default();
                let mut recreated = false;
                if GetClientRect(hwnd, &mut client).is_ok() {
                    recreated = paint(dc, client);
                }
                let _ = EndPaint(hwnd, &ps);
                if recreated {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let (changed, need_track) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let need_track = !st.tracking_mouse;
                    st.tracking_mouse = true;
                    let lx = px / st.scale;
                    let ly = py / st.scale;
                    let rows_len = row_count_for(st.filter);
                    if st.dragging {
                        if let Some((track_top, track_bottom, _, thumb_h)) =
                            thumb_metrics(st.scroll, rows_len)
                        {
                            let avail = (track_bottom - track_top - thumb_h).max(1.0);
                            let ratio =
                                ((ly - st.drag_offset_y - track_top) / avail).clamp(0.0, 1.0);
                            let next = clamp_scroll(ratio * max_scroll(rows_len), rows_len);
                            let moved = (next - st.scroll).abs() > 0.25;
                            st.scroll = next;
                            return (moved, need_track);
                        }
                        return (false, need_track);
                    }
                    let prev = st.hover;
                    st.hover = hit_test(lx, ly, st.scroll, st.filter);
                    (st.hover != prev, need_track)
                });
                if need_track {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut track);
                }
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let (changed, release_cap) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.tracking_mouse = false;
                    if st.dragging {
                        return (false, false);
                    }
                    let had_hover = st.hover.take().is_some();
                    let had_pressed = st.pressed.take().is_some();
                    (had_hover || had_pressed, had_pressed)
                });
                if release_cap {
                    release_capture_if_owned(hwnd);
                }
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR if (lp.0 & 0xFFFF) as u32 == HTCLIENT => {
                let interactive = STATE.with(|s| {
                    matches!(
                        s.borrow().hover,
                        Some(Hit::Tab(_) | Hit::Row(_) | Hit::Close)
                    )
                });
                let id = if interactive { IDC_HAND } else { IDC_ARROW };
                if let Ok(cursor) = LoadCursorW(None, id) {
                    SetCursor(Some(cursor));
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, message, wp, lp)
            }
            WM_LBUTTONDOWN => {
                let _ = SetFocus(Some(hwnd));
                let (px, py) = client_mouse_xy(hwnd, lp);
                let (scale, scroll, filter) = STATE.with(|s| {
                    let st = s.borrow();
                    (st.scale, st.scroll, st.filter)
                });
                let lx = px / scale;
                let ly = py / scale;
                let hit = hit_test(lx, ly, scroll, filter);
                let rows_len = row_count_for(filter);
                match hit {
                    Some(Hit::Thumb) => {
                        if let Some((_, _, thumb_top, _)) = thumb_metrics(scroll, rows_len) {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.dragging = true;
                                st.drag_offset_y = ly - thumb_top;
                                st.pressed = Some(Hit::Thumb);
                            });
                            let _ = SetCapture(hwnd);
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                    Some(Hit::Track) => {
                        if let Some((track_top, track_bottom, _, thumb_h)) =
                            thumb_metrics(scroll, rows_len)
                        {
                            let avail = (track_bottom - track_top - thumb_h).max(1.0);
                            let ratio = ((ly - track_top - thumb_h * 0.5) / avail).clamp(0.0, 1.0);
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                st.scroll = clamp_scroll(ratio * max_scroll(rows_len), rows_len);
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                    Some(target @ (Hit::Tab(_) | Hit::Row(_) | Hit::Close)) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.pressed = Some(target);
                            st.focus = None;
                        });
                        let _ = SetCapture(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    None => {}
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let (was_dragging, pressed, scale, scroll, filter) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.dragging;
                    st.dragging = false;
                    let p = st.pressed.take();
                    (d, p, st.scale, st.scroll, st.filter)
                });
                release_capture_if_owned(hwnd);
                let lx = px / scale;
                let ly = py / scale;
                let release_hit = hit_test(lx, ly, scroll, filter);
                STATE.with(|s| s.borrow_mut().hover = release_hit);
                if !was_dragging && pressed.is_some() && release_hit == pressed {
                    match release_hit {
                        Some(Hit::Tab(idx)) => activate_tab(hwnd, idx),
                        Some(Hit::Row(pos)) => select_row(hwnd, pos),
                        Some(Hit::Close) => {
                            let _ = DestroyWindow(hwnd);
                        }
                        _ => {}
                    }
                } else {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                let changed = STATE.with(|s| clear_capture_state(&mut s.borrow_mut()));
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) as u16 as i16) as f32;
                let moved = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let rows_len = row_count_for(st.filter);
                    let next = clamp_scroll(st.scroll - (delta / 120.0) * ROW_H * 3.0, rows_len);
                    let m = (next - st.scroll).abs() > 0.25;
                    st.scroll = next;
                    m
                });
                if moved {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                if handle_keydown(hwnd, VIRTUAL_KEY(wp.0 as u16)) {
                    LRESULT(0)
                } else {
                    DefWindowProcW(hwnd, message, wp, lp)
                }
            }
            WM_DPICHANGED => {
                let ex_style = WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
                if let Some((_, scale)) = handle_dialog_dpi_changed(
                    hwnd,
                    wp,
                    lp,
                    (LOGICAL_W as f32, LOGICAL_H as f32),
                    260,
                    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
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
            WM_TIMER if wp.0 == TAB_ANIM_TIMER => {
                let settled = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let done = tab_slide_progress(st.tab_anim_at, Instant::now()) >= 0.999;
                    if done {
                        st.tab_anim_from = tab_index_of(st.filter);
                        st.tab_anim_at = None;
                    }
                    done
                });
                if settled {
                    let _ = KillTimer(Some(hwnd), TAB_ANIM_TIMER);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), TAB_ANIM_TIMER);
                DIALOG.with(|d| d.set(HWND::default()));
                PAINTER.with(|p| *p.borrow_mut() = None);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wp, lp),
        }
    }
}

struct CachedPickerView {
    catalog_gen: u64,
    filter: ContinentFilter,
    tabs_w: [Vec<u16>; 6],
    note_w: Vec<u16>,
    close_w: Vec<u16>,
    rows: Vec<RowChoice>,
    row_labels: Vec<(Vec<u16>, Vec<u16>)>,
}

impl CachedPickerView {
    fn build(catalog_gen: u64, filter: ContinentFilter) -> Self {
        let detected_system = i18n::detect_system_locale();
        let tabs_w = std::array::from_fn(|idx| {
            ContinentFilter::ALL_TABS[idx]
                .label()
                .encode_utf16()
                .collect()
        });
        let note_w = i18n::t("lang-picker-restart-note").encode_utf16().collect();
        let close_w = i18n::t("lang-picker-close").encode_utf16().collect();
        let rtl_badge = i18n::t("lang-picker-rtl-badge");
        let rtl_ui = i18n::is_rtl();
        let sys_primary: Vec<u16> = i18n::t("lang-picker-system").encode_utf16().collect();
        let sys_meta_str = if rtl_ui {
            if detected_system.rtl {
                format!(
                    "{} · \u{2066}{}\u{2069}",
                    detected_system.autonym, detected_system.tag
                )
            } else {
                format!(
                    "\u{2066}{}\u{2069} · \u{2066}{}\u{2069}",
                    detected_system.autonym, detected_system.tag
                )
            }
        } else {
            format!("{} · {}", detected_system.autonym, detected_system.tag)
        };
        let sys_meta: Vec<u16> = sys_meta_str.encode_utf16().collect();
        let cont_labels = [
            i18n::continent_label(Continent::Europe),
            i18n::continent_label(Continent::Americas),
            i18n::continent_label(Continent::Asia),
            i18n::continent_label(Continent::Africa),
            i18n::continent_label(Continent::Oceania),
        ];
        let rows = visible_rows(filter);
        let row_labels = rows
            .iter()
            .map(|&choice| match choice {
                RowChoice::System => (sys_primary.clone(), sys_meta.clone()),
                RowChoice::Locale(idx) => {
                    let loc: &LocaleInfo = &SUPPORTED_LOCALES[idx];
                    let cont = &cont_labels[loc.continent as usize];
                    let meta = if rtl_ui {
                        if loc.rtl {
                            format!("{cont} · \u{2066}{}\u{2069} · {rtl_badge}", loc.tag)
                        } else {
                            format!("{cont} · \u{2066}{}\u{2069}", loc.tag)
                        }
                    } else if loc.rtl {
                        format!("{cont} · {} · {rtl_badge}", loc.tag)
                    } else {
                        format!("{cont} · {}", loc.tag)
                    };
                    let primary: Vec<u16> = if rtl_ui && !loc.rtl {
                        let mut v = Vec::with_capacity(loc.autonym.len() + 2);
                        v.push(0x2066);
                        v.extend(loc.autonym.encode_utf16());
                        v.push(0x2069);
                        v
                    } else {
                        loc.autonym.encode_utf16().collect()
                    };
                    (primary, meta.encode_utf16().collect())
                }
            })
            .collect();
        Self {
            catalog_gen,
            filter,
            tabs_w,
            note_w,
            close_w,
            rows,
            row_labels,
        }
    }
}

struct DialogPainter {
    factory: ID2D1Factory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke: ID2D1StrokeStyle,
    body_fmt: IDWriteTextFormat,
    meta_fmt: IDWriteTextFormat,
    pill_fmt: IDWriteTextFormat,
    note_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
    view_cache: Option<CachedPickerView>,
    recreate_streak: u8,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        let locale_w = i18n::bcp47_wide();
        let rtl = i18n::is_rtl();
        // SAFETY: Single-threaded D2D/DirectWrite resources stay strictly on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let stroke = create_round_stroke_style(&factory)?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let make_fmt = |size: f32,
                            weight: DWRITE_FONT_WEIGHT,
                            align: DWRITE_TEXT_ALIGNMENT,
                            wrap: bool|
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
                fmt.SetTextAlignment(align)?;
                fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                if rtl {
                    let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
                }
                if wrap {
                    fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
                } else {
                    fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                    let ellipsis = write.CreateEllipsisTrimmingSign(&fmt)?;
                    fmt.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            delimiter: 0,
                            delimiterCount: 0,
                        },
                        &ellipsis,
                    )?;
                }
                Ok(fmt)
            };
            let body_fmt = make_fmt(
                13.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let meta_fmt = make_fmt(
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                false,
            )?;
            let pill_fmt = make_fmt(
                11.2,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let note_fmt = make_fmt(
                11.3,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            Ok(Self {
                factory,
                target,
                brush,
                stroke,
                body_fmt,
                meta_fmt,
                pill_fmt,
                note_fmt,
                buffer: DibBuffer::new()?,
                view_cache: None,
                recreate_streak: 0,
            })
        }
    }

    unsafe fn fill_round(
        &self,
        r: D2D_RECT_F,
        radius: f32,
        fill: D2D1_COLOR_F,
        border: D2D1_COLOR_F,
    ) {
        let rr = D2D1_ROUNDED_RECT {
            rect: r,
            radiusX: radius,
            radiusY: radius,
        };
        // SAFETY: Valid D2D render target during BeginDraw..EndDraw.
        unsafe {
            self.brush.SetColor(&fill);
            self.target.FillRoundedRectangle(&rr, &self.brush);
            if border.a > 0.01 {
                self.brush.SetColor(&border);
                self.target
                    .DrawRoundedRectangle(&rr, &self.brush, 1.0, None);
            }
        }
    }

    unsafe fn draw_wide(
        &self,
        wide: &[u16],
        fmt: &IDWriteTextFormat,
        r: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        // SAFETY: Valid D2D render target during BeginDraw..EndDraw.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                wide,
                fmt,
                &r,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn ensure_view_cache(&mut self, filter: ContinentFilter) {
        let generation = i18n::catalog_generation();
        let valid = self
            .view_cache
            .as_ref()
            .is_some_and(|c| c.catalog_gen == generation && c.filter == filter);
        if !valid {
            self.view_cache = Some(CachedPickerView::build(generation, filter));
        }
    }

    fn render(&mut self, dc: HDC, client: RECT) -> bool {
        let width = client.right.max(1);
        let height = client.bottom.max(1);
        if !self.buffer.ensure_at_least(width, height) {
            return false;
        }
        let (scale, filter, tab_from, tab_at, scroll, hover, pressed, focus, dragging) = STATE
            .with(|s| {
                let st = s.borrow();
                (
                    st.scale,
                    st.filter,
                    st.tab_anim_from,
                    st.tab_anim_at,
                    st.scroll,
                    st.hover,
                    st.pressed,
                    st.focus,
                    st.dragging,
                )
            });
        self.ensure_view_cache(filter);
        let Some(view) = self.view_cache.as_ref() else {
            return false;
        };
        let active_pref = menu::language_preference();
        let rtl = i18n::is_rtl();
        let hc = high_contrast_enabled();
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        // SAFETY: buffer.dc() holds a live 32-bit DIBSection of at least width x height pixels.
        unsafe {
            let pal = DialogPalette::current(hc);
            let accent = pal.accent;
            let accent_text = pal.accent_text;
            let bg = pal.bg;
            let card_bg = pal.card_bg;
            let text_main = pal.text;
            let text_muted = pal.muted;
            let card_border = pal.card_border;

            if self.target.BindDC(self.buffer.dc(), &local).is_err() {
                return false;
            }
            self.target.BeginDraw();
            self.target.SetTransform(&Matrix3x2 {
                M11: scale,
                M22: scale,
                ..Default::default()
            });
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.Clear(Some(&bg));

            // Clean borderless underline continent tab strip (skip hairline in HC where boxed tabs carry borders)
            if !hc {
                self.brush.SetColor(&card_border);
                self.target.DrawLine(
                    Vector2 {
                        X: LIST_LEFT,
                        Y: PILL_Y + PILL_H,
                    },
                    Vector2 {
                        X: LIST_RIGHT,
                        Y: PILL_Y + PILL_H,
                    },
                    &self.brush,
                    1.0,
                    None,
                );
            }
            for (idx, &tab) in ContinentFilter::ALL_TABS.iter().enumerate() {
                let r = tab_rect(idx, rtl);
                let active = tab == filter;
                let hovered = hover == Some(Hit::Tab(idx));
                let is_pressed = pressed == Some(Hit::Tab(idx));
                let focused = focus == Some(FocusTarget::Tab(idx));
                if hc {
                    let (fill, border, ink) = if active || hovered {
                        (accent, text_main, accent_text)
                    } else {
                        (bg, if focused { accent } else { text_main }, text_main)
                    };
                    self.fill_round(r, 6.0, fill, border);
                    if focused && (active || hovered) {
                        self.brush.SetColor(&accent_text);
                        self.target.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: rect(
                                    r.left + 2.0,
                                    r.top + 2.0,
                                    r.right - 2.0,
                                    r.bottom - 2.0,
                                ),
                                radiusX: 4.0,
                                radiusY: 4.0,
                            },
                            &self.brush,
                            1.5,
                            None,
                        );
                    }
                    self.draw_wide(&view.tabs_w[idx], &self.pill_fmt, r, ink);
                } else {
                    if is_pressed || hovered {
                        let fill = if is_pressed {
                            pal.ctrl_pressed
                        } else {
                            pal.ctrl_hover
                        };
                        self.fill_round(
                            rect(r.left, r.top, r.right, r.bottom - 2.0),
                            6.0,
                            fill,
                            rgba(0, 0, 0, 0.0),
                        );
                    }
                    if focused {
                        self.fill_round(
                            rect(r.left + 0.5, r.top + 0.5, r.right - 0.5, r.bottom - 2.5),
                            6.0,
                            rgba(0, 0, 0, 0.0),
                            accent,
                        );
                    }
                    let ink = if active || hovered || is_pressed {
                        text_main
                    } else {
                        text_muted
                    };
                    self.draw_wide(&view.tabs_w[idx], &self.pill_fmt, r, ink);
                }
            }
            if !hc {
                let active_idx = tab_index_of(filter);
                let from_r = tab_rect(tab_from.min(ContinentFilter::ALL_TABS.len() - 1), rtl);
                let to_r = tab_rect(active_idx, rtl);
                let p_slide = tab_slide_progress(tab_at, Instant::now());
                let bar_inset = 10.0;
                let from_l = (from_r.left + bar_inset).min(from_r.right - 4.0);
                let from_ri = (from_r.right - bar_inset).max(from_l + 4.0);
                let to_l = (to_r.left + bar_inset).min(to_r.right - 4.0);
                let to_ri = (to_r.right - bar_inset).max(to_l + 4.0);
                let ul_l = from_l + (to_l - from_l) * p_slide;
                let ul_r = from_ri + (to_ri - from_ri) * p_slide;
                self.brush.SetColor(&accent);
                self.target.FillRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(ul_l, to_r.bottom - 2.5, ul_r, to_r.bottom),
                        radiusX: 1.25,
                        radiusY: 1.25,
                    },
                    &self.brush,
                );
            }

            // List card surface
            let list_rc = rect(LIST_LEFT, LIST_TOP, LIST_RIGHT, LIST_BOTTOM);
            self.fill_round(list_rc, 10.0, card_bg, card_border);

            let sb = thumb_metrics(scroll, view.rows.len());
            let clip_rc = rect(
                LIST_LEFT + 2.0,
                LIST_TOP + 6.0,
                LIST_RIGHT - 2.0,
                LIST_BOTTOM - 6.0,
            );
            self.target
                .PushAxisAlignedClip(&clip_rc, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            for (pos, (&choice, (primary_w, meta_w_text))) in
                view.rows.iter().zip(view.row_labels.iter()).enumerate()
            {
                let r = row_rect(pos, scroll, sb.is_some(), rtl);
                if r.bottom < LIST_TOP || r.top > LIST_BOTTOM {
                    continue;
                }
                let is_selected = choice.pref_tag().eq_ignore_ascii_case(&active_pref);
                let row_hovered = hover == Some(Hit::Row(pos));
                let row_focused = focus == Some(FocusTarget::List(pos));
                if row_hovered || row_focused || is_selected {
                    let row_fill = if hc {
                        if row_hovered { accent } else { bg }
                    } else if row_hovered {
                        rgba(26, 26, 33, 1.0)
                    } else if is_selected {
                        let a = menu::effective_accent_rgb();
                        rgba(
                            (12.0 + f32::from(a.0) * 0.10).round() as u8,
                            (12.0 + f32::from(a.1) * 0.10).round() as u8,
                            (16.0 + f32::from(a.2) * 0.10).round() as u8,
                            1.0,
                        )
                    } else {
                        rgba(20, 20, 26, 1.0)
                    };
                    let row_border = if row_focused {
                        if hc && row_hovered { text_main } else { accent }
                    } else if is_selected && !hc {
                        let a = menu::effective_amoled_accent_rgb();
                        rgba(a.0, a.1, a.2, 0.52)
                    } else {
                        rgba(0, 0, 0, 0.0)
                    };
                    self.fill_round(r, 7.0, row_fill, row_border);
                }

                // Selection indicator check on leading edge (left in LTR, right in RTL)
                let check_x = if rtl { r.right - 22.0 } else { r.left + 12.0 };
                let check_cy = (r.top + r.bottom) * 0.5;
                let ink = if hc && row_hovered {
                    accent_text
                } else {
                    text_main
                };
                let sub_ink = if hc && row_hovered {
                    accent_text
                } else {
                    text_muted
                };

                if is_selected {
                    self.brush.SetColor(&if hc && row_hovered {
                        accent_text
                    } else {
                        accent
                    });
                    self.target.DrawLine(
                        Vector2 {
                            X: check_x,
                            Y: check_cy + 0.5,
                        },
                        Vector2 {
                            X: check_x + 3.5,
                            Y: check_cy + 4.0,
                        },
                        &self.brush,
                        1.9,
                        Some(&self.stroke),
                    );
                    self.target.DrawLine(
                        Vector2 {
                            X: check_x + 3.5,
                            Y: check_cy + 4.0,
                        },
                        Vector2 {
                            X: check_x + 9.5,
                            Y: check_cy - 3.5,
                        },
                        &self.brush,
                        1.9,
                        Some(&self.stroke),
                    );
                }

                let meta_w = 205.0;
                let (primary_rc, meta_rc) = if rtl {
                    let text_right = r.right - 30.0;
                    let meta_right = (r.left + meta_w + 10.0).min(text_right - 80.0);
                    (
                        rect(meta_right + 8.0, r.top, text_right, r.bottom),
                        rect(r.left + 10.0, r.top, meta_right, r.bottom),
                    )
                } else {
                    let text_left = r.left + 30.0;
                    let meta_left = (r.right - meta_w - 10.0).max(text_left + 80.0);
                    (
                        rect(text_left, r.top, meta_left - 8.0, r.bottom),
                        rect(meta_left, r.top, r.right - 10.0, r.bottom),
                    )
                };
                self.draw_wide(primary_w, &self.body_fmt, primary_rc, ink);
                self.draw_wide(meta_w_text, &self.meta_fmt, meta_rc, sub_ink);
            }
            self.target.PopAxisAlignedClip();

            // Minimal AMOLED vertical scrollbar (shared across all dialogs)
            if let Some((_, _, thumb_top, thumb_h)) = sb {
                let sb_x = scrollbar_bar_x(rtl);
                draw_dialog_scrollbar(
                    &self.target,
                    &self.brush,
                    sb_x,
                    thumb_top,
                    thumb_h,
                    dragging || hover == Some(Hit::Thumb),
                    &pal,
                );
            }

            // Footer automatic restart note + Close pill (mirrored in RTL)
            self.draw_wide(
                &view.note_w,
                &self.note_fmt,
                footer_note_rect(rtl),
                text_muted,
            );
            let close_rc = close_rect(rtl);
            let close_hover = hover == Some(Hit::Close);
            let close_pressed = pressed == Some(Hit::Close);
            let close_focus = focus == Some(FocusTarget::Close);
            let (c_fill, c_border, c_ink) = if hc {
                if close_hover || close_pressed {
                    (accent, text_main, accent_text)
                } else {
                    (bg, if close_focus { accent } else { text_main }, text_main)
                }
            } else if close_pressed {
                (pal.ctrl_pressed, rgba(66, 66, 78, 1.0), pal.btn_text)
            } else if close_hover {
                (pal.ctrl_hover, rgba(74, 74, 88, 1.0), pal.btn_text)
            } else {
                (
                    pal.ctrl_bg,
                    if close_focus { accent } else { pal.border },
                    pal.btn_text,
                )
            };
            self.fill_round(close_rc, DIALOG_PRIMARY_BTN_RADIUS, c_fill, c_border);
            if close_focus {
                let ring_c = if hc && (close_hover || close_pressed) {
                    accent_text
                } else {
                    accent
                };
                self.brush.SetColor(&ring_c);
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(
                            close_rc.left + 1.0,
                            close_rc.top + 1.0,
                            close_rc.right - 1.0,
                            close_rc.bottom - 1.0,
                        ),
                        radiusX: (DIALOG_PRIMARY_BTN_RADIUS - 1.0).max(1.0),
                        radiusY: (DIALOG_PRIMARY_BTN_RADIUS - 1.0).max(1.0),
                    },
                    &self.brush,
                    1.8,
                    None,
                );
            }
            self.draw_wide(&view.close_w, &self.pill_fmt, close_rc, c_ink);

            let finish = self.target.EndDraw(None, None);
            if let Err(err) = finish {
                if err.code() == D2DERR_RECREATE_TARGET && self.recreate_streak < 2 {
                    self.recreate_streak += 1;
                    if let Ok((target, brush)) = create_bgra_dc_target(&self.factory) {
                        self.target = target;
                        self.brush = brush;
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
    fn continent_filters_cover_all_supported_locales_cleanly() {
        let all = visible_rows(ContinentFilter::All);
        assert_eq!(all.len(), SUPPORTED_LOCALES.len() + 1);
        assert_eq!(all[0], RowChoice::System);

        let mut continent_sum = 0;
        for c in Continent::ALL {
            let filtered = visible_rows(ContinentFilter::Only(c));
            assert!(!filtered.is_empty(), "continent {c:?} must have locales");
            assert!(
                filtered.iter().all(|r| matches!(r, RowChoice::Locale(_))),
                "continent tabs must not duplicate System row"
            );
            continent_sum += filtered.len();
        }
        assert_eq!(continent_sum, SUPPORTED_LOCALES.len());
        assert_eq!(pref_from_wparam(0), Some(SYSTEM_PREF));
        assert_eq!(pref_from_wparam(1), Some(SUPPORTED_LOCALES[0].tag));
        assert_eq!(pref_from_wparam(SUPPORTED_LOCALES.len() + 1), None);
    }

    #[test]
    fn language_picker_rtl_geometry_mirrors_tabs_scrollbar_and_footer_cleanly() {
        let ltr_first = tab_rect(0, false);
        let rtl_first = tab_rect(0, true);
        assert!(ltr_first.left < rtl_first.left);
        assert!(rtl_first.right <= LIST_RIGHT + 0.5);
        assert!(close_rect(true).right < footer_note_rect(true).left);
        assert!(footer_note_rect(false).right < close_rect(false).left);
        assert!(scrollbar_bar_x(true) < LIST_LEFT + SCROLLBAR_W);
        assert!(scrollbar_bar_x(false) > LIST_RIGHT - SCROLLBAR_W);
        let row_rtl = row_rect(0, 0.0, true, true);
        assert!(row_rtl.left > LIST_LEFT + SCROLLBAR_W);
        assert!(
            hit_test_dir(
                close_rect(true).left + 10.0,
                close_rect(true).top + 10.0,
                0.0,
                ContinentFilter::All,
                true
            ) == Some(Hit::Close)
        );
        assert!(
            hit_test_dir(
                rtl_first.left + 10.0,
                rtl_first.top + 10.0,
                0.0,
                ContinentFilter::All,
                true
            ) == Some(Hit::Tab(0))
        );
    }

    #[test]
    fn language_picker_dpi_scale_clamps_within_constrained_laptop_work_area() {
        let scale = compute_clamped_dialog_scale(
            (1366, 728),
            (16, 39),
            (LOGICAL_W as f32, LOGICAL_H as f32),
            260,
            144,
        );
        let win_w = (LOGICAL_W as f32 * scale).round() as i32 + 16;
        let win_h = (LOGICAL_H as f32 * scale).round() as i32 + 39;
        assert!(win_w <= 1366, "picker overflowed width: {win_w}");
        assert!(win_h <= 728, "picker overflowed height: {win_h}");
        assert!(
            (viewport_h() % ROW_H).abs() < 0.01,
            "language list inner height {} must be an exact multiple of ROW_H {ROW_H}",
            viewport_h()
        );
    }
}
