//! AMOLED black Global Language Picker dialog grouped by continent with minimal Direct2D
//! scrollbar, keyboard navigation, High Contrast support, and automatic restart notice.
use super::{
    i18n::{self, Continent, LocaleInfo, SUPPORTED_LOCALES, SYSTEM_PREF},
    menu,
    ui_common::{
        DibBuffer, apply_amoled_chrome, colorref_to_d2d, high_contrast_enabled, rgba_u8 as rgba,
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
            Dxgi::Common::*,
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::*,
            Input::KeyboardAndMouse::{
                GetKeyState, ReleaseCapture, SetCapture, SetFocus, TME_LEAVE, TRACKMOUSEEVENT,
                TrackMouseEvent, VIRTUAL_KEY, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT,
                VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 540;
const LOGICAL_H: i32 = 568;
const PILL_Y: f32 = 50.0;
const PILL_H: f32 = 28.0;
const LIST_LEFT: f32 = 16.0;
const LIST_TOP: f32 = 88.0;
const LIST_RIGHT: f32 = 524.0;
const LIST_BOTTOM: f32 = 486.0;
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

struct State {
    owner: HWND,
    scale: f32,
    filter: ContinentFilter,
    scroll: f32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    focus: Option<FocusTarget>,
    last_row: usize,
    dragging: bool,
    drag_offset_y: f32,
    on_select_msg: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            owner: HWND::default(),
            scale: 1.0,
            filter: ContinentFilter::All,
            scroll: 0.0,
            hover: None,
            pressed: None,
            focus: None,
            last_row: 0,
            dragging: false,
            drag_offset_y: 0.0,
            on_select_msg: 0,
        }
    }
}

thread_local! {
    static DIALOG: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<State> = RefCell::new(State::default());
    static PAINTER: RefCell<Option<DialogPainter>> = const { RefCell::new(None) };
}

fn visible_rows(filter: ContinentFilter) -> Vec<RowChoice> {
    let mut rows = Vec::with_capacity(SUPPORTED_LOCALES.len() + 1);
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
        let class = w!("ContextActionsNativeLanguages");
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
        let avail_w = (work.right - work.left - chrome_w - 16).max(260) as f32;
        let avail_h = (work.bottom - work.top - chrome_h - 16).max(260) as f32;
        let scale = (dpi as f32 / 96.0)
            .min(avail_w / LOGICAL_W as f32)
            .min(avail_h / LOGICAL_H as f32)
            .max(0.5);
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
        let title = menu::wide(&i18n::t("lang-picker-title"));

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
        });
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

fn tab_rect(index: usize) -> D2D_RECT_F {
    let count = ContinentFilter::ALL_TABS.len() as f32;
    let gap = 6.0;
    let total_w = (LIST_RIGHT - LIST_LEFT) - gap * (count - 1.0);
    let w = total_w / count;
    let left = LIST_LEFT + index as f32 * (w + gap);
    rect(left, PILL_Y, left + w, PILL_Y + PILL_H)
}

const fn close_rect() -> D2D_RECT_F {
    rect(430.0, 514.0, 524.0, 546.0)
}

fn viewport_h() -> f32 {
    LIST_BOTTOM - LIST_TOP - 8.0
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

fn row_rect(pos: usize, scroll: f32, has_scrollbar: bool) -> D2D_RECT_F {
    let y = LIST_TOP + 4.0 + pos as f32 * ROW_H - scroll;
    let right = if has_scrollbar {
        LIST_RIGHT - SCROLLBAR_W - 4.0
    } else {
        LIST_RIGHT - 8.0
    };
    rect(LIST_LEFT + 6.0, y, right, y + ROW_H)
}

fn thumb_metrics(scroll: f32, row_count: usize) -> Option<(f32, f32, f32, f32)> {
    let max_s = max_scroll(row_count);
    if max_s <= 0.5 {
        return None;
    }
    let track_top = LIST_TOP + 8.0;
    let track_bottom = LIST_BOTTOM - 8.0;
    let track_h = (track_bottom - track_top).max(1.0);
    let content_h = (row_count as f32 * ROW_H).max(1.0);
    let thumb_h = ((viewport_h() / content_h) * track_h).clamp(28.0, track_h);
    let ratio = (scroll / max_s).clamp(0.0, 1.0);
    let thumb_top = track_top + ratio * (track_h - thumb_h);
    Some((track_top, track_bottom, thumb_top, thumb_h))
}

fn hit_test(x: f32, y: f32, scroll: f32, filter: ContinentFilter) -> Option<Hit> {
    for idx in 0..ContinentFilter::ALL_TABS.len() {
        if contains(tab_rect(idx), x, y) {
            return Some(Hit::Tab(idx));
        }
    }
    if contains(close_rect(), x, y) {
        return Some(Hit::Close);
    }
    let rows = visible_rows(filter);
    let sb = thumb_metrics(scroll, rows.len());
    if let Some((track_top, track_bottom, thumb_top, thumb_h)) = sb {
        let sb_rect = rect(
            LIST_RIGHT - SCROLLBAR_W,
            track_top,
            LIST_RIGHT,
            track_bottom,
        );
        if contains(sb_rect, x, y) {
            if y >= thumb_top && y <= thumb_top + thumb_h {
                return Some(Hit::Thumb);
            }
            return Some(Hit::Track);
        }
    }
    let list_right = LIST_RIGHT - if sb.is_some() { SCROLLBAR_W } else { 0.0 };
    if (LIST_LEFT..=list_right).contains(&x) && (LIST_TOP..=LIST_BOTTOM).contains(&y) {
        for pos in 0..rows.len() {
            let r = row_rect(pos, scroll, sb.is_some());
            if r.bottom < LIST_TOP || r.top > LIST_BOTTOM {
                continue;
            }
            if contains(r, x, y) {
                return Some(Hit::Row(pos));
            }
        }
    }
    None
}

fn select_row(hwnd: HWND, row_pos: usize) {
    let (owner, notify_msg, choice) = STATE.with(|s| {
        let st = s.borrow();
        let rows = visible_rows(st.filter);
        (st.owner, st.on_select_msg, rows.get(row_pos).copied())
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

fn activate_tab(hwnd: HWND, tab_idx: usize) {
    if let Some(&filter) = ContinentFilter::ALL_TABS.get(tab_idx) {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.filter = filter;
            st.scroll = 0.0;
            st.last_row = 0;
        });
        // SAFETY: Repaints our owned picker window after switching continent filter.
        let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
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
    let row_count = STATE.with(|s| visible_rows(s.borrow().filter).len());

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
        let next = if vk == VK_LEFT {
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
            let cur = match st.focus {
                Some(FocusTarget::List(r)) => r.min(row_count - 1),
                _ => st.last_row.min(row_count - 1),
            };
            let next = match vk {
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
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let (changed, need_track) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let lx = px / st.scale;
                    let ly = py / st.scale;
                    let rows_len = visible_rows(st.filter).len();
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
                            return (moved, false);
                        }
                        return (false, false);
                    }
                    let prev = st.hover;
                    st.hover = hit_test(lx, ly, st.scroll, st.filter);
                    (st.hover != prev, st.hover != prev)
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
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let c = st.hover.is_some() || st.pressed.is_some();
                    st.hover = None;
                    st.pressed = None;
                    c
                });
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
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let (scale, scroll, filter) = STATE.with(|s| {
                    let st = s.borrow();
                    (st.scale, st.scroll, st.filter)
                });
                let lx = px / scale;
                let ly = py / scale;
                let hit = hit_test(lx, ly, scroll, filter);
                let rows_len = visible_rows(filter).len();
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
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let (was_dragging, pressed, scale, scroll, filter) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.dragging;
                    st.dragging = false;
                    let p = st.pressed.take();
                    (d, p, st.scale, st.scroll, st.filter)
                });
                let _ = ReleaseCapture();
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
                    let rows_len = visible_rows(st.filter).len();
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
                let suggested = *(lp.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                let mut client = RECT::default();
                if GetClientRect(hwnd, &mut client).is_ok() {
                    let sx = client.right as f32 / LOGICAL_W as f32;
                    let sy = client.bottom as f32 / LOGICAL_H as f32;
                    STATE.with(|s| s.borrow_mut().scale = sx.min(sy).max(0.5));
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED => {
                apply_amoled_chrome(hwnd, COLORREF(0x0024_1E1E));
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                DIALOG.with(|d| d.set(HWND::default()));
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
    stroke: ID2D1StrokeStyle,
    title_fmt: IDWriteTextFormat,
    body_fmt: IDWriteTextFormat,
    meta_fmt: IDWriteTextFormat,
    pill_fmt: IDWriteTextFormat,
    note_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
    recreate_streak: u8,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        let locale_w = i18n::bcp47_wide();
        let rtl = i18n::is_rtl();
        // SAFETY: Single-threaded D2D/DirectWrite resources stay strictly on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            let target = factory.CreateDCRenderTarget(&props)?;
            let brush = target.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None)?;
            let stroke = factory.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    dashCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    miterLimit: 10.0,
                    dashStyle: D2D1_DASH_STYLE_SOLID,
                    dashOffset: 0.0,
                },
                None,
            )?;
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
            let title_fmt = make_fmt(
                16.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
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
                11.8,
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
                title_fmt,
                body_fmt,
                meta_fmt,
                pill_fmt,
                note_fmt,
                buffer: DibBuffer::new()?,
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

    unsafe fn draw_text(
        &self,
        text: &str,
        fmt: &IDWriteTextFormat,
        r: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        let wide: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: Valid D2D render target during BeginDraw..EndDraw.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                &wide,
                fmt,
                &r,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn render(&mut self, dc: HDC, client: RECT) -> bool {
        let width = client.right.max(1);
        let height = client.bottom.max(1);
        if !self.buffer.ensure_at_least(width, height) {
            return false;
        }
        let (scale, filter, scroll, hover, pressed, focus, dragging) = STATE.with(|s| {
            let st = s.borrow();
            (
                st.scale,
                st.filter,
                st.scroll,
                st.hover,
                st.pressed,
                st.focus,
                st.dragging,
            )
        });
        let rows = visible_rows(filter);
        let active_pref = menu::language_preference();
        let detected_system = i18n::detect_system_locale();
        let hc = high_contrast_enabled();
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        // SAFETY: buffer.dc() holds a live 32-bit DIBSection of at least width x height pixels.
        unsafe {
            let accent = colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHT)), 1.0);
            let accent_text = colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)), 1.0);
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
                rgba(138, 138, 152, 1.0)
            };
            let card_border = if hc { text_main } else { rgba(34, 34, 42, 1.0) };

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

            // Header
            let heading = i18n::t_args(
                "lang-picker-heading",
                &[("total", FluentValue::from(SUPPORTED_LOCALES.len()))],
            );
            self.draw_text(
                &heading,
                &self.title_fmt,
                rect(18.0, 12.0, LIST_RIGHT, 42.0),
                text_main,
            );

            // Continent filter pills
            for (idx, &tab) in ContinentFilter::ALL_TABS.iter().enumerate() {
                let r = tab_rect(idx);
                let active = tab == filter;
                let hovered = hover == Some(Hit::Tab(idx));
                let is_pressed = pressed == Some(Hit::Tab(idx));
                let focused = focus == Some(FocusTarget::Tab(idx));
                let (fill, border, ink) = if hc {
                    if active || hovered {
                        (accent, text_main, accent_text)
                    } else {
                        (bg, if focused { accent } else { text_main }, text_main)
                    }
                } else if active {
                    (accent, accent, accent_text)
                } else if is_pressed {
                    (rgba(16, 16, 20, 1.0), rgba(66, 66, 78, 1.0), text_main)
                } else if hovered {
                    (rgba(30, 30, 36, 1.0), rgba(74, 74, 88, 1.0), text_main)
                } else {
                    (
                        rgba(18, 18, 22, 1.0),
                        if focused {
                            accent
                        } else {
                            rgba(38, 38, 46, 1.0)
                        },
                        text_muted,
                    )
                };
                self.fill_round(r, 7.0, fill, border);
                self.draw_text(&tab.label(), &self.pill_fmt, r, ink);
            }

            // List card surface
            let list_rc = rect(LIST_LEFT, LIST_TOP, LIST_RIGHT, LIST_BOTTOM);
            self.fill_round(list_rc, 10.0, card_bg, card_border);

            let sb = thumb_metrics(scroll, rows.len());
            let clip_rc = rect(
                LIST_LEFT + 2.0,
                LIST_TOP + 2.0,
                LIST_RIGHT - 2.0,
                LIST_BOTTOM - 2.0,
            );
            self.target
                .PushAxisAlignedClip(&clip_rc, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            let rtl = i18n::is_rtl();
            let rtl_badge = i18n::t("lang-picker-rtl-badge");
            for (pos, &choice) in rows.iter().enumerate() {
                let r = row_rect(pos, scroll, sb.is_some());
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
                        rgba(16, 24, 36, 1.0)
                    } else {
                        rgba(20, 20, 26, 1.0)
                    };
                    let row_border = if row_focused {
                        if hc && row_hovered { text_main } else { accent }
                    } else if is_selected && !hc {
                        rgba(48, 86, 128, 0.85)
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

                let (primary_label, meta_label) = match choice {
                    RowChoice::System => (
                        i18n::t("lang-picker-system"),
                        format!("{} · {}", detected_system.autonym, detected_system.tag),
                    ),
                    RowChoice::Locale(idx) => {
                        let loc: &LocaleInfo = &SUPPORTED_LOCALES[idx];
                        let cont = i18n::continent_label(loc.continent);
                        let meta = if loc.rtl {
                            format!("{cont} · {} · {rtl_badge}", loc.tag)
                        } else {
                            format!("{cont} · {}", loc.tag)
                        };
                        (loc.autonym.to_owned(), meta)
                    }
                };

                let meta_w = 195.0;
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
                self.draw_text(&primary_label, &self.body_fmt, primary_rc, ink);
                self.draw_text(&meta_label, &self.meta_fmt, meta_rc, sub_ink);
            }
            self.target.PopAxisAlignedClip();

            // Minimal AMOLED vertical scrollbar
            if let Some((track_top, track_bottom, thumb_top, thumb_h)) = sb {
                let sb_x = LIST_RIGHT - 9.0;
                let track_rc = rect(sb_x, track_top, sb_x + 5.0, track_bottom);
                self.fill_round(
                    track_rc,
                    2.5,
                    if hc { bg } else { rgba(18, 18, 24, 1.0) },
                    rgba(0, 0, 0, 0.0),
                );
                let thumb_color = if hc {
                    if dragging || hover == Some(Hit::Thumb) {
                        accent
                    } else {
                        text_main
                    }
                } else if dragging {
                    rgba(118, 118, 138, 1.0)
                } else if hover == Some(Hit::Thumb) {
                    rgba(88, 88, 106, 1.0)
                } else {
                    rgba(54, 54, 66, 1.0)
                };
                let thumb_rc = rect(sb_x, thumb_top, sb_x + 5.0, thumb_top + thumb_h);
                self.fill_round(thumb_rc, 2.5, thumb_color, rgba(0, 0, 0, 0.0));
            }

            // Footer automatic restart note + Close pill
            let note = i18n::t("lang-picker-restart-note");
            self.draw_text(
                &note,
                &self.note_fmt,
                rect(18.0, 496.0, 418.0, 554.0),
                text_muted,
            );
            let close_rc = close_rect();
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
                (rgba(16, 16, 20, 1.0), rgba(66, 66, 78, 1.0), text_main)
            } else if close_hover {
                (rgba(30, 30, 36, 1.0), rgba(74, 74, 88, 1.0), text_main)
            } else {
                (
                    rgba(20, 20, 25, 1.0),
                    if close_focus {
                        accent
                    } else {
                        rgba(48, 48, 58, 1.0)
                    },
                    text_main,
                )
            };
            self.fill_round(close_rc, 7.0, c_fill, c_border);
            self.draw_text(
                &i18n::t("lang-picker-close"),
                &self.pill_fmt,
                close_rc,
                c_ink,
            );

            let finish = self.target.EndDraw(None, None);
            if let Err(err) = finish {
                if err.code() == D2DERR_RECREATE_TARGET && self.recreate_streak < 2 {
                    self.recreate_streak += 1;
                    let props = D2D1_RENDER_TARGET_PROPERTIES {
                        r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                        },
                        dpiX: 96.0,
                        dpiY: 96.0,
                        ..Default::default()
                    };
                    if let Ok(target) = self.factory.CreateDCRenderTarget(&props)
                        && let Ok(brush) =
                            target.CreateSolidColorBrush(&rgba(255, 255, 255, 1.0), None)
                    {
                        self.target = target;
                        self.brush = brush;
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
}
