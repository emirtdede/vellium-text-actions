//! AMOLED black multi-select, reorderable Search Engine manager dialog with custom HTTPS URL
//! templates (`{query}`), minimal Direct2D scrollbar, keyboard navigation, RTL, DPI, and High Contrast.
use super::{
    i18n, menu, text,
    ui_common::{
        DibBuffer, apply_amoled_chrome, colorref_to_d2d, compute_clamped_dialog_scale,
        create_bgra_dc_target, create_round_stroke_style, high_contrast_enabled,
        release_capture_if_owned, rgba_u8 as rgba,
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
                VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_MENU,
                VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 568;
const LOGICAL_H: i32 = 592;
const LIST_LEFT: f32 = 16.0;
const LIST_TOP: f32 = 58.0;
const LIST_RIGHT: f32 = 552.0;
const LIST_BOTTOM: f32 = 396.0;
const ROW_H: f32 = 34.0;
const SCROLLBAR_W: f32 = 14.0;
const CUSTOM_TOP: f32 = 406.0;
const CUSTOM_BOTTOM: f32 = 532.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit {
    SelectAll,
    ResetOrder,
    RowToggle(usize),
    RowUp(usize),
    RowDown(usize),
    RowDelete(usize),
    Thumb,
    Track,
    NameInput,
    UrlInput,
    AddCustom,
    Done,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FocusTarget {
    SelectAll,
    ResetOrder,
    List(usize),
    NameInput,
    UrlInput,
    AddCustom,
    Done,
}

#[derive(Default)]
struct TextInput {
    value: String,
    caret: usize, // char index
    select_all: bool,
}

impl TextInput {
    fn clear(&mut self) {
        self.value.clear();
        self.caret = 0;
        self.select_all = false;
    }

    fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map_or(self.value.len(), |(b, _)| b)
    }

    fn insert_str(&mut self, s: &str, max_chars: usize) {
        if self.select_all {
            self.clear();
        }
        let mut current_len = self.char_len();
        let mut insert_buf = String::new();
        for ch in s.chars() {
            if ch.is_control() || ch == '\t' {
                continue;
            }
            if current_len >= max_chars {
                break;
            }
            insert_buf.push(ch);
            current_len += 1;
        }
        if insert_buf.is_empty() {
            return;
        }
        let clamped = self.caret.min(self.char_len());
        let byte_pos = self.byte_index(clamped);
        self.value.insert_str(byte_pos, &insert_buf);
        self.caret = clamped + insert_buf.chars().count();
        self.select_all = false;
    }

    fn backspace(&mut self) {
        if self.select_all {
            self.clear();
            return;
        }
        let len = self.char_len();
        let pos = self.caret.min(len);
        if pos == 0 {
            return;
        }
        let start = self.byte_index(pos - 1);
        let end = self.byte_index(pos);
        self.value.replace_range(start..end, "");
        self.caret = pos - 1;
    }

    fn delete(&mut self) {
        if self.select_all {
            self.clear();
            return;
        }
        let len = self.char_len();
        let pos = self.caret.min(len);
        if pos >= len {
            return;
        }
        let start = self.byte_index(pos);
        let end = self.byte_index(pos + 1);
        self.value.replace_range(start..end, "");
    }

    fn move_left(&mut self) {
        if self.select_all {
            self.caret = 0;
            self.select_all = false;
        } else {
            self.caret = self.caret.saturating_sub(1);
        }
    }

    fn move_right(&mut self) {
        let len = self.char_len();
        if self.select_all {
            self.caret = len;
            self.select_all = false;
        } else {
            self.caret = (self.caret + 1).min(len);
        }
    }

    fn move_home(&mut self) {
        self.caret = 0;
        self.select_all = false;
    }

    fn move_end(&mut self) {
        self.caret = self.char_len();
        self.select_all = false;
    }
}

#[derive(Default)]
struct State {
    owner: HWND,
    scale: f32,
    scroll: f32,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    focus: Option<FocusTarget>,
    last_row: usize,
    dragging: bool,
    drag_offset_y: f32,
    name_input: TextInput,
    url_input: TextInput,
    error_key: Option<&'static str>,
    on_change_msg: u32,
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
        let class = w!("VelliumTextActionsSearch");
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
        let title = menu::wide(&i18n::t("search-picker-title"));
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.owner = owner;
            st.scale = scale;
            st.scroll = 0.0;
            st.hover = None;
            st.pressed = None;
            st.focus = None;
            st.last_row = 0;
            st.dragging = false;
            st.name_input.clear();
            st.url_input.clear();
            st.error_key = None;
            st.on_change_msg = notify_msg;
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
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Requests repaint of our owned search picker HWND on the UI thread.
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
    mirror_rect(rect(18.0, 14.0, 224.0, 44.0), rtl)
}

fn select_all_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(232.0, 16.0, 388.0, 42.0), rtl)
}

fn reset_order_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(396.0, 16.0, 552.0, 42.0), rtl)
}

fn custom_heading_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(28.0, CUSTOM_TOP + 8.0, 456.0, CUSTOM_TOP + 26.0), rtl)
}

fn custom_count_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(462.0, CUSTOM_TOP + 8.0, 540.0, CUSTOM_TOP + 26.0), rtl)
}

fn name_input_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(28.0, CUSTOM_TOP + 32.0, 224.0, CUSTOM_TOP + 60.0), rtl)
}

fn url_hint_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(234.0, CUSTOM_TOP + 32.0, 540.0, CUSTOM_TOP + 60.0),
        rtl,
    )
}

fn url_input_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(28.0, CUSTOM_TOP + 68.0, 434.0, CUSTOM_TOP + 96.0), rtl)
}

fn add_custom_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(442.0, CUSTOM_TOP + 68.0, 540.0, CUSTOM_TOP + 96.0),
        rtl,
    )
}

fn custom_status_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(28.0, CUSTOM_TOP + 100.0, 540.0, CUSTOM_BOTTOM - 4.0),
        rtl,
    )
}

fn hint_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(18.0, 544.0, 444.0, 574.0), rtl)
}

fn done_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(454.0, 544.0, 552.0, 574.0), rtl)
}

struct RowGeometry {
    row: D2D_RECT_F,
    up: D2D_RECT_F,
    down: D2D_RECT_F,
    delete: Option<D2D_RECT_F>,
}

fn row_rects(pos: usize, scroll: f32, is_custom: bool, rtl: bool) -> RowGeometry {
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
        let delete = is_custom.then_some(rect(
            up.right + 6.0,
            btn_top,
            up.right + 6.0 + btn_size,
            btn_top + btn_size,
        ));
        RowGeometry {
            row,
            up,
            down,
            delete,
        }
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
        let delete = is_custom.then_some(rect(
            up.left - btn_size - 6.0,
            btn_top,
            up.left - 6.0,
            btn_top + btn_size,
        ));
        RowGeometry {
            row,
            up,
            down,
            delete,
        }
    }
}

fn hit_test_dir(
    lx: f32,
    ly: f32,
    scroll: f32,
    entries: &[menu::SearchEntry],
    rtl: bool,
) -> Option<Hit> {
    if contains(select_all_rect(rtl), lx, ly) {
        return Some(Hit::SelectAll);
    }
    if contains(reset_order_rect(rtl), lx, ly) {
        return Some(Hit::ResetOrder);
    }
    if contains(done_rect(rtl), lx, ly) {
        return Some(Hit::Done);
    }
    if contains(name_input_rect(rtl), lx, ly) {
        return Some(Hit::NameInput);
    }
    if contains(url_input_rect(rtl), lx, ly) {
        return Some(Hit::UrlInput);
    }
    if contains(add_custom_rect(rtl), lx, ly) {
        return Some(Hit::AddCustom);
    }
    if (LIST_LEFT..=LIST_RIGHT).contains(&lx) && (LIST_TOP..=LIST_BOTTOM).contains(&ly) {
        let on_sb = if rtl {
            lx <= LIST_LEFT + SCROLLBAR_W
        } else {
            lx >= LIST_RIGHT - SCROLLBAR_W
        };
        if on_sb && max_scroll(entries.len()) > 0.0 {
            let (_, _, thumb_top, thumb_h) = thumb_metrics(scroll, entries.len());
            if ly >= thumb_top && ly <= thumb_top + thumb_h {
                return Some(Hit::Thumb);
            }
            return Some(Hit::Track);
        }
        for (pos, entry) in entries.iter().enumerate() {
            let geom = row_rects(pos, scroll, entry.is_custom(), rtl);
            if geom.row.bottom < LIST_TOP || geom.row.top > LIST_BOTTOM {
                continue;
            }
            if geom.delete.is_some_and(|r| contains(r, lx, ly)) {
                return Some(Hit::RowDelete(pos));
            }
            if contains(geom.up, lx, ly) {
                return Some(Hit::RowUp(pos));
            }
            if contains(geom.down, lx, ly) {
                return Some(Hit::RowDown(pos));
            }
            if contains(geom.row, lx, ly) {
                return Some(Hit::RowToggle(pos));
            }
        }
    }
    None
}

fn hit_is_enabled(hit: Hit, entries: &[menu::SearchEntry]) -> bool {
    match hit {
        Hit::SelectAll | Hit::Done | Hit::NameInput | Hit::UrlInput => true,
        Hit::ResetOrder => !menu::is_default_search_entries(),
        Hit::RowToggle(pos) => pos < entries.len(),
        Hit::RowUp(pos) => pos > 0 && pos < entries.len(),
        Hit::RowDown(pos) => pos + 1 < entries.len(),
        Hit::RowDelete(pos) => entries.get(pos).is_some_and(menu::SearchEntry::is_custom),
        Hit::AddCustom => menu::custom_search_count() < text::MAX_CUSTOM_SEARCHES,
        Hit::Thumb | Hit::Track => false,
    }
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

fn clear_capture_state(st: &mut State) -> bool {
    let was_d = st.dragging;
    let was_p = st.pressed.take().is_some();
    st.dragging = false;
    was_d || was_p
}

fn submit_custom_search(hwnd: HWND) {
    let (name, template) = STATE.with(|s| {
        let st = s.borrow();
        (st.name_input.value.clone(), st.url_input.value.clone())
    });
    if menu::custom_search_count() >= text::MAX_CUSTOM_SEARCHES {
        STATE.with(|s| s.borrow_mut().error_key = Some("search-picker-err-limit"));
        // SAFETY: Invalidates only our live dialog HWND.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        return;
    }
    match menu::add_custom_search(&name, &template) {
        Ok(new_pos) => {
            let count = menu::search_entries().len();
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.name_input.clear();
                st.url_input.clear();
                st.error_key = None;
                st.last_row = new_pos;
                st.scroll = ensure_row_visible(st.scroll, new_pos, count);
            });
            notify_owner();
        }
        Err(err) => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.error_key = Some(err.i18n_key());
                st.focus = Some(
                    if matches!(
                        err,
                        text::CustomSearchError::EmptyName | text::CustomSearchError::NameTooLong
                    ) {
                        FocusTarget::NameInput
                    } else {
                        FocusTarget::UrlInput
                    },
                );
            });
        }
    }
    // SAFETY: Invalidates only our live dialog HWND.
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

fn domain_hint(template: &str) -> &str {
    template
        .strip_prefix("https://")
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .unwrap_or("")
}

fn isolate_ltr_tokens(text: &str) -> String {
    text.replace("{query}", "\u{200E}{query}\u{200E}")
        .replace("https://", "\u{200E}https://\u{200E}")
}

extern "system" fn dialog_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Handles messages solely for our owned search picker HWND.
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
            WM_MOUSEMOVE => {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = TrackMouseEvent(&mut tme);
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let entries = menu::search_entries();
                let rtl = i18n::is_rtl();
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    if st.dragging {
                        let (track_top, track_bottom, _, thumb_h) =
                            thumb_metrics(st.scroll, entries.len());
                        let usable = (track_bottom - track_top - thumb_h).max(1.0);
                        let ratio = ((ly - st.drag_offset_y - track_top) / usable).clamp(0.0, 1.0);
                        st.scroll = ratio * max_scroll(entries.len());
                        return true;
                    }
                    let next = hit_test_dir(lx, ly, st.scroll, &entries, rtl)
                        .filter(|&h| h == Hit::Thumb || hit_is_enabled(h, &entries));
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
                    if st.dragging {
                        return false;
                    }
                    let had_hover = st.hover.take().is_some();
                    let had_pressed = st.pressed.take().is_some();
                    had_hover || had_pressed
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) as u16 as i16) as f32;
                let count = menu::search_entries().len();
                let max_s = max_scroll(count);
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.scroll = (st.scroll - (delta / 120.0) * ROW_H * 2.0).clamp(0.0, max_s);
                });
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let entries = menu::search_entries();
                let rtl = i18n::is_rtl();
                let mut capture = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    let hit = hit_test_dir(lx, ly, st.scroll, &entries, rtl);
                    match hit {
                        Some(Hit::Thumb) => {
                            let (_, _, thumb_top, _) = thumb_metrics(st.scroll, entries.len());
                            st.dragging = true;
                            st.drag_offset_y = ly - thumb_top;
                            capture = true;
                        }
                        Some(Hit::Track) => {
                            let (track_top, track_bottom, _, thumb_h) =
                                thumb_metrics(st.scroll, entries.len());
                            let usable = (track_bottom - track_top - thumb_h).max(1.0);
                            let ratio = ((ly - track_top - thumb_h * 0.5) / usable).clamp(0.0, 1.0);
                            st.scroll = ratio * max_scroll(entries.len());
                        }
                        Some(Hit::NameInput) => {
                            st.focus = Some(FocusTarget::NameInput);
                            st.name_input.caret = st.name_input.char_len();
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                            st.pressed = None;
                        }
                        Some(Hit::UrlInput) => {
                            st.focus = Some(FocusTarget::UrlInput);
                            st.url_input.caret = st.url_input.char_len();
                            st.url_input.select_all = false;
                            st.name_input.select_all = false;
                            st.pressed = None;
                        }
                        Some(h) if hit_is_enabled(h, &entries) => {
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                            st.pressed = Some(h);
                            st.focus = match h {
                                Hit::SelectAll => Some(FocusTarget::SelectAll),
                                Hit::ResetOrder => Some(FocusTarget::ResetOrder),
                                Hit::RowToggle(p)
                                | Hit::RowUp(p)
                                | Hit::RowDown(p)
                                | Hit::RowDelete(p) => {
                                    st.last_row = p;
                                    Some(FocusTarget::List(p))
                                }
                                Hit::AddCustom => Some(FocusTarget::AddCustom),
                                Hit::Done => Some(FocusTarget::Done),
                                _ => st.focus,
                            };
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
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let entries = menu::search_entries();
                let rtl = i18n::is_rtl();
                let (was_dragging, pressed, lx, ly, scroll) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.dragging;
                    st.dragging = false;
                    let p = st.pressed.take();
                    (
                        d,
                        p,
                        px / st.scale.max(0.5),
                        py / st.scale.max(0.5),
                        st.scroll,
                    )
                });
                release_capture_if_owned(hwnd);
                if was_dragging {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                let released = hit_test_dir(lx, ly, scroll, &entries, rtl);
                if let Some(hit) = pressed
                    && Some(hit) == released
                {
                    match hit {
                        Hit::SelectAll => {
                            if menu::toggle_all_searches() {
                                notify_owner();
                            }
                        }
                        Hit::ResetOrder => {
                            if !menu::is_default_search_entries() && menu::reset_search_entries() {
                                notify_owner();
                            }
                        }
                        Hit::Done => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        Hit::RowToggle(pos) => {
                            if menu::toggle_search_entry(pos) {
                                notify_owner();
                            }
                        }
                        Hit::RowUp(pos) => {
                            if let Some(next_pos) = menu::move_search_entry(pos, -1) {
                                let count = menu::search_entries().len();
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.last_row = next_pos;
                                    st.focus = Some(FocusTarget::List(next_pos));
                                    st.scroll = ensure_row_visible(st.scroll, next_pos, count);
                                });
                                notify_owner();
                            }
                        }
                        Hit::RowDown(pos) => {
                            if let Some(next_pos) = menu::move_search_entry(pos, 1) {
                                let count = menu::search_entries().len();
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.last_row = next_pos;
                                    st.focus = Some(FocusTarget::List(next_pos));
                                    st.scroll = ensure_row_visible(st.scroll, next_pos, count);
                                });
                                notify_owner();
                            }
                        }
                        Hit::RowDelete(pos) => {
                            if menu::remove_custom_search(pos) {
                                let count = menu::search_entries().len();
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.error_key = None;
                                    st.scroll = st.scroll.clamp(0.0, max_scroll(count));
                                    if count > 0 {
                                        let clamped = pos.min(count - 1);
                                        st.last_row = clamped;
                                        st.focus = Some(FocusTarget::List(clamped));
                                    }
                                });
                                notify_owner();
                            }
                        }
                        Hit::AddCustom => {
                            submit_custom_search(hwnd);
                            return LRESULT(0);
                        }
                        Hit::NameInput | Hit::UrlInput | Hit::Thumb | Hit::Track => {}
                    }
                    let refreshed = menu::search_entries();
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.hover = hit_test_dir(lx, ly, st.scroll, &refreshed, rtl)
                            .filter(|&h| h == Hit::Thumb || hit_is_enabled(h, &refreshed));
                    });
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_CHAR => {
                let code = wp.0 as u32;
                let focused_input = STATE.with(|s| match s.borrow().focus {
                    Some(FocusTarget::NameInput) => Some(0_u8),
                    Some(FocusTarget::UrlInput) => Some(1_u8),
                    _ => None,
                });
                let Some(which) = focused_input else {
                    return LRESULT(0);
                };
                if code == 0x08 {
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.error_key = None;
                        if which == 0 {
                            st.name_input.backspace();
                        } else {
                            st.url_input.backspace();
                        }
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                } else if code >= 0x20
                    && let Some(ch) = char::from_u32(code)
                {
                    let mut buf = [0_u8; 4];
                    let slice = ch.encode_utf8(&mut buf);
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.error_key = None;
                        if which == 0 {
                            st.name_input.insert_str(slice, 40);
                        } else {
                            st.url_input.insert_str(slice, 300);
                        }
                    });
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let key = VIRTUAL_KEY(wp.0 as u16);
                let ctrl = GetKeyState(i32::from(VK_CONTROL.0)) < 0;
                let shift = GetKeyState(i32::from(VK_SHIFT.0)) < 0;
                let alt = GetKeyState(i32::from(VK_MENU.0)) < 0;
                if key == VK_ESCAPE {
                    let _ = DestroyWindow(hwnd);
                    return LRESULT(0);
                }
                let focus_now = STATE.with(|s| s.borrow().focus);
                let in_text_input = matches!(
                    focus_now,
                    Some(FocusTarget::NameInput | FocusTarget::UrlInput)
                );
                if in_text_input && key != VK_TAB {
                    let is_name = focus_now == Some(FocusTarget::NameInput);
                    if ctrl {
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
                                        st.error_key = None;
                                        if is_name {
                                            st.name_input.insert_str(&pasted, 40);
                                        } else {
                                            st.url_input.insert_str(&pasted, 300);
                                        }
                                    });
                                    let _ = InvalidateRect(Some(hwnd), None, false);
                                }
                                return LRESULT(0);
                            }
                            b'C' | b'X' => {
                                let text_val = STATE.with(|s| {
                                    let st = s.borrow();
                                    if is_name {
                                        st.name_input.value.clone()
                                    } else {
                                        st.url_input.value.clone()
                                    }
                                });
                                if !text_val.is_empty() {
                                    let utf16: Vec<u16> = text_val.encode_utf16().collect();
                                    let _ = crate::copy(hwnd, &utf16);
                                    if wp.0 as u8 == b'X' {
                                        STATE.with(|s| {
                                            let mut st = s.borrow_mut();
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
                    match key {
                        VK_LEFT => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            if is_name {
                                st.name_input.move_left();
                            } else {
                                st.url_input.move_left();
                            }
                        }),
                        VK_RIGHT => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            if is_name {
                                st.name_input.move_right();
                            } else {
                                st.url_input.move_right();
                            }
                        }),
                        VK_HOME => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            if is_name {
                                st.name_input.move_home();
                            } else {
                                st.url_input.move_home();
                            }
                        }),
                        VK_END => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            if is_name {
                                st.name_input.move_end();
                            } else {
                                st.url_input.move_end();
                            }
                        }),
                        VK_DELETE => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.error_key = None;
                            if is_name {
                                st.name_input.delete();
                            } else {
                                st.url_input.delete();
                            }
                        }),
                        VK_RETURN => {
                            if is_name {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.focus = Some(FocusTarget::UrlInput);
                                    st.name_input.select_all = false;
                                    st.url_input.caret = st.url_input.char_len();
                                });
                            } else {
                                submit_custom_search(hwnd);
                                return LRESULT(0);
                            }
                        }
                        _ => return LRESULT(0),
                    }
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }

                let entries = menu::search_entries();
                let count = entries.len();
                let mut changed = false;
                let mut close_now = false;
                let mut do_add = false;
                let mut repaint = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    match key {
                        VK_TAB => {
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                            let mut order = vec![FocusTarget::SelectAll];
                            if !menu::is_default_search_entries() {
                                order.push(FocusTarget::ResetOrder);
                            }
                            if count > 0 {
                                order.push(FocusTarget::List(st.last_row.min(count - 1)));
                            }
                            order.push(FocusTarget::NameInput);
                            order.push(FocusTarget::UrlInput);
                            if menu::custom_search_count() < text::MAX_CUSTOM_SEARCHES {
                                order.push(FocusTarget::AddCustom);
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
                            st.focus = Some(target);
                            if let FocusTarget::List(row) = target {
                                st.scroll = ensure_row_visible(st.scroll, row, count);
                            }
                            repaint = true;
                        }
                        VK_UP | VK_DOWN if count > 0 => {
                            let delta: isize = if key == VK_UP { -1 } else { 1 };
                            let row = match st.focus {
                                Some(FocusTarget::List(r)) => r.min(count - 1),
                                _ => st.last_row.min(count - 1),
                            };
                            if alt {
                                if let Some(moved) = menu::move_search_entry(row, delta) {
                                    st.last_row = moved;
                                    st.focus = Some(FocusTarget::List(moved));
                                    st.scroll = ensure_row_visible(st.scroll, moved, count);
                                    changed = true;
                                    repaint = true;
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
                        VK_DELETE => {
                            if let Some(FocusTarget::List(row)) = st.focus
                                && entries.get(row).is_some_and(menu::SearchEntry::is_custom)
                                && menu::remove_custom_search(row)
                            {
                                let new_count = menu::search_entries().len();
                                st.scroll = st.scroll.clamp(0.0, max_scroll(new_count));
                                if new_count > 0 {
                                    let clamped = row.min(new_count - 1);
                                    st.last_row = clamped;
                                    st.focus = Some(FocusTarget::List(clamped));
                                }
                                changed = true;
                                repaint = true;
                            }
                        }
                        VK_SPACE | VK_RETURN => match st.focus {
                            Some(FocusTarget::SelectAll) => {
                                if menu::toggle_all_searches() {
                                    changed = true;
                                    repaint = true;
                                }
                            }
                            Some(FocusTarget::ResetOrder) => {
                                if !menu::is_default_search_entries()
                                    && menu::reset_search_entries()
                                {
                                    changed = true;
                                    repaint = true;
                                }
                            }
                            Some(FocusTarget::List(row)) if row < count => {
                                if menu::toggle_search_entry(row) {
                                    changed = true;
                                    repaint = true;
                                }
                            }
                            Some(FocusTarget::AddCustom) => {
                                do_add = true;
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
                if do_add {
                    submit_custom_search(hwnd);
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
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let dpi = (wp.0 & 0xFFFF) as u32;
                let suggested = *(lp.0 as *const RECT);
                let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
                let mut chrome = RECT::default();
                let _ =
                    AdjustWindowRectExForDpi(&mut chrome, style, false, WINDOW_EX_STYLE(0), dpi);
                let monitor = MonitorFromRect(&suggested, MONITOR_DEFAULTTONEAREST);
                let mut mon_info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                let work = if GetMonitorInfoW(monitor, &mut mon_info).as_bool() {
                    mon_info.rcWork
                } else {
                    suggested
                };
                let scale = compute_clamped_dialog_scale(
                    (work.right - work.left, work.bottom - work.top),
                    (
                        (chrome.right - chrome.left).max(0),
                        (chrome.bottom - chrome.top).max(0),
                    ),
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
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
                apply_amoled_chrome(hwnd, COLORREF(0x0024_1E1E));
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
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke_round: ID2D1StrokeStyle,
    heading_fmt: IDWriteTextFormat,
    pill_fmt: IDWriteTextFormat,
    row_fmt: IDWriteTextFormat,
    hint_fmt: IDWriteTextFormat,
    hint_end_fmt: IDWriteTextFormat,
    url_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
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
            let make = |size: f32,
                        weight: DWRITE_FONT_WEIGHT,
                        align: DWRITE_TEXT_ALIGNMENT,
                        force_ltr: bool| {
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
                target,
                brush,
                stroke_round,
                heading_fmt: make(
                    15.5,
                    DWRITE_FONT_WEIGHT_SEMI_BOLD,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    false,
                )?,
                pill_fmt: make(
                    12.0,
                    DWRITE_FONT_WEIGHT_MEDIUM,
                    DWRITE_TEXT_ALIGNMENT_CENTER,
                    false,
                )?,
                row_fmt: make(
                    13.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    false,
                )?,
                hint_fmt: make(
                    11.5,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    false,
                )?,
                hint_end_fmt: make(
                    11.5,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_TRAILING,
                    false,
                )?,
                url_fmt: make(
                    12.0,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_TEXT_ALIGNMENT_LEADING,
                    true,
                )?,
                buffer: DibBuffer::new()?,
            })
        }
    }
}

fn paint(dc: HDC, bounds: RECT, scale: f32) -> bool {
    let width = bounds.right - bounds.left;
    let height = bounds.bottom - bounds.top;
    if width <= 0 || height <= 0 {
        return false;
    }
    let hc = high_contrast_enabled();
    let entries = menu::search_entries();
    let rtl = i18n::is_rtl();
    let (scroll, hover, pressed, focus, name_val, name_sel, url_val, url_sel, error_key) = STATE
        .with(|s| {
            let st = s.borrow();
            (
                st.scroll.clamp(0.0, max_scroll(entries.len())),
                st.hover,
                st.pressed,
                st.focus,
                st.name_input.value.clone(),
                st.name_input.select_all,
                st.url_input.value.clone(),
                st.url_input.select_all,
                st.error_key,
            )
        });
    let all_selected = menu::all_searches_enabled();
    let is_default = menu::is_default_search_entries();
    let enabled_count = entries.iter().filter(|e| e.enabled).count();
    let custom_count = entries.iter().filter(|e| e.is_custom()).count();
    let can_add = custom_count < text::MAX_CUSTOM_SEARCHES;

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
            let bg = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOW)), 1.0)
            } else {
                rgba(0, 0, 0, 1.0)
            };
            let card = if hc { bg } else { rgba(11, 11, 15, 1.0) };
            let input_bg = if hc { bg } else { rgba(18, 18, 24, 1.0) };
            let card_border = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0)
            } else {
                rgba(36, 36, 44, 1.0)
            };
            let ink = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0)
            } else {
                rgba(244, 244, 246, 1.0)
            };
            let muted = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_GRAYTEXT)), 1.0)
            } else {
                rgba(154, 154, 166, 1.0)
            };
            let error_ink = if hc { ink } else { rgba(255, 128, 128, 1.0) };
            let accent = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHT)), 1.0)
            } else {
                colorref_to_d2d(menu::effective_accent_colorref(), 1.0)
            };
            let accent_text = if hc {
                colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)), 1.0)
            } else {
                colorref_to_d2d(menu::effective_accent_text_colorref(), 1.0)
            };
            let focus_ring = if hc {
                accent
            } else {
                let (r, g, b) = menu::effective_amoled_accent_rgb();
                rgba(r, g, b, 0.92)
            };
            let row_hover_bg = if hc { accent } else { rgba(24, 24, 30, 1.0) };
            let pill_bg = if hc { bg } else { rgba(20, 20, 26, 1.0) };
            let pill_hover = if hc { accent } else { rgba(32, 32, 42, 1.0) };
            let pill_press = if hc { accent } else { rgba(42, 42, 54, 1.0) };

            p.target.BeginDraw();
            p.target.SetTransform(&Matrix3x2 {
                M11: scale,
                M12: 0.0,
                M21: 0.0,
                M22: scale,
                M31: 0.0,
                M32: 0.0,
            });
            p.target.Clear(Some(&bg));

            // Header
            p.brush.SetColor(&ink);
            let title_w = menu::wide(&i18n::t("search-picker-heading"));
            p.target.DrawText(
                &title_w[..title_w.len() - 1],
                &p.heading_fmt,
                &heading_rect(rtl),
                &p.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            let draw_pill = |r: D2D_RECT_F,
                             label: &str,
                             hit_id: Hit,
                             enabled: bool,
                             primary: bool,
                             focused: bool| {
                let is_hover = enabled && hover == Some(hit_id);
                let is_press = enabled && pressed == Some(hit_id);
                let fill = if !enabled {
                    rgba(14, 14, 18, 1.0)
                } else if primary {
                    if is_press {
                        rgba(
                            (accent.r * 215.0) as u8,
                            (accent.g * 215.0) as u8,
                            (accent.b * 215.0) as u8,
                            1.0,
                        )
                    } else if is_hover {
                        rgba(
                            (accent.r * 235.0) as u8,
                            (accent.g * 235.0) as u8,
                            (accent.b * 235.0) as u8,
                            1.0,
                        )
                    } else {
                        accent
                    }
                } else if is_press {
                    pill_press
                } else if is_hover {
                    pill_hover
                } else {
                    pill_bg
                };
                let rr = D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: 7.0,
                    radiusY: 7.0,
                };
                p.brush.SetColor(&fill);
                p.target.FillRoundedRectangle(&rr, &p.brush);
                p.brush.SetColor(&if focused {
                    focus_ring
                } else if primary && enabled {
                    accent
                } else if is_hover {
                    rgba(72, 72, 86, 1.0)
                } else {
                    card_border
                });
                p.target
                    .DrawRoundedRectangle(&rr, &p.brush, if focused { 1.6 } else { 1.0 }, None);
                p.brush.SetColor(&if !enabled {
                    rgba(82, 82, 92, 1.0)
                } else if primary || (hc && is_hover) {
                    accent_text
                } else {
                    ink
                });
                let lw = menu::wide(label);
                p.target.DrawText(
                    &lw[..lw.len() - 1],
                    &p.pill_fmt,
                    &r,
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            };

            let sel_label = i18n::t(if all_selected {
                "picker-deselect-all"
            } else {
                "picker-select-all"
            });
            draw_pill(
                select_all_rect(rtl),
                &sel_label,
                Hit::SelectAll,
                true,
                false,
                focus == Some(FocusTarget::SelectAll),
            );
            draw_pill(
                reset_order_rect(rtl),
                &i18n::t("picker-reset-order"),
                Hit::ResetOrder,
                !is_default,
                false,
                focus == Some(FocusTarget::ResetOrder),
            );

            // Engine list card
            let list_rr = D2D1_ROUNDED_RECT {
                rect: rect(LIST_LEFT, LIST_TOP, LIST_RIGHT, LIST_BOTTOM),
                radiusX: 10.0,
                radiusY: 10.0,
            };
            p.brush.SetColor(&card);
            p.target.FillRoundedRectangle(&list_rr, &p.brush);
            p.brush.SetColor(&card_border);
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
            let total_rows = entries.len();
            for (pos, entry) in entries.iter().enumerate() {
                let geom = row_rects(pos, scroll, entry.is_custom(), rtl);
                if geom.row.bottom < LIST_TOP || geom.row.top > LIST_BOTTOM {
                    continue;
                }
                let row_hovered = matches!(
                    hover,
                    Some(Hit::RowToggle(i) | Hit::RowUp(i) | Hit::RowDown(i) | Hit::RowDelete(i))
                        if i == pos
                );
                let row_focused = focus == Some(FocusTarget::List(pos));
                if row_hovered {
                    p.brush.SetColor(&row_hover_bg);
                    p.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: geom.row,
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        &p.brush,
                    );
                }
                if row_focused {
                    p.brush.SetColor(&focus_ring);
                    p.target.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect(
                                geom.row.left + 0.8,
                                geom.row.top + 0.8,
                                geom.row.right - 0.8,
                                geom.row.bottom - 0.8,
                            ),
                            radiusX: 7.0,
                            radiusY: 7.0,
                        },
                        &p.brush,
                        1.5,
                        None,
                    );
                }
                let cb_size = 16.0;
                let cb_top = geom.row.top + (ROW_H - cb_size) * 0.5;
                let cb_left = if rtl {
                    geom.row.right - 10.0 - cb_size
                } else {
                    geom.row.left + 10.0
                };
                let cb_rr = D2D1_ROUNDED_RECT {
                    rect: rect(cb_left, cb_top, cb_left + cb_size, cb_top + cb_size),
                    radiusX: 4.0,
                    radiusY: 4.0,
                };
                if entry.enabled {
                    p.brush.SetColor(&accent);
                    p.target.FillRoundedRectangle(&cb_rr, &p.brush);
                    p.brush.SetColor(&accent_text);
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
                    p.brush.SetColor(&rgba(16, 16, 22, 1.0));
                    p.target.FillRoundedRectangle(&cb_rr, &p.brush);
                    p.brush.SetColor(&if row_hovered {
                        rgba(116, 116, 130, 1.0)
                    } else {
                        rgba(64, 64, 76, 1.0)
                    });
                    p.target.DrawRoundedRectangle(&cb_rr, &p.brush, 1.1, None);
                }

                // Engine label (with domain suffix for custom entries)
                let controls_edge = geom.delete.unwrap_or(geom.up);
                let (lbl_left, lbl_right) = if rtl {
                    (controls_edge.right + 8.0, cb_left - 10.0)
                } else {
                    (cb_left + cb_size + 10.0, controls_edge.left - 8.0)
                };
                let display = match &entry.kind {
                    menu::SearchKind::Builtin(b) => b.label().to_owned(),
                    menu::SearchKind::Custom { name, template } => {
                        let host = domain_hint(template);
                        if host.is_empty() {
                            name.clone()
                        } else {
                            format!("{name} · {host}")
                        }
                    }
                };
                p.brush.SetColor(&if hc && row_hovered {
                    accent_text
                } else if entry.enabled {
                    ink
                } else {
                    muted
                });
                let lbl_w = menu::wide(&display);
                p.target.DrawText(
                    &lbl_w[..lbl_w.len() - 1],
                    &p.row_fmt,
                    &rect(lbl_left, geom.row.top, lbl_right, geom.row.bottom),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );

                // Optional Delete button for custom engines
                if let Some(del_rc) = geom.delete {
                    let del_hover = hover == Some(Hit::RowDelete(pos));
                    let del_press = pressed == Some(Hit::RowDelete(pos));
                    if del_hover || del_press {
                        p.brush.SetColor(&if del_press {
                            rgba(120, 32, 36, 1.0)
                        } else {
                            rgba(88, 26, 30, 1.0)
                        });
                        p.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: del_rc,
                                radiusX: 5.0,
                                radiusY: 5.0,
                            },
                            &p.brush,
                        );
                    }
                    p.brush.SetColor(&if del_hover {
                        rgba(255, 165, 165, 1.0)
                    } else {
                        muted
                    });
                    let cx = (del_rc.left + del_rc.right) * 0.5;
                    let cy = (del_rc.top + del_rc.bottom) * 0.5;
                    p.target.DrawLine(
                        Vector2 {
                            X: cx - 3.6,
                            Y: cy - 3.6,
                        },
                        Vector2 {
                            X: cx + 3.6,
                            Y: cy + 3.6,
                        },
                        &p.brush,
                        1.45,
                        Some(&p.stroke_round),
                    );
                    p.target.DrawLine(
                        Vector2 {
                            X: cx + 3.6,
                            Y: cy - 3.6,
                        },
                        Vector2 {
                            X: cx - 3.6,
                            Y: cy + 3.6,
                        },
                        &p.brush,
                        1.45,
                        Some(&p.stroke_round),
                    );
                }

                // Reorder up / down chevrons
                for (btn_rect, is_up, enabled, hit_id) in [
                    (geom.up, true, pos > 0, Hit::RowUp(pos)),
                    (geom.down, false, pos + 1 < total_rows, Hit::RowDown(pos)),
                ] {
                    let is_h = enabled && hover == Some(hit_id);
                    let is_p = enabled && pressed == Some(hit_id);
                    if is_h || is_p {
                        p.brush
                            .SetColor(&if is_p { pill_press } else { pill_hover });
                        p.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: btn_rect,
                                radiusX: 5.0,
                                radiusY: 5.0,
                            },
                            &p.brush,
                        );
                    }
                    p.brush.SetColor(&if !enabled {
                        rgba(56, 56, 66, 1.0)
                    } else if is_h {
                        if hc { accent_text } else { ink }
                    } else {
                        muted
                    });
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
                        1.5,
                        Some(&p.stroke_round),
                    );
                    p.target.DrawLine(
                        Vector2 { X: cx, Y: cy + dy },
                        Vector2 {
                            X: cx + 4.0,
                            Y: cy - dy,
                        },
                        &p.brush,
                        1.5,
                        Some(&p.stroke_round),
                    );
                }
            }
            p.target.PopAxisAlignedClip();

            // Minimal Direct2D scrollbar
            if max_scroll(total_rows) > 0.0 {
                let (_, _, thumb_top, thumb_h) = thumb_metrics(scroll, total_rows);
                let sb_x = if rtl {
                    LIST_LEFT + 6.0
                } else {
                    LIST_RIGHT - 9.0
                };
                let thumb_active = hover == Some(Hit::Thumb) || STATE.with(|s| s.borrow().dragging);
                p.brush.SetColor(&if hc {
                    ink
                } else if thumb_active {
                    rgba(148, 152, 166, 0.92)
                } else {
                    rgba(90, 92, 106, 0.65)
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

            // Custom search engine card
            let custom_rr = D2D1_ROUNDED_RECT {
                rect: rect(LIST_LEFT, CUSTOM_TOP, LIST_RIGHT, CUSTOM_BOTTOM),
                radiusX: 10.0,
                radiusY: 10.0,
            };
            p.brush.SetColor(&card);
            p.target.FillRoundedRectangle(&custom_rr, &p.brush);
            p.brush.SetColor(&card_border);
            p.target
                .DrawRoundedRectangle(&custom_rr, &p.brush, 1.0, None);

            p.brush.SetColor(&ink);
            let ch_w = menu::wide(&i18n::t("search-picker-custom-heading"));
            p.target.DrawText(
                &ch_w[..ch_w.len() - 1],
                &p.row_fmt,
                &custom_heading_rect(rtl),
                &p.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            p.brush.SetColor(&muted);
            let cnt_w = menu::wide(&format!(
                "\u{200E}{custom_count} / {}\u{200E}",
                text::MAX_CUSTOM_SEARCHES
            ));
            p.target.DrawText(
                &cnt_w[..cnt_w.len() - 1],
                &p.hint_end_fmt,
                &custom_count_rect(rtl),
                &p.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            // Helper to render sleek AMOLED Direct2D text input boxes
            let draw_input = |r: D2D_RECT_F,
                              val: &str,
                              placeholder: &str,
                              focused: bool,
                              selected_all: bool,
                              hovered: bool,
                              fmt: &IDWriteTextFormat| {
                let rr = D2D1_ROUNDED_RECT {
                    rect: r,
                    radiusX: 6.0,
                    radiusY: 6.0,
                };
                p.brush.SetColor(&input_bg);
                p.target.FillRoundedRectangle(&rr, &p.brush);
                if selected_all && !val.is_empty() {
                    p.brush.SetColor(&rgba(
                        (accent.r * 255.0) as u8,
                        (accent.g * 255.0) as u8,
                        (accent.b * 255.0) as u8,
                        0.28,
                    ));
                    p.target.FillRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: rect(r.left + 4.0, r.top + 4.0, r.right - 4.0, r.bottom - 4.0),
                            radiusX: 4.0,
                            radiusY: 4.0,
                        },
                        &p.brush,
                    );
                }
                p.brush.SetColor(&if focused {
                    focus_ring
                } else if hovered {
                    rgba(72, 72, 86, 1.0)
                } else {
                    card_border
                });
                p.target
                    .DrawRoundedRectangle(&rr, &p.brush, if focused { 1.5 } else { 1.0 }, None);

                let text_rc = rect(r.left + 8.0, r.top, r.right - 8.0, r.bottom);
                if val.is_empty() {
                    p.brush.SetColor(&muted);
                    let ph_w = menu::wide(placeholder);
                    p.target.DrawText(
                        &ph_w[..ph_w.len() - 1],
                        fmt,
                        &text_rc,
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                } else {
                    p.brush.SetColor(&ink);
                    let display = if focused {
                        format!("{val}|")
                    } else {
                        val.to_owned()
                    };
                    let vw = menu::wide(&display);
                    p.target.DrawText(
                        &vw[..vw.len() - 1],
                        fmt,
                        &text_rc,
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                }
            };

            draw_input(
                name_input_rect(rtl),
                &name_val,
                &i18n::t("search-picker-name-placeholder"),
                focus == Some(FocusTarget::NameInput),
                name_sel,
                hover == Some(Hit::NameInput),
                &p.row_fmt,
            );
            p.brush.SetColor(&muted);
            let tpl_hint = menu::wide(&isolate_ltr_tokens(&i18n::t("search-picker-url-hint")));
            p.target.DrawText(
                &tpl_hint[..tpl_hint.len() - 1],
                &p.hint_fmt,
                &url_hint_rect(rtl),
                &p.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            draw_input(
                url_input_rect(rtl),
                &url_val,
                "https://example.com/search?q={query}",
                focus == Some(FocusTarget::UrlInput),
                url_sel,
                hover == Some(Hit::UrlInput),
                &p.url_fmt,
            );
            draw_pill(
                add_custom_rect(rtl),
                &i18n::t("search-picker-add"),
                Hit::AddCustom,
                can_add,
                true,
                focus == Some(FocusTarget::AddCustom),
            );

            // Status / validation line inside custom card
            if let Some(err_key) = error_key {
                p.brush.SetColor(&error_ink);
                let ew = menu::wide(&isolate_ltr_tokens(&i18n::t(err_key)));
                p.target.DrawText(
                    &ew[..ew.len() - 1],
                    &p.hint_fmt,
                    &custom_status_rect(rtl),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            } else {
                p.brush.SetColor(&muted);
                let info_w = menu::wide(&i18n::t("search-picker-https-note"));
                p.target.DrawText(
                    &info_w[..info_w.len() - 1],
                    &p.hint_fmt,
                    &custom_status_rect(rtl),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }

            // Footer hint + Done button
            let footer_text = if enabled_count == 0 {
                i18n::t("search-picker-hint-none")
            } else if enabled_count == 1 {
                i18n::t("search-picker-hint-direct")
            } else {
                i18n::t_args(
                    "search-picker-hint-menu",
                    &[("count", FluentValue::from(enabled_count))],
                )
            };
            p.brush.SetColor(&muted);
            let fw = menu::wide(&footer_text);
            p.target.DrawText(
                &fw[..fw.len() - 1],
                &p.hint_fmt,
                &hint_rect(rtl),
                &p.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            draw_pill(
                done_rect(rtl),
                &i18n::t("picker-done"),
                Hit::Done,
                true,
                false,
                focus == Some(FocusTarget::Done),
            );

            let hr = p.target.EndDraw(None, None);
            if hr == Err(windows::core::Error::from(D2DERR_RECREATE_TARGET)) {
                *slot = None;
                return true;
            }
            if hr.is_ok() {
                let _ = BitBlt(dc, 0, 0, width, height, Some(p.buffer.dc()), 0, 0, SRCCOPY);
            }
            false
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_picker_rtl_mirrors_controls_and_custom_delete_button() {
        let entries = vec![
            menu::SearchEntry {
                kind: menu::SearchKind::Builtin(text::BuiltinSearch::Google),
                enabled: true,
            },
            menu::SearchEntry {
                kind: menu::SearchKind::Custom {
                    name: "TDK".into(),
                    template: "https://sozluk.gov.tr/?q={query}".into(),
                },
                enabled: true,
            },
        ];
        assert!(select_all_rect(false).left < reset_order_rect(false).left);
        assert!(select_all_rect(true).left > reset_order_rect(true).left);
        assert!(url_input_rect(false).right < add_custom_rect(false).left);
        assert!(add_custom_rect(true).right < url_input_rect(true).left);

        let ltr_row = row_rects(1, 0.0, true, false);
        let rtl_row = row_rects(1, 0.0, true, true);
        let ltr_del = ltr_row.delete.expect("custom row has delete");
        let rtl_del = rtl_row.delete.expect("custom row has delete in RTL");
        assert!(ltr_del.right < ltr_row.up.left);
        assert!(rtl_del.left > rtl_row.up.right);
        assert_eq!(
            hit_test_dir(
                (ltr_del.left + ltr_del.right) * 0.5,
                (ltr_del.top + ltr_del.bottom) * 0.5,
                0.0,
                &entries,
                false,
            ),
            Some(Hit::RowDelete(1))
        );
        assert_eq!(
            hit_test_dir(
                (rtl_del.left + rtl_del.right) * 0.5,
                (rtl_del.top + rtl_del.bottom) * 0.5,
                0.0,
                &entries,
                true,
            ),
            Some(Hit::RowDelete(1))
        );
    }

    #[test]
    fn text_input_handles_utf8_editing_and_limits_cleanly() {
        let mut inp = TextInput::default();
        inp.insert_str("Türkçe\nSözlük", 10);
        assert_eq!(inp.value, "TürkçeSözl");
        inp.backspace();
        assert_eq!(inp.value, "TürkçeSöz");
        inp.move_left();
        inp.delete();
        assert_eq!(inp.value, "TürkçeSö");
    }
}
