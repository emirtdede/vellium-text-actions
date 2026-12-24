use super::{REQUESTS, Request, Selection, copy, i18n, menu};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::{Duration, Instant};

#[path = "glass.rs"]
pub(super) mod glass;
use windows::Win32::{
    Foundation::*,
    Graphics::{Dwm::*, Gdi::*},
    System::{DataExchange::IsClipboardFormatAvailable, Variant::*},
    UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const CONFIRM: Duration = Duration::from_millis(1050);
const VISIBLE: Duration = Duration::from_secs(5);
const PANEL_VISIBLE: Duration = Duration::from_secs(12);
const CLICK_GUARD: Duration = Duration::from_millis(180);
const CLOSE_FADE_MS: u32 = 270;
const PANEL_COLLAPSE_MS: u32 = 180;
const WHEEL_COLLAPSE_MS: u32 = 145;
const IDLE_TIMER: usize = 1;
const CLOSE_TIMER: usize = 2;
const PANEL_COLLAPSE_TIMER: usize = 3;
const ROW_HEIGHT: i32 = 30;
const ROWS_PER_PAGE: usize = 7;
const SUBWHEEL_PAGE_SIZE: usize = 5;
const ATTACHED_PANEL_MIN_W: i32 = 336;
pub(super) const PANEL_DISMISS: u32 = WM_APP + 7;
pub(super) const PANEL_CHOICE: u32 = WM_APP + 8;

pub(super) const HOTKEY_ESC: i32 = 10;
const HOTKEY_NAV_LEFT: i32 = 11;
const HOTKEY_NAV_RIGHT: i32 = 12;
const HOTKEY_NAV_UP: i32 = 13;
const HOTKEY_NAV_DOWN: i32 = 14;
const HOTKEY_NAV_RETURN: i32 = 15;
const HOTKEY_NAV_SPACE: i32 = 16;
const HOTKEY_NAV_BACK: i32 = 17;
const HOTKEY_NAV_TAB: i32 = 18;
pub(super) const HOTKEY_NAV_MAX: i32 = HOTKEY_NAV_TAB;

static VISIBLE_TOOLBAR: AtomicIsize = AtomicIsize::new(0);

fn set_visible_toolbar(hwnd: Option<HWND>) {
    VISIBLE_TOOLBAR.store(hwnd.map_or(0, |h| h.0 as isize), Ordering::Release);
}

pub(super) fn is_visible() -> bool {
    VISIBLE_TOOLBAR.load(Ordering::Acquire) != 0
}

unsafe fn set_click_through(hwnd: HWND, enable: bool) {
    // SAFETY: Updates WS_EX_TRANSPARENT strictly on our owned toolbar popup HWND.
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let next = if enable {
            ex | WS_EX_TRANSPARENT.0
        } else {
            ex & !WS_EX_TRANSPARENT.0
        };
        if next != ex {
            let _ = SetWindowLongW(hwnd, GWL_EXSTYLE, next as i32);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PanelHit {
    Item(usize),
    Previous,
    Next,
    Back,
}

#[derive(Clone, Copy)]
struct PaginationGeometry {
    top: i32,
    btn_h: i32,
    btn_w: i32,
    prev_left: i32,
    prev_enabled: bool,
    next_left: i32,
    next_enabled: bool,
    label_left: i32,
    label_right: i32,
}

pub(super) fn shutdown_graphics_thread() {
    glass::shutdown_thread();
}

enum SlotLabel<'a> {
    Slice(&'a [u16]),
    Key(&'static str),
    Empty,
}

impl SlotLabel<'_> {
    fn is_empty(&self) -> bool {
        match self {
            Self::Slice(slice) => slice.is_empty(),
            Self::Key(_) => false,
            Self::Empty => true,
        }
    }
}

struct SubWheelSlot<'a> {
    hit: PanelHit,
    label: SlotLabel<'a>,
    enabled: bool,
}

struct PaginationButton {
    hit: PanelHit,
    label_key: &'static str,
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    enabled: bool,
}

struct PanelPagination {
    page_text: String,
    label_left: i32,
    label_top: i32,
    label_right: i32,
    label_height: i32,
    previous: PaginationButton,
    next: PaginationButton,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum PanelDivider {
    Horizontal(f32),
    Vertical(f32),
}

struct Panel {
    kind: usize,
    items: Vec<(usize, Vec<u16>)>,
    page: usize,
    page_size: usize,
    hover: Option<PanelHit>,
    pressed: Option<PanelHit>,
    original: RECT,
    original_dpi: i32,
    toolbar_x: i32,
    toolbar_y: i32,
    list_x: i32,
    list_y: i32,
    list_width: i32,
    width: i32,
    radial_subwheel: bool,
    side_attached: bool,
}

fn encode_panel_items(items: Vec<(usize, String)>) -> Vec<(usize, Vec<u16>)> {
    items
        .into_iter()
        .map(|(id, text)| (id, text.encode_utf16().collect()))
        .collect()
}

pub(super) const fn should_dismiss_on_mouse_message(message: u32) -> bool {
    matches!(
        message,
        WM_LBUTTONDOWN
            | WM_RBUTTONDOWN
            | WM_MBUTTONDOWN
            | WM_XBUTTONDOWN
            | WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL
    )
}

pub(super) fn dismiss_outside(point: POINT) {
    let raw = VISIBLE_TOOLBAR.load(Ordering::Acquire);
    if raw != 0 {
        let hwnd = HWND(raw as *mut _);
        // SAFETY: Inspect the HWND under the pointer and post a dismiss request to our UI thread.
        unsafe {
            if WindowFromPoint(point) != hwnd {
                let _ = PostMessageW(Some(hwnd), PANEL_DISMISS, WPARAM(0), LPARAM(0));
            }
        }
    }
}
pub(super) const ACTIONS: [Action; 8] = [
    Action::Cut,
    Action::Copy,
    Action::Paste,
    Action::Delete,
    Action::Search,
    Action::Translate,
    Action::Transform,
    Action::More,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Action {
    Cut,
    Copy,
    Paste,
    PasteHistory,
    Delete,
    Search,
    Translate,
    Transform,
    More,
}

impl Action {
    pub(super) const fn label_key(self, copied: bool) -> &'static str {
        match (self, copied) {
            (Self::Cut, _) => "action-cut",
            (Self::Copy, true) => "action-copied",
            (Self::Copy, false) => "action-copy",
            (Self::Paste, _) => "action-paste",
            (Self::PasteHistory, _) => "action-history",
            (Self::Delete, _) => "action-delete",
            (Self::Search, _) => "action-search",
            (Self::Translate, _) => "action-translate",
            (Self::Transform, _) => "action-transform",
            (Self::More, _) => "action-more",
        }
    }

    pub(super) fn label(self, copied: bool) -> String {
        i18n::t(self.label_key(copied))
    }
}

pub(super) struct Surface {
    selection: Option<Selection>,
    actions: Vec<Action>,
    enabled: Vec<Action>,
    hover: Option<Action>,
    pressed: Option<Action>,
    copied_until: Option<Instant>,
    opened_at: Option<Instant>,
    deadline: Option<Instant>,
    closing_until: Option<Instant>,
    panel_collapsing: Option<(Instant, bool)>,
    panel_collapsed_rect: (f32, f32, f32, f32),
    dpi: i32,
    glass: Option<glass::Glass>,
    glass_retry_after: Option<Instant>,
    high_contrast: bool,
    transparent: bool,
    layout: menu::ToolbarLayout,
    content: usize,
    light: bool,
    tracking_mouse: bool,
    panel: Option<Panel>,
    esc_hotkey_active: bool,
    nav_hotkey_mask: u8,
    keyboard_nav: bool,
}

impl Surface {
    pub(super) const fn new() -> Self {
        Self {
            selection: None,
            actions: Vec::new(),
            enabled: Vec::new(),
            hover: None,
            pressed: None,
            copied_until: None,
            opened_at: None,
            deadline: None,
            closing_until: None,
            panel_collapsing: None,
            panel_collapsed_rect: (0.0, 0.0, 1.0, 1.0),
            dpi: 96,
            glass: None,
            glass_retry_after: None,
            high_contrast: false,
            transparent: false,
            layout: menu::ToolbarLayout::Horizontal,
            content: 0,
            light: false,
            tracking_mouse: false,
            panel: None,
            esc_hotkey_active: false,
            nav_hotkey_mask: 0,
            keyboard_nav: false,
        }
    }

    fn sync_hotkeys(&mut self, hwnd: HWND, visible: bool, nav: bool) {
        // SAFETY: Registers/unregisters temporary navigation hotkeys solely while keyboard
        // navigation is active so mouse-opened toolbars never hijack Esc or nav keys globally.
        unsafe {
            let want_nav = visible && nav;
            if want_nav && !self.esc_hotkey_active {
                self.esc_hotkey_active =
                    RegisterHotKey(Some(hwnd), HOTKEY_ESC, MOD_NOREPEAT, u32::from(VK_ESCAPE.0))
                        .is_ok();
            } else if !want_nav && self.esc_hotkey_active {
                let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ESC);
                self.esc_hotkey_active = false;
            }
            const NAV_KEYS: [(i32, VIRTUAL_KEY); 8] = [
                (HOTKEY_NAV_LEFT, VK_LEFT),
                (HOTKEY_NAV_RIGHT, VK_RIGHT),
                (HOTKEY_NAV_UP, VK_UP),
                (HOTKEY_NAV_DOWN, VK_DOWN),
                (HOTKEY_NAV_RETURN, VK_RETURN),
                (HOTKEY_NAV_SPACE, VK_SPACE),
                (HOTKEY_NAV_BACK, VK_BACK),
                (HOTKEY_NAV_TAB, VK_TAB),
            ];
            if want_nav && self.nav_hotkey_mask == 0 {
                let mut mask = 0_u8;
                for (idx, &(id, vk)) in NAV_KEYS.iter().enumerate() {
                    if RegisterHotKey(Some(hwnd), id, MOD_NOREPEAT, u32::from(vk.0)).is_ok() {
                        mask |= 1_u8 << idx;
                    }
                }
                self.nav_hotkey_mask = mask;
            } else if !want_nav && self.nav_hotkey_mask != 0 {
                for (idx, &(id, _)) in NAV_KEYS.iter().enumerate() {
                    if (self.nav_hotkey_mask & (1_u8 << idx)) != 0 {
                        let _ = UnregisterHotKey(Some(hwnd), id);
                    }
                }
                self.nav_hotkey_mask = 0;
            }
        }
    }

    pub(super) fn activate_keyboard_nav(&mut self, hwnd: HWND) -> bool {
        if self.selection.is_none() || self.closing_until.is_some() {
            return false;
        }
        self.keyboard_nav = true;
        self.sync_hotkeys(hwnd, true, true);
        let now = Instant::now();
        self.deadline = Some(
            now + if self.panel.is_some() {
                PANEL_VISIBLE
            } else {
                VISIBLE
            },
        );
        if let Some(panel) = self.panel.as_mut() {
            if panel.hover.is_none() {
                let start = panel.page * panel.page_size;
                let end = (start + panel.page_size).min(panel.items.len());
                panel.hover = (start..end)
                    .find(|&idx| panel.items[idx].0 != 0)
                    .map(PanelHit::Item)
                    .or(Some(PanelHit::Back));
            }
        } else if self.hover.is_none() {
            self.hover = self.enabled.first().copied();
        }
        self.redraw(hwnd);
        true
    }

    fn execute_action(&mut self, hwnd: HWND, action: Action) {
        // SAFETY: Runs on the toolbar's owning UI thread against live `hwnd`.
        unsafe {
            let Some(item) = self.selection.as_ref() else {
                return;
            };
            if GetForegroundWindow().0 as isize != item.source {
                self.hide(hwnd);
                return;
            }
            if action == Action::Copy {
                if self.copied_until.is_none() {
                    let normalized = super::normalize_crlf_u16(&item.text);
                    if copy(hwnd, &normalized) {
                        self.confirm_copy(Instant::now());
                        self.redraw(hwnd);
                    } else {
                        menu::plain_copy_feedback(hwnd, false);
                    }
                }
            } else if let Some(kind) = match action {
                Action::Search => Some(1),
                Action::Translate => Some(2),
                Action::Transform => Some(3),
                Action::More => Some(4),
                Action::PasteHistory => Some(5),
                _ => None,
            } {
                let _ = PostMessageW(Some(hwnd), menu::TOOL_MENU, WPARAM(kind), LPARAM(0));
            } else if let Some(requests) = REQUESTS.get()
                && requests
                    .try_send(Request::Edit(action, item.clone(), Instant::now()))
                    .is_ok()
            {
                self.hide(hwnd);
            }
        }
    }

    fn execute_panel_hit(&mut self, hwnd: HWND, kind: usize, row: PanelHit) {
        // SAFETY: Runs on the toolbar's owning UI thread against live `hwnd`.
        unsafe {
            match row {
                PanelHit::Back => {
                    self.close_panel(hwnd);
                }
                PanelHit::Item(index) => {
                    let item_id = self
                        .panel
                        .as_ref()
                        .and_then(|p| p.items.get(index))
                        .map_or(0, |&(id, _)| id);
                    if kind == 4 && item_id == 5 {
                        if menu::selected_transform_count() > 1 {
                            let _ = self.open_panel(hwnd, 3);
                        } else {
                            let _ = PostMessageW(Some(hwnd), PANEL_CHOICE, WPARAM(3), LPARAM(0));
                        }
                    } else if kind == 4 && item_id == 3 {
                        if menu::effective_translate_count() > 1 {
                            let _ = self.open_panel(hwnd, 2);
                        } else if menu::effective_translate_count() == 1 {
                            let _ = PostMessageW(Some(hwnd), PANEL_CHOICE, WPARAM(4), LPARAM(3));
                        }
                    } else if kind == 4 && item_id == 6 {
                        if menu::enabled_search_count() > 1 {
                            let _ = self.open_panel(hwnd, 1);
                        } else if menu::enabled_search_count() == 1 {
                            let _ = PostMessageW(Some(hwnd), PANEL_CHOICE, WPARAM(4), LPARAM(6));
                        }
                    } else if item_id != 0 {
                        let _ = PostMessageW(
                            Some(hwnd),
                            PANEL_CHOICE,
                            WPARAM(kind),
                            LPARAM(item_id as isize),
                        );
                    }
                }
                PanelHit::Previous => {
                    if let Some(panel) = self.panel.as_mut() {
                        panel.page = panel.page.saturating_sub(1);
                        panel.hover = if self.keyboard_nav {
                            let start = panel.page * panel.page_size;
                            let end = (start + panel.page_size).min(panel.items.len());
                            (start..end)
                                .find(|&idx| panel.items[idx].0 != 0)
                                .map(PanelHit::Item)
                        } else {
                            None
                        };
                    }
                    self.deadline = Some(Instant::now() + PANEL_VISIBLE);
                    self.redraw(hwnd);
                }
                PanelHit::Next => {
                    if let Some(panel) = self.panel.as_mut() {
                        let max_page = panel.items.len().saturating_sub(1) / panel.page_size.max(1);
                        panel.page = (panel.page + 1).min(max_page);
                        panel.hover = if self.keyboard_nav {
                            let start = panel.page * panel.page_size;
                            let end = (start + panel.page_size).min(panel.items.len());
                            (start..end)
                                .find(|&idx| panel.items[idx].0 != 0)
                                .map(PanelHit::Item)
                        } else {
                            None
                        };
                    }
                    self.deadline = Some(Instant::now() + PANEL_VISIBLE);
                    self.redraw(hwnd);
                }
            }
        }
    }

    pub(super) fn handle_hotkey(&mut self, hwnd: HWND, id: i32) -> bool {
        if self.selection.is_none() || self.closing_until.is_some() {
            return false;
        }
        if id == HOTKEY_ESC {
            if self.panel.is_some() {
                self.close_panel(hwnd);
            } else {
                self.hide(hwnd);
            }
            return true;
        }
        if !self.keyboard_nav {
            return false;
        }
        let now = Instant::now();
        self.deadline = Some(
            now + if self.panel.is_some() {
                PANEL_VISIBLE
            } else {
                VISIBLE
            },
        );
        if id == HOTKEY_NAV_BACK {
            if self.panel.is_some() {
                self.close_panel(hwnd);
            } else {
                self.hide(hwnd);
            }
            return true;
        }
        if let Some(panel_kind) = self.panel.as_ref().map(|p| p.kind) {
            match id {
                HOTKEY_NAV_RETURN | HOTKEY_NAV_SPACE => {
                    if let Some(hit) = self.panel.as_ref().and_then(|p| p.hover) {
                        self.execute_panel_hit(hwnd, panel_kind, hit);
                    }
                    return true;
                }
                HOTKEY_NAV_UP | HOTKEY_NAV_DOWN | HOTKEY_NAV_LEFT | HOTKEY_NAV_RIGHT
                | HOTKEY_NAV_TAB => {
                    let rtl = i18n::is_rtl();
                    if let Some(panel) = self.panel.as_mut() {
                        let paged = panel.items.len() > panel.page_size;
                        let max_page = panel.items.len().saturating_sub(1) / panel.page_size.max(1);
                        let is_prev_page =
                            (id == HOTKEY_NAV_LEFT && !rtl) || (id == HOTKEY_NAV_RIGHT && rtl);
                        let is_next_page =
                            (id == HOTKEY_NAV_RIGHT && !rtl) || (id == HOTKEY_NAV_LEFT && rtl);
                        if !panel.radial_subwheel && paged && (is_prev_page || is_next_page) {
                            if is_prev_page && panel.page > 0 {
                                panel.page -= 1;
                            } else if is_next_page && panel.page < max_page {
                                panel.page += 1;
                            }
                            let start = panel.page * panel.page_size;
                            let end = (start + panel.page_size).min(panel.items.len());
                            panel.hover = (start..end)
                                .find(|&idx| panel.items[idx].0 != 0)
                                .map(PanelHit::Item);
                        } else {
                            let start = panel.page * panel.page_size;
                            let end = (start + panel.page_size).min(panel.items.len());
                            let mut targets: Vec<PanelHit> = (start..end)
                                .filter(|&idx| panel.items[idx].0 != 0)
                                .map(PanelHit::Item)
                                .collect();
                            if paged {
                                if panel.page > 0 {
                                    targets.push(PanelHit::Previous);
                                }
                                if panel.page < max_page {
                                    targets.push(PanelHit::Next);
                                }
                            }
                            if panel.radial_subwheel {
                                targets.push(PanelHit::Back);
                            }
                            if !targets.is_empty() {
                                let back_step = matches!(id, HOTKEY_NAV_UP | HOTKEY_NAV_LEFT);
                                let next = match panel
                                    .hover
                                    .and_then(|cur| targets.iter().position(|&t| t == cur))
                                {
                                    Some(pos) if back_step => {
                                        (pos + targets.len() - 1) % targets.len()
                                    }
                                    Some(pos) => (pos + 1) % targets.len(),
                                    None if back_step => targets.len() - 1,
                                    None => 0,
                                };
                                panel.hover = Some(targets[next]);
                            }
                        }
                    }
                    self.redraw(hwnd);
                    return true;
                }
                _ => return false,
            }
        }
        match id {
            HOTKEY_NAV_RETURN | HOTKEY_NAV_SPACE => {
                if let Some(action) = self.hover.or_else(|| self.enabled.first().copied()) {
                    self.execute_action(hwnd, action);
                }
                true
            }
            HOTKEY_NAV_LEFT | HOTKEY_NAV_RIGHT | HOTKEY_NAV_UP | HOTKEY_NAV_DOWN
            | HOTKEY_NAV_TAB => {
                if self.enabled.is_empty() {
                    return true;
                }
                let rtl = i18n::is_rtl();
                let step_back = match id {
                    HOTKEY_NAV_UP => true,
                    HOTKEY_NAV_DOWN | HOTKEY_NAV_TAB => false,
                    HOTKEY_NAV_LEFT => !rtl || self.is_vertical() || self.is_wheel(),
                    HOTKEY_NAV_RIGHT => rtl && !self.is_vertical() && !self.is_wheel(),
                    _ => false,
                };
                let next = match self
                    .hover
                    .and_then(|cur| self.enabled.iter().position(|&a| a == cur))
                {
                    Some(pos) if step_back => (pos + self.enabled.len() - 1) % self.enabled.len(),
                    Some(pos) => (pos + 1) % self.enabled.len(),
                    None if step_back => self.enabled.len() - 1,
                    None => 0,
                };
                self.hover = Some(self.enabled[next]);
                self.redraw(hwnd);
                true
            }
            _ => false,
        }
    }

    pub(super) fn wheel(&mut self, hwnd: HWND, wp: WPARAM) {
        if self.closing_until.is_some() || self.panel_collapsing.is_some() {
            return;
        }
        let delta = ((wp.0 >> 16) as u16) as i16;
        if let Some(panel) = self.panel.as_mut()
            && panel.items.len() > panel.page_size
            && delta != 0
        {
            let max_page = panel.items.len().saturating_sub(1) / panel.page_size.max(1);
            let next_page = if delta > 0 {
                panel.page.saturating_sub(1)
            } else {
                (panel.page + 1).min(max_page)
            };
            if next_page != panel.page {
                panel.page = next_page;
                panel.hover = None;
                self.deadline = Some(Instant::now() + PANEL_VISIBLE);
                self.redraw(hwnd);
            }
            return;
        }
        self.hide(hwnd);
    }

    pub(super) fn hide_for_clear_history(&mut self, hwnd: HWND) {
        if self.panel.as_ref().is_some_and(|p| p.kind == 5) {
            self.hide(hwnd);
        }
    }

    pub(super) fn open_panel(&mut self, hwnd: HWND, kind: usize) -> bool {
        if self.panel_collapsing.is_some() {
            self.finish_panel_collapse(hwnd, false);
        }
        let Some(selection) = self.selection.as_ref() else {
            return false;
        };
        let radial = self.is_wheel();
        let items = encode_panel_items(menu::panel_items(kind, selection, radial));
        if items.is_empty() {
            return false;
        }
        if self.panel.as_ref().is_some_and(|panel| panel.kind == kind) {
            self.close_panel(hwnd);
            return true;
        }
        let saved_original = self.panel.as_ref().map(|panel| panel.original);
        let original_dpi = self
            .panel
            .as_ref()
            .map_or(self.dpi, |panel| panel.original_dpi);
        if self.panel.is_some() && !radial {
            self.finish_panel_collapse(hwnd, false);
        }
        // SAFETY: All geometry queries and changes apply to the owned toolbar HWND.
        unsafe {
            let mut original = RECT::default();
            if let Some(prev) = saved_original {
                original = prev;
            } else if GetWindowRect(hwnd, &mut original).is_err() {
                return false;
            }
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return false;
            }
            let work = info.rcWork;
            if radial {
                let paged = items.len() > 8;
                let page_size = if paged {
                    SUBWHEEL_PAGE_SIZE
                } else {
                    items.len()
                };
                let slot_count = if paged { 7 } else { items.len().max(2) };
                let (_, main_outer) = self.wheel_radii();
                let (_, sub_outer) = wheel_radii_for(slot_count);
                let outer_r = main_outer.max(sub_outer);
                let diameter = (outer_r * 2.0).round() as i32;
                let max_work_d = (work.right - work.left).min(work.bottom - work.top);
                if diameter <= 0 || max_work_d <= 0 {
                    return false;
                }
                let max_fit_dpi = (max_work_d * 96 / diameter).max(1);
                let prev_dpi = self.dpi;
                self.dpi = original_dpi.min(max_fit_dpi);
                let pixel_d = self.px(diameter);
                if pixel_d > work.right - work.left || pixel_d > work.bottom - work.top {
                    self.dpi = prev_dpi;
                    return false;
                }
                let orig_cx = (original.left + original.right) / 2;
                let orig_cy = (original.top + original.bottom) / 2;
                let x = (orig_cx - pixel_d / 2).clamp(work.left, work.right - pixel_d);
                let y = (orig_cy - pixel_d / 2).clamp(work.top, work.bottom - pixel_d);
                self.hover = None;
                self.pressed = None;
                let initial_hover = if self.keyboard_nav {
                    items
                        .iter()
                        .take(page_size)
                        .position(|&(id, _)| id != 0)
                        .map(PanelHit::Item)
                        .or(Some(PanelHit::Back))
                } else {
                    None
                };
                self.panel = Some(Panel {
                    kind,
                    items,
                    page: 0,
                    page_size,
                    hover: initial_hover,
                    pressed: None,
                    original,
                    original_dpi,
                    toolbar_x: 0,
                    toolbar_y: 0,
                    list_x: 0,
                    list_y: 0,
                    list_width: diameter,
                    width: diameter,
                    radial_subwheel: true,
                    side_attached: false,
                });
                self.deadline = Some(Instant::now() + PANEL_VISIBLE);
                set_visible_toolbar(Some(hwnd));
                self.update_window_frame(hwnd, pixel_d, pixel_d);
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    x,
                    y,
                    pixel_d,
                    pixel_d,
                    SWP_NOACTIVATE,
                );
                self.panel_collapsed_rect = (0.0, 0.0, pixel_d as f32, pixel_d as f32);
                self.redraw(hwnd);
                if let Some(glass) = self.glass.as_ref()
                    && crate::ui_common::animations_enabled()
                {
                    let _ = glass.animate_wheel_expand(pixel_d, pixel_d);
                }
                return true;
            }
            let (w, h) = self.logical_size();
            if self.is_vertical() {
                let list_width = ATTACHED_PANEL_MIN_W;
                let logical_height = (work.bottom - work.top) * 96 / self.dpi;
                let available_rows = ((logical_height - 16) / ROW_HEIGHT).max(0) as usize;
                let paged = items.len() > available_rows.min(ROWS_PER_PAGE);
                let page_size = if paged {
                    available_rows.saturating_sub(1)
                } else {
                    available_rows
                }
                .min(ROWS_PER_PAGE);
                if page_size > 0 {
                    let rows = items.len().min(page_size) as i32;
                    let list_height = 16 + rows * ROW_HEIGHT + if paged { ROW_HEIGHT } else { 0 };
                    let total_w = w + list_width;
                    let total_h = h.max(list_height);
                    let pixel_width = self.px(total_w);
                    let pixel_height = self.px(total_h);
                    if pixel_width <= work.right - work.left
                        && pixel_height <= work.bottom - work.top
                    {
                        let toolbar_w_px = self.px(w);
                        let (x, panel_on_right) = side_panel_anchor_x(
                            original,
                            toolbar_w_px,
                            pixel_width - toolbar_w_px,
                            work,
                            i18n::is_rtl(),
                        );
                        let y = original.top.clamp(work.top, work.bottom - pixel_height);
                        let toolbar_x = if panel_on_right { 0 } else { list_width };
                        let list_x = if panel_on_right { w } else { 0 };
                        let toolbar_y =
                            ((original.top - y) * 96 / self.dpi).clamp(0, (total_h - h).max(0));
                        let initial_hover = if self.keyboard_nav {
                            items
                                .iter()
                                .take(page_size)
                                .position(|&(id, _)| id != 0)
                                .map(PanelHit::Item)
                        } else {
                            None
                        };
                        self.panel = Some(Panel {
                            kind,
                            items,
                            page: 0,
                            page_size,
                            hover: initial_hover,
                            pressed: None,
                            original,
                            original_dpi,
                            toolbar_x,
                            toolbar_y,
                            list_x,
                            list_y: 0,
                            list_width,
                            width: total_w,
                            radial_subwheel: false,
                            side_attached: true,
                        });
                        self.deadline = Some(Instant::now() + PANEL_VISIBLE);
                        set_visible_toolbar(Some(hwnd));
                        self.update_window_frame(hwnd, pixel_width, pixel_height);
                        let _ = SetWindowPos(
                            hwnd,
                            Some(HWND_TOPMOST),
                            x,
                            y,
                            pixel_width,
                            pixel_height,
                            SWP_NOACTIVATE,
                        );
                        let collapsed = (
                            self.px(toolbar_x) as f32,
                            self.px(toolbar_y) as f32,
                            toolbar_w_px as f32,
                            self.px(h) as f32,
                        );
                        self.panel_collapsed_rect = collapsed;
                        self.redraw(hwnd);
                        if let Some(glass) = self.glass.as_ref()
                            && crate::ui_common::animations_enabled()
                        {
                            let _ = glass.animate_panel_expand(
                                collapsed.0,
                                collapsed.1,
                                collapsed.2,
                                collapsed.3,
                                pixel_width as f32,
                                pixel_height as f32,
                            );
                        }
                        return true;
                    }
                }
            }
            let width = w.max(ATTACHED_PANEL_MIN_W);
            let logical_height = (work.bottom - work.top) * 96 / self.dpi;
            let available_rows = ((logical_height - h - 16) / ROW_HEIGHT).max(0) as usize;
            let paged = items.len() > available_rows.min(ROWS_PER_PAGE);
            let page_size = if paged {
                available_rows.saturating_sub(1)
            } else {
                available_rows
            }
            .min(ROWS_PER_PAGE);
            if page_size == 0 {
                return false;
            }
            let rows = items.len().min(page_size) as i32;
            let list_height = 16 + rows * ROW_HEIGHT + if paged { ROW_HEIGHT } else { 0 };
            let pixel_width = self.px(width);
            let pixel_height = self.px(h + list_height);
            if pixel_width > work.right - work.left || pixel_height > work.bottom - work.top {
                return false;
            }
            let below = original.top + pixel_height <= work.bottom;
            let toolbar_y = if below { 0 } else { list_height };
            let list_y = if below { h } else { 0 };
            let rtl = i18n::is_rtl();
            let bar_w_px = self.px(w);
            let bar_h_px = self.px(h);
            let from_x = if rtl {
                (pixel_width - bar_w_px).max(0) as f32
            } else {
                0.0
            };
            let collapsed = (
                from_x,
                self.px(toolbar_y) as f32,
                bar_w_px as f32,
                bar_h_px as f32,
            );
            let x = panel_anchor_x(original, pixel_width, work, rtl);
            let y = (original.top - self.px(toolbar_y)).clamp(work.top, work.bottom - pixel_height);
            self.panel_collapsed_rect = collapsed;
            let toolbar_x = if rtl { (width - w).max(0) } else { 0 };
            let initial_hover = if self.keyboard_nav {
                items
                    .iter()
                    .take(page_size)
                    .position(|&(id, _)| id != 0)
                    .map(PanelHit::Item)
            } else {
                None
            };
            self.panel = Some(Panel {
                kind,
                items,
                page: 0,
                page_size,
                hover: initial_hover,
                pressed: None,
                original,
                original_dpi,
                toolbar_x,
                toolbar_y,
                list_x: 0,
                list_y,
                list_width: width,
                width,
                radial_subwheel: false,
                side_attached: false,
            });
            self.deadline = Some(Instant::now() + PANEL_VISIBLE);
            set_visible_toolbar(Some(hwnd));
            self.update_window_frame(hwnd, pixel_width, pixel_height);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                pixel_width,
                pixel_height,
                SWP_NOACTIVATE,
            );
            self.redraw(hwnd);
            if let Some(glass) = self.glass.as_ref()
                && crate::ui_common::animations_enabled()
            {
                let _ = glass.animate_panel_expand(
                    collapsed.0,
                    collapsed.1,
                    collapsed.2,
                    collapsed.3,
                    pixel_width as f32,
                    pixel_height as f32,
                );
            }
        }
        true
    }

    pub(super) fn dismiss(&mut self, hwnd: HWND) {
        self.hide(hwnd);
    }

    fn close_panel(&mut self, hwnd: HWND) {
        if self.panel_collapsing.is_some() {
            return;
        }
        let Some(panel) = self.panel.as_ref() else {
            return;
        };
        let radial = panel.radial_subwheel;
        let collapsed = self.panel_collapsed_rect;
        if crate::ui_common::animations_enabled()
            && let Some(glass) = self.glass.as_ref()
        {
            // SAFETY: Reads current client rect and arms a short collapse timer on our owned HWND.
            unsafe {
                let mut rc = RECT::default();
                if GetClientRect(hwnd, &mut rc).is_ok() {
                    let cur_w = (rc.right - rc.left).max(1);
                    let cur_h = (rc.bottom - rc.top).max(1);
                    let started = if radial {
                        glass.animate_wheel_collapse(cur_w, cur_h).is_ok()
                    } else {
                        glass
                            .animate_panel_collapse(
                                cur_w as f32,
                                cur_h as f32,
                                collapsed.0,
                                collapsed.1,
                                collapsed.2,
                                collapsed.3,
                            )
                            .is_ok()
                    };
                    if started {
                        let ms = if radial {
                            WHEEL_COLLAPSE_MS
                        } else {
                            PANEL_COLLAPSE_MS
                        };
                        self.panel_collapsing = Some((
                            Instant::now() + Duration::from_millis(u64::from(ms)),
                            radial,
                        ));
                        let _ = SetTimer(Some(hwnd), PANEL_COLLAPSE_TIMER, ms, None);
                        return;
                    }
                }
            }
        }
        self.finish_panel_collapse(hwnd, false);
    }

    fn finish_panel_collapse(&mut self, hwnd: HWND, bloom_radial: bool) {
        self.panel_collapsing = None;
        // SAFETY: Cancels our collapse timer and restores the owned toolbar bounds.
        unsafe {
            let _ = KillTimer(Some(hwnd), PANEL_COLLAPSE_TIMER);
        }
        let Some(panel) = self.panel.take() else {
            return;
        };
        self.dpi = panel.original_dpi;
        let bounds = panel.original;
        let width = bounds.right - bounds.left;
        let height = bounds.bottom - bounds.top;
        // SAFETY: Restore the owned toolbar's size and, where applicable, circular shape.
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                bounds.left,
                bounds.top,
                width,
                height,
                SWP_NOACTIVATE,
            );
            self.update_window_frame(hwnd, width, height);
        }
        self.deadline = Some(Instant::now() + VISIBLE);
        self.redraw(hwnd);
        if let Some(glass) = self.glass.as_ref() {
            if bloom_radial && self.is_circular() && crate::ui_common::animations_enabled() {
                let _ = glass.animate_wheel_expand(width, height);
            } else {
                glass.reset_visual_transform();
            }
        }
    }

    fn panel_rows(&self) -> impl Iterator<Item = (PanelHit, &[u16], i32, i32, i32, bool)> + '_ {
        self.panel
            .iter()
            .filter(|panel| !panel.radial_subwheel)
            .flat_map(|panel| {
                let start = panel.page * panel.page_size;
                panel
                    .items
                    .iter()
                    .skip(start)
                    .take(panel.page_size)
                    .enumerate()
                    .map(move |(index, (id, name))| {
                        (
                            PanelHit::Item(index + start),
                            name.as_slice(),
                            panel.list_x + 8,
                            panel.list_y + 8 + index as i32 * ROW_HEIGHT,
                            panel.list_width - 16,
                            *id != 0,
                        )
                    })
            })
    }

    fn panel_pagination_geometry(&self, rtl: bool) -> Option<PaginationGeometry> {
        let panel = self.panel.as_ref()?;
        if panel.radial_subwheel || panel.items.len() <= panel.page_size {
            return None;
        }
        let base_x = panel.list_x;
        let list_w = panel.list_width;
        let btn_w = 112.min((list_w - 118) / 2).max(76);
        let btn_h = 24;
        let gap = 6;
        let pad = 10;
        let top = panel.list_y + 8 + panel.page_size as i32 * ROW_HEIGHT + 3;
        let prev_enabled = panel.page > 0;
        let next_enabled = (panel.page + 1) * panel.page_size < panel.items.len();
        let (prev_left, next_left, label_left, label_right) = if rtl {
            let next_l = base_x + pad;
            let prev_l = next_l + btn_w + gap;
            let lbl_l = prev_l + btn_w + 8;
            let lbl_r = (base_x + list_w - 14).max(lbl_l);
            (prev_l, next_l, lbl_l, lbl_r)
        } else {
            let next_l = (base_x + list_w - pad - btn_w).max(base_x + 8);
            let prev_l = (next_l - gap - btn_w).max(base_x + 8);
            let lbl_l = base_x + 14;
            (prev_l, next_l, lbl_l, (prev_l - 8).max(lbl_l))
        };
        Some(PaginationGeometry {
            top,
            btn_h,
            btn_w,
            prev_left,
            prev_enabled,
            next_left,
            next_enabled,
            label_left,
            label_right,
        })
    }

    fn panel_pagination_dir(&self, rtl: bool) -> Option<PanelPagination> {
        let panel = self.panel.as_ref()?;
        let geom = self.panel_pagination_geometry(rtl)?;
        let total_pages = panel.items.len().div_ceil(panel.page_size);
        Some(PanelPagination {
            page_text: format!("{} / {total_pages}", panel.page + 1),
            label_left: geom.label_left,
            label_top: geom.top,
            label_right: geom.label_right,
            label_height: geom.btn_h,
            previous: PaginationButton {
                hit: PanelHit::Previous,
                label_key: "panel-prev",
                left: geom.prev_left,
                top: geom.top,
                width: geom.btn_w,
                height: geom.btn_h,
                enabled: geom.prev_enabled,
            },
            next: PaginationButton {
                hit: PanelHit::Next,
                label_key: "panel-next",
                left: geom.next_left,
                top: geom.top,
                width: geom.btn_w,
                height: geom.btn_h,
                enabled: geom.next_enabled,
            },
        })
    }

    fn panel_pagination(&self) -> Option<PanelPagination> {
        self.panel_pagination_dir(i18n::is_rtl())
    }

    fn subwheel_slot_count(&self) -> usize {
        let Some(panel) = self.panel.as_ref().filter(|p| p.radial_subwheel) else {
            return 0;
        };
        if panel.items.len() <= 8 {
            panel.items.len()
        } else {
            7
        }
    }

    fn subwheel_slot_hit_dir(&self, slot_index: usize, rtl: bool) -> Option<PanelHit> {
        let panel = self.panel.as_ref().filter(|p| p.radial_subwheel)?;
        if panel.items.len() <= 8 {
            let (id, _) = panel.items.get(slot_index)?;
            return (*id != 0).then_some(PanelHit::Item(slot_index));
        }
        let start = panel.page * panel.page_size;
        let next_enabled = (panel.page + 1) * panel.page_size < panel.items.len();
        let prev_enabled = panel.page > 0;
        match slot_index {
            0..=2 => {
                let idx = start + slot_index;
                panel
                    .items
                    .get(idx)
                    .and_then(|(id, _)| (*id != 0).then_some(PanelHit::Item(idx)))
            }
            3 => {
                if rtl {
                    prev_enabled.then_some(PanelHit::Previous)
                } else {
                    next_enabled.then_some(PanelHit::Next)
                }
            }
            4 => {
                if rtl {
                    next_enabled.then_some(PanelHit::Next)
                } else {
                    prev_enabled.then_some(PanelHit::Previous)
                }
            }
            5 | 6 => {
                let idx = start + (slot_index - 2);
                panel
                    .items
                    .get(idx)
                    .and_then(|(id, _)| (*id != 0).then_some(PanelHit::Item(idx)))
            }
            _ => None,
        }
    }

    fn subwheel_slots_dir(&self, rtl: bool) -> Vec<SubWheelSlot<'_>> {
        let Some(panel) = self.panel.as_ref().filter(|p| p.radial_subwheel) else {
            return Vec::new();
        };
        if panel.items.len() <= 8 {
            return panel
                .items
                .iter()
                .enumerate()
                .map(|(index, (id, label))| SubWheelSlot {
                    hit: PanelHit::Item(index),
                    label: SlotLabel::Slice(label.as_slice()),
                    enabled: *id != 0,
                })
                .collect();
        }
        let start = panel.page * panel.page_size;
        let next_enabled = (panel.page + 1) * panel.page_size < panel.items.len();
        let make_item = |offset: usize| {
            let index = start + offset;
            if let Some((id, label)) = panel.items.get(index) {
                SubWheelSlot {
                    hit: PanelHit::Item(index),
                    label: SlotLabel::Slice(label.as_slice()),
                    enabled: *id != 0,
                }
            } else {
                SubWheelSlot {
                    hit: PanelHit::Item(usize::MAX),
                    label: SlotLabel::Empty,
                    enabled: false,
                }
            }
        };
        let next_slot = SubWheelSlot {
            hit: PanelHit::Next,
            label: SlotLabel::Key("panel-next"),
            enabled: next_enabled,
        };
        let prev_slot = SubWheelSlot {
            hit: PanelHit::Previous,
            label: SlotLabel::Key("panel-prev"),
            enabled: panel.page > 0,
        };
        // 7-wedge symmetric paged sub-wheel: 5 items around top/sides;
        // bottom-right (index 3) and bottom-left (index 4) mirror for RTL reading order.
        let (bottom_right, bottom_left) = if rtl {
            (prev_slot, next_slot)
        } else {
            (next_slot, prev_slot)
        };
        vec![
            make_item(0),
            make_item(1),
            make_item(2),
            bottom_right,
            bottom_left,
            make_item(3),
            make_item(4),
        ]
    }

    fn subwheel_slots(&self) -> Vec<SubWheelSlot<'_>> {
        self.subwheel_slots_dir(i18n::is_rtl())
    }

    fn subwheel_page_text(&self) -> Option<String> {
        let panel = self.panel.as_ref().filter(|p| p.radial_subwheel)?;
        if panel.items.len() <= 8 {
            return None;
        }
        let total = panel.items.len().div_ceil(panel.page_size);
        Some(format!("{} / {total}", panel.page + 1))
    }

    fn panel_hit_dir(&self, x: i32, y: i32, rtl: bool) -> Option<PanelHit> {
        if self.panel_collapsing.is_some() {
            return None;
        }
        if self.is_radial_subwheel() {
            let count = self.subwheel_slot_count();
            if count == 0 {
                return None;
            }
            let (inner_r, outer_r) = self.active_wheel_radii();
            let scale = f64::from(self.dpi) / 96.0;
            let cx = f64::from(outer_r) * scale;
            let cy = f64::from(outer_r) * scale;
            let dx = f64::from(x) - cx;
            let dy = f64::from(y) - cy;
            let dist = dx.hypot(dy);
            let inner_px = f64::from(inner_r) * scale;
            let outer_px = f64::from(outer_r) * scale;
            if dist <= inner_px {
                return Some(PanelHit::Back);
            }
            if dist > outer_px {
                return None;
            }
            let step = std::f64::consts::TAU / count as f64;
            let angle = dx.atan2(-dy).rem_euclid(std::f64::consts::TAU);
            let index = (((angle + step * 0.5).rem_euclid(std::f64::consts::TAU)) / step).floor()
                as usize
                % count;
            return self.subwheel_slot_hit_dir(index, rtl);
        }
        if let Some(geom) = self.panel_pagination_geometry(rtl)
            && (self.px(geom.top)..self.px(geom.top + geom.btn_h)).contains(&y)
        {
            if geom.prev_enabled
                && (self.px(geom.prev_left)..self.px(geom.prev_left + geom.btn_w)).contains(&x)
            {
                return Some(PanelHit::Previous);
            }
            if geom.next_enabled
                && (self.px(geom.next_left)..self.px(geom.next_left + geom.btn_w)).contains(&x)
            {
                return Some(PanelHit::Next);
            }
        }
        self.panel_rows()
            .find_map(|(hit, _, left, top, width, enabled)| {
                (enabled
                    && (self.px(left)..self.px(left + width)).contains(&x)
                    && (self.px(top)..self.px(top + ROW_HEIGHT)).contains(&y))
                .then_some(hit)
            })
    }

    fn panel_hit(&self, x: i32, y: i32) -> Option<PanelHit> {
        self.panel_hit_dir(x, y, i18n::is_rtl())
    }

    pub(super) fn nchit(&self, hwnd: HWND, lp: LPARAM) -> Option<LRESULT> {
        if self.closing_until.is_some() {
            return Some(LRESULT(HTTRANSPARENT as isize));
        }
        if !self.is_circular() {
            return None;
        }
        let mut pt = POINT {
            x: i32::from((lp.0 & 0xffff) as i16),
            y: i32::from(((lp.0 >> 16) & 0xffff) as i16),
        };
        // SAFETY: Convert screen cursor coordinate into this owned window's client space.
        if !unsafe { ScreenToClient(hwnd, &mut pt) }.as_bool() {
            return None;
        }
        let (_, outer_r) = self.active_wheel_radii();
        let center = f64::from(outer_r) * f64::from(self.dpi) / 96.0;
        let dist = (f64::from(pt.x) - center).hypot(f64::from(pt.y) - center);
        (dist > center).then_some(LRESULT(HTTRANSPARENT as isize))
    }

    pub(super) fn take_for_menu(&mut self, hwnd: HWND) -> Option<Selection> {
        let selection = self.selection.take();
        self.hide(hwnd);
        selection
    }

    pub(super) fn refresh(&mut self, hwnd: HWND, selection: Option<Selection>) {
        // SAFETY: Called on the toolbar's owning thread with its live HWND.
        unsafe {
            if !menu::ENABLED.load(std::sync::atomic::Ordering::Relaxed) {
                self.hide(hwnd);
                return;
            }
            if self.panel_collapsing.is_some() {
                self.finish_panel_collapse(hwnd, false);
            }
            if self.panel.is_some() {
                // Dismiss stale open panels if the selection was cleared, edited, or switched
                // to a different text/window; only ignore identical re-notifications.
                let same_selection = selection.as_ref().is_some_and(|next| {
                    self.selection.as_ref().is_some_and(|old| {
                        old.source == next.source
                            && old.text == next.text
                            && GetForegroundWindow().0 as isize == next.source
                    })
                });
                if !same_selection {
                    self.hide(hwnd);
                }
                return;
            }
            let Some(selection) = selection.filter(|item| {
                item.at.elapsed() <= super::MAX_AGE
                    && GetForegroundWindow().0 as isize == item.source
            }) else {
                // Preserve a freshly opened empty-field caret popup briefly against trailing UIA
                // notifications (~350ms), then dismiss promptly as soon as the user starts typing.
                let keep_fresh_caret = self.selection.as_ref().is_some_and(|item| {
                    item.text.is_empty()
                        && GetForegroundWindow().0 as isize == item.source
                        && self
                            .opened_at
                            .is_some_and(|opened| opened.elapsed() < Duration::from_millis(350))
                });
                if !keep_fresh_caret {
                    self.hide(hwnd);
                }
                return;
            };
            if self.selection.as_ref().is_some_and(|old| {
                old.source == selection.source
                    && old.anchor == selection.anchor
                    && old.bounds == selection.bounds
                    && old.text == selection.text
                    && old.editable == selection.editable
                    && old.protected == selection.protected
                    && old.edit_target == selection.edit_target
            }) {
                if selection.keyboard_invoked && !self.keyboard_nav {
                    let _ = self.activate_keyboard_nav(hwnd);
                }
                return;
            }
            let monitor = MonitorFromPoint(selection.anchor, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let mut dpi = 96;
            let mut vertical = 96;
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                self.hide(hwnd);
                return;
            }
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical);
            use menu::Preference;
            self.layout = menu::toolbar_layout();
            self.content = Preference::Content.get();
            self.dpi = dpi as i32 * [100, 85, 115, 130, 72][Preference::Size.get().min(4)] / 100;
            self.actions.clear();
            self.enabled.clear();
            let has_text = !selection.text.is_empty();
            let uipi_blocked =
                selection.editable && super::foreground_is_uipi_blocked(selection.source);
            let editable_for_ui = selection.editable && !uipi_blocked;
            let has_clipboard_text = IsClipboardFormatAvailable(13).is_ok();
            let has_paste_history =
                super::clipboard_history::available_for_toolbar(has_clipboard_text);
            let has_searches = menu::enabled_search_count() > 0;
            let has_translates = menu::effective_translate_count() > 0;
            let has_transforms = menu::selected_transform_count() > 0;
            let has_more = has_text && !menu::panel_items(4, &selection, false).is_empty();
            let visible_mask: u8 = (0..ACTIONS.len())
                .fold(0, |mask, idx| mask | (u8::from(menu::visible(idx)) << idx));
            let (resolved_actions, resolved_enabled) = resolve_selection_actions(
                visible_mask,
                has_text,
                editable_for_ui,
                selection.protected,
                has_clipboard_text,
                has_paste_history,
                has_searches,
                has_translates,
                has_transforms,
                has_more,
            );
            self.actions = resolved_actions;
            self.enabled = resolved_enabled;
            if self.actions.is_empty() {
                self.hide(hwnd);
                return;
            }
            let (width, height) = self.logical_size();
            if width <= 0 || height <= 0 {
                self.hide(hwnd);
                return;
            }
            let work = info.rcWork;
            self.dpi = self
                .dpi
                .min((work.right - work.left) * 96 / width)
                .min((work.bottom - work.top) * 96 / height)
                .max(1);
            let (width, height) = (self.px(width), self.px(height));
            if work.right - work.left < width || work.bottom - work.top < height {
                self.hide(hwnd);
                return;
            }
            let mut cursor_pt = POINT::default();
            let cursor = GetCursorPos(&mut cursor_pt).is_ok().then_some(cursor_pt);
            let (x, y) = toolbar_anchor_pos(
                selection.anchor,
                selection.bounds,
                cursor,
                width,
                height,
                work,
                self.is_vertical(),
                i18n::is_rtl(),
                AnchorMetrics {
                    gap_above: self.px(10),
                    gap_below: self.px(12),
                    gap_side: self.px(22),
                    cursor_gap: self.px(26),
                    align_y: self.px(24),
                },
            );
            let keyboard_invoked = selection.keyboard_invoked;
            self.copied_until = None;
            self.keyboard_nav = keyboard_invoked;
            self.hover = if keyboard_invoked {
                self.enabled.first().copied()
            } else {
                None
            };
            self.pressed = None;
            let now = Instant::now();
            self.deadline = Some(now + VISIBLE);
            self.selection = Some(selection);
            self.theme_changed(hwnd, false);
            if self.glass.is_none() {
                // WS_EX_NOREDIRECTIONBITMAP discards GDI output; never show an invisible
                // HWND_TOPMOST popup that would silently intercept pointer clicks.
                self.hide_immediate(hwnd);
                return;
            }
            self.update_window_frame(hwnd, width, height);
            let was_closing = self.closing_until.take().is_some();
            if was_closing {
                let _ = KillTimer(Some(hwnd), CLOSE_TIMER);
            }
            set_click_through(hwnd, false);
            let opening = !IsWindowVisible(hwnd).as_bool() || was_closing;
            if opening {
                self.opened_at = Some(now);
            }
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE,
            );
            // Draw into the resized DirectComposition surface before making the popup visible so
            // transitioning from a smaller to a larger wheel never flashes a stale frame.
            self.redraw(hwnd);
            if self.glass.is_none() {
                return;
            }
            if opening {
                if let Some(glass) = self.glass.as_ref() {
                    if crate::ui_common::animations_enabled() {
                        let _ = glass.animate_open(width, height, self.is_vertical());
                    } else {
                        glass.reset_visual_transform();
                    }
                }
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            set_visible_toolbar(Some(hwnd));
            self.sync_hotkeys(hwnd, true, self.keyboard_nav);
            let _ = SetTimer(Some(hwnd), IDLE_TIMER, 100, None);
        }
    }

    pub(super) fn tick(&mut self, hwnd: HWND, timer_id: usize) {
        let now = Instant::now();
        if timer_id == CLOSE_TIMER {
            if self.closing_until.is_some() {
                self.hide_immediate(hwnd);
            }
            return;
        }
        if timer_id == PANEL_COLLAPSE_TIMER {
            if let Some((_, radial)) = self.panel_collapsing {
                self.finish_panel_collapse(hwnd, radial);
            }
            return;
        }
        if let Some((until, radial)) = self.panel_collapsing
            && now >= until
        {
            self.finish_panel_collapse(hwnd, radial);
        }
        if let Some(until) = self.closing_until {
            if now >= until {
                self.hide_immediate(hwnd);
            }
            return;
        }
        // SAFETY: GetForegroundWindow only reads the current foreground identity.
        let foreground = unsafe { GetForegroundWindow() }.0 as isize;
        if self
            .selection
            .as_ref()
            .is_none_or(|item| item.source != foreground)
            || self.should_idle_expire(now)
        {
            self.hide(hwnd);
        } else if self.expire_confirmation(now) {
            // SAFETY: hwnd is the live toolbar window.
            self.redraw(hwnd);
        }
    }

    pub(super) fn pointer(&mut self, hwnd: HWND, message: u32, position: LPARAM) {
        if self.closing_until.is_some() || self.panel_collapsing.is_some() {
            return;
        }
        let x = (position.0 as u16) as i16 as i32;
        let y = ((position.0 >> 16) as u16) as i16 as i32;
        let hit = self.hit(x, y);
        let panel_hit = self.panel_hit(x, y);
        // SAFETY: Input messages and mouse tracking belong to the live toolbar window.
        unsafe {
            match message {
                WM_MOUSEMOVE => {
                    self.deadline = Some(
                        Instant::now()
                            + if self.panel.is_some() {
                                PANEL_VISIBLE
                            } else {
                                VISIBLE
                            },
                    );
                    let changed = self.panel.as_mut().is_some_and(|panel| {
                        let changed = panel.hover != panel_hit;
                        panel.hover = panel_hit;
                        changed
                    });
                    if self.hover != hit || changed {
                        self.hover = hit;
                        self.redraw(hwnd);
                    }
                    if !self.tracking_mouse {
                        let mut track = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        self.tracking_mouse = TrackMouseEvent(&mut track).is_ok();
                    }
                }
                WM_MOUSELEAVE => {
                    self.tracking_mouse = false;
                    self.deadline = Some(
                        Instant::now()
                            + if self.panel.is_some() {
                                PANEL_VISIBLE
                            } else {
                                VISIBLE
                            },
                    );
                    if !self.keyboard_nav {
                        self.hover = None;
                        if let Some(panel) = self.panel.as_mut() {
                            panel.hover = None;
                        }
                    }
                    self.pressed = None;
                    if let Some(panel) = self.panel.as_mut() {
                        panel.pressed = None;
                    }
                    self.redraw(hwnd);
                }
                WM_LBUTTONDOWN => {
                    if self.click_guard_active(Instant::now()) {
                        self.pressed = None;
                        if let Some(panel) = self.panel.as_mut() {
                            panel.pressed = None;
                        }
                        return;
                    }
                    self.pressed = hit;
                    if let Some(panel) = self.panel.as_mut() {
                        panel.pressed = panel_hit;
                    }
                }
                WM_LBUTTONUP => {
                    let panel_action = self.panel.as_mut().and_then(|panel| {
                        let row = panel.pressed.take().filter(|row| Some(*row) == panel_hit)?;
                        Some((panel.kind, row))
                    });
                    if let Some((kind, row)) = panel_action {
                        self.execute_panel_hit(hwnd, kind, row);
                        return;
                    }
                    if let Some(action) = self.pressed.take()
                        && Some(action) == hit
                        && (self.panel.is_some()
                            || self.deadline.is_some_and(|end| Instant::now() < end))
                    {
                        self.execute_action(hwnd, action);
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) fn update_theme(&mut self, hwnd: HWND) {
        self.glass_retry_after = None;
        if self.selection.is_some() {
            self.theme_changed(hwnd, true);
            self.redraw(hwnd);
        }
    }

    pub(super) fn reset_graphics(&mut self, hwnd: HWND) {
        // Dismiss any active popup so a display/DPI/session change never strands it at stale
        // coordinates or outdated monitor scaling.
        self.hide_immediate(hwnd);
        if let Some(surface) = self.glass.take() {
            surface.detach();
        }
        self.glass_retry_after = None;
    }

    pub(super) fn shutdown(&mut self, hwnd: HWND) {
        self.hide_immediate(hwnd);
        if let Some(surface) = self.glass.take() {
            surface.detach();
        }
    }

    fn theme_changed(&mut self, hwnd: HWND, update_frame: bool) {
        // SAFETY: DWM receives pointers to correctly sized attributes and margins.
        unsafe {
            self.high_contrast = crate::ui_common::high_contrast_enabled();
            self.transparent = glass::transparency_enabled();
            let set = |key, value: i32| {
                DwmSetWindowAttribute(hwnd, key, (&value as *const i32).cast(), 4)
            };
            self.light = menu::light_surface();
            let _ = set(
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                i32::from(!self.high_contrast && !self.light),
            );
            // The popup is created with WS_EX_NOREDIRECTIONBITMAP so DWM never allocates a GDI
            // redirection bitmap behind the circular wheel; Composition handles every theme,
            // including High Contrast and WARP software fallback.
            if self.glass.is_none()
                && self
                    .glass_retry_after
                    .is_none_or(|until| Instant::now() >= until)
            {
                match glass::Glass::new(hwnd) {
                    Ok(surface) => {
                        self.glass = Some(surface);
                        self.glass_retry_after = None;
                    }
                    Err(_) => {
                        self.glass_retry_after = Some(Instant::now() + Duration::from_secs(2));
                    }
                }
            }
            if self.glass.is_none() {
                crate::ui_common::clear_system_backdrop(hwnd);
            }
            if update_frame {
                let mut rect = RECT::default();
                if GetClientRect(hwnd, &mut rect).is_ok() {
                    self.update_window_frame(hwnd, rect.right - rect.left, rect.bottom - rect.top);
                }
            }
        }
    }

    fn update_window_frame(&self, hwnd: HWND, width: i32, height: i32) {
        let using_comp = self.glass.is_some();
        let circular = self.is_circular();
        // SAFETY: Updates DWM frame attributes and region solely on our owned popup HWND.
        unsafe {
            let corner = if using_comp || circular {
                DWMWCP_DONOTROUND.0
            } else {
                DWMWCP_ROUND.0
            };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&corner as *const i32).cast(),
                size_of::<i32>() as u32,
            );
            let border: u32 = if using_comp || circular {
                DWMWA_COLOR_NONE
            } else {
                DWMWA_COLOR_DEFAULT
            };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                (&border as *const u32).cast(),
                size_of::<u32>() as u32,
            );
            if circular && width > 0 && height > 0 {
                // Clip OS hit-testing to the wheel disk so clicks in the 4 transparent corners
                // pass through to external apps underneath (HTTRANSPARENT only works same-thread).
                let region = CreateEllipticRgn(0, 0, width + 1, height + 1);
                if !region.is_invalid() && SetWindowRgn(hwnd, Some(region), false) == 0 {
                    let _ = DeleteObject(region.into());
                }
            } else {
                SetWindowRgn(hwnd, None, false);
            }
        }
    }

    fn redraw(&mut self, hwnd: HWND) {
        let mut draw_ok = false;
        let mut failed_comp = false;
        // SAFETY: The toolbar owns hwnd. Its Composition resources are bound to this thread.
        unsafe {
            let mut bounds = RECT::default();
            if let Some(mut surface) = self.glass.take() {
                if GetClientRect(hwnd, &mut bounds).is_ok() {
                    if surface.draw(self, bounds.right, bounds.bottom).is_ok() {
                        self.glass = Some(surface);
                        draw_ok = true;
                    } else {
                        surface.detach();
                        // Attempt one immediate DirectComposition rebuild (including WARP fallback)
                        // so GPU TDR / display resets recover visibly on WS_EX_NOREDIRECTIONBITMAP.
                        if let Ok(mut rebuilt) = glass::Glass::new(hwnd) {
                            if rebuilt.draw(self, bounds.right, bounds.bottom).is_ok() {
                                self.glass = Some(rebuilt);
                                self.glass_retry_after = None;
                                draw_ok = true;
                            } else {
                                rebuilt.detach();
                                failed_comp = true;
                            }
                        } else {
                            failed_comp = true;
                        }
                    }
                } else {
                    self.glass = Some(surface);
                }
            } else {
                failed_comp = true;
            }
        }
        if draw_ok {
            return;
        }
        if failed_comp {
            self.glass_retry_after = Some(Instant::now() + Duration::from_secs(2));
            // Never keep an invisible WS_EX_NOREDIRECTIONBITMAP popup shown when Composition failed.
            self.hide_immediate(hwnd);
        }
    }

    pub(super) fn paint(&self, hwnd: HWND) {
        // SAFETY: WS_EX_NOREDIRECTIONBITMAP windows are rendered exclusively by DirectComposition
        // (and hidden if Composition is unavailable), so WM_PAINT only validates the update region.
        unsafe {
            let mut paint = PAINTSTRUCT::default();
            let _ = BeginPaint(hwnd, &mut paint);
            let _ = EndPaint(hwnd, &paint);
        }
    }

    fn confirm_copy(&mut self, now: Instant) {
        self.copied_until = Some(now + CONFIRM);
        self.deadline = Some(now + VISIBLE);
    }

    fn expire_confirmation(&mut self, now: Instant) -> bool {
        if self.copied_until.is_some_and(|until| now >= until) {
            self.copied_until = None;
            return true;
        }
        false
    }

    fn is_wheel(&self) -> bool {
        self.layout == menu::ToolbarLayout::Radial && self.actions.len() > 1
    }

    pub(super) fn is_vertical(&self) -> bool {
        self.layout.is_vertical()
    }

    pub(super) fn is_vertical_list(&self) -> bool {
        self.layout == menu::ToolbarLayout::VerticalList
    }

    fn is_radial_subwheel(&self) -> bool {
        self.panel
            .as_ref()
            .is_some_and(|panel| panel.radial_subwheel)
    }

    fn is_circular(&self) -> bool {
        self.is_wheel()
            && self
                .panel
                .as_ref()
                .is_none_or(|panel| panel.radial_subwheel)
    }

    fn bar_cell_size(&self) -> (i32, i32) {
        match self.layout {
            menu::ToolbarLayout::VerticalList => match self.content {
                1 => (44, 38),
                2 => (132, 32),
                _ => (148, 34),
            },
            menu::ToolbarLayout::VerticalStack => match self.content {
                1 => (48, 46),
                2 => (84, 36),
                _ => (76, 56),
            },
            menu::ToolbarLayout::Horizontal | menu::ToolbarLayout::Radial => match self.content {
                1 => (48, 48),
                2 => (76, 44),
                _ => (76, 64),
            },
        }
    }

    fn wheel_radii(&self) -> (f32, f32) {
        wheel_radii_for_content(self.actions.len(), self.content)
    }

    fn active_wheel_radii(&self) -> (f32, f32) {
        let (main_in, main_out) = self.wheel_radii();
        if let Some(panel) = self.panel.as_ref().filter(|p| p.radial_subwheel) {
            let slots = if panel.items.len() > 8 {
                7
            } else {
                panel.items.len().max(2)
            };
            let (_, sub_out) = wheel_radii_for(slots);
            let outer_r = main_out.max(sub_out);
            let inner_r = (outer_r * 0.33).round();
            (inner_r, outer_r)
        } else {
            (main_in, main_out)
        }
    }

    fn wheel_center(&self) -> (f32, f32) {
        let (_, outer_r) = self.active_wheel_radii();
        (outer_r, outer_r)
    }

    fn panel_action(&self) -> Option<Action> {
        self.panel.as_ref().and_then(|panel| match panel.kind {
            1 => Some(Action::Search),
            2 => Some(Action::Translate),
            3 => Some(Action::Transform),
            4 => Some(Action::More),
            5 => Some(Action::PasteHistory),
            _ => None,
        })
    }

    pub(super) fn panel_divider(&self) -> Option<PanelDivider> {
        let panel = self.panel.as_ref().filter(|p| !p.radial_subwheel)?;
        if panel.side_attached {
            Some(PanelDivider::Vertical(if panel.list_x > panel.toolbar_x {
                panel.list_x as f32 + 0.5
            } else {
                panel.toolbar_x as f32 - 0.5
            }))
        } else {
            Some(PanelDivider::Horizontal(
                if panel.list_y > panel.toolbar_y {
                    panel.list_y as f32 + 0.5
                } else {
                    panel.toolbar_y as f32 - 0.5
                },
            ))
        }
    }

    fn logical_size(&self) -> (i32, i32) {
        if self.is_wheel() {
            let (_, outer_r) = self.wheel_radii();
            let diameter = (outer_r * 2.0).round() as i32;
            (diameter, diameter)
        } else if self.is_vertical() {
            let (cell_w, cell_h) = self.bar_cell_size();
            (12 + cell_w, 12 + cell_h * self.actions.len() as i32)
        } else {
            let (cell_w, cell_h) = self.bar_cell_size();
            (16 + cell_w * self.actions.len() as i32, cell_h)
        }
    }

    fn cell_rect_dir(&self, index: usize, rtl: bool) -> (i32, i32, i32, i32) {
        if self.is_vertical() {
            let (cell_w, cell_h) = self.bar_cell_size();
            let base_x = self.panel.as_ref().map_or(0, |p| p.toolbar_x);
            let base_y = self.panel.as_ref().map_or(0, |p| p.toolbar_y);
            return (
                base_x + 6,
                base_y + 6 + cell_h * index as i32,
                cell_w,
                cell_h,
            );
        }
        if !self.is_wheel() {
            let (cell_w, cell_h) = self.bar_cell_size();
            let top = self.panel.as_ref().map_or(0, |p| p.toolbar_y);
            let left = if rtl {
                let container_w = self
                    .panel
                    .as_ref()
                    .filter(|p| !p.radial_subwheel)
                    .map_or_else(|| 16 + cell_w * self.actions.len() as i32, |p| p.width);
                container_w - 8 - cell_w * (index as i32 + 1)
            } else {
                8 + cell_w * index as i32
            };
            return (left, top, cell_w, cell_h);
        }
        let angle = std::f64::consts::TAU * index as f64 / self.actions.len() as f64;
        let (inner_r, outer_r) = self.wheel_radii();
        let radius = f64::from(inner_r + (outer_r - inner_r) * 0.54);
        let (cx, cy) = self.wheel_center();
        let (sin, cos) = angle.sin_cos();
        (
            (f64::from(cx) + sin * radius).round() as i32 - 38,
            (f64::from(cy) - cos * radius).round() as i32 - 31,
            76,
            62,
        )
    }

    fn cell_rect(&self, index: usize) -> (i32, i32, i32, i32) {
        self.cell_rect_dir(index, i18n::is_rtl())
    }

    fn hit_dir(&self, x: i32, y: i32, rtl: bool) -> Option<Action> {
        if self.is_radial_subwheel() {
            return None;
        }
        if self.is_wheel() {
            let (inner_r, outer_r) = self.wheel_radii();
            let (cx_f, cy_f) = self.wheel_center();
            let cx = f64::from(cx_f) * f64::from(self.dpi) / 96.0;
            let cy = f64::from(cy_f) * f64::from(self.dpi) / 96.0;
            let dx = f64::from(x) - cx;
            let dy = f64::from(y) - cy;
            let dist = dx.hypot(dy);
            let inner_px = f64::from(inner_r) * f64::from(self.dpi) / 96.0;
            let outer_px = f64::from(outer_r) * f64::from(self.dpi) / 96.0;
            if dist < inner_px || dist > outer_px {
                return None;
            }
            let count = self.actions.len();
            let step = std::f64::consts::TAU / count as f64;
            let angle = dx.atan2(-dy).rem_euclid(std::f64::consts::TAU);
            let index = (((angle + step * 0.5).rem_euclid(std::f64::consts::TAU)) / step).floor()
                as usize
                % count;
            let action = *self.actions.get(index)?;
            return self.enabled.contains(&action).then_some(action);
        }
        self.actions
            .iter()
            .copied()
            .enumerate()
            .find_map(|(index, action)| {
                let (left, top, cell_w, cell_h) = self.cell_rect_dir(index, rtl);
                let inset = if self.is_vertical() {
                    1
                } else if cell_h >= 60 {
                    5
                } else {
                    4
                };
                ((self.px(left)..self.px(left + cell_w)).contains(&x)
                    && (self.px(top + inset)..self.px(top + cell_h - inset)).contains(&y)
                    && self.enabled.contains(&action))
                .then_some(action)
            })
    }

    fn hit(&self, x: i32, y: i32) -> Option<Action> {
        self.hit_dir(x, y, i18n::is_rtl())
    }

    fn px(&self, dip: i32) -> i32 {
        dip * self.dpi / 96
    }

    fn should_idle_expire(&self, now: Instant) -> bool {
        !self.tracking_mouse && self.deadline.is_some_and(|deadline| now >= deadline)
    }

    fn click_guard_active(&self, now: Instant) -> bool {
        self.opened_at
            .is_some_and(|opened| now.saturating_duration_since(opened) < CLICK_GUARD)
    }

    pub(super) fn hide_immediate_public(&mut self, hwnd: HWND) {
        self.hide_immediate(hwnd);
    }

    fn hide(&mut self, hwnd: HWND) {
        self.selection = None;
        if let Some(panel) = self.panel.take() {
            self.dpi = panel.original_dpi;
        }
        self.panel_collapsing = None;
        self.hover = None;
        self.pressed = None;
        self.tracking_mouse = false;
        self.keyboard_nav = false;
        set_visible_toolbar(None);
        self.sync_hotkeys(hwnd, false, false);
        self.opened_at = None;
        self.deadline = None;
        self.copied_until = None;
        // SAFETY: Timers and visibility belong strictly to our owned popup HWND.
        unsafe {
            let _ = KillTimer(Some(hwnd), IDLE_TIMER);
            let _ = KillTimer(Some(hwnd), PANEL_COLLAPSE_TIMER);
            if IsWindowVisible(hwnd).as_bool() && crate::ui_common::animations_enabled() {
                if self.closing_until.is_none() {
                    if let Some(glass) = self.glass.as_ref() {
                        let mut rc = RECT::default();
                        let (w, h) = if GetClientRect(hwnd, &mut rc).is_ok() {
                            (rc.right - rc.left, rc.bottom - rc.top)
                        } else {
                            (1, 1)
                        };
                        if glass.animate_close(w, h, self.is_vertical()).is_ok() {
                            // Make the fading topmost window click-through across processes so
                            // clicks/drags/scrolls underneath are never swallowed during fade-out.
                            set_click_through(hwnd, true);
                            self.closing_until = Some(
                                Instant::now() + Duration::from_millis(u64::from(CLOSE_FADE_MS)),
                            );
                            let _ = SetTimer(Some(hwnd), CLOSE_TIMER, CLOSE_FADE_MS, None);
                            return;
                        }
                    }
                } else {
                    return;
                }
            }
        }
        self.hide_immediate(hwnd);
    }

    fn hide_immediate(&mut self, hwnd: HWND) {
        self.selection = None;
        if let Some(panel) = self.panel.take() {
            self.dpi = panel.original_dpi;
        }
        self.panel_collapsing = None;
        self.hover = None;
        self.pressed = None;
        self.tracking_mouse = false;
        self.keyboard_nav = false;
        set_visible_toolbar(None);
        self.sync_hotkeys(hwnd, false, false);
        self.opened_at = None;
        self.deadline = None;
        self.copied_until = None;
        self.closing_until = None;
        // SAFETY: The timers and window are owned by this UI thread.
        unsafe {
            set_click_through(hwnd, false);
            let _ = KillTimer(Some(hwnd), IDLE_TIMER);
            let _ = KillTimer(Some(hwnd), CLOSE_TIMER);
            let _ = KillTimer(Some(hwnd), PANEL_COLLAPSE_TIMER);
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        if let Some(glass) = self.glass.as_ref() {
            glass.reset_visual_transform();
        }
    }
}

fn panel_anchor_x(original: RECT, pixel_width: i32, work: RECT, rtl: bool) -> i32 {
    let preferred = if rtl {
        original.right - pixel_width
    } else {
        original.left
    };
    preferred.clamp(work.left, work.right - pixel_width)
}

fn side_panel_anchor_x(
    original: RECT,
    toolbar_w_px: i32,
    list_w_px: i32,
    work: RECT,
    rtl: bool,
) -> (i32, bool) {
    let total_w_px = toolbar_w_px + list_w_px;
    let fits_right = original.left + total_w_px <= work.right;
    let fits_left = original.right - total_w_px >= work.left;
    let panel_on_right = if rtl {
        !fits_left && fits_right
    } else {
        fits_right || !fits_left
    };
    let preferred_x = if panel_on_right {
        original.left
    } else {
        original.right - total_w_px
    };
    (
        preferred_x.clamp(work.left, work.right - total_w_px),
        panel_on_right,
    )
}

#[derive(Clone, Copy)]
struct AnchorMetrics {
    gap_above: i32,
    gap_below: i32,
    gap_side: i32,
    cursor_gap: i32,
    align_y: i32,
}

#[allow(clippy::too_many_arguments)]
fn toolbar_anchor_pos(
    anchor: POINT,
    bounds: RECT,
    cursor: Option<POINT>,
    width: i32,
    height: i32,
    work: RECT,
    vertical: bool,
    rtl: bool,
    m: AnchorMetrics,
) -> (i32, i32) {
    let sel_left = bounds.left.min(anchor.x);
    let sel_right = bounds.right.max(anchor.x);
    let sel_top = bounds.top.min(anchor.y);
    let sel_bottom = bounds.bottom.max(anchor.y.saturating_add(16));
    if vertical {
        let mut y = sel_top
            .saturating_sub(m.align_y)
            .clamp(work.top, work.bottom - height);
        let cursor_near = |cand_x: i32, cand_y: i32| -> bool {
            cursor.is_some_and(|pt| {
                pt.x >= cand_x.saturating_sub(m.cursor_gap)
                    && pt.x <= cand_x.saturating_add(width + m.cursor_gap)
                    && pt.y >= cand_y.saturating_sub(m.gap_above)
                    && pt.y <= cand_y.saturating_add(height + m.gap_above)
            })
        };
        let mut right_x = sel_right.saturating_add(m.gap_side);
        if cursor_near(right_x, y)
            && let Some(pt) = cursor
        {
            right_x = right_x.max(pt.x.saturating_add(m.cursor_gap));
        }
        let mut left_x = sel_left.saturating_sub(width + m.gap_side);
        if cursor_near(left_x, y)
            && let Some(pt) = cursor
        {
            left_x = left_x.min(pt.x.saturating_sub(width + m.cursor_gap));
        }
        let fits_right = right_x <= work.right - width;
        let fits_left = left_x >= work.left;
        let x = if rtl {
            if fits_left {
                left_x
            } else if fits_right {
                right_x
            } else {
                anchor
                    .x
                    .saturating_sub(width / 2)
                    .clamp(work.left, work.right - width)
            }
        } else if fits_right {
            right_x
        } else if fits_left {
            left_x
        } else {
            anchor
                .x
                .saturating_sub(width / 2)
                .clamp(work.left, work.right - width)
        };
        // Last-resort vertical escape when neither horizontal side fits (e.g. full-width line).
        if cursor_near(x, y)
            && let Some(pt) = cursor
        {
            let below = sel_bottom.max(pt.y).saturating_add(m.gap_below);
            let above = sel_top.min(pt.y).saturating_sub(height + m.gap_above);
            if below <= work.bottom - height {
                y = below;
            } else if above >= work.top {
                y = above;
            }
        }
        return (x, y);
    }
    let above = sel_top.saturating_sub(height + m.gap_above);
    let below = sel_bottom.saturating_add(m.gap_below);
    let preferred_y = if above >= work.top {
        above
    } else if below <= work.bottom - height {
        below
    } else {
        anchor.y.saturating_sub(height / 2)
    };
    let mut y = preferred_y.clamp(work.top, work.bottom - height);
    let mut x = anchor
        .x
        .saturating_sub(width / 2)
        .clamp(work.left, work.right - width);
    // Avoid spawning Horizontal or Radial layouts directly underneath an active selection pointer
    // (e.g., upward drags, double/triple clicks near the top of the screen, or tall blocks), while
    // leaving keyboard-triggered selections with a parked far-away cursor anchored at the text.
    if let Some(pt) = cursor {
        let pad = m.gap_above.max(8);
        let cursor_near_selection = pt.x >= sel_left.saturating_sub(width + 120)
            && pt.x <= sel_right.saturating_add(width + 120)
            && pt.y >= sel_top.saturating_sub(height + 120)
            && pt.y <= sel_bottom.saturating_add(height + 120);
        let overlaps = |cx: i32, cy: i32| -> bool {
            pt.x >= cx.saturating_sub(pad)
                && pt.x <= cx.saturating_add(width + pad)
                && pt.y >= cy.saturating_sub(pad)
                && pt.y <= cy.saturating_add(height + pad)
        };
        if cursor_near_selection && overlaps(x, y) {
            let alt_below = sel_bottom.max(pt.y).saturating_add(m.gap_below);
            let alt_above = sel_top.min(pt.y).saturating_sub(height + m.gap_above);
            if alt_below <= work.bottom - height && !overlaps(x, alt_below) {
                y = alt_below;
            } else if alt_above >= work.top && !overlaps(x, alt_above) {
                y = alt_above;
            } else {
                let right_x = pt.x.saturating_add(m.cursor_gap);
                let left_x = pt.x.saturating_sub(width + m.cursor_gap);
                if right_x <= work.right - width {
                    x = right_x;
                } else if left_x >= work.left {
                    x = left_x;
                }
            }
        }
    }
    (x, y)
}

fn wheel_radii_for_content(count: usize, content: usize) -> (f32, f32) {
    let count = count.max(2) as f64;
    let angle = std::f64::consts::PI / count;
    let (min_arc_w, min_mid_r) = match content {
        1 => (32.0, 62.0_f32),
        2 => (40.0, 66.0_f32),
        _ => (42.0, 74.0_f32),
    };
    let mid_r = ((min_arc_w / angle.sin()).ceil() as f32).max(min_mid_r);
    let outer_r = (mid_r / 0.68).round();
    // Keep the center hub wide enough (>= 55 DIP text box) to display hovered action labels
    // clearly even in compact 2-4 slice icon-only wheels.
    let inner_r = (outer_r * 0.33).round().max(35.0);
    (inner_r, outer_r)
}

fn wheel_radii_for(count: usize) -> (f32, f32) {
    wheel_radii_for_content(count, 0)
}

#[allow(clippy::too_many_arguments)]
fn resolve_selection_actions(
    visible_mask: u8,
    has_text: bool,
    editable: bool,
    protected: bool,
    has_clipboard_text: bool,
    has_paste_history: bool,
    has_searches: bool,
    has_translates: bool,
    has_transforms: bool,
    has_more: bool,
) -> (Vec<Action>, Vec<Action>) {
    let candidates = if has_text {
        &ACTIONS[..]
    } else {
        &ACTIONS[..4]
    };
    let mut actions = Vec::with_capacity(candidates.len() + 1);
    let mut enabled = Vec::with_capacity(candidates.len() + 1);
    for (index, action) in candidates.iter().copied().enumerate() {
        let is_visible = (visible_mask & (1_u8 << index)) != 0;
        if is_visible && (!protected || matches!(action, Action::Paste | Action::Delete)) {
            if (action == Action::Search && !has_searches)
                || (action == Action::Translate && !has_translates)
                || (action == Action::Transform && !has_transforms)
                || (action == Action::More && !has_more)
            {
                if has_text {
                    actions.push(action);
                }
            } else if action_available(action, has_text, editable, has_clipboard_text)
                || (protected && action == Action::Delete)
            {
                enabled.push(action);
                actions.push(action);
            }
        }
        // Keep Clipboard History visible on editable fields whenever opt-in history is enabled,
        // even if the user chose to hide the standard Paste button from Visible Actions.
        if action == Action::Paste && editable && !protected && has_paste_history {
            enabled.push(Action::PasteHistory);
            actions.push(Action::PasteHistory);
        }
    }
    (actions, enabled)
}

fn action_available(action: Action, has_text: bool, editable: bool, clipboard_text: bool) -> bool {
    match action {
        Action::Paste => editable && clipboard_text,
        Action::PasteHistory => editable,
        Action::Copy | Action::Search | Action::Translate | Action::Transform | Action::More => {
            has_text
        }
        Action::Cut | Action::Delete => editable && has_text,
    }
}

pub(super) fn icon_paths(action: Action, confirmed: bool) -> &'static [&'static [(i32, i32)]] {
    match (action, confirmed) {
        (_, true) => &[&[(3, 10), (8, 15), (17, 5)]],
        (Action::Cut, _) => &[
            &[(4, 4), (17, 16)],
            &[(16, 4), (6, 13)],
            &[(6, 13), (3, 12), (1, 15), (3, 18), (6, 17), (6, 13)],
        ],
        (Action::Copy, _) => &[
            &[(7, 7), (17, 7), (17, 17), (7, 17), (7, 7)],
            &[(4, 13), (3, 13), (3, 3), (13, 3), (13, 4)],
        ],
        (Action::Paste, _) => &[
            &[(6, 5), (4, 5), (4, 18), (16, 18), (16, 5), (14, 5)],
            &[(7, 3), (13, 3), (13, 7), (7, 7), (7, 3)],
            &[(7, 11), (13, 11)],
            &[(7, 14), (12, 14)],
        ],
        (Action::PasteHistory, _) => &[
            // Rewind arrow + clock circle + hands
            &[
                (4, 8),
                (6, 5),
                (10, 3),
                (14, 4),
                (17, 8),
                (17, 13),
                (14, 16),
                (9, 17),
                (5, 14),
            ],
            &[(3, 4), (4, 8), (8, 7)],
            &[(10, 6), (10, 10), (13, 12)],
        ],
        (Action::Search, _) => &[
            &[
                (11, 4),
                (6, 4),
                (3, 7),
                (3, 11),
                (6, 14),
                (11, 14),
                (14, 11),
                (14, 7),
                (11, 4),
            ],
            &[(13, 13), (18, 18)],
        ],
        (Action::Translate, _) => &[
            &[(2, 5), (11, 5)],
            &[(6, 2), (6, 5)],
            &[(3, 8), (10, 14)],
            &[(10, 5), (8, 10), (3, 14)],
            &[(11, 17), (15, 8), (19, 17)],
            &[(13, 13), (17, 13)],
        ],
        (Action::Transform, _) => &[&[(3, 7), (17, 7), (13, 3)], &[(17, 13), (3, 13), (7, 17)]],
        (Action::More, _) => &[
            &[(3, 3), (8, 3), (8, 8), (3, 8), (3, 3)],
            &[(12, 3), (17, 3), (17, 8), (12, 8), (12, 3)],
            &[(3, 12), (8, 12), (8, 17), (3, 17), (3, 12)],
            &[(12, 12), (17, 12), (17, 17), (12, 17), (12, 12)],
        ],
        (Action::Delete, _) => &[
            &[(3, 6), (17, 6)],
            &[(5, 7), (6, 17), (14, 17), (15, 7)],
            &[(8, 6), (8, 3), (12, 3), (12, 6)],
            &[(9, 9), (9, 14)],
            &[(12, 9), (12, 14)],
        ],
    }
}

pub(super) fn attribute_allows_editing(value: &VARIANT) -> bool {
    // SAFETY: windows::Win32::System::Variant::VARIANT::drop owns VariantClear on scope exit.
    unsafe {
        value.Anonymous.Anonymous.vt == VT_BOOL
            && VariantToBoolean(value).is_ok_and(|readonly| !readonly.as_bool())
    }
}

pub(super) fn send_edit(action: Action, source: isize) -> bool {
    let key = match action {
        Action::Cut => VK_X,
        Action::Paste => VK_V,
        Action::Delete => VK_DELETE,
        _ => return false,
    };
    let stroke = |vk, flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let key_flags = if action == Action::Delete {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYBD_EVENT_FLAGS(0)
    };
    let inputs = [
        stroke(VK_CONTROL, KEYBD_EVENT_FLAGS(0)),
        stroke(key, key_flags),
        stroke(key, key_flags | KEYEVENTF_KEYUP),
        stroke(VK_CONTROL, KEYEVENTF_KEYUP),
    ];
    let sequence = if action == Action::Delete {
        &inputs[1..3]
    } else {
        &inputs
    };
    dispatch_input(sequence, source)
}

fn next_utf16_chunk(remaining: &[u16], max_units: usize) -> (&[u16], &[u16]) {
    if remaining.len() <= max_units {
        return (remaining, &[]);
    }
    let mut split = max_units.max(1);
    // Never split a UTF-16 surrogate pair (high 0xD800..=0xDBFF + low 0xDC00..=0xDFFF)
    // across SendInput batches so supplementary characters (emoji/CJK ext) stay intact.
    if split > 1
        && (0xD800..=0xDBFF).contains(&remaining[split - 1])
        && (0xDC00..=0xDFFF).contains(&remaining[split])
    {
        split -= 1;
    }
    remaining.split_at(split)
}

pub(super) fn send_replacement(text: &[u16], source: isize) -> bool {
    // Keep each SendInput batch well below Windows' 10,000 USERPostMessageLimit so long
    // replacements (even when forced onto SendInput by ProtectedOrComplex clipboard fallback)
    // never silently drop trailing UTF-16 code units or split UTF-16 surrogate pairs.
    const CHUNK_UNITS: usize = 128;
    let mut inputs = Vec::with_capacity(text.len().min(CHUNK_UNITS) * 2);
    let mut remaining = text;
    while !remaining.is_empty() {
        let (chunk, rest) = next_utf16_chunk(remaining, CHUNK_UNITS);
        remaining = rest;
        inputs.clear();
        for &unit in chunk {
            for flags in [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP] {
                inputs.push(INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wScan: unit,
                            dwFlags: flags,
                            ..Default::default()
                        },
                    },
                });
            }
        }
        if !dispatch_input(&inputs, source) {
            return false;
        }
        if !remaining.is_empty() {
            std::thread::sleep(Duration::from_millis(8));
        }
    }
    true
}

fn dispatch_input(inputs: &[INPUT], source: isize) -> bool {
    // SAFETY: This runs only after an explicit click and fresh UIA selection verification.
    // SendInput silently drops input across higher-integrity UIPI boundaries while still returning
    // `inputs.len()`; detect elevated foreground targets up front so transforms fall back cleanly.
    unsafe {
        // Allow a brief release grace window when the user just finished a Shift+Click selection
        // or Ctrl+Alt+Shift+Space hotkey so momentary held modifiers don't cause silent no-ops.
        for attempt in 0..16 {
            if GetForegroundWindow().0 as isize != source
                || super::foreground_is_uipi_blocked(source)
            {
                return false;
            }
            let any_mod = [VK_CONTROL, VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN]
                .iter()
                .any(|vk| GetAsyncKeyState(i32::from(vk.0)) < 0);
            if !any_mod {
                break;
            }
            if attempt == 15 {
                return false;
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        SendInput(inputs, size_of::<INPUT>() as i32) as usize == inputs.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attached_panel_preserves_toolbar_hit_targets_and_pages_choices() {
        let _guard = crate::i18n::I18N_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = crate::i18n::init_for_preference("tr");
        let mut surface = Surface::new();
        surface.actions = vec![Action::Copy, Action::Transform];
        surface.enabled = surface.actions.clone();
        surface.panel = Some(Panel {
            kind: 3,
            items: encode_panel_items((1..=10).map(|id| (id, id.to_string())).collect()),
            page: 0,
            page_size: 7,
            hover: None,
            pressed: None,
            original: RECT::default(),
            original_dpi: 96,
            toolbar_x: 0,
            toolbar_y: 0,
            list_x: 0,
            list_y: 64,
            list_width: 296,
            width: 296,
            radial_subwheel: false,
            side_attached: false,
        });
        assert!(surface.hit(110, 20) == Some(Action::Transform));
        assert!(surface.panel_hit(15, 75) == Some(PanelHit::Item(0)));
        let pager = surface.panel_pagination().expect("paged");
        assert_eq!(pager.previous.width, pager.next.width);
        assert!(!pager.previous.enabled);
        assert!(pager.next.enabled);
        assert!(pager.previous.left > 100);
        assert!(
            surface
                .panel_hit(pager.previous.left + 10, pager.previous.top + 10)
                .is_none()
        );
        assert!(
            surface.panel_hit(pager.next.left + 10, pager.next.top + 10) == Some(PanelHit::Next)
        );
        surface.panel.as_mut().unwrap().page = 1;
        let pager2 = surface.panel_pagination().expect("paged");
        assert!(pager2.previous.enabled);
        assert!(!pager2.next.enabled);
        assert!(surface.panel_hit(15, 75) == Some(PanelHit::Item(7)));
        assert!(
            surface.panel_hit(pager2.previous.left + 10, pager2.previous.top + 10)
                == Some(PanelHit::Previous)
        );
        assert!(
            surface
                .panel_hit(pager2.next.left + 10, pager2.next.top + 10)
                .is_none()
        );
    }

    #[test]
    fn copy_confirmation_expires_before_the_toolbar() {
        let _guard = crate::i18n::I18N_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = crate::i18n::init_for_preference("tr");
        let now = Instant::now();
        let mut surface = Surface::new();
        surface.confirm_copy(now);
        assert!(!surface.expire_confirmation(now + CONFIRM - Duration::from_millis(1)));
        assert!(surface.copied_until.is_some());
        assert!(surface.expire_confirmation(now + CONFIRM));
        assert!(surface.copied_until.is_none());
        assert_eq!(surface.deadline, Some(now + VISIBLE));
        assert_eq!(Action::Copy.label(true), "Kopyalandı");
        assert_eq!(Action::Copy.label(false), "Kopyala");
    }

    #[test]
    fn empty_editable_field_offers_only_paste_when_clipboard_has_text() {
        let allowed = ACTIONS.map(|action| action_available(action, false, true, true));
        assert_eq!(
            allowed,
            [false, false, true, false, false, false, false, false]
        );
        for action in ACTIONS {
            assert!(!action_available(action, false, true, false));
            assert!(!action_available(action, false, false, true));
        }

        // Default toolbar mask (Cut, Copy, Paste, Search, Translate, More): empty caret with
        // clipboard text must show ONLY active Paste (never disabled Cut/Copy/Delete buttons).
        let default_mask: u8 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 4) | (1 << 5) | (1 << 7);
        let (actions, enabled) = resolve_selection_actions(
            default_mask,
            false,
            true,
            false,
            true,
            false,
            true,
            true,
            true,
            true,
        );
        assert_eq!(actions, vec![Action::Paste]);
        assert_eq!(enabled, vec![Action::Paste]);

        // Empty caret with clipboard history enabled adds History right beside Paste.
        let (hist_actions, hist_enabled) = resolve_selection_actions(
            default_mask,
            false,
            true,
            false,
            true,
            true,
            true,
            true,
            true,
            true,
        );
        assert_eq!(hist_actions, vec![Action::Paste, Action::PasteHistory]);
        assert_eq!(hist_enabled, vec![Action::Paste, Action::PasteHistory]);

        // Empty caret with empty clipboard must suppress the popup completely when history is empty.
        let (empty_actions, empty_enabled) = resolve_selection_actions(
            default_mask,
            false,
            true,
            false,
            false,
            false,
            true,
            true,
            true,
            true,
        );
        assert!(empty_actions.is_empty());
        assert!(empty_enabled.is_empty());

        // Password box (protected = true) still allows Paste and Delete (and suppresses PasteHistory).
        let all_mask: u8 = 0xFF;
        let (pw_actions, pw_enabled) = resolve_selection_actions(
            all_mask, false, true, true, true, true, true, true, true, true,
        );
        assert_eq!(pw_actions, vec![Action::Paste, Action::Delete]);
        assert_eq!(pw_enabled, vec![Action::Paste, Action::Delete]);
    }

    #[test]
    fn radial_buttons_share_geometry_with_hit_testing() {
        let mut surface = Surface::new();
        surface.layout = menu::ToolbarLayout::Radial;
        surface.actions = ACTIONS.to_vec();
        surface.enabled = surface.actions.clone();
        let (width, height) = surface.logical_size();
        assert_eq!(width, height);
        for (index, action) in ACTIONS.into_iter().enumerate() {
            let (left, top, _, _) = surface.cell_rect(index);
            assert!(surface.hit(left + 38, top + 31) == Some(action));
        }
        assert!(surface.hit(width / 2, height / 2).is_none());
    }

    #[test]
    fn radial_subwheel_opens_pure_circular_second_wheel_without_box() {
        let mut surface = Surface::new();
        surface.layout = menu::ToolbarLayout::Radial;
        surface.actions = ACTIONS.to_vec();
        surface.enabled = surface.actions.clone();
        let (w, _) = surface.logical_size();
        surface.panel = Some(Panel {
            kind: 4,
            items: encode_panel_items(vec![
                (2, "Düz metin\nkopyala".into()),
                (5, "Dönüştür ›".into()),
                (3, "Çevir".into()),
                (6, "Ara".into()),
                (7, "Ayarlar".into()),
                (0, "2 kelime\n13 krk · 1 str".into()),
            ]),
            page: 0,
            page_size: 6,
            hover: None,
            pressed: None,
            original: RECT::default(),
            original_dpi: 96,
            toolbar_x: 0,
            toolbar_y: 0,
            list_x: 0,
            list_y: 0,
            list_width: w,
            width: w,
            radial_subwheel: true,
            side_attached: false,
        });
        assert!(surface.is_circular());
        assert!(surface.is_radial_subwheel());
        assert!(surface.panel_divider().is_none());
        assert!(surface.panel_pagination().is_none());
        let (inner_r, outer_r) = surface.active_wheel_radii();
        let cx = outer_r.round() as i32;
        let cy = outer_r.round() as i32;
        // Center hub returns Back, main wheel hits are suppressed.
        assert!(
            surface
                .hit(cx, cy - ((inner_r + outer_r) * 0.5) as i32)
                .is_none()
        );
        assert!(surface.panel_hit(cx, cy) == Some(PanelHit::Back));
        // Top slice (12 o'clock) hits item 0 ("Düz metin kopyala").
        assert!(
            surface.panel_hit(cx, cy - ((inner_r + outer_r) * 0.5) as i32)
                == Some(PanelHit::Item(0))
        );
        // Paged 27-item Transform sub-wheel keeps 7 symmetric wedges with fixed Prev/Next.
        surface.panel.as_mut().unwrap().kind = 3;
        surface.panel.as_mut().unwrap().items =
            encode_panel_items((1..=27).map(|i| (i, format!("T{i}"))).collect());
        surface.panel.as_mut().unwrap().page_size = SUBWHEEL_PAGE_SIZE;
        let slots = surface.subwheel_slots();
        assert_eq!(slots.len(), 7);
        assert!(slots[3].hit == PanelHit::Next && slots[3].enabled);
        assert!(slots[4].hit == PanelHit::Previous && !slots[4].enabled);
        assert_eq!(surface.subwheel_page_text().as_deref(), Some("1 / 6"));
    }

    #[test]
    fn hit_testing_uses_the_visible_actions_in_display_order() {
        let mut surface = Surface::new();
        surface.dpi = 192;
        surface.actions = vec![Action::Cut, Action::Copy, Action::Delete];
        surface.enabled = surface.actions.clone();
        assert!(surface.hit(15, 50).is_none());
        assert!(surface.hit(45, 118).is_none());
        assert!(surface.hit(45, 50) == Some(Action::Cut));
        assert!(surface.hit(180, 50) == Some(Action::Copy));
        assert!(surface.hit(330, 50) == Some(Action::Delete));
        assert!(surface.hit(480, 50).is_none());
        surface.enabled = vec![Action::Copy];
        assert!(surface.hit(45, 50).is_none());
        assert!(surface.hit(180, 50) == Some(Action::Copy));
    }

    #[test]
    fn panel_pagination_mirrors_controls_in_rtl_and_matches_zero_alloc_hit_test() {
        let mut surface = Surface::new();
        surface.dpi = 96;
        surface.panel = Some(Panel {
            kind: 3,
            items: encode_panel_items((1..=20).map(|i| (i, format!("T{i}"))).collect()),
            page: 1,
            page_size: 8,
            hover: None,
            pressed: None,
            original: RECT::default(),
            original_dpi: 96,
            toolbar_x: 0,
            toolbar_y: 0,
            list_x: 0,
            list_y: 64,
            list_width: 340,
            width: 340,
            radial_subwheel: false,
            side_attached: false,
        });
        let ltr = surface
            .panel_pagination_dir(false)
            .expect("LTR pagination present");
        let rtl = surface
            .panel_pagination_dir(true)
            .expect("RTL pagination present");
        assert!(ltr.label_right <= ltr.previous.left);
        assert!(ltr.previous.left < ltr.next.left);
        assert!(rtl.next.left < rtl.previous.left);
        assert!(rtl.previous.left + rtl.previous.width <= rtl.label_left);
        assert_eq!(
            surface.panel_hit_dir(rtl.next.left + 10, rtl.next.top + 8, true),
            Some(PanelHit::Next)
        );
        assert_eq!(
            surface.panel_hit_dir(rtl.previous.left + 10, rtl.previous.top + 8, true),
            Some(PanelHit::Previous)
        );
    }

    #[test]
    fn compact_content_modes_shrink_horizontal_and_radial_toolbar_geometry() {
        let mut surface = Surface::new();
        surface.actions = vec![Action::Cut, Action::Copy, Action::Paste, Action::Delete];
        surface.enabled = surface.actions.clone();
        surface.content = 0;
        let (both_w, both_h) = surface.logical_size();
        surface.content = 1;
        let (icon_w, icon_h) = surface.logical_size();
        surface.content = 2;
        let (label_w, label_h) = surface.logical_size();
        assert!(icon_w < both_w && icon_h < both_h);
        assert_eq!(label_w, both_w);
        assert!(label_h < both_h);
        // Hit-testing matches compact icon-only cells.
        surface.content = 1;
        let (left, top, cell_w, cell_h) = surface.cell_rect_dir(1, false);
        assert!(surface.hit_dir(left + cell_w / 2, top + cell_h / 2, false) == Some(Action::Copy));
        // Radial wheel compacts for icon-only mode while preserving a readable center hub (>= 55 DIP).
        surface.layout = menu::ToolbarLayout::Radial;
        surface.content = 0;
        let (r_both, _) = surface.logical_size();
        surface.content = 1;
        let (r_icon, _) = surface.logical_size();
        let (icon_inner, _) = surface.wheel_radii();
        assert!(r_icon < r_both);
        assert!(
            2.0 * (icon_inner - 2.5 - 5.0) >= 55.0,
            "icon-only wheel hub text box must stay readable"
        );
    }

    #[test]
    fn rtl_attached_panel_pins_right_edge_to_keep_buttons_under_cursor() {
        let original = RECT {
            left: 500,
            top: 200,
            right: 708,
            bottom: 248,
        };
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let ltr_x = panel_anchor_x(original, 296, work, false);
        let rtl_x = panel_anchor_x(original, 296, work, true);
        assert_eq!(ltr_x, original.left);
        assert_eq!(rtl_x + 296, original.right);
    }

    #[test]
    fn horizontal_toolbar_and_radial_subwheel_mirror_for_rtl() {
        let mut surface = Surface::new();
        surface.actions = vec![Action::Cut, Action::Copy, Action::Delete];
        surface.enabled = surface.actions.clone();
        let (cut_l, _, cw, ch) = surface.cell_rect_dir(0, true);
        let (del_l, _, _, _) = surface.cell_rect_dir(2, true);
        assert!(cut_l > del_l, "RTL must place first action on the right");
        assert!(surface.hit_dir(cut_l + cw / 2, ch / 2, true) == Some(Action::Cut));
        assert!(surface.hit_dir(del_l + cw / 2, ch / 2, true) == Some(Action::Delete));
        surface.layout = menu::ToolbarLayout::Radial;
        surface.panel = Some(Panel {
            kind: 3,
            items: encode_panel_items((1..=20).map(|i| (i, format!("T{i}"))).collect()),
            page: 1,
            page_size: SUBWHEEL_PAGE_SIZE,
            hover: None,
            pressed: None,
            original: RECT::default(),
            original_dpi: 96,
            toolbar_x: 0,
            toolbar_y: 0,
            list_x: 0,
            list_y: 0,
            list_width: 300,
            width: 300,
            radial_subwheel: true,
            side_attached: false,
        });
        let ltr_slots = surface.subwheel_slots_dir(false);
        let rtl_slots = surface.subwheel_slots_dir(true);
        assert_eq!(ltr_slots[3].hit, PanelHit::Next);
        assert_eq!(ltr_slots[4].hit, PanelHit::Previous);
        assert_eq!(rtl_slots[3].hit, PanelHit::Previous);
        assert_eq!(rtl_slots[4].hit, PanelHit::Next);
        assert_eq!(
            surface.subwheel_slot_hit_dir(3, true),
            Some(PanelHit::Previous)
        );
        assert_eq!(surface.subwheel_slot_hit_dir(4, true), Some(PanelHit::Next));
    }

    #[test]
    fn vertical_layouts_stack_rows_hit_test_and_open_side_attached_panels() {
        let _guard = crate::i18n::I18N_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = crate::i18n::init_for_preference("tr");
        let mut surface = Surface::new();
        surface.actions = vec![Action::Cut, Action::Copy, Action::Paste, Action::More];
        surface.enabled = surface.actions.clone();

        surface.layout = menu::ToolbarLayout::VerticalList;
        let (list_w, list_h) = surface.logical_size();
        surface.layout = menu::ToolbarLayout::VerticalStack;
        let (stack_w, stack_h) = surface.logical_size();
        assert!(list_w > stack_w, "list rows are wider than stacked tiles");
        assert!(list_h < stack_h, "list rows are more compact vertically");

        surface.layout = menu::ToolbarLayout::VerticalList;
        let (r0_l, r0_t, r0_w, r0_h) = surface.cell_rect_dir(0, false);
        let (r1_l, r1_t, _, _) = surface.cell_rect_dir(1, false);
        assert_eq!(r0_l, r1_l);
        assert_eq!(r1_t, r0_t + r0_h);
        assert_eq!(
            surface.hit_dir(r0_l + r0_w / 2, r0_t + r0_h / 2, false),
            Some(Action::Cut)
        );
        assert_eq!(
            surface.hit_dir(r1_l + r0_w / 2, r1_t + r0_h / 2, false),
            Some(Action::Copy)
        );

        // Side-attached panel on the right preserves vertical toolbar hits and vertical divider.
        surface.panel = Some(Panel {
            kind: 3,
            items: encode_panel_items((1..=12).map(|id| (id, format!("Item {id}"))).collect()),
            page: 0,
            page_size: 7,
            hover: None,
            pressed: None,
            original: RECT::default(),
            original_dpi: 96,
            toolbar_x: 0,
            toolbar_y: 0,
            list_x: list_w,
            list_y: 0,
            list_width: 296,
            width: list_w + 296,
            radial_subwheel: false,
            side_attached: true,
        });
        assert_eq!(
            surface.panel_divider(),
            Some(PanelDivider::Vertical(list_w as f32 + 0.5))
        );
        assert_eq!(surface.hit_dir(list_w / 2, 20, false), Some(Action::Cut));
        assert_eq!(
            surface.panel_hit_dir(list_w + 20, 20, false),
            Some(PanelHit::Item(0))
        );
        let pager = surface.panel_pagination_dir(false).expect("side pager");
        assert!(pager.label_left >= list_w);
        assert!(pager.next.left + pager.next.width <= list_w + 296);
        assert_eq!(
            surface.panel_hit_dir(pager.next.left + 10, pager.next.top + 8, false),
            Some(PanelHit::Next)
        );

        // Side anchor flips cleanly near monitor edges and mirrors in RTL.
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let near_left = RECT {
            left: 120,
            top: 200,
            right: 280,
            bottom: 420,
        };
        let (x_ltr, right_ltr) = side_panel_anchor_x(near_left, 160, 296, work, false);
        assert!(right_ltr && x_ltr == 120);
        let near_right = RECT {
            left: 1740,
            top: 200,
            right: 1900,
            bottom: 420,
        };
        let (x_flip, right_flip) = side_panel_anchor_x(near_right, 160, 296, work, false);
        assert!(!right_flip && x_flip + 456 == 1900);
        let mid = RECT {
            left: 800,
            top: 200,
            right: 960,
            bottom: 420,
        };
        let (x_rtl, right_rtl) = side_panel_anchor_x(mid, 160, 296, work, true);
        assert!(!right_rtl && x_rtl + 456 == 960);
    }

    #[test]
    fn vertical_toolbar_stays_clear_of_short_word_bounds_and_mouse_cursor() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let metrics = AnchorMetrics {
            gap_above: 10,
            gap_below: 12,
            gap_side: 22,
            cursor_gap: 26,
            align_y: 24,
        };
        // Short 3-letter word ("bir"): 22px wide at x=400..422, y=300..320.
        let bir_bounds = RECT {
            left: 400,
            top: 300,
            right: 422,
            bottom: 320,
        };
        let bir_anchor = POINT { x: 411, y: 300 };

        // Case 1: Dragging left-to-right and releasing slightly past "bir" (cursor at 434).
        let (x1, _y1) = toolbar_anchor_pos(
            bir_anchor,
            bir_bounds,
            Some(POINT { x: 434, y: 310 }),
            160,
            216,
            work,
            true,
            false,
            metrics,
        );
        assert!(
            x1 >= 434 + 26,
            "must keep >= 26px clearance from cursor: x={x1}"
        );
        assert!(x1 >= bir_bounds.right + 22);

        // Case 2: Double-clicking center of "bir" (cursor at 411).
        let (x2, _) = toolbar_anchor_pos(
            bir_anchor,
            bir_bounds,
            Some(POINT { x: 411, y: 310 }),
            160,
            216,
            work,
            true,
            false,
            metrics,
        );
        assert!(x2 >= bir_bounds.right + 22);
        assert!(x2 >= 411 + 26);

        // Case 3: Keyboard selection with mouse parked far right (must NOT teleport to cursor).
        let (x3, _) = toolbar_anchor_pos(
            bir_anchor,
            bir_bounds,
            Some(POINT { x: 1400, y: 310 }),
            160,
            216,
            work,
            true,
            false,
            metrics,
        );
        assert_eq!(x3, bir_bounds.right + 22);

        // Case 4: Short word near right monitor edge flips cleanly left of both text and cursor.
        let edge_bounds = RECT {
            left: 1860,
            top: 300,
            right: 1882,
            bottom: 320,
        };
        let (x4, _) = toolbar_anchor_pos(
            POINT { x: 1871, y: 300 },
            edge_bounds,
            Some(POINT { x: 1888, y: 310 }),
            160,
            216,
            work,
            true,
            false,
            metrics,
        );
        assert!(x4 + 160 <= edge_bounds.left - 22);

        // Case 5: Spawn click guard suppresses immediate phantom clicks and releases after 180ms.
        let mut surface = Surface::new();
        let t0 = Instant::now();
        surface.opened_at = Some(t0);
        assert!(surface.click_guard_active(t0 + Duration::from_millis(50)));
        assert!(surface.click_guard_active(t0 + Duration::from_millis(179)));
        assert!(!surface.click_guard_active(t0 + CLICK_GUARD));
    }

    #[test]
    fn utf16_chunking_preserves_surrogate_pairs_at_boundary() {
        let mut text = "a".repeat(127);
        text.push('😀');
        text.push_str("tail");
        let units: Vec<u16> = text.encode_utf16().collect();
        let (first, rest) = next_utf16_chunk(&units, 128);
        assert_eq!(first.len(), 127);
        assert_eq!(rest[0], 0xD83D);
        assert_eq!(rest[1], 0xDE00);
        let (second, tail) = next_utf16_chunk(rest, 128);
        assert!(tail.is_empty());
        let mut rejoined = Vec::new();
        rejoined.extend_from_slice(first);
        rejoined.extend_from_slice(second);
        assert_eq!(String::from_utf16(&rejoined).unwrap(), text);
    }

    #[test]
    fn outside_clicks_and_scroll_wheel_trigger_dismiss_while_hover_pauses_expiry() {
        // Fix #1: Both outside pointer clicks and horizontal/vertical wheel scroll dismiss toolbar.
        assert!(should_dismiss_on_mouse_message(WM_LBUTTONDOWN));
        assert!(should_dismiss_on_mouse_message(WM_RBUTTONDOWN));
        assert!(should_dismiss_on_mouse_message(WM_MBUTTONDOWN));
        assert!(should_dismiss_on_mouse_message(WM_XBUTTONDOWN));
        assert!(should_dismiss_on_mouse_message(WM_MOUSEWHEEL));
        assert!(should_dismiss_on_mouse_message(WM_MOUSEHWHEEL));
        assert!(!should_dismiss_on_mouse_message(WM_MOUSEMOVE));
        assert!(!should_dismiss_on_mouse_message(WM_LBUTTONUP));

        // Fix #6: Hovering over the toolbar pauses idle expiry; leaving allows normal expiry.
        let mut surface = Surface::new();
        let t0 = Instant::now();
        surface.deadline = Some(t0 + VISIBLE);
        surface.tracking_mouse = true;
        assert!(!surface.should_idle_expire(t0 + VISIBLE + Duration::from_secs(10)));
        surface.tracking_mouse = false;
        assert!(!surface.should_idle_expire(t0 + Duration::from_secs(2)));
        assert!(surface.should_idle_expire(t0 + VISIBLE));
    }

    #[test]
    fn paste_history_stays_visible_even_when_paste_button_is_hidden() {
        // Mask disables Action::Paste (index 2) while leaving Copy/Cut/etc. enabled.
        let visible_mask = !(1_u8 << 2);
        let (actions, enabled) = resolve_selection_actions(
            visible_mask,
            false,
            true,
            false,
            false,
            true,
            false,
            false,
            false,
            false,
        );
        assert!(actions.contains(&Action::PasteHistory));
        assert!(enabled.contains(&Action::PasteHistory));
    }
}
