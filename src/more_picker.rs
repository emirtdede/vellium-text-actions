//! AMOLED black multi-select and reorderable More menu manager dialog with live accent color,
//! keyboard navigation, RTL, DPI, and High Contrast support.
use super::{
    i18n, menu,
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_RADIUS, DIALOG_PRIMARY_BTN_W,
        DialogPalette, DibBuffer, apply_amoled_chrome, blit_dialog_buffer, client_mouse_xy,
        compute_clamped_dialog_scale, create_bgra_dc_target, create_round_stroke_style,
        dialog_ex_style, format_dialog_title, handle_dialog_dpi_changed, high_contrast_enabled,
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
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::*,
            Input::KeyboardAndMouse::{
                GetKeyState, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
                VK_CONTROL, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_MENU, VK_RETURN, VK_SHIFT,
                VK_SPACE, VK_TAB, VK_UP,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    SelectAll,
    ResetOrder,
    Done,
    RowToggle(usize),
    RowUp(usize),
    RowDown(usize),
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
    hover: Option<Hit>,
    hovered_badge: Option<usize>,
    pressed: Option<Hit>,
    focus: Option<FocusTarget>,
    last_row: usize,
    tracking_mouse: bool,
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
        let class = w!("VelliumTextActionsMore");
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
        let title = menu::wide(&format_dialog_title(&i18n::t("more-picker-title")));
        STATE.with(|s| {
            let mut st = s.borrow_mut();
            st.owner = owner;
            st.scale = scale;
            st.hover = None;
            st.hovered_badge = None;
            st.pressed = None;
            st.focus = None;
            st.last_row = 0;
            st.tracking_mouse = false;
            st.on_change_msg = notify_msg;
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
        // SAFETY: Closes only our owned More picker dialog HWND on the UI thread.
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

pub(super) fn invalidate() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Requests repaint of our own More picker HWND on the UI thread.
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

fn heading_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(LIST_LEFT + 276.0, 12.0, LIST_RIGHT - 2.0, 38.0)
    } else {
        rect(LIST_LEFT + 2.0, 12.0, LIST_RIGHT - 276.0, 38.0)
    }
}

fn select_all_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(LIST_LEFT + 152.0, 12.0, LIST_LEFT + 268.0, 38.0)
    } else {
        rect(LIST_RIGHT - 268.0, 12.0, LIST_RIGHT - 152.0, 38.0)
    }
}

fn reset_order_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(LIST_LEFT, 12.0, LIST_LEFT + 146.0, 38.0)
    } else {
        rect(LIST_RIGHT - 146.0, 12.0, LIST_RIGHT, 38.0)
    }
}

fn done_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(
            LIST_LEFT,
            478.0,
            LIST_LEFT + DIALOG_PRIMARY_BTN_W,
            478.0 + DIALOG_PRIMARY_BTN_H,
        )
    } else {
        rect(
            LIST_RIGHT - DIALOG_PRIMARY_BTN_W,
            478.0,
            LIST_RIGHT,
            478.0 + DIALOG_PRIMARY_BTN_H,
        )
    }
}

fn hint_rect(rtl: bool) -> D2D_RECT_F {
    if rtl {
        rect(
            LIST_LEFT + DIALOG_PRIMARY_BTN_W + 10.0,
            478.0,
            LIST_RIGHT - 2.0,
            478.0 + DIALOG_PRIMARY_BTN_H,
        )
    } else {
        rect(
            LIST_LEFT + 2.0,
            478.0,
            LIST_RIGHT - DIALOG_PRIMARY_BTN_W - 10.0,
            478.0 + DIALOG_PRIMARY_BTN_H,
        )
    }
}

fn row_rects(pos: usize, rtl: bool) -> (D2D_RECT_F, D2D_RECT_F, D2D_RECT_F) {
    let top = LIST_TOP + 6.0 + pos as f32 * ROW_H;
    let bottom = top + ROW_H;
    let row = rect(LIST_LEFT + 6.0, top, LIST_RIGHT - 6.0, bottom);
    let btn_y0 = top + 5.0;
    let btn_y1 = bottom - 5.0;
    if rtl {
        let down = rect(row.left + 6.0, btn_y0, row.left + 30.0, btn_y1);
        let up = rect(row.left + 34.0, btn_y0, row.left + 58.0, btn_y1);
        (row, up, down)
    } else {
        let down = rect(row.right - 30.0, btn_y0, row.right - 6.0, btn_y1);
        let up = rect(row.right - 58.0, btn_y0, row.right - 34.0, btn_y1);
        (row, up, down)
    }
}

fn smart_badge_rect(pos: usize, rtl: bool) -> D2D_RECT_F {
    let (row_rc, up_rc, _) = row_rects(pos, rtl);
    let badge_w = 66.0;
    if rtl {
        rect(
            up_rc.right + 8.0,
            row_rc.top + 7.0,
            up_rc.right + 8.0 + badge_w,
            row_rc.bottom - 7.0,
        )
    } else {
        rect(
            up_rc.left - 8.0 - badge_w,
            row_rc.top + 7.0,
            up_rc.left - 8.0,
            row_rc.bottom - 7.0,
        )
    }
}

fn smart_badge_at(x: f32, y: f32, rtl: bool) -> Option<usize> {
    if !(LIST_LEFT..=LIST_RIGHT).contains(&x) || !(LIST_TOP..=LIST_BOTTOM).contains(&y) {
        return None;
    }
    let order = menu::more_order();
    for (pos, &idx_u8) in order.iter().enumerate() {
        let Some(item) = menu::MORE_ITEMS.get(usize::from(idx_u8)).copied() else {
            continue;
        };
        if item.is_smart_conditional() && contains(smart_badge_rect(pos, rtl), x, y) {
            return Some(pos);
        }
    }
    None
}

fn smart_tooltip_key(item: menu::MoreItem) -> Option<&'static str> {
    match item {
        menu::MoreItem::QuickCalc => Some("more-picker-smart-tip-calc"),
        menu::MoreItem::OpenLink => Some("more-picker-smart-tip-link"),
        menu::MoreItem::SendEmail => Some("more-picker-smart-tip-email"),
        _ => None,
    }
}

fn tooltip_rect(anchor: D2D_RECT_F, rtl: bool) -> D2D_RECT_F {
    let tip_w = 320.0;
    let tip_h = 58.0;
    let raw_left = if rtl {
        anchor.left
    } else {
        anchor.right - tip_w
    };
    let left = raw_left.clamp(
        LIST_LEFT + 6.0,
        (LIST_RIGHT - 6.0 - tip_w).max(LIST_LEFT + 6.0),
    );
    let top = if anchor.top - 6.0 - tip_h >= LIST_TOP + 2.0 {
        anchor.top - 6.0 - tip_h
    } else {
        anchor.bottom + 6.0
    };
    rect(left, top, left + tip_w, top + tip_h)
}

fn hit_test(x: f32, y: f32, rtl: bool) -> Option<Hit> {
    if contains(select_all_rect(rtl), x, y) {
        return Some(Hit::SelectAll);
    }
    if contains(reset_order_rect(rtl), x, y) {
        return Some(Hit::ResetOrder);
    }
    if contains(done_rect(rtl), x, y) {
        return Some(Hit::Done);
    }
    if (LIST_LEFT..=LIST_RIGHT).contains(&x) && (LIST_TOP..=LIST_BOTTOM).contains(&y) {
        for pos in 0..menu::MORE_COUNT {
            let (row, up, down) = row_rects(pos, rtl);
            if contains(up, x, y) {
                return Some(Hit::RowUp(pos));
            }
            if contains(down, x, y) {
                return Some(Hit::RowDown(pos));
            }
            if contains(row, x, y) {
                return Some(Hit::RowToggle(pos));
            }
        }
    }
    None
}

fn notify_owner() {
    let (owner, msg) = STATE.with(|s| {
        let st = s.borrow();
        (st.owner, st.on_change_msg)
    });
    if !owner.is_invalid() && msg != 0 {
        // SAFETY: Posts More-menu-changed notification strictly to our own Settings owner HWND.
        let _ = unsafe { PostMessageW(Some(owner), msg, WPARAM(0), LPARAM(0)) };
    }
}

fn cycle_focus(current: Option<FocusTarget>, reverse: bool, last_row: usize) -> FocusTarget {
    let can_reset = !menu::is_default_more_order();
    let row = last_row.min(menu::MORE_COUNT - 1);
    let mut order = Vec::with_capacity(4);
    order.push(FocusTarget::SelectAll);
    if can_reset {
        order.push(FocusTarget::ResetOrder);
    }
    order.push(FocusTarget::List(row));
    order.push(FocusTarget::Done);
    let Some(cur) = current else {
        return if reverse {
            *order.last().unwrap_or(&FocusTarget::Done)
        } else {
            order[0]
        };
    };
    let pos = order
        .iter()
        .position(|&t| matches!((t, cur), (FocusTarget::List(_), FocusTarget::List(_))) || t == cur)
        .unwrap_or(0);
    if reverse {
        order[(pos + order.len() - 1) % order.len()]
    } else {
        order[(pos + 1) % order.len()]
    }
}

fn notify_save_failed_owner() {
    let owner = STATE.with(|s| s.borrow().owner);
    if !owner.is_invalid() {
        menu::notify_save_failed(owner);
    }
}

fn hit_is_enabled(hit: Hit) -> bool {
    match hit {
        Hit::SelectAll | Hit::Done | Hit::RowToggle(_) => true,
        Hit::ResetOrder => !menu::is_default_more_order(),
        Hit::RowUp(pos) => pos > 0 && pos < menu::MORE_COUNT,
        Hit::RowDown(pos) => pos + 1 < menu::MORE_COUNT,
    }
}

fn perform_hit(hwnd: HWND, hit: Hit) {
    let mut save_failed = false;
    let changed = match hit {
        Hit::SelectAll => {
            let ok = if menu::all_more_selected() {
                menu::clear_all_more()
            } else {
                menu::select_all_more()
            };
            if !ok {
                save_failed = true;
            }
            ok
        }
        Hit::ResetOrder => {
            if !menu::is_default_more_order() {
                let ok = menu::reset_more_order();
                if ok {
                    STATE.with(|s| {
                        let mut st = s.borrow_mut();
                        if st.focus == Some(FocusTarget::ResetOrder) {
                            st.focus = Some(FocusTarget::SelectAll);
                        }
                    });
                } else {
                    save_failed = true;
                }
                ok
            } else {
                false
            }
        }
        Hit::Done => {
            // SAFETY: Destroys only our owned More picker dialog HWND.
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            return;
        }
        Hit::RowToggle(pos) => {
            let order = menu::more_order();
            if let Some(&idx) = order.get(pos) {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.last_row = pos;
                    st.focus = Some(FocusTarget::List(pos));
                });
                let ok = menu::toggle_more_item(usize::from(idx));
                if !ok {
                    save_failed = true;
                }
                ok
            } else {
                false
            }
        }
        Hit::RowUp(pos) => {
            if let Some(target) = menu::move_more_item(pos, -1) {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.last_row = target;
                    st.focus = Some(FocusTarget::List(target));
                });
                true
            } else {
                if pos > 0 && pos < menu::MORE_COUNT {
                    save_failed = true;
                }
                false
            }
        }
        Hit::RowDown(pos) => {
            if let Some(target) = menu::move_more_item(pos, 1) {
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.last_row = target;
                    st.focus = Some(FocusTarget::List(target));
                });
                true
            } else {
                if pos + 1 < menu::MORE_COUNT {
                    save_failed = true;
                }
                false
            }
        }
    };
    if save_failed {
        notify_save_failed_owner();
    }
    if changed {
        notify_owner();
    }
    // SAFETY: Requests repaint of our own More picker HWND.
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

extern "system" fn dialog_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // SAFETY: Standard Win32 dialog procedure scoped strictly to our More picker HWND.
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
                    let cursor_id = STATE.with(|s| match s.borrow().hover {
                        Some(h) if hit_is_enabled(h) => IDC_HAND,
                        _ => IDC_ARROW,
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
                let scale = STATE.with(|s| s.borrow().scale.max(0.5));
                let lx = px / scale;
                let ly = py / scale;
                let rtl = i18n::is_rtl();
                let hit = hit_test(lx, ly, rtl);
                let badge = smart_badge_at(lx, ly, rtl);
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let diff = st.hover != hit || st.hovered_badge != badge;
                    st.hover = hit;
                    st.hovered_badge = badge;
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
                    let had_hover = st.hover.take().is_some();
                    let had_badge = st.hovered_badge.take().is_some();
                    had_hover || had_badge
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (px, py) = client_mouse_xy(hwnd, lparam);
                let scale = STATE.with(|s| s.borrow().scale.max(0.5));
                let hit =
                    hit_test(px / scale, py / scale, i18n::is_rtl()).filter(|&h| hit_is_enabled(h));
                STATE.with(|s| s.borrow_mut().pressed = hit);
                if hit.is_some() {
                    SetCapture(hwnd);
                }
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lparam);
                let (scale, pressed) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    (st.scale.max(0.5), st.pressed.take())
                });
                release_capture_if_owned(hwnd);
                let hit =
                    hit_test(px / scale, py / scale, i18n::is_rtl()).filter(|&h| hit_is_enabled(h));
                if let Some(h) = pressed
                    && Some(h) == hit
                {
                    perform_hit(hwnd, h);
                    if h != Hit::Done {
                        let next_hover = hit_test(px / scale, py / scale, i18n::is_rtl())
                            .filter(|&nh| hit_is_enabled(nh));
                        STATE.with(|s| s.borrow_mut().hover = next_hover);
                    }
                } else {
                    STATE.with(|s| s.borrow_mut().hover = hit);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                STATE.with(|s| s.borrow_mut().pressed = None);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_SYSKEYDOWN | WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wparam.0 as u16);
                if msg == WM_SYSKEYDOWN && !matches!(vk, VK_UP | VK_DOWN) {
                    return DefWindowProcW(hwnd, msg, wparam, lparam);
                }
                let ctrl = (GetKeyState(i32::from(VK_CONTROL.0)) as u16 & 0x8000) != 0;
                let shift = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                let alt = (msg == WM_SYSKEYDOWN
                    || (GetKeyState(i32::from(VK_MENU.0)) as u16 & 0x8000) != 0)
                    && !ctrl;
                match vk {
                    VK_ESCAPE => {
                        let _ = DestroyWindow(hwnd);
                        return LRESULT(0);
                    }
                    VK_TAB => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let next = cycle_focus(st.focus, shift, st.last_row);
                            st.focus = Some(next);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                    VK_UP | VK_DOWN if alt => {
                        let pos = STATE.with(|s| {
                            let st = s.borrow();
                            match st.focus {
                                Some(FocusTarget::List(p)) => Some(p),
                                _ => Some(st.last_row),
                            }
                        });
                        if let Some(p) = pos {
                            perform_hit(
                                hwnd,
                                if vk == VK_UP {
                                    Hit::RowUp(p)
                                } else {
                                    Hit::RowDown(p)
                                },
                            );
                        }
                        return LRESULT(0);
                    }
                    VK_UP | VK_DOWN | VK_HOME | VK_END => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let cur = match st.focus {
                                Some(FocusTarget::List(p)) => p,
                                _ => st.last_row,
                            };
                            let next = match vk {
                                VK_UP => cur.saturating_sub(1),
                                VK_DOWN => (cur + 1).min(menu::MORE_COUNT - 1),
                                VK_HOME => 0,
                                VK_END => menu::MORE_COUNT - 1,
                                _ => cur,
                            };
                            st.last_row = next;
                            st.focus = Some(FocusTarget::List(next));
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                        return LRESULT(0);
                    }
                    VK_SPACE | VK_RETURN => {
                        let target = STATE.with(|s| s.borrow().focus);
                        match target {
                            Some(FocusTarget::SelectAll) => perform_hit(hwnd, Hit::SelectAll),
                            Some(FocusTarget::ResetOrder) => perform_hit(hwnd, Hit::ResetOrder),
                            Some(FocusTarget::List(p)) => perform_hit(hwnd, Hit::RowToggle(p)),
                            Some(FocusTarget::Done) => perform_hit(hwnd, Hit::Done),
                            None if vk == VK_RETURN => perform_hit(hwnd, Hit::Done),
                            None => {}
                        }
                        return LRESULT(0);
                    }
                    _ => {}
                }
                DefWindowProcW(hwnd, msg, wparam, lparam)
            }
            WM_CLOSE => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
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
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke: ID2D1StrokeStyle,
    body_fmt: IDWriteTextFormat,
    muted_fmt: IDWriteTextFormat,
    badge_fmt: IDWriteTextFormat,
    center_fmt: IDWriteTextFormat,
    tip_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
    recreate_streak: u8,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        // SAFETY: Direct2D/DirectWrite resources stay strictly on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let stroke = create_round_stroke_style(&factory)?;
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
            let body_fmt = make(
                13.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;
            let muted_fmt = make(
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?;
            let badge_fmt = make(
                10.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?;
            let center_fmt = make(
                12.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?;
            let tip_fmt = write.CreateTextFormat(
                w!("Segoe UI Variable"),
                None,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                11.5,
                PCWSTR(locale.as_ptr()),
            )?;
            let _ = tip_fmt.SetReadingDirection(dir);
            let _ = tip_fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
            let _ = tip_fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = tip_fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP);

            Ok(Self {
                factory,
                target,
                brush,
                stroke,
                body_fmt,
                muted_fmt,
                badge_fmt,
                center_fmt,
                tip_fmt,
                buffer: DibBuffer::new()?,
                recreate_streak: 0,
            })
        }
    }

    fn render(&mut self, dc: HDC, client: RECT) -> bool {
        let width = (client.right - client.left).max(1);
        let height = (client.bottom - client.top).max(1);
        if !self.buffer.ensure_exact(width, height) {
            return false;
        }
        let (scale, hover, hovered_badge, pressed, focus) = STATE.with(|s| {
            let st = s.borrow();
            (
                st.scale.max(0.5),
                st.hover,
                st.hovered_badge,
                st.pressed,
                st.focus,
            )
        });
        let focused_row = match focus {
            Some(FocusTarget::List(p)) => Some(p),
            _ => None,
        };
        let order = menu::more_order();
        let selected_count = menu::selected_more_count();
        let rtl = i18n::is_rtl();
        let hc = high_contrast_enabled();
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        let pal = DialogPalette::current(hc);
        let badge_accent = menu::effective_amoled_accent_rgb();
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
            self.target.Clear(Some(&pal.bg));

            // Semantic muted selection counter + borderless ghost Select All / Reset Order
            let count_w: Vec<u16> = format!(
                "{} \u{200E}({selected_count} / {})\u{200E}",
                i18n::t("translate-picker-selected-tab"),
                menu::MORE_COUNT
            )
            .encode_utf16()
            .collect();
            self.draw_wide(&count_w, &self.muted_fmt, heading_rect(rtl), pal.muted);
            let all_selected = menu::all_more_selected();
            let can_reset = !menu::is_default_more_order();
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
                    pressed == Some(Hit::SelectAll) && hover == Some(Hit::SelectAll),
                    focus == Some(FocusTarget::SelectAll),
                    true,
                    &pal,
                );
            });
            i18n::with_wide("picker-reset-order", |wide| {
                self.draw_ghost_button_wide(
                    reset_order_rect(rtl),
                    wide,
                    hover == Some(Hit::ResetOrder),
                    pressed == Some(Hit::ResetOrder) && hover == Some(Hit::ResetOrder),
                    focus == Some(FocusTarget::ResetOrder),
                    can_reset,
                    &pal,
                );
            });
            if !hc {
                let div_x = if rtl {
                    LIST_LEFT + 149.0
                } else {
                    LIST_RIGHT - 149.0
                };
                self.brush.SetColor(&pal.card_border);
                self.target.DrawLine(
                    Vector2 { X: div_x, Y: 19.0 },
                    Vector2 { X: div_x, Y: 31.0 },
                    &self.brush,
                    1.0,
                    None,
                );
            }

            // List card surface
            let list_rc = rect(LIST_LEFT, LIST_TOP, LIST_RIGHT, LIST_BOTTOM);
            self.fill_round(list_rc, 10.0, pal.card_bg, pal.card_border);

            for (pos, &idx_u8) in order.iter().enumerate() {
                let idx = usize::from(idx_u8);
                let Some(item) = menu::MORE_ITEMS.get(idx).copied() else {
                    continue;
                };
                let (row_rc, up_rc, down_rc) = row_rects(pos, rtl);
                let is_selected = menu::more_selected(idx);
                let row_hovered = matches!(
                    hover,
                    Some(Hit::RowToggle(p) | Hit::RowUp(p) | Hit::RowDown(p)) if p == pos
                );
                let row_focused = focused_row == Some(pos);
                if row_hovered || row_focused {
                    let row_fill = if hc {
                        if row_hovered { pal.accent } else { pal.bg }
                    } else {
                        rgba(22, 22, 28, 1.0)
                    };
                    let row_border = if row_focused {
                        pal.focus_ring(row_hovered)
                    } else {
                        rgba(0, 0, 0, 0.0)
                    };
                    self.fill_round(row_rc, 7.0, row_fill, row_border);
                }

                // Checkbox
                let cb_size = 16.0;
                let cb_left = if rtl {
                    row_rc.right - 8.0 - cb_size
                } else {
                    row_rc.left + 8.0
                };
                let cb_top = row_rc.top + (ROW_H - cb_size) * 0.5;
                let cb_rc = rect(cb_left, cb_top, cb_left + cb_size, cb_top + cb_size);
                let (cb_fill, cb_border, check_ink) = if hc && row_hovered {
                    (pal.bg, pal.accent_text, pal.text)
                } else if is_selected {
                    (
                        pal.accent,
                        if hc { pal.text } else { pal.accent },
                        pal.accent_text,
                    )
                } else if hc {
                    (pal.bg, pal.text, pal.accent_text)
                } else {
                    (
                        rgba(20, 20, 25, 1.0),
                        rgba(116, 116, 128, 1.0),
                        pal.accent_text,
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

                // Optional subtle "Smart" pill for conditional actions (QuickCalc / OpenLink / SendEmail)
                let smart = item.is_smart_conditional();
                let badge_w = if smart { 66.0 } else { 0.0 };
                let badge_gap = if smart { 8.0 } else { 0.0 };
                if smart {
                    let badge_rc = smart_badge_rect(pos, rtl);
                    let badge_hot = hovered_badge == Some(pos);
                    let (b_fill, b_border, b_ink) = if hc {
                        (
                            pal.bg,
                            if row_hovered {
                                pal.accent_text
                            } else {
                                pal.text
                            },
                            pal.text,
                        )
                    } else if badge_hot {
                        (
                            rgba(badge_accent.0, badge_accent.1, badge_accent.2, 0.24),
                            rgba(badge_accent.0, badge_accent.1, badge_accent.2, 0.55),
                            rgba(badge_accent.0, badge_accent.1, badge_accent.2, 1.0),
                        )
                    } else {
                        (
                            rgba(badge_accent.0, badge_accent.1, badge_accent.2, 0.12),
                            rgba(0, 0, 0, 0.0),
                            rgba(badge_accent.0, badge_accent.1, badge_accent.2, 0.92),
                        )
                    };
                    self.fill_round(badge_rc, 10.0, b_fill, b_border);
                    i18n::with_wide("more-picker-smart-badge", |wide| {
                        self.draw_wide(wide, &self.badge_fmt, badge_rc, b_ink);
                    });
                }

                let text_bounds = if rtl {
                    rect(
                        up_rc.right + 8.0 + badge_w + badge_gap,
                        row_rc.top,
                        cb_rc.left - 10.0,
                        row_rc.bottom,
                    )
                } else {
                    rect(
                        cb_rc.right + 10.0,
                        row_rc.top,
                        up_rc.left - 8.0 - badge_w - badge_gap,
                        row_rc.bottom,
                    )
                };
                let text_color = if hc && row_hovered {
                    pal.accent_text
                } else if is_selected || hc {
                    pal.text
                } else {
                    pal.muted
                };
                i18n::with_wide(item.picker_label_key(), |wide| {
                    self.draw_wide(wide, &self.body_fmt, text_bounds, text_color);
                });

                self.draw_arrow_button(
                    up_rc,
                    true,
                    pos > 0,
                    hover == Some(Hit::RowUp(pos)),
                    row_hovered,
                    &pal,
                );
                self.draw_arrow_button(
                    down_rc,
                    false,
                    pos + 1 < menu::MORE_COUNT,
                    hover == Some(Hit::RowDown(pos)),
                    row_hovered,
                    &pal,
                );
            }

            // Footer hint + Done button
            let hint_key = if selected_count == 0 {
                "more-picker-hint-empty"
            } else {
                "more-picker-hint-default"
            };
            i18n::with_wide(hint_key, |wide| {
                self.draw_wide(wide, &self.muted_fmt, hint_rect(rtl), pal.muted);
            });
            i18n::with_wide("picker-done", |wide| {
                self.draw_pill_button_wide(
                    done_rect(rtl),
                    wide,
                    hover == Some(Hit::Done),
                    pressed == Some(Hit::Done) && hover == Some(Hit::Done),
                    focus == Some(FocusTarget::Done),
                    true,
                    &pal,
                );
            });

            // Floating tooltip when pointer rests on a "Smart" pill badge OR keyboard focuses a Smart row.
            let focused_smart_pos = match focus {
                Some(FocusTarget::List(pos)) => order
                    .get(pos)
                    .and_then(|&idx_u8| menu::MORE_ITEMS.get(usize::from(idx_u8)).copied())
                    .filter(|item| item.is_smart_conditional())
                    .map(|_| pos),
                _ => None,
            };
            if let Some(pos) = hovered_badge.or(focused_smart_pos)
                && let Some(&idx_u8) = order.get(pos)
                && let Some(item) = menu::MORE_ITEMS.get(usize::from(idx_u8)).copied()
                && let Some(tip_key) = smart_tooltip_key(item)
            {
                let anchor = smart_badge_rect(pos, rtl);
                let tip_rc = tooltip_rect(anchor, rtl);
                let (t_fill, t_border, t_ink) = if hc {
                    (pal.bg, pal.text, pal.text)
                } else {
                    (
                        rgba(18, 20, 26, 0.98),
                        rgba(badge_accent.0, badge_accent.1, badge_accent.2, 0.48),
                        pal.text,
                    )
                };
                self.fill_round(tip_rc, 8.0, t_fill, t_border);
                let inner = rect(
                    tip_rc.left + 10.0,
                    tip_rc.top + 4.0,
                    tip_rc.right - 10.0,
                    tip_rc.bottom - 4.0,
                );
                i18n::with_wide(tip_key, |wide| {
                    self.draw_wide(wide, &self.tip_fmt, inner, t_ink);
                });
            }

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
        pal: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if pal.hc {
                if !enabled {
                    (pal.bg, pal.disabled, pal.disabled)
                } else if hovered || pressed || focused {
                    (pal.accent, pal.text, pal.accent_text)
                } else {
                    (pal.bg, pal.text, pal.text)
                }
            } else {
                let fill = if !enabled {
                    pal.ctrl_disabled
                } else if pressed {
                    pal.ctrl_pressed
                } else if hovered {
                    pal.ctrl_hover
                } else {
                    pal.ctrl_bg
                };
                let border = if !enabled {
                    pal.border_muted
                } else if focused {
                    pal.accent
                } else if hovered || pressed {
                    rgba(66, 66, 80, 1.0)
                } else {
                    pal.border
                };
                let ink = if enabled { pal.text } else { pal.disabled };
                (fill, border, ink)
            };
            self.fill_round(r, DIALOG_PRIMARY_BTN_RADIUS, fill, border);
            if focused && enabled {
                self.brush
                    .SetColor(&if pal.hc { pal.text } else { pal.accent });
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
        pal: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if pal.hc {
                if !enabled {
                    (pal.bg, pal.disabled, pal.disabled)
                } else if hovered || pressed || focused {
                    (pal.accent, pal.text, pal.accent_text)
                } else {
                    (pal.bg, pal.text, pal.text)
                }
            } else {
                let fill = if !enabled {
                    rgba(0, 0, 0, 0.0)
                } else if pressed {
                    pal.ctrl_pressed
                } else if hovered {
                    pal.ctrl_hover
                } else {
                    rgba(0, 0, 0, 0.0)
                };
                let border = if focused && enabled {
                    pal.accent
                } else {
                    rgba(0, 0, 0, 0.0)
                };
                let ink = if !enabled {
                    pal.disabled
                } else if hovered || pressed {
                    pal.text
                } else {
                    pal.muted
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
        pal: &DialogPalette,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw.
        unsafe {
            let (fill, border, ink) = if pal.hc {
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
                } else if hovered {
                    (pal.bg, pal.text, pal.text)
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
                    pal.text
                } else {
                    pal.muted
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
                    X: cx - 3.6,
                    Y: cy - dy,
                },
                Vector2 { X: cx, Y: cy + dy },
                &self.brush,
                1.5,
                Some(&self.stroke),
            );
            self.target.DrawLine(
                Vector2 { X: cx, Y: cy + dy },
                Vector2 {
                    X: cx + 3.6,
                    Y: cy - dy,
                },
                &self.brush,
                1.5,
                Some(&self.stroke),
            );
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
    fn more_picker_fits_all_items_and_mirrors_cleanly_in_rtl() {
        let (last_row, _, _) = row_rects(menu::MORE_COUNT - 1, false);
        assert!((last_row.bottom - (LIST_BOTTOM - 6.0)).abs() < 0.01);
        assert!(select_all_rect(false).left > heading_rect(false).left);
        assert!(select_all_rect(true).left < heading_rect(true).left);
        assert!(done_rect(false).left > hint_rect(false).left);
        assert!(done_rect(true).left < hint_rect(true).left);
    }

    #[test]
    fn smart_badge_tooltip_covers_all_conditional_items_and_stays_in_bounds() {
        for item in menu::MORE_ITEMS {
            assert_eq!(
                smart_tooltip_key(item).is_some(),
                item.is_smart_conditional(),
                "smart tooltip mismatch for {item:?}"
            );
        }
        for rtl in [false, true] {
            for pos in 0..menu::MORE_COUNT {
                let badge = smart_badge_rect(pos, rtl);
                let tip = tooltip_rect(badge, rtl);
                assert!(tip.left >= LIST_LEFT && tip.right <= LIST_RIGHT);
                assert!(tip.top >= LIST_TOP && tip.bottom <= LIST_BOTTOM);
            }
        }
    }
}
