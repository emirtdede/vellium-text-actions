//! AMOLED black multi-select, reorderable Search Engine manager dialog with custom HTTPS URL
//! templates (`{query}`), minimal Direct2D scrollbar, keyboard navigation, RTL, DPI, and High Contrast.
use super::{
    i18n, menu, text,
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_RADIUS, DIALOG_PRIMARY_BTN_W,
        DialogPalette, DibBuffer, apply_amoled_chrome, blit_dialog_buffer, client_mouse_xy,
        compute_clamped_dialog_scale, create_bgra_dc_target, create_round_stroke_style,
        dialog_ex_style, draw_dialog_scrollbar, format_dialog_title, handle_dialog_dpi_changed,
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
const LOGICAL_H: i32 = 594;
const LIST_LEFT: f32 = 16.0;
const LIST_TOP: f32 = 46.0;
const LIST_RIGHT: f32 = 552.0;
const LIST_BOTTOM: f32 = 398.0;
const ROW_H: f32 = 34.0;
const SCROLLBAR_W: f32 = 14.0;
const CUSTOM_TOP: f32 = 408.0;
const CUSTOM_BOTTOM: f32 = 534.0;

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
pub(super) struct TextInput {
    pub(super) value: String,
    pub(super) caret: usize, // char index
    pub(super) select_all: bool,
}

impl TextInput {
    pub(super) fn clear(&mut self) {
        self.value.clear();
        self.caret = 0;
        self.select_all = false;
    }

    pub(super) fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map_or(self.value.len(), |(b, _)| b)
    }

    pub(super) fn utf16_offset(&self, char_idx: usize) -> u32 {
        self.value
            .chars()
            .take(char_idx)
            .map(char::len_utf16)
            .sum::<usize>() as u32
    }

    pub(super) fn insert_str(&mut self, s: &str, max_chars: usize) {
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

    pub(super) fn insert_str_max_bytes(&mut self, s: &str, max_bytes: usize) {
        if self.select_all {
            self.clear();
        }
        let mut current_bytes = self.value.len();
        let mut insert_buf = String::new();
        for ch in s.chars() {
            if ch.is_control() || ch == '\t' {
                continue;
            }
            let ch_len = ch.len_utf8();
            if current_bytes + ch_len > max_bytes {
                break;
            }
            insert_buf.push(ch);
            current_bytes += ch_len;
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

    pub(super) fn backspace(&mut self) {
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

    pub(super) fn delete(&mut self) {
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

    pub(super) fn move_left(&mut self) {
        if self.select_all {
            self.caret = 0;
            self.select_all = false;
        } else {
            self.caret = self.caret.saturating_sub(1);
        }
    }

    pub(super) fn move_right(&mut self) {
        let len = self.char_len();
        if self.select_all {
            self.caret = len;
            self.select_all = false;
        } else {
            self.caret = (self.caret + 1).min(len);
        }
    }

    pub(super) fn move_home(&mut self) {
        self.caret = 0;
        self.select_all = false;
    }

    pub(super) fn move_end(&mut self) {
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
    tracking_mouse: bool,
    pending_surrogate: Option<u16>,
    name_input: TextInput,
    url_input: TextInput,
    error_key: Option<&'static str>,
    on_change_msg: u32,
    entries: Vec<menu::SearchEntry>,
    is_default: bool,
    all_selected: bool,
    enabled_count: usize,
    custom_count: usize,
}

impl State {
    fn refresh_entries(&mut self) {
        self.entries = menu::search_entries();
        self.is_default = menu::is_default_search_entries();
        self.all_selected = menu::all_searches_enabled();
        self.enabled_count = self.entries.iter().filter(|e| e.enabled).count();
        self.custom_count = self.entries.iter().filter(|e| e.is_custom()).count();
        self.scroll = self.scroll.clamp(0.0, max_scroll(self.entries.len()));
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
        let title = menu::wide(&format_dialog_title(&i18n::t("search-picker-title")));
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
            st.tracking_mouse = false;
            st.pending_surrogate = None;
            st.name_input.clear();
            st.url_input.clear();
            st.error_key = None;
            st.on_change_msg = notify_msg;
            st.refresh_entries();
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
    STATE.with(|s| s.borrow_mut().refresh_entries());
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
    let row_top = pos as f32 * ROW_H;
    let row_bottom = row_top + ROW_H;
    let view_h = (LIST_BOTTOM - LIST_TOP - 12.0).max(1.0);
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
    mirror_rect(rect(18.0, 12.0, LIST_RIGHT - 246.0, 38.0), rtl)
}

fn select_all_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(LIST_RIGHT - 238.0, 12.0, LIST_RIGHT - 122.0, 38.0),
        rtl,
    )
}

fn reset_order_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(rect(LIST_RIGHT - 116.0, 12.0, LIST_RIGHT, 38.0), rtl)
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
    let right = LIST_RIGHT - DIALOG_PRIMARY_BTN_W - 10.0;
    mirror_rect(rect(18.0, 546.0, right, 546.0 + DIALOG_PRIMARY_BTN_H), rtl)
}

fn done_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            LIST_RIGHT - DIALOG_PRIMARY_BTN_W,
            546.0,
            LIST_RIGHT,
            546.0 + DIALOG_PRIMARY_BTN_H,
        ),
        rtl,
    )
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

fn hit_is_enabled(hit: Hit, st: &State) -> bool {
    match hit {
        Hit::SelectAll | Hit::Done | Hit::NameInput | Hit::UrlInput => true,
        Hit::ResetOrder => !st.is_default,
        Hit::RowToggle(pos) => pos < st.entries.len(),
        Hit::RowUp(pos) => pos > 0 && pos < st.entries.len(),
        Hit::RowDown(pos) => pos + 1 < st.entries.len(),
        Hit::RowDelete(pos) => st
            .entries
            .get(pos)
            .is_some_and(menu::SearchEntry::is_custom),
        Hit::AddCustom => st.custom_count < text::MAX_CUSTOM_SEARCHES,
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

fn notify_save_failed_owner() {
    let owner = STATE.with(|s| s.borrow().owner);
    if !owner.is_invalid() {
        menu::notify_save_failed(owner);
    }
}

fn clear_capture_state(st: &mut State) -> bool {
    let was_d = st.dragging;
    let was_p = st.pressed.take().is_some();
    st.dragging = false;
    was_d || was_p
}

fn submit_custom_search(hwnd: HWND) {
    let (name, template, can_add) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.name_input.value.clone(),
            st.url_input.value.clone(),
            st.custom_count < text::MAX_CUSTOM_SEARCHES,
        )
    });
    if !can_add {
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.error_key = Some("search-picker-err-limit");
            if st.focus == Some(FocusTarget::AddCustom) {
                st.focus = Some(FocusTarget::Done);
            }
        });
        // SAFETY: Invalidates only our live dialog HWND.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
        return;
    }
    match menu::add_custom_search(&name, &template) {
        Ok(new_pos) => {
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.refresh_entries();
                st.name_input.clear();
                st.url_input.clear();
                st.pending_surrogate = None;
                st.error_key = None;
                st.last_row = new_pos.min(st.entries.len().saturating_sub(1));
                st.scroll = ensure_row_visible(st.scroll, st.last_row, st.entries.len());
                st.focus = if st.custom_count >= text::MAX_CUSTOM_SEARCHES {
                    Some(FocusTarget::List(st.last_row))
                } else {
                    Some(FocusTarget::NameInput)
                };
            });
            notify_owner();
        }
        Err(err) => {
            if err == text::CustomSearchError::SaveFailed {
                notify_save_failed_owner();
            }
            STATE.with(|s| {
                let mut st = s.borrow_mut();
                st.refresh_entries();
                st.error_key = Some(err.i18n_key());
                st.focus = match err {
                    text::CustomSearchError::EmptyName | text::CustomSearchError::NameTooLong => {
                        Some(FocusTarget::NameInput)
                    }
                    text::CustomSearchError::LimitReached => Some(FocusTarget::Done),
                    text::CustomSearchError::SaveFailed => st.focus,
                    _ => Some(FocusTarget::UrlInput),
                };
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
            WM_SETCURSOR => {
                if (lp.0 & 0xFFFF) as u32 == HTCLIENT {
                    let cursor_id = STATE.with(|s| {
                        let st = s.borrow();
                        match st.hover {
                            Some(Hit::NameInput | Hit::UrlInput) => IDC_IBEAM,
                            Some(Hit::Thumb) => IDC_HAND,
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
                    if st.dragging {
                        let (track_top, track_bottom, _, thumb_h) =
                            thumb_metrics(st.scroll, st.entries.len());
                        let usable = (track_bottom - track_top - thumb_h).max(1.0);
                        let ratio = ((ly - st.drag_offset_y - track_top) / usable).clamp(0.0, 1.0);
                        let next_scroll = ratio * max_scroll(st.entries.len());
                        let diff = (next_scroll - st.scroll).abs() > 0.01;
                        st.scroll = next_scroll;
                        return diff;
                    }
                    let next = hit_test_dir(lx, ly, st.scroll, &st.entries, rtl)
                        .filter(|&h| h == Hit::Thumb || hit_is_enabled(h, &st));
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
                    let max_s = max_scroll(st.entries.len());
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
                    let hit = hit_test_dir(lx, ly, st.scroll, &st.entries, rtl);
                    st.pending_surrogate = None;
                    match hit {
                        Some(Hit::Thumb) => {
                            let (_, _, thumb_top, _) = thumb_metrics(st.scroll, st.entries.len());
                            st.dragging = true;
                            st.drag_offset_y = ly - thumb_top;
                            capture = true;
                        }
                        Some(Hit::Track) => {
                            let (track_top, track_bottom, _, thumb_h) =
                                thumb_metrics(st.scroll, st.entries.len());
                            let usable = (track_bottom - track_top - thumb_h).max(1.0);
                            let ratio = ((ly - track_top - thumb_h * 0.5) / usable).clamp(0.0, 1.0);
                            st.scroll = ratio * max_scroll(st.entries.len());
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
                        Some(h) if hit_is_enabled(h, &st) => {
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
                let (px, py) = client_mouse_xy(hwnd, lp);
                let rtl = i18n::is_rtl();
                let (was_dragging, pressed, lx, ly, released) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let d = st.dragging;
                    st.dragging = false;
                    let p = st.pressed.take();
                    let lx = px / st.scale.max(0.5);
                    let ly = py / st.scale.max(0.5);
                    let rel = hit_test_dir(lx, ly, st.scroll, &st.entries, rtl);
                    if d {
                        st.hover = rel.filter(|&h| h == Hit::Thumb || hit_is_enabled(h, &st));
                    }
                    (d, p, lx, ly, rel)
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
                        Hit::SelectAll => {
                            if menu::toggle_all_searches() {
                                STATE.with(|s| s.borrow_mut().refresh_entries());
                                notify_owner();
                            } else {
                                save_failed = true;
                            }
                        }
                        Hit::ResetOrder => {
                            if !menu::is_default_search_entries() {
                                if menu::reset_search_entries() {
                                    STATE.with(|s| {
                                        let mut st = s.borrow_mut();
                                        st.refresh_entries();
                                        if st.focus == Some(FocusTarget::ResetOrder) {
                                            st.focus = Some(FocusTarget::SelectAll);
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
                        Hit::RowToggle(pos) => {
                            if menu::toggle_search_entry(pos) {
                                STATE.with(|s| s.borrow_mut().refresh_entries());
                                notify_owner();
                            } else {
                                save_failed = true;
                            }
                        }
                        Hit::RowUp(pos) => {
                            if let Some(next_pos) = menu::move_search_entry(pos, -1) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.refresh_entries();
                                    st.last_row = next_pos;
                                    st.focus = Some(FocusTarget::List(next_pos));
                                    st.scroll =
                                        ensure_row_visible(st.scroll, next_pos, st.entries.len());
                                });
                                notify_owner();
                            } else if pos > 0 {
                                save_failed = true;
                            }
                        }
                        Hit::RowDown(pos) => {
                            if let Some(next_pos) = menu::move_search_entry(pos, 1) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.refresh_entries();
                                    st.last_row = next_pos;
                                    st.focus = Some(FocusTarget::List(next_pos));
                                    st.scroll =
                                        ensure_row_visible(st.scroll, next_pos, st.entries.len());
                                });
                                notify_owner();
                            } else if STATE.with(|s| pos + 1 < s.borrow().entries.len()) {
                                save_failed = true;
                            }
                        }
                        Hit::RowDelete(pos) => {
                            if menu::remove_custom_search(pos) {
                                STATE.with(|s| {
                                    let mut st = s.borrow_mut();
                                    st.refresh_entries();
                                    st.error_key = None;
                                    let count = st.entries.len();
                                    if count > 0 {
                                        let clamped = pos.min(count - 1);
                                        st.last_row = clamped;
                                        st.focus = Some(FocusTarget::List(clamped));
                                    }
                                });
                                notify_owner();
                            } else {
                                save_failed = true;
                            }
                        }
                        Hit::AddCustom => {
                            submit_custom_search(hwnd);
                            return LRESULT(0);
                        }
                        Hit::NameInput | Hit::UrlInput | Hit::Thumb | Hit::Track => {}
                    }
                    if save_failed {
                        notify_save_failed_owner();
                    }
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.hover = hit_test_dir(lx, ly, st.scroll, &st.entries, rtl)
                            .filter(|&h| h == Hit::Thumb || hit_is_enabled(h, &st));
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
                    if message == WM_SYSKEYDOWN {
                        return LRESULT(0);
                    }
                    let is_name = focus_now == Some(FocusTarget::NameInput);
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
                                    let copied = crate::copy(hwnd, &utf16);
                                    if wp.0 as u8 == b'X' && copied {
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
                        VK_LEFT => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.pending_surrogate = None;
                            if is_name {
                                if rtl_name {
                                    st.name_input.move_right();
                                } else {
                                    st.name_input.move_left();
                                }
                            } else {
                                st.url_input.move_left();
                            }
                        }),
                        VK_RIGHT => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.pending_surrogate = None;
                            if is_name {
                                if rtl_name {
                                    st.name_input.move_left();
                                } else {
                                    st.name_input.move_right();
                                }
                            } else {
                                st.url_input.move_right();
                            }
                        }),
                        VK_HOME => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.pending_surrogate = None;
                            if is_name {
                                st.name_input.move_home();
                            } else {
                                st.url_input.move_home();
                            }
                        }),
                        VK_END => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.pending_surrogate = None;
                            if is_name {
                                st.name_input.move_end();
                            } else {
                                st.url_input.move_end();
                            }
                        }),
                        VK_DELETE => STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.pending_surrogate = None;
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
                                    st.pending_surrogate = None;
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

                let mut changed = false;
                let mut save_failed = false;
                let mut close_now = false;
                let mut do_add = false;
                let mut repaint = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let count = st.entries.len();
                    match key {
                        VK_TAB => {
                            st.pending_surrogate = None;
                            st.name_input.select_all = false;
                            st.url_input.select_all = false;
                            let mut order = vec![FocusTarget::SelectAll];
                            if !st.is_default {
                                order.push(FocusTarget::ResetOrder);
                            }
                            if count > 0 {
                                order.push(FocusTarget::List(st.last_row.min(count - 1)));
                            }
                            order.push(FocusTarget::NameInput);
                            order.push(FocusTarget::UrlInput);
                            if st.custom_count < text::MAX_CUSTOM_SEARCHES {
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
                                let can_move =
                                    (delta < 0 && row > 0) || (delta > 0 && row + 1 < count);
                                if let Some(moved) = menu::move_search_entry(row, delta) {
                                    st.refresh_entries();
                                    st.last_row = moved;
                                    st.focus = Some(FocusTarget::List(moved));
                                    st.scroll =
                                        ensure_row_visible(st.scroll, moved, st.entries.len());
                                    changed = true;
                                    repaint = true;
                                } else if can_move {
                                    save_failed = true;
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
                                && st
                                    .entries
                                    .get(row)
                                    .is_some_and(menu::SearchEntry::is_custom)
                            {
                                if menu::remove_custom_search(row) {
                                    st.refresh_entries();
                                    st.error_key = None;
                                    let new_count = st.entries.len();
                                    if new_count > 0 {
                                        let clamped = row.min(new_count - 1);
                                        st.last_row = clamped;
                                        st.focus = Some(FocusTarget::List(clamped));
                                    }
                                    changed = true;
                                    repaint = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                        }
                        VK_SPACE | VK_RETURN => match st.focus {
                            Some(FocusTarget::SelectAll) => {
                                if menu::toggle_all_searches() {
                                    st.refresh_entries();
                                    changed = true;
                                    repaint = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                            Some(FocusTarget::ResetOrder) => {
                                if !st.is_default {
                                    if menu::reset_search_entries() {
                                        st.refresh_entries();
                                        st.focus = Some(FocusTarget::SelectAll);
                                        changed = true;
                                        repaint = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            }
                            Some(FocusTarget::List(row)) if row < count => {
                                if menu::toggle_search_entry(row) {
                                    st.refresh_entries();
                                    changed = true;
                                    repaint = true;
                                } else {
                                    save_failed = true;
                                }
                            }
                            Some(FocusTarget::AddCustom)
                                if st.custom_count < text::MAX_CUSTOM_SEARCHES =>
                            {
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
                if save_failed {
                    notify_save_failed_owner();
                }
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
    write: IDWriteFactory,
    pill_fmt: IDWriteTextFormat,
    row_fmt: IDWriteTextFormat,
    row_edit_fmt: IDWriteTextFormat,
    hint_fmt: IDWriteTextFormat,
    hint_end_fmt: IDWriteTextFormat,
    url_fmt: IDWriteTextFormat,
    url_edit_fmt: IDWriteTextFormat,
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
                stroke_round,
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
        let scroll = st.scroll.clamp(0.0, max_scroll(st.entries.len()));
        let hover = st.hover;
        let pressed = st.pressed;
        let focus = st.focus;
        let dragging = st.dragging;
        let all_selected = st.all_selected;
        let is_default = st.is_default;
        let enabled_count = st.enabled_count;
        let custom_count = st.custom_count;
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

                // Semantic muted selection count in top utility bar (no duplicate in-page heading)
                let total_rows = st.entries.len();
                p.brush.SetColor(&pal.muted);
                let count_text = format!(
                    "{} \u{200E}({enabled_count} / {total_rows})\u{200E}",
                    i18n::t("translate-picker-selected-tab")
                );
                let count_w = fill_wide(&mut p.wide_buf, &count_text);
                p.target.DrawText(
                    count_w,
                    &p.hint_fmt,
                    &heading_rect(rtl),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );

                // Calm borderless ghost text action helper for top utility bar
                let draw_ghost_key = |p: &mut DialogPainter,
                                      r: D2D_RECT_F,
                                      key: &str,
                                      hit_id: Hit,
                                      enabled: bool,
                                      focused: bool| {
                    let is_hover = enabled && hover == Some(hit_id);
                    let is_press = enabled && pressed == Some(hit_id) && is_hover;
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: 6.0,
                        radiusY: 6.0,
                    };
                    if is_hover || is_press || hc {
                        let fill = if !enabled {
                            if hc { pal.bg } else { rgba(0, 0, 0, 0.0) }
                        } else if is_press {
                            pal.ctrl_pressed
                        } else if is_hover {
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
                            focus_ring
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
                    } else if hc && (is_hover || is_press) {
                        pal.accent_text
                    } else if is_hover || is_press {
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

                let draw_pill_key = |p: &mut DialogPainter,
                                     r: D2D_RECT_F,
                                     key: &str,
                                     hit_id: Hit,
                                     enabled: bool,
                                     primary: bool,
                                     focused: bool| {
                    let is_hover = enabled && hover == Some(hit_id);
                    let is_press = enabled && pressed == Some(hit_id) && is_hover;
                    let fill = if !enabled {
                        pal.ctrl_disabled
                    } else if primary {
                        if hc {
                            pal.accent
                        } else if is_press {
                            rgba(
                                (pal.accent.r * 215.0) as u8,
                                (pal.accent.g * 215.0) as u8,
                                (pal.accent.b * 215.0) as u8,
                                1.0,
                            )
                        } else if is_hover {
                            rgba(
                                (pal.accent.r * 235.0) as u8,
                                (pal.accent.g * 235.0) as u8,
                                (pal.accent.b * 235.0) as u8,
                                1.0,
                            )
                        } else {
                            pal.accent
                        }
                    } else if is_press {
                        pal.ctrl_pressed
                    } else if is_hover {
                        pal.ctrl_hover
                    } else {
                        pal.ctrl_bg
                    };
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: DIALOG_PRIMARY_BTN_RADIUS,
                        radiusY: DIALOG_PRIMARY_BTN_RADIUS,
                    };
                    p.brush.SetColor(&fill);
                    p.target.FillRoundedRectangle(&rr, &p.brush);
                    let on_hl = enabled && (primary || is_hover || is_press);
                    p.brush.SetColor(&if focused {
                        if hc && on_hl { pal.text } else { focus_ring }
                    } else if !enabled {
                        pal.border_muted
                    } else if primary {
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
                    } else if primary || (hc && (is_hover || is_press)) {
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

                draw_ghost_key(
                    p,
                    select_all_rect(rtl),
                    if all_selected {
                        "picker-deselect-all"
                    } else {
                        "picker-select-all"
                    },
                    Hit::SelectAll,
                    true,
                    focus == Some(FocusTarget::SelectAll),
                );
                draw_ghost_key(
                    p,
                    reset_order_rect(rtl),
                    "picker-reset-order",
                    Hit::ResetOrder,
                    !is_default,
                    focus == Some(FocusTarget::ResetOrder),
                );
                if !hc {
                    let div_x = if rtl {
                        (LOGICAL_W as f32) - (LIST_RIGHT - 119.0)
                    } else {
                        LIST_RIGHT - 119.0
                    };
                    p.brush.SetColor(&pal.card_border);
                    p.target.DrawLine(
                        Vector2 { X: div_x, Y: 19.0 },
                        Vector2 { X: div_x, Y: 31.0 },
                        &p.brush,
                        1.0,
                        None,
                    );
                }

                // Engine list card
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
                        LIST_LEFT + 2.0,
                        LIST_TOP + 6.0,
                        LIST_RIGHT - 2.0,
                        LIST_BOTTOM - 6.0,
                    ),
                    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                );
                for (pos, entry) in st.entries.iter().enumerate() {
                    let geom = row_rects(pos, scroll, entry.is_custom(), rtl);
                    if geom.row.bottom < LIST_TOP || geom.row.top > LIST_BOTTOM {
                        continue;
                    }
                    let row_hovered = matches!(
                        hover,
                        Some(
                            Hit::RowToggle(i)
                                | Hit::RowUp(i)
                                | Hit::RowDown(i)
                                | Hit::RowDelete(i)
                        ) if i == pos
                    );
                    let row_focused = focus == Some(FocusTarget::List(pos));
                    if row_hovered {
                        p.brush.SetColor(&pal.row_hover);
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
                        p.brush.SetColor(&if hc && row_hovered {
                            pal.accent_text
                        } else {
                            focus_ring
                        });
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
                        let cb_fill = if hc && row_hovered {
                            pal.accent_text
                        } else {
                            pal.accent
                        };
                        let cb_mark = if hc && row_hovered {
                            pal.accent
                        } else {
                            pal.accent_text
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
                            if row_hovered {
                                pal.accent_text
                            } else {
                                pal.text
                            }
                        } else if row_hovered {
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
                    p.brush.SetColor(&if hc && row_hovered {
                        pal.accent_text
                    } else if entry.enabled || hc {
                        pal.text
                    } else {
                        pal.muted
                    });
                    p.wide_buf.clear();
                    match &entry.kind {
                        menu::SearchKind::Builtin(b) => {
                            p.wide_buf.extend(b.label().encode_utf16());
                        }
                        menu::SearchKind::Custom { name, template } => {
                            let host = domain_hint(template);
                            p.wide_buf.extend(name.encode_utf16());
                            if !host.is_empty() {
                                p.wide_buf.extend(" · ".encode_utf16());
                                p.wide_buf.extend(host.encode_utf16());
                            }
                        }
                    }
                    p.target.DrawText(
                        &p.wide_buf,
                        &p.row_fmt,
                        &rect(lbl_left, geom.row.top, lbl_right, geom.row.bottom),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );

                    // Optional Delete button for custom engines
                    if let Some(del_rc) = geom.delete {
                        let del_hover = hover == Some(Hit::RowDelete(pos));
                        let del_press = pressed == Some(Hit::RowDelete(pos)) && del_hover;
                        if del_hover || del_press {
                            p.brush.SetColor(&if hc {
                                pal.bg
                            } else if del_press {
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
                            if hc {
                                p.brush.SetColor(&pal.text);
                                p.target.DrawRoundedRectangle(
                                    &D2D1_ROUNDED_RECT {
                                        rect: del_rc,
                                        radiusX: 5.0,
                                        radiusY: 5.0,
                                    },
                                    &p.brush,
                                    1.0,
                                    None,
                                );
                            }
                        }
                        p.brush.SetColor(&if hc {
                            if del_hover {
                                pal.text
                            } else if row_hovered {
                                pal.accent_text
                            } else {
                                pal.text
                            }
                        } else if del_hover {
                            rgba(255, 165, 165, 1.0)
                        } else {
                            pal.muted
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

                    // Minimal borderless reorder chevrons (pill ONLY on hover/press or HC)
                    for (btn_rect, is_up, enabled, hit_id) in [
                        (geom.up, true, pos > 0, Hit::RowUp(pos)),
                        (geom.down, false, pos + 1 < total_rows, Hit::RowDown(pos)),
                    ] {
                        let is_h = enabled && hover == Some(hit_id);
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
                            if hc {
                                pal.disabled
                            } else {
                                rgba(52, 52, 62, 1.0)
                            }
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
                            Vector2 {
                                X: cx - 3.8,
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
                                X: cx + 3.8,
                                Y: cy - dy,
                            },
                            &p.brush,
                            1.45,
                            Some(&p.stroke_round),
                        );
                    }
                }
                p.target.PopAxisAlignedClip();

                // Minimal Direct2D scrollbar
                if max_scroll(total_rows) > 0.0 {
                    let (_, _, thumb_top, thumb_h) = thumb_metrics(scroll, total_rows);
                    let sb_x = if rtl {
                        LIST_LEFT + 5.0
                    } else {
                        LIST_RIGHT - 9.0
                    };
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

                // Custom search engine card
                let custom_rr = D2D1_ROUNDED_RECT {
                    rect: rect(LIST_LEFT, CUSTOM_TOP, LIST_RIGHT, CUSTOM_BOTTOM),
                    radiusX: 10.0,
                    radiusY: 10.0,
                };
                p.brush.SetColor(&pal.card_bg);
                p.target.FillRoundedRectangle(&custom_rr, &p.brush);
                p.brush.SetColor(&pal.card_border);
                p.target
                    .DrawRoundedRectangle(&custom_rr, &p.brush, 1.0, None);

                p.brush.SetColor(&pal.text);
                i18n::with_wide("search-picker-custom-heading", |ch_w| {
                    p.target.DrawText(
                        ch_w,
                        &p.row_fmt,
                        &custom_heading_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                });
                p.brush.SetColor(&pal.muted);
                let cnt_text = format!(
                    "\u{200E}{custom_count} / {}\u{200E}",
                    text::MAX_CUSTOM_SEARCHES
                );
                let cnt_w = fill_wide(&mut p.wide_buf, &cnt_text);
                p.target.DrawText(
                    cnt_w,
                    &p.hint_end_fmt,
                    &custom_count_rect(rtl),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );

                // DirectWrite-measured text inputs with proportional caret & horizontal scrolling
                let draw_input = |p: &mut DialogPainter,
                                  r: D2D_RECT_F,
                                  input: &TextInput,
                                  placeholder: &str,
                                  focused: bool,
                                  hovered: bool,
                                  is_url: bool| {
                    let rr = D2D1_ROUNDED_RECT {
                        rect: r,
                        radiusX: 6.0,
                        radiusY: 6.0,
                    };
                    let input_bg = if hc { pal.bg } else { rgba(18, 18, 24, 1.0) };
                    p.brush.SetColor(&input_bg);
                    p.target.FillRoundedRectangle(&rr, &p.brush);
                    if input.select_all && !input.value.is_empty() {
                        let sel_bg = if hc {
                            pal.accent
                        } else {
                            rgba(
                                (pal.accent.r * 255.0) as u8,
                                (pal.accent.g * 255.0) as u8,
                                (pal.accent.b * 255.0) as u8,
                                0.28,
                            )
                        };
                        p.brush.SetColor(&sel_bg);
                        p.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: rect(
                                    r.left + 4.0,
                                    r.top + 4.0,
                                    r.right - 4.0,
                                    r.bottom - 4.0,
                                ),
                                radiusX: 4.0,
                                radiusY: 4.0,
                            },
                            &p.brush,
                        );
                    }
                    p.brush.SetColor(&if focused {
                        focus_ring
                    } else if hovered {
                        if hc {
                            pal.accent
                        } else {
                            rgba(72, 72, 86, 1.0)
                        }
                    } else {
                        pal.card_border
                    });
                    p.target.DrawRoundedRectangle(
                        &rr,
                        &p.brush,
                        if focused { 1.5 } else { 1.0 },
                        None,
                    );

                    let text_rc = rect(r.left + 8.0, r.top, r.right - 8.0, r.bottom);
                    let inner_w = (text_rc.right - text_rc.left).max(1.0);
                    let inner_h = (text_rc.bottom - text_rc.top).max(1.0);
                    let is_rtl_field = rtl && !is_url;
                    if input.value.is_empty() {
                        let ph_rc = if focused {
                            if is_rtl_field {
                                rect(
                                    text_rc.left,
                                    text_rc.top,
                                    text_rc.right - 5.0,
                                    text_rc.bottom,
                                )
                            } else {
                                rect(
                                    text_rc.left + 5.0,
                                    text_rc.top,
                                    text_rc.right,
                                    text_rc.bottom,
                                )
                            }
                        } else {
                            text_rc
                        };
                        p.brush.SetColor(&if hc { pal.disabled } else { pal.muted });
                        let ph_w = fill_wide(&mut p.wide_buf, placeholder);
                        let ph_fmt = if is_url { &p.url_fmt } else { &p.row_fmt };
                        p.target.DrawText(
                            ph_w,
                            ph_fmt,
                            &ph_rc,
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                        if focused {
                            let cx = if is_rtl_field {
                                text_rc.right - 1.0
                            } else {
                                text_rc.left + 1.0
                            };
                            p.brush.SetColor(&pal.text);
                            p.target.DrawLine(
                                Vector2 {
                                    X: cx,
                                    Y: r.top + 6.0,
                                },
                                Vector2 {
                                    X: cx,
                                    Y: r.bottom - 6.0,
                                },
                                &p.brush,
                                1.5,
                                None,
                            );
                        }
                    } else if focused {
                        let edit_fmt = if is_url {
                            &p.url_edit_fmt
                        } else {
                            &p.row_edit_fmt
                        };
                        p.wide_buf.clear();
                        p.wide_buf.extend(input.value.encode_utf16());
                        let utf16_caret = input.utf16_offset(input.caret);
                        if let Ok(layout) =
                            p.write
                                .CreateTextLayout(&p.wide_buf, edit_fmt, inner_w, inner_h)
                        {
                            let mut caret_x = if is_rtl_field { inner_w } else { 0.0 };
                            let mut caret_y = 0.0_f32;
                            let mut htm = DWRITE_HIT_TEST_METRICS::default();
                            let _ = layout.HitTestTextPosition(
                                utf16_caret,
                                false,
                                &mut caret_x,
                                &mut caret_y,
                                &mut htm,
                            );
                            let shift_x = if is_rtl_field {
                                (2.0 - caret_x).max(0.0)
                            } else {
                                -((caret_x - (inner_w - 2.0)).max(0.0))
                            };
                            p.target
                                .PushAxisAlignedClip(&text_rc, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                            p.brush.SetColor(&if hc && input.select_all {
                                pal.accent_text
                            } else {
                                pal.text
                            });
                            p.target.DrawTextLayout(
                                Vector2 {
                                    X: text_rc.left + shift_x,
                                    Y: text_rc.top,
                                },
                                &layout,
                                &p.brush,
                                D2D1_DRAW_TEXT_OPTIONS_NONE,
                            );
                            let draw_cx = (text_rc.left + caret_x + shift_x)
                                .clamp(text_rc.left + 0.75, text_rc.right - 0.75);
                            p.brush.SetColor(&if hc && input.select_all {
                                pal.accent_text
                            } else {
                                pal.text
                            });
                            p.target.DrawLine(
                                Vector2 {
                                    X: draw_cx,
                                    Y: r.top + 6.0,
                                },
                                Vector2 {
                                    X: draw_cx,
                                    Y: r.bottom - 6.0,
                                },
                                &p.brush,
                                1.5,
                                None,
                            );
                            p.target.PopAxisAlignedClip();
                        }
                    } else {
                        p.brush.SetColor(&pal.text);
                        let fmt = if is_url { &p.url_fmt } else { &p.row_fmt };
                        let vw = fill_wide(&mut p.wide_buf, &input.value);
                        p.target.DrawText(
                            vw,
                            fmt,
                            &text_rc,
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    }
                };

                let name_ph = i18n::t("search-picker-name-placeholder");
                draw_input(
                    p,
                    name_input_rect(rtl),
                    &st.name_input,
                    &name_ph,
                    focus == Some(FocusTarget::NameInput),
                    hover == Some(Hit::NameInput),
                    false,
                );
                p.brush.SetColor(&pal.muted);
                let url_hint = isolate_ltr_tokens(&i18n::t("search-picker-url-hint"));
                let tpl_hint = fill_wide(&mut p.wide_buf, &url_hint);
                p.target.DrawText(
                    tpl_hint,
                    &p.hint_fmt,
                    &url_hint_rect(rtl),
                    &p.brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                draw_input(
                    p,
                    url_input_rect(rtl),
                    &st.url_input,
                    "https://example.com/search?q={query}",
                    focus == Some(FocusTarget::UrlInput),
                    hover == Some(Hit::UrlInput),
                    true,
                );
                draw_pill_key(
                    p,
                    add_custom_rect(rtl),
                    "search-picker-add",
                    Hit::AddCustom,
                    can_add,
                    true,
                    focus == Some(FocusTarget::AddCustom),
                );

                // Status / validation line inside custom card
                if let Some(err_key) = st.error_key {
                    p.brush.SetColor(&pal.error_text);
                    let err_txt = isolate_ltr_tokens(&i18n::t(err_key));
                    let ew = fill_wide(&mut p.wide_buf, &err_txt);
                    p.target.DrawText(
                        ew,
                        &p.hint_fmt,
                        &custom_status_rect(rtl),
                        &p.brush,
                        D2D1_DRAW_TEXT_OPTIONS_CLIP,
                        DWRITE_MEASURING_MODE_NATURAL,
                    );
                } else {
                    p.brush.SetColor(&pal.muted);
                    i18n::with_wide("search-picker-https-note", |info_w| {
                        p.target.DrawText(
                            info_w,
                            &p.hint_fmt,
                            &custom_status_rect(rtl),
                            &p.brush,
                            D2D1_DRAW_TEXT_OPTIONS_CLIP,
                            DWRITE_MEASURING_MODE_NATURAL,
                        );
                    });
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
                p.brush.SetColor(&pal.muted);
                let fw = fill_wide(&mut p.wide_buf, &footer_text);
                p.target.DrawText(
                    fw,
                    &p.hint_fmt,
                    &hint_rect(rtl),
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

        // UTF-8 byte cap keeps URL input aligned with validate_custom_search's 300-byte limit.
        let mut url_inp = TextInput::default();
        url_inp.insert_str_max_bytes(&"ü".repeat(200), 300);
        assert!(url_inp.value.len() <= 300);
        assert_eq!(url_inp.value.len(), 300);
        assert_eq!(url_inp.utf16_offset(url_inp.caret), 150);
        let inner_h = LIST_BOTTOM - LIST_TOP - 12.0;
        assert!(
            (inner_h % ROW_H).abs() < 0.01,
            "search list inner height {inner_h} must be an exact multiple of ROW_H {ROW_H}"
        );
    }
}
