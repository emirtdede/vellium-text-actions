//! AMOLED black multi-select and reorderable Transform manager dialog with a minimal Direct2D scrollbar.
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
                VK_CONTROL, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_MENU, VK_NEXT, VK_PRIOR,
                VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 548;
const LOGICAL_H: i32 = 524;
const LIST_LEFT: f32 = 16.0;
const LIST_TOP: f32 = 46.0;
const LIST_RIGHT: f32 = 532.0;
const LIST_BOTTOM: f32 = 466.0;
const ROW_H: f32 = 34.0;
const SCROLLBAR_W: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    SelectAll,
    ResetOrder,
    Done,
    RowToggle(usize),
    RowUp(usize),
    RowDown(usize),
    Thumb,
    Track,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusTarget {
    SelectAll,
    ResetOrder,
    List(usize),
    Done,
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
    on_change_msg: u32,
    tracking_mouse: bool,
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
        let class = w!("VelliumTextActionsTransforms");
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
        let title = menu::wide(&format_dialog_title(&i18n::t("picker-title")));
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
            st.on_change_msg = notify_msg;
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
        DIALOG.with(|slot| slot.set(hwnd));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

fn clear_capture_state(st: &mut State) -> bool {
    let was_d = st.dragging;
    let was_p = st.pressed.take().is_some();
    st.dragging = false;
    was_d || was_p
}

fn ensure_row_visible(scroll: f32, pos: usize) -> f32 {
    let row_top = pos as f32 * ROW_H;
    let row_bottom = row_top + ROW_H;
    let view_h = (LIST_BOTTOM - LIST_TOP - 12.0).max(1.0);
    if row_top < scroll {
        row_top.clamp(0.0, max_scroll())
    } else if row_bottom > scroll + view_h {
        (row_bottom - view_h).clamp(0.0, max_scroll())
    } else {
        scroll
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
        // SAFETY: Requests repaint of our own transform picker HWND on the UI thread.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn max_scroll() -> f32 {
    let content_h = menu::TRANSFORM_COUNT as f32 * ROW_H + 12.0;
    let viewport_h = LIST_BOTTOM - LIST_TOP;
    (content_h - viewport_h).max(0.0)
}

fn thumb_metrics(scroll: f32) -> (f32, f32, f32, f32) {
    let track_top = LIST_TOP + 6.0;
    let track_bottom = LIST_BOTTOM - 6.0;
    let track_h = (track_bottom - track_top).max(1.0);
    let content_h = menu::TRANSFORM_COUNT as f32 * ROW_H + 12.0;
    let viewport_h = LIST_BOTTOM - LIST_TOP;
    let thumb_h = ((viewport_h / content_h.max(1.0)) * track_h).clamp(28.0, track_h);
    let max_s = max_scroll();
    let ratio = if max_s > 0.0 {
        (scroll / max_s).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_top = track_top + ratio * (track_h - thumb_h);
    (track_top, track_bottom, thumb_top, thumb_h)
}

fn mirror_rect(r: D2D_RECT_F, rtl: bool) -> D2D_RECT_F {
    if rtl {
        let w = LOGICAL_W as f32;
        rect(w - r.right, r.top, w - r.left, r.bottom)
    } else {
        r
    }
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

fn done_rect(rtl: bool) -> D2D_RECT_F {
    mirror_rect(
        rect(
            LIST_RIGHT - DIALOG_PRIMARY_BTN_W,
            478.0,
            LIST_RIGHT,
            478.0 + DIALOG_PRIMARY_BTN_H,
        ),
        rtl,
    )
}

fn hint_rect(rtl: bool) -> D2D_RECT_F {
    let right = LIST_RIGHT - DIALOG_PRIMARY_BTN_W - 10.0;
    mirror_rect(rect(18.0, 478.0, right, 478.0 + DIALOG_PRIMARY_BTN_H), rtl)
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

fn contains(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn hit_test_dir(lx: f32, ly: f32, scroll: f32, rtl: bool) -> Option<Hit> {
    if contains(select_all_rect(rtl), lx, ly) {
        return Some(Hit::SelectAll);
    }
    if contains(reset_order_rect(rtl), lx, ly) {
        return Some(Hit::ResetOrder);
    }
    if contains(done_rect(rtl), lx, ly) {
        return Some(Hit::Done);
    }
    if (LIST_LEFT..=LIST_RIGHT).contains(&lx) && (LIST_TOP..=LIST_BOTTOM).contains(&ly) {
        let on_sb = if rtl {
            lx <= LIST_LEFT + SCROLLBAR_W
        } else {
            lx >= LIST_RIGHT - SCROLLBAR_W
        };
        if on_sb {
            let (_, _, thumb_top, thumb_h) = thumb_metrics(scroll);
            if ly >= thumb_top && ly <= thumb_top + thumb_h {
                return Some(Hit::Thumb);
            }
            return Some(Hit::Track);
        }
        for pos in 0..menu::TRANSFORM_COUNT {
            let (row, up, down) = row_rects(pos, scroll, rtl);
            if row.bottom < LIST_TOP || row.top > LIST_BOTTOM {
                continue;
            }
            if contains(up, lx, ly) {
                return Some(Hit::RowUp(pos));
            }
            if contains(down, lx, ly) {
                return Some(Hit::RowDown(pos));
            }
            if contains(row, lx, ly) {
                return Some(Hit::RowToggle(pos));
            }
        }
    }
    None
}

fn hit_test(lx: f32, ly: f32, scroll: f32) -> Option<Hit> {
    hit_test_dir(lx, ly, scroll, i18n::is_rtl())
}

fn hit_is_enabled(hit: Hit) -> bool {
    match hit {
        Hit::SelectAll | Hit::Done | Hit::RowToggle(_) => true,
        Hit::ResetOrder => !menu::is_default_transform_order(),
        Hit::RowUp(pos) => pos > 0 && pos < menu::TRANSFORM_COUNT,
        Hit::RowDown(pos) => pos + 1 < menu::TRANSFORM_COUNT,
        Hit::Thumb | Hit::Track => false,
    }
}

fn notify_owner() {
    STATE.with(|s| {
        let st = s.borrow();
        if !st.owner.is_invalid() && st.on_change_msg != 0 {
            // SAFETY: Posts notification message to our live settings owner window.
            unsafe {
                let _ = PostMessageW(Some(st.owner), st.on_change_msg, WPARAM(0), LPARAM(0));
            }
        }
    });
}

fn notify_save_failed() {
    let owner = STATE.with(|s| s.borrow().owner);
    menu::notify_save_failed(owner);
}

extern "system" fn dialog_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Handles messages solely for our owned transform picker HWND.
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
                    let (scroll, hover, pressed, focus, dragging) = STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        st.scale = scale;
                        (st.scroll, st.hover, st.pressed, st.focus, st.dragging)
                    });
                    PAINTER.with(|slot| {
                        let mut slot = slot.borrow_mut();
                        if slot.is_none() {
                            *slot = DialogPainter::new().ok();
                        }
                        if let Some(painter) = slot.as_mut() {
                            recreated = painter
                                .paint(dc, bounds, scale, scroll, hover, pressed, focus, dragging);
                        }
                    });
                }
                let _ = EndPaint(hwnd, &ps);
                if recreated {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR if (lp.0 & 0xffff) as u32 == HTCLIENT => {
                let interactive = STATE.with(|s| s.borrow().hover.is_some_and(hit_is_enabled));
                let cursor_id = if interactive { IDC_HAND } else { IDC_ARROW };
                if let Ok(cursor) = LoadCursorW(None, cursor_id) {
                    SetCursor(Some(cursor));
                }
                LRESULT(1)
            }
            WM_MOUSEMOVE => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let (changed, need_track) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let need_track = !st.tracking_mouse;
                    st.tracking_mouse = true;
                    let scale = st.scale.max(0.5);
                    let lx = px / scale;
                    let ly = py / scale;
                    if st.dragging {
                        let (track_top, track_bottom, _, thumb_h) = thumb_metrics(st.scroll);
                        let range = (track_bottom - track_top - thumb_h).max(1.0);
                        let new_top =
                            (ly - st.drag_offset_y).clamp(track_top, track_bottom - thumb_h);
                        let next_scroll = ((new_top - track_top) / range) * max_scroll();
                        if (next_scroll - st.scroll).abs() > 0.1 {
                            st.scroll = next_scroll;
                            return (true, need_track);
                        }
                        return (false, need_track);
                    }
                    let next_hover = hit_test(lx, ly, st.scroll);
                    if next_hover != st.hover {
                        st.hover = next_hover;
                        return (true, need_track);
                    }
                    (false, need_track)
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
                    st.tracking_mouse = false;
                    if st.hover.is_some() && !st.dragging {
                        st.hover = None;
                        return true;
                    }
                    false
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) as i16) as f32 / 120.0;
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let next = (st.scroll - delta * ROW_H * 2.0).clamp(0.0, max_scroll());
                    if (next - st.scroll).abs() > 0.1 {
                        st.scroll = next;
                        return true;
                    }
                    false
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let (hit, had_focus) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let scale = st.scale.max(0.5);
                    let h = hit_test(px / scale, py / scale, st.scroll);
                    let cleared_focus = st.focus.take().is_some();
                    (h, cleared_focus)
                });
                match hit {
                    Some(Hit::Thumb) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let ly = py / st.scale.max(0.5);
                            let (_, _, thumb_top, _) = thumb_metrics(st.scroll);
                            st.dragging = true;
                            st.drag_offset_y = ly - thumb_top;
                        });
                        SetCapture(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    Some(Hit::Track) => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let ly = py / st.scale.max(0.5);
                            let (track_top, track_bottom, _, thumb_h) = thumb_metrics(st.scroll);
                            let range = (track_bottom - track_top - thumb_h).max(1.0);
                            let target =
                                (ly - thumb_h * 0.5).clamp(track_top, track_bottom - thumb_h);
                            st.scroll = ((target - track_top) / range) * max_scroll();
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    Some(h) if hit_is_enabled(h) => {
                        STATE.with(|s| s.borrow_mut().pressed = Some(h));
                        SetCapture(hwnd);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    _ if had_focus => {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let (was_dragging, pressed_hit, activated, hover_changed) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let was_d = st.dragging;
                    let pressed = st.pressed.take();
                    st.dragging = false;
                    let scale = st.scale.max(0.5);
                    let next_hover = hit_test(px / scale, py / scale, st.scroll);
                    let h_changed = st.hover != next_hover;
                    st.hover = next_hover;
                    let fired = pressed.filter(|&h| next_hover == Some(h) && hit_is_enabled(h));
                    (was_d, pressed.is_some(), fired, h_changed)
                });
                if was_dragging || pressed_hit {
                    release_capture_if_owned(hwnd);
                }
                if let Some(hit) = activated {
                    match hit {
                        Hit::SelectAll => {
                            let saved = if menu::all_transforms_selected() {
                                menu::clear_all_transforms()
                            } else {
                                menu::select_all_transforms()
                            };
                            if saved {
                                notify_owner();
                            } else {
                                notify_save_failed();
                            }
                        }
                        Hit::ResetOrder => {
                            if !menu::is_default_transform_order() {
                                if menu::reset_transform_order() {
                                    notify_owner();
                                } else {
                                    notify_save_failed();
                                }
                            }
                        }
                        Hit::Done => {
                            let _ = DestroyWindow(hwnd);
                            return LRESULT(0);
                        }
                        Hit::RowToggle(pos) => {
                            let order = menu::transform_order();
                            if let Some(&idx) = order.get(pos) {
                                if menu::toggle_transform(usize::from(idx)) {
                                    notify_owner();
                                } else {
                                    notify_save_failed();
                                }
                            }
                        }
                        Hit::RowUp(pos) => {
                            if pos > 0 && pos < menu::TRANSFORM_COUNT {
                                if menu::move_transform(pos, -1).is_some() {
                                    notify_owner();
                                } else {
                                    notify_save_failed();
                                }
                            }
                        }
                        Hit::RowDown(pos) => {
                            if pos + 1 < menu::TRANSFORM_COUNT {
                                if menu::move_transform(pos, 1).is_some() {
                                    notify_owner();
                                } else {
                                    notify_save_failed();
                                }
                            }
                        }
                        Hit::Thumb | Hit::Track => {}
                    }
                    let _ = InvalidateRect(Some(hwnd), None, false);
                } else if was_dragging || pressed_hit || hover_changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                // Keep `st.hover` intact so synchronous WM_CAPTURECHANGED from ReleaseCapture()
                // inside WM_LBUTTONUP never wipes the freshly computed hover highlight/cursor.
                let changed = STATE.with(|s| clear_capture_state(&mut s.borrow_mut()));
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let key = VIRTUAL_KEY(wp.0 as u16);
                let ctrl_down = (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0;
                let alt_down = (message == WM_SYSKEYDOWN
                    || (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0)
                    && !ctrl_down;
                if message == WM_SYSKEYDOWN && !matches!(key, VK_UP | VK_DOWN) {
                    return DefWindowProcW(hwnd, message, wp, lp);
                }
                match key {
                    VK_ESCAPE => {
                        let _ = DestroyWindow(hwnd);
                    }
                    VK_TAB => {
                        let backward = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                        let can_reset = !menu::is_default_transform_order();
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let row = st.last_row.min(menu::TRANSFORM_COUNT - 1);
                            let mut order = Vec::with_capacity(4);
                            order.push(FocusTarget::SelectAll);
                            if can_reset {
                                order.push(FocusTarget::ResetOrder);
                            }
                            order.push(FocusTarget::List(row));
                            order.push(FocusTarget::Done);
                            let cur_idx = st.focus.and_then(|f| match f {
                                FocusTarget::List(_) => {
                                    order.iter().position(|t| matches!(t, FocusTarget::List(_)))
                                }
                                other => order.iter().position(|&t| t == other),
                            });
                            let next_idx = match cur_idx {
                                Some(idx) if backward => {
                                    if idx == 0 {
                                        order.len() - 1
                                    } else {
                                        idx - 1
                                    }
                                }
                                Some(idx) => (idx + 1) % order.len(),
                                None if backward => order.len() - 1,
                                None => 0,
                            };
                            let next_focus = order[next_idx];
                            st.focus = Some(next_focus);
                            if let FocusTarget::List(r) = next_focus {
                                st.scroll = ensure_row_visible(st.scroll, r);
                            }
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_DOWN => {
                        let mut reordered = false;
                        let mut save_failed = false;
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let cur_row = match st.focus {
                                Some(FocusTarget::List(r)) => Some(r),
                                _ => None,
                            };
                            let cur = cur_row.unwrap_or(st.last_row);
                            if alt_down {
                                if cur + 1 < menu::TRANSFORM_COUNT {
                                    if let Some(next) = menu::move_transform(cur, 1) {
                                        st.focus = Some(FocusTarget::List(next));
                                        st.last_row = next;
                                        st.scroll = ensure_row_visible(st.scroll, next);
                                        reordered = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            } else {
                                let next = if cur_row.is_none() {
                                    cur.min(menu::TRANSFORM_COUNT - 1)
                                } else {
                                    (cur + 1).min(menu::TRANSFORM_COUNT - 1)
                                };
                                st.focus = Some(FocusTarget::List(next));
                                st.last_row = next;
                                st.scroll = ensure_row_visible(st.scroll, next);
                            }
                        });
                        if reordered {
                            notify_owner();
                        } else if save_failed {
                            notify_save_failed();
                        }
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_UP => {
                        let mut reordered = false;
                        let mut save_failed = false;
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let cur = match st.focus {
                                Some(FocusTarget::List(r)) => r,
                                _ => st.last_row,
                            };
                            if alt_down {
                                if cur > 0 && cur < menu::TRANSFORM_COUNT {
                                    if let Some(next) = menu::move_transform(cur, -1) {
                                        st.focus = Some(FocusTarget::List(next));
                                        st.last_row = next;
                                        st.scroll = ensure_row_visible(st.scroll, next);
                                        reordered = true;
                                    } else {
                                        save_failed = true;
                                    }
                                }
                            } else {
                                let next = cur.saturating_sub(1);
                                st.focus = Some(FocusTarget::List(next));
                                st.last_row = next;
                                st.scroll = ensure_row_visible(st.scroll, next);
                            }
                        });
                        if reordered {
                            notify_owner();
                        } else if save_failed {
                            notify_save_failed();
                        }
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_SPACE | VK_RETURN => {
                        let target = STATE.with(|s| s.borrow().focus);
                        match target {
                            Some(FocusTarget::SelectAll) => {
                                let saved = if menu::all_transforms_selected() {
                                    menu::clear_all_transforms()
                                } else {
                                    menu::select_all_transforms()
                                };
                                if saved {
                                    notify_owner();
                                    let _ = InvalidateRect(Some(hwnd), None, false);
                                } else {
                                    notify_save_failed();
                                }
                            }
                            Some(FocusTarget::ResetOrder) => {
                                if !menu::is_default_transform_order() {
                                    if menu::reset_transform_order() {
                                        STATE.with(|s| {
                                            s.borrow_mut().focus = Some(FocusTarget::SelectAll)
                                        });
                                        notify_owner();
                                        let _ = InvalidateRect(Some(hwnd), None, false);
                                    } else {
                                        notify_save_failed();
                                    }
                                }
                            }
                            Some(FocusTarget::Done) => {
                                let _ = DestroyWindow(hwnd);
                            }
                            Some(FocusTarget::List(pos)) => {
                                let order = menu::transform_order();
                                if let Some(&idx) = order.get(pos) {
                                    if menu::toggle_transform(usize::from(idx)) {
                                        notify_owner();
                                        let _ = InvalidateRect(Some(hwnd), None, false);
                                    } else {
                                        notify_save_failed();
                                    }
                                }
                            }
                            None if key == VK_RETURN => {
                                let _ = DestroyWindow(hwnd);
                            }
                            None => {}
                        }
                    }
                    VK_HOME => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.focus = Some(FocusTarget::List(0));
                            st.last_row = 0;
                            st.scroll = 0.0;
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_END => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let last = menu::TRANSFORM_COUNT - 1;
                            st.focus = Some(FocusTarget::List(last));
                            st.last_row = last;
                            st.scroll = max_scroll();
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_NEXT | VK_PRIOR => {
                        let dir = if key == VK_NEXT { 6_isize } else { -6_isize };
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let cur = match st.focus {
                                Some(FocusTarget::List(r)) => r as isize,
                                _ => st.last_row as isize,
                            };
                            let next =
                                (cur + dir).clamp(0, (menu::TRANSFORM_COUNT - 1) as isize) as usize;
                            st.focus = Some(FocusTarget::List(next));
                            st.last_row = next;
                            st.scroll = ensure_row_visible(st.scroll, next);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                let ex_style = WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
                if let Some((_, scale)) = handle_dialog_dpi_changed(
                    hwnd,
                    wp,
                    lp,
                    (LOGICAL_W as f32, LOGICAL_H as f32),
                    240,
                    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
                    ex_style,
                ) {
                    STATE.with(|s| s.borrow_mut().scale = scale);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                DIALOG.with(|slot| slot.set(HWND::default()));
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
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke: ID2D1StrokeStyle,
    body_fmt: IDWriteTextFormat,
    center_fmt: IDWriteTextFormat,
    muted_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
    wide_buf: RefCell<Vec<u16>>,
    recreate_streak: u8,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        // SAFETY: Creates thread-local Direct2D/DirectWrite resources for this dialog.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let stroke = create_round_stroke_style(&factory)?;
            let locale_w = i18n::bcp47_wide();
            let rtl = i18n::is_rtl();
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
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
                if rtl {
                    let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
                }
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
                Ok::<IDWriteTextFormat, windows::core::Error>(fmt)
            };
            let body_fmt = make(
                13.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;
            let center_fmt = make(
                11.6,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?;
            let muted_fmt = make(
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;
            let buffer = DibBuffer::new()?;
            Ok(Self {
                factory,
                target,
                brush,
                stroke,
                body_fmt,
                center_fmt,
                muted_fmt,
                buffer,
                wide_buf: RefCell::new(Vec::with_capacity(64)),
                recreate_streak: 0,
            })
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint(
        &mut self,
        dc: HDC,
        bounds: RECT,
        scale: f32,
        scroll: f32,
        hover: Option<Hit>,
        pressed: Option<Hit>,
        focus: Option<FocusTarget>,
        dragging: bool,
    ) -> bool {
        let width = bounds.right - bounds.left;
        let height = bounds.bottom - bounds.top;
        if !self.buffer.ensure_at_least(width, height) {
            return false;
        }
        let focused_row = match focus {
            Some(FocusTarget::List(r)) => Some(r),
            _ => None,
        };
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        let order = menu::transform_order();
        let selected_count = menu::selected_transform_count();
        let rtl = i18n::is_rtl();
        let hc = high_contrast_enabled();
        let p = DialogPalette::current(hc);
        // SAFETY: buffer.dc() holds a live 32-bit DIBSection of at least width x height pixels.
        unsafe {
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
            self.target.Clear(Some(&p.bg));

            // Semantic muted selection counter (no duplicate in-page heading)
            let count_str = format!(
                "{} \u{200E}({selected_count} / {})\u{200E}",
                i18n::t("translate-picker-selected-tab"),
                menu::TRANSFORM_COUNT
            );
            self.draw_text(&count_str, &self.muted_fmt, heading_rect(rtl), p.muted);

            // Calm borderless ghost actions for Select All / Reset Order
            let all_selected = menu::all_transforms_selected();
            let can_reset = !menu::is_default_transform_order();
            let select_key = if all_selected {
                "picker-deselect-all"
            } else {
                "picker-select-all"
            };
            i18n::with_wide(select_key, |wide| {
                self.draw_ghost_button_wide(
                    select_all_rect(rtl),
                    wide,
                    hover == Some(Hit::SelectAll),
                    pressed == Some(Hit::SelectAll),
                    focus == Some(FocusTarget::SelectAll),
                    true,
                    &p,
                );
            });
            i18n::with_wide("picker-reset-order", |wide| {
                self.draw_ghost_button_wide(
                    reset_order_rect(rtl),
                    wide,
                    hover == Some(Hit::ResetOrder),
                    pressed == Some(Hit::ResetOrder),
                    focus == Some(FocusTarget::ResetOrder),
                    can_reset,
                    &p,
                );
            });
            if !p.hc {
                let div_x = if rtl {
                    (LOGICAL_W as f32) - (LIST_RIGHT - 119.0)
                } else {
                    LIST_RIGHT - 119.0
                };
                self.brush.SetColor(&p.card_border);
                self.target.DrawLine(
                    Vector2 { X: div_x, Y: 19.0 },
                    Vector2 { X: div_x, Y: 31.0 },
                    &self.brush,
                    1.0,
                    None,
                );
            }

            // List card surface.
            let list_rc = rect(LIST_LEFT, LIST_TOP, LIST_RIGHT, LIST_BOTTOM);
            self.fill_round(list_rc, 10.0, p.card_bg, p.card_border);

            // Clip rows strictly inside the card's 6px inner vertical padding.
            let clip_rc = rect(
                LIST_LEFT + 2.0,
                LIST_TOP + 6.0,
                LIST_RIGHT - 2.0,
                LIST_BOTTOM - 6.0,
            );
            self.target
                .PushAxisAlignedClip(&clip_rc, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);

            for (pos, &idx_u8) in order.iter().enumerate() {
                let idx = usize::from(idx_u8);
                let (row_rc, up_rc, down_rc) = row_rects(pos, scroll, rtl);
                if row_rc.bottom < LIST_TOP || row_rc.top > LIST_BOTTOM {
                    continue;
                }
                let is_selected = menu::transform_selected(idx);
                let row_hovered = matches!(
                    hover,
                    Some(Hit::RowToggle(p) | Hit::RowUp(p) | Hit::RowDown(p)) if p == pos
                );
                let row_focused = focused_row == Some(pos);
                if row_hovered || row_focused {
                    let row_fill = if p.hc {
                        if row_hovered { p.accent } else { p.bg }
                    } else {
                        rgba(22, 22, 28, 1.0)
                    };
                    let row_border = if row_focused {
                        if p.hc && row_hovered {
                            p.text
                        } else {
                            p.accent
                        }
                    } else {
                        rgba(0, 0, 0, 0.0)
                    };
                    self.fill_round(row_rc, 7.0, row_fill, row_border);
                    if p.hc && row_focused && row_hovered {
                        self.brush.SetColor(&p.accent_text);
                        self.target.DrawRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: rect(
                                    row_rc.left + 1.5,
                                    row_rc.top + 1.5,
                                    row_rc.right - 1.5,
                                    row_rc.bottom - 1.5,
                                ),
                                radiusX: 5.5,
                                radiusY: 5.5,
                            },
                            &self.brush,
                            1.5,
                            None,
                        );
                    }
                }
                // Checkbox (leading edge: left in LTR, right in RTL)
                let cb_size = 16.0;
                let cb_left = if rtl {
                    row_rc.right - 8.0 - cb_size
                } else {
                    row_rc.left + 8.0
                };
                let cb_top = row_rc.top + (ROW_H - cb_size) * 0.5;
                let cb_rc = rect(cb_left, cb_top, cb_left + cb_size, cb_top + cb_size);
                let (cb_fill, cb_border, check_ink) = if p.hc && row_hovered {
                    (p.bg, p.accent_text, p.text)
                } else if is_selected {
                    (
                        p.accent,
                        if p.hc { p.text } else { p.accent },
                        p.accent_text,
                    )
                } else if p.hc {
                    (p.bg, p.text, p.accent_text)
                } else {
                    (
                        rgba(20, 20, 25, 1.0),
                        rgba(116, 116, 128, 1.0),
                        p.accent_text,
                    )
                };
                self.fill_round(cb_rc, 4.0, cb_fill, cb_border);
                if is_selected {
                    self.brush.SetColor(&check_ink);
                    let p0 = Vector2 {
                        X: cb_left + 3.8,
                        Y: cb_top + 8.3,
                    };
                    let p1 = Vector2 {
                        X: cb_left + 6.8,
                        Y: cb_top + 11.4,
                    };
                    let p2 = Vector2 {
                        X: cb_left + 12.2,
                        Y: cb_top + 4.8,
                    };
                    self.target
                        .DrawLine(p0, p1, &self.brush, 1.7, Some(&self.stroke));
                    self.target
                        .DrawLine(p1, p2, &self.brush, 1.7, Some(&self.stroke));
                }
                let text_bounds = if rtl {
                    rect(
                        up_rc.right + 8.0,
                        row_rc.top,
                        cb_rc.left - 10.0,
                        row_rc.bottom,
                    )
                } else {
                    rect(
                        cb_rc.right + 10.0,
                        row_rc.top,
                        up_rc.left - 8.0,
                        row_rc.bottom,
                    )
                };
                let text_color = if p.hc && row_hovered {
                    p.accent_text
                } else if is_selected {
                    p.text
                } else {
                    p.muted
                };
                match text::transform_label_key(idx) {
                    Some((Some(key), _)) => {
                        i18n::with_wide(key, |wide| {
                            self.draw_wide(wide, &self.body_fmt, text_bounds, text_color);
                        });
                    }
                    Some((None, literal)) => {
                        self.draw_text(literal, &self.body_fmt, text_bounds, text_color);
                    }
                    None => {}
                }
                // Reorder up / down minimal buttons
                self.draw_arrow_button(
                    up_rc,
                    true,
                    pos > 0,
                    hover == Some(Hit::RowUp(pos)),
                    row_hovered,
                    &p,
                );
                self.draw_arrow_button(
                    down_rc,
                    false,
                    pos + 1 < menu::TRANSFORM_COUNT,
                    hover == Some(Hit::RowDown(pos)),
                    row_hovered,
                    &p,
                );
            }
            self.target.PopAxisAlignedClip();

            // Custom minimal AMOLED vertical scrollbar (shared across all dialogs).
            let (_, _, thumb_top, thumb_h) = thumb_metrics(scroll);
            let sb_x = if rtl {
                LIST_LEFT + 5.0
            } else {
                LIST_RIGHT - 9.0
            };
            draw_dialog_scrollbar(
                &self.target,
                &self.brush,
                sb_x,
                thumb_top,
                thumb_h,
                dragging || hover == Some(Hit::Thumb),
                &p,
            );

            // Footer hint + Done button (mirrored in RTL).
            let hint_key = if selected_count == 0 {
                "picker-hint-empty"
            } else {
                "picker-hint-default"
            };
            i18n::with_wide(hint_key, |wide| {
                self.draw_wide(wide, &self.muted_fmt, hint_rect(rtl), p.muted);
            });
            i18n::with_wide("picker-done", |wide| {
                self.draw_pill_button_wide(
                    done_rect(rtl),
                    wide,
                    hover == Some(Hit::Done),
                    pressed == Some(Hit::Done),
                    focus == Some(FocusTarget::Done),
                    true,
                    &p,
                );
            });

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
    unsafe fn draw_pill_button_wide(
        &self,
        r: D2D_RECT_F,
        wide: &[u16],
        hovered: bool,
        pressed: bool,
        focused: bool,
        enabled: bool,
        p: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if p.hc {
                if !enabled {
                    (p.bg, p.disabled, p.disabled)
                } else if hovered || pressed || focused {
                    (p.accent, p.text, p.accent_text)
                } else {
                    (p.bg, p.text, p.text)
                }
            } else {
                let fill = if !enabled {
                    p.ctrl_disabled
                } else if pressed {
                    p.ctrl_pressed
                } else if hovered {
                    p.ctrl_hover
                } else {
                    p.ctrl_bg
                };
                let border = if !enabled {
                    p.border_muted
                } else if focused {
                    p.accent
                } else if hovered || pressed {
                    rgba(72, 72, 86, 1.0)
                } else {
                    p.border
                };
                let ink = if enabled { p.btn_text } else { p.disabled };
                (fill, border, ink)
            };
            self.fill_round(r, DIALOG_PRIMARY_BTN_RADIUS, fill, border);
            if focused && enabled {
                self.brush.SetColor(&if p.hc { p.text } else { p.accent });
                self.target.DrawRoundedRectangle(
                    &D2D1_ROUNDED_RECT {
                        rect: rect(r.left + 1.0, r.top + 1.0, r.right - 1.0, r.bottom - 1.0),
                        radiusX: (DIALOG_PRIMARY_BTN_RADIUS - 1.0).max(1.0),
                        radiusY: (DIALOG_PRIMARY_BTN_RADIUS - 1.0).max(1.0),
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
    unsafe fn draw_ghost_button_wide(
        &self,
        r: D2D_RECT_F,
        wide: &[u16],
        hovered: bool,
        pressed: bool,
        focused: bool,
        enabled: bool,
        p: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if p.hc {
                if !enabled {
                    (p.bg, p.disabled, p.disabled)
                } else if hovered || pressed || focused {
                    (p.accent, p.text, p.accent_text)
                } else {
                    (p.bg, p.text, p.text)
                }
            } else {
                let fill = if !enabled {
                    rgba(0, 0, 0, 0.0)
                } else if pressed {
                    rgba(18, 18, 24, 1.0)
                } else if hovered {
                    rgba(26, 26, 34, 1.0)
                } else {
                    rgba(0, 0, 0, 0.0)
                };
                let border = if focused && enabled {
                    p.accent
                } else {
                    rgba(0, 0, 0, 0.0)
                };
                let ink = if !enabled {
                    p.disabled
                } else if hovered || pressed {
                    p.text
                } else {
                    p.muted
                };
                (fill, border, ink)
            };
            self.fill_round(r, 6.0, fill, border);
            self.draw_wide(wide, &self.center_fmt, r, ink);
        }
    }

    unsafe fn draw_arrow_button(
        &self,
        r: D2D_RECT_F,
        up: bool,
        enabled: bool,
        hovered: bool,
        row_hovered: bool,
        p: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if p.hc {
                if !enabled {
                    (
                        p.bg,
                        if row_hovered {
                            p.accent_text
                        } else {
                            p.disabled
                        },
                        p.disabled,
                    )
                } else if hovered {
                    (p.bg, p.text, p.text)
                } else {
                    (
                        p.bg,
                        if row_hovered { p.accent_text } else { p.text },
                        p.text,
                    )
                }
            } else {
                let fill = if enabled && hovered {
                    rgba(34, 34, 44, 1.0)
                } else {
                    rgba(0, 0, 0, 0.0)
                };
                let border = rgba(0, 0, 0, 0.0);
                let ink = if !enabled {
                    rgba(52, 52, 62, 1.0)
                } else if hovered {
                    rgba(242, 242, 248, 1.0)
                } else {
                    p.muted
                };
                (fill, border, ink)
            };
            if fill.a > 0.0 || border.a > 0.0 {
                self.fill_round(r, 5.0, fill, border);
            }
            let cx = (r.left + r.right) * 0.5;
            let cy = (r.top + r.bottom) * 0.5;
            let dy = if up { -2.2 } else { 2.2 };
            self.brush.SetColor(&ink);
            self.target.DrawLine(
                Vector2 {
                    X: cx - 3.8,
                    Y: cy - dy,
                },
                Vector2 { X: cx, Y: cy + dy },
                &self.brush,
                1.45,
                Some(&self.stroke),
            );
            self.target.DrawLine(
                Vector2 { X: cx, Y: cy + dy },
                Vector2 {
                    X: cx + 3.8,
                    Y: cy - dy,
                },
                &self.brush,
                1.45,
                Some(&self.stroke),
            );
        }
    }

    unsafe fn draw_wide(
        &self,
        wide: &[u16],
        format: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                wide,
                format,
                &bounds,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    unsafe fn draw_text(
        &self,
        text: &str,
        format: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        let mut wide = self.wide_buf.borrow_mut();
        wide.clear();
        wide.extend(text.encode_utf16());
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            self.draw_wide(&wide, format, bounds, color);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_reorder_arrows_and_scrollbar_are_not_clickable_pointer_targets() {
        assert!(!hit_is_enabled(Hit::RowUp(0)));
        assert!(hit_is_enabled(Hit::RowUp(1)));
        assert!(hit_is_enabled(Hit::RowDown(0)));
        assert!(!hit_is_enabled(Hit::RowDown(menu::TRANSFORM_COUNT - 1)));
        assert!(hit_is_enabled(Hit::SelectAll));
        assert!(hit_is_enabled(Hit::Done));
        assert!(hit_is_enabled(Hit::RowToggle(0)));
        assert!(!hit_is_enabled(Hit::Thumb));
        assert!(!hit_is_enabled(Hit::Track));
    }

    #[test]
    fn capture_release_clears_pressed_and_dragging_without_wiping_hover() {
        let mut st = State {
            hover: Some(Hit::RowToggle(2)),
            pressed: Some(Hit::RowToggle(2)),
            dragging: true,
            ..Default::default()
        };
        assert!(clear_capture_state(&mut st));
        assert!(!st.dragging);
        assert!(st.pressed.is_none());
        assert!(st.hover == Some(Hit::RowToggle(2)));
    }

    #[test]
    fn transform_picker_rtl_geometry_mirrors_pills_rows_and_scrollbar_cleanly() {
        assert!(reset_order_rect(true).right < select_all_rect(true).left);
        assert!(select_all_rect(true).right < heading_rect(true).left);
        assert!(done_rect(true).right < hint_rect(true).left);
        let (row_rtl, up_rtl, down_rtl) = row_rects(0, 0.0, true);
        assert!(row_rtl.left > LIST_LEFT + SCROLLBAR_W);
        assert!(down_rtl.right < up_rtl.left);
        assert!(up_rtl.right < row_rtl.right - 30.0);
        assert!(
            hit_test_dir(up_rtl.left + 6.0, up_rtl.top + 6.0, 0.0, true) == Some(Hit::RowUp(0))
        );
        assert!(
            hit_test_dir(
                done_rect(true).left + 8.0,
                done_rect(true).top + 8.0,
                0.0,
                true
            ) == Some(Hit::Done)
        );
        assert!(hit_test_dir(LIST_LEFT + 5.0, LIST_TOP + 20.0, 0.0, true) == Some(Hit::Thumb));
        let inner_h = LIST_BOTTOM - LIST_TOP - 12.0;
        assert!(
            (inner_h % ROW_H).abs() < 0.01,
            "list inner height {inner_h} must be an exact multiple of ROW_H {ROW_H}"
        );
    }
}
