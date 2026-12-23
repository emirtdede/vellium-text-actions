//! The notification-area icon opens one native settings window.
use super::{
    accent_picker, clipboard_history, clipboard_picker, i18n, language_picker,
    menu::{self, Preference, ThemePreset, ToolbarLayout},
    more_picker, search_picker, text, theme_picker,
    toolbar::{ACTIONS, Action, glass, icon_paths},
    transform_picker, translate_picker,
    ui_common::{
        DibBuffer, animations_enabled, apply_amoled_chrome, clear_system_backdrop,
        colorref_to_d2d as from_colorref, compute_clamped_dialog_scale, create_bgra_dc_target,
        create_outer_arc, create_round_stroke_style, create_wedge, draw_app_emblem,
        release_capture_if_owned, resolve_theme_surface_for_preset, rgba_u8 as rgba,
    },
};
use fluent_bundle::FluentValue;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::sync::Once;
use std::time::Instant;
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dwm::*,
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::{
                BST_CHECKED, COMBOBOXINFO, DRAWITEMSTRUCT, GetComboBoxInfo, ICC_WIN95_CLASSES,
                INITCOMMONCONTROLSEX, InitCommonControlsEx, MEASUREITEMSTRUCT, ODS_COMBOBOXEDIT,
                ODS_FOCUS, ODS_SELECTED, SetWindowTheme, TOOLTIP_FLAGS, TOOLTIPS_CLASSW,
                TTF_IDISHWND, TTF_RTLREADING, TTF_SUBCLASS, TTM_ADDTOOLW, TTM_UPDATETIPTEXTW,
                TTS_ALWAYSTIP, TTS_NOPREFIX, TTTOOLINFOW, WM_MOUSELEAVE,
            },
            HiDpi::*,
            Input::KeyboardAndMouse::{
                EnableWindow, GetCapture, GetFocus, IsWindowEnabled, SetCapture, SetFocus,
                TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY, VK_DOWN, VK_END,
                VK_ESCAPE, VK_HOME, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP,
            },
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, PWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const TTTOOLINFOW_V2_SIZE: u32 = std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32;
static COMMON_CONTROLS_INIT: Once = Once::new();

const TRANSFORM_CHANGED: u32 = WM_APP + 12;
const REBUILD_UI: u32 = WM_APP + 13;
const STARTUP_SYNC: u32 = WM_APP + 14;
const CLIPBOARD_CHANGED: u32 = WM_APP + 15;
const LANGUAGE_SELECTED: u32 = WM_APP + 16;
const ACCENT_CHANGED: u32 = WM_APP + 18;
const MORE_CHANGED: u32 = WM_APP + 19;
const SEARCH_CHANGED: u32 = WM_APP + 20;
const TRANSLATE_CHANGED: u32 = WM_APP + 21;
const THEME_CHANGED: u32 = WM_APP + 22;

const fn is_combo_id(id: usize) -> bool {
    matches!(id, 102..=104)
}

const fn is_picker_id(id: usize) -> bool {
    matches!(id, 100..=101 | 105..=109 | ID_CLIPBOARD)
}
const ID_ACCENT: usize = 108;
const ID_MORE: usize = 109;
const ID_ENABLED: usize = 310;
const ID_STARTUP: usize = 311;
const ID_RESTORE: usize = 312;
const ID_ABOUT: usize = 313;
const ID_CLIPBOARD: usize = 314;
const FADE_TIMER: usize = 91;
const FADE_OPEN_MS: f32 = 155.0;
const FADE_CLOSE_MS: f32 = 120.0;
const SETTINGS_STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_POPUP.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_CLIPCHILDREN.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CaptionBtn {
    Minimize,
    Close,
}

thread_local! {
    static WINDOW: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static OWNER: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static HOVERED: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static PALETTE: Cell<Option<Palette>> = const { Cell::new(None) };
    static FONT: Cell<HFONT> = const { Cell::new(HFONT(std::ptr::null_mut())) };
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
    static PREVIEW_BG: Cell<usize> = const { Cell::new(0) };
    static SWATCH_HOVER: Cell<Option<usize>> = const { Cell::new(None) };
    static SWATCH_TIP: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static CAPTION_HOVER: Cell<Option<CaptionBtn>> = const { Cell::new(None) };
    static CAPTION_PRESSED: Cell<Option<CaptionBtn>> = const { Cell::new(None) };
    static CAPTION_TRACKING: Cell<bool> = const { Cell::new(false) };
    static PENDING_REBUILD: Cell<bool> = const { Cell::new(false) };
    static FADE: Cell<Option<(Instant, bool)>> = const { Cell::new(None) };
}

unsafe fn start_settings_fade(hwnd: HWND, closing: bool) {
    // SAFETY: Toggles WS_EX_LAYERED alpha solely on our owned Settings HWND during open/close fade.
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex & WS_EX_LAYERED.0) == 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, (ex | WS_EX_LAYERED.0) as i32);
        }
        let initial_alpha = if closing { 255_u8 } else { 0_u8 };
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), initial_alpha, LWA_ALPHA);
        FADE.with(|f| f.set(Some((Instant::now(), closing))));
        let _ = SetTimer(Some(hwnd), FADE_TIMER, 16, None);
    }
}

unsafe fn finish_settings_open_fade(hwnd: HWND) {
    // SAFETY: Clears temporary WS_EX_LAYERED once open fade finishes so steady-state painting has zero layered cost.
    unsafe {
        let _ = KillTimer(Some(hwnd), FADE_TIMER);
        FADE.with(|f| f.set(None));
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex & WS_EX_LAYERED.0) != 0 {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            SetWindowLongW(hwnd, GWL_EXSTYLE, (ex & !WS_EX_LAYERED.0) as i32);
            let _ = RedrawWindow(
                Some(hwnd),
                None,
                None,
                RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_UPDATENOW,
            );
        }
    }
}

// Logical window bounds (seamless custom AMOLED titlebar + 5 rounded section cards).
const WIDTH: i32 = 680;
const HEIGHT: i32 = 816;
const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;
const TITLEBAR_H: i32 = 38;
const CAPTION_BTN_W: f32 = 46.0;
const SECTIONS: [(i32, i32, i32, i32); 5] = [
    (16, 46, 334, 348),
    (346, 46, 664, 348),
    (16, 358, 664, 460),
    (16, 470, 664, 710),
    (16, 720, 664, 804),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FooterControlRects {
    enabled: (i32, i32, i32, i32),
    startup: (i32, i32, i32, i32),
    clipboard: (i32, i32, i32, i32),
    restore: (i32, i32, i32, i32),
    about: (i32, i32, i32, i32),
}

const fn footer_control_rects() -> FooterControlRects {
    // Inside SECTIONS[4] = (16, 720, 664, 804) with 16 DIP side / 9 DIP vertical padding:
    // Row 1: 2 wide checkboxes spanning 32..648 (303 + 10 + 303 = 616) so long localized labels
    //        fit inline without clipping across all 73 languages.
    // Row 2: 3 equal-width action buttons spanning 32..648 (200 + 8 + 200 + 8 + 200 = 616).
    // Both rows share identical 29 DIP height with 8 DIP vertical gap (9 + 29 + 8 + 29 + 9 = 84).
    FooterControlRects {
        enabled: (32, 729, 303, 29),
        startup: (345, 729, 303, 29),
        clipboard: (32, 766, 200, 29),
        restore: (240, 766, 200, 29),
        about: (448, 766, 200, 29),
    }
}

struct TitlebarLayout {
    emblem_x: f32,
    emblem_y: f32,
    emblem_k: f32,
    title: D2D_RECT_F,
    auto_saved: D2D_RECT_F,
    divider_x: f32,
    minimize: D2D_RECT_F,
    close: D2D_RECT_F,
}

fn titlebar_layout(width: f32, scale: f32, rtl: bool) -> TitlebarLayout {
    let h = TITLEBAR_H as f32 * scale;
    let btn_w = CAPTION_BTN_W * scale;
    let emblem_size = 18.0 * scale;
    let emblem_k = emblem_size / 24.0;
    let emblem_y = (h - emblem_size) * 0.5;
    if rtl {
        let close = d2d_rect(0.0, 0.0, btn_w, h);
        let minimize = d2d_rect(btn_w, 0.0, btn_w * 2.0, h);
        let divider_x = btn_w * 2.0 + 10.0 * scale;
        let auto_saved = d2d_rect(divider_x + 10.0 * scale, 0.0, divider_x + 198.0 * scale, h);
        let emblem_x = width - 16.0 * scale - emblem_size;
        let title = d2d_rect(
            auto_saved.right + 8.0 * scale,
            0.0,
            emblem_x - 8.0 * scale,
            h,
        );
        TitlebarLayout {
            emblem_x,
            emblem_y,
            emblem_k,
            title,
            auto_saved,
            divider_x,
            minimize,
            close,
        }
    } else {
        let close = d2d_rect(width - btn_w, 0.0, width, h);
        let minimize = d2d_rect(width - btn_w * 2.0, 0.0, width - btn_w, h);
        let divider_x = minimize.left - 10.0 * scale;
        let auto_saved = d2d_rect(divider_x - 198.0 * scale, 0.0, divider_x - 10.0 * scale, h);
        let emblem_x = 16.0 * scale;
        let title = d2d_rect(
            emblem_x + emblem_size + 8.0 * scale,
            0.0,
            auto_saved.left - 8.0 * scale,
            h,
        );
        TitlebarLayout {
            emblem_x,
            emblem_y,
            emblem_k,
            title,
            auto_saved,
            divider_x,
            minimize,
            close,
        }
    }
}

fn rect_contains(r: D2D_RECT_F, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

fn titlebar_hit_button(width: f32, scale: f32, rtl: bool, x: f32, y: f32) -> Option<CaptionBtn> {
    if y < 0.0 || y > TITLEBAR_H as f32 * scale {
        return None;
    }
    let tb = titlebar_layout(width, scale, rtl);
    if rect_contains(tb.close, x, y) {
        Some(CaptionBtn::Close)
    } else if rect_contains(tb.minimize, x, y) {
        Some(CaptionBtn::Minimize)
    } else {
        None
    }
}
const PREVIEW_STYLE: WINDOW_STYLE = WINDOW_STYLE(0x000D);
const SS_RIGHT_STYLE: WINDOW_STYLE = WINDOW_STYLE(0x0002);
const SS_NOTIFY_STYLE: WINDOW_STYLE = WINDOW_STYLE(0x0100);

#[derive(Clone, Copy)]
struct PreviewBackdrop {
    top_left: D2D1_COLOR_F,
    bottom_right: D2D1_COLOR_F,
    outline: D2D1_COLOR_F,
}

const PREVIEW_BACKDROPS: [PreviewBackdrop; 5] = [
    // 0: Windows 11 Bloom Blue
    PreviewBackdrop {
        top_left: rgba(18, 76, 188, 1.0),
        bottom_right: rgba(66, 132, 214, 1.0),
        outline: rgba(44, 56, 78, 1.0),
    },
    // 1: Sunset Purple-Magenta
    PreviewBackdrop {
        top_left: rgba(82, 30, 152, 1.0),
        bottom_right: rgba(219, 39, 119, 1.0),
        outline: rgba(84, 44, 76, 1.0),
    },
    // 2: Emerald Ocean Teal
    PreviewBackdrop {
        top_left: rgba(6, 95, 70, 1.0),
        bottom_right: rgba(14, 165, 233, 1.0),
        outline: rgba(36, 70, 82, 1.0),
    },
    // 3: Bright Light Desktop
    PreviewBackdrop {
        top_left: rgba(218, 226, 238, 1.0),
        bottom_right: rgba(244, 247, 252, 1.0),
        outline: rgba(74, 80, 92, 1.0),
    },
    // 4: Deep Night Slate
    PreviewBackdrop {
        top_left: rgba(14, 16, 24, 1.0),
        bottom_right: rgba(34, 40, 56, 1.0),
        outline: rgba(48, 52, 64, 1.0),
    },
];

fn preview_backdrop(index: usize) -> PreviewBackdrop {
    PREVIEW_BACKDROPS[index.min(PREVIEW_BACKDROPS.len() - 1)]
}

fn swatch_accessible_label(index: usize) -> String {
    let clamped = index.min(PREVIEW_BACKDROPS.len() - 1);
    format!(
        "{} ({}/{})",
        i18n::t("settings-backdrop"),
        clamped + 1,
        PREVIEW_BACKDROPS.len()
    )
}

fn transform_summary() -> String {
    let selected = menu::selected_transforms();
    if selected.is_empty() {
        return i18n::t("settings-transform-none");
    }
    if selected.len() == menu::TRANSFORM_COUNT {
        return i18n::t_args(
            "settings-transform-all",
            &[("total", FluentValue::from(menu::TRANSFORM_COUNT))],
        );
    }
    let first_name = selected
        .first()
        .map_or_else(String::new, |&idx| text::transform_label(idx));
    if selected.len() == 1 {
        first_name
    } else {
        i18n::t_args(
            "settings-transform-selected",
            &[
                ("count", FluentValue::from(selected.len())),
                ("first", FluentValue::from(first_name)),
            ],
        )
    }
}

fn language_summary() -> String {
    i18n::current_language_button_label(&menu::language_preference())
}

fn format_accent_summary(custom: Option<(u8, u8, u8)>) -> String {
    match custom {
        // Wrap hex code in Unicode LRM so DirectWrite DrawText never flips `#RRGGBB` to `RRGGBB#` in RTL.
        Some(rgb) => format!("\u{200E}{}\u{200E}", menu::format_hex_color(rgb)),
        None => i18n::t("accent-system"),
    }
}

fn search_summary() -> String {
    let enabled = menu::enabled_search_entries();
    if enabled.is_empty() {
        return i18n::t("settings-search-none");
    }
    let first_name = enabled[0].label().to_owned();
    if enabled.len() == 1 {
        first_name
    } else {
        i18n::t_args(
            "settings-search-selected",
            &[
                ("count", FluentValue::from(enabled.len())),
                ("first", FluentValue::from(first_name)),
            ],
        )
    }
}

fn translate_summary() -> String {
    let active = menu::active_translator();
    let provider = active.label();
    if !active.uses_target() {
        return provider.to_owned();
    }
    let targets = menu::effective_translate_targets();
    let source_tag = if active.uses_source() {
        menu::effective_translate_source()
    } else {
        menu::TRANSLATE_AUTO_TAG
    };
    let source_name = (source_tag != menu::TRANSLATE_AUTO_TAG)
        .then(|| {
            i18n::SUPPORTED_LOCALES
                .iter()
                .find(|loc| loc.tag == source_tag)
                .map(|loc| loc.autonym)
        })
        .flatten();
    if targets.is_empty() {
        return format!("{provider} · {}", i18n::t("settings-translate-none"));
    }
    if targets.len() == 1 {
        if let Some(src) = source_name {
            let arrow = if i18n::is_rtl() { "←" } else { "→" };
            format!("{provider} · {src} {arrow} {}", targets[0].autonym)
        } else {
            format!("{provider} · {}", targets[0].autonym)
        }
    } else {
        let provider_display = if let Some(src) = source_name {
            format!("{provider} ({src})")
        } else {
            provider.to_owned()
        };
        i18n::t_args(
            "settings-translate-selected",
            &[
                ("provider", FluentValue::from(provider_display)),
                ("count", FluentValue::from(targets.len())),
            ],
        )
    }
}

fn theme_summary() -> String {
    let preset = menu::active_theme();
    let custom_opacity = menu::custom_glass_opacity();
    let eff = menu::effective_opacity_pct(preset, custom_opacity);
    let name = i18n::t(preset.label_key());
    if eff < menu::OPACITY_MAX || custom_opacity.is_some() {
        format!("{name} · {eff}%")
    } else {
        name
    }
}

fn accent_summary() -> String {
    format_accent_summary(menu::custom_accent_rgb())
}

fn more_summary() -> String {
    let selected = menu::selected_more_items();
    if selected.is_empty() {
        return i18n::t("settings-more-none");
    }
    if selected.len() == menu::MORE_COUNT {
        return i18n::t_args(
            "settings-more-all",
            &[("total", FluentValue::from(menu::MORE_COUNT))],
        );
    }
    let first_name = selected
        .first()
        .map_or_else(String::new, |item| i18n::t(item.picker_label_key()));
    if selected.len() == 1 {
        first_name
    } else {
        i18n::t_args(
            "settings-more-selected",
            &[
                ("count", FluentValue::from(selected.len())),
                ("first", FluentValue::from(first_name)),
            ],
        )
    }
}

// Natural ascending order in the Size dropdown mapped to backward-compatible storage IDs:
// 0 = Normal, 1 = Small, 2 = Large, 3 = Extra large, 4 = Extra small.
const SIZE_COMBO_TO_PREF: [usize; 5] = [4, 1, 0, 2, 3];

const LAYOUT_COMBO_TO_PREF: [usize; 4] = [0, 2, 3, 1];

fn layout_combo_to_pref(combo_index: usize) -> usize {
    LAYOUT_COMBO_TO_PREF.get(combo_index).copied().unwrap_or(0)
}

fn layout_pref_to_combo(pref_value: usize) -> usize {
    LAYOUT_COMBO_TO_PREF
        .iter()
        .position(|&value| value == pref_value)
        .unwrap_or(0)
}

fn size_combo_to_pref(combo_index: usize) -> usize {
    SIZE_COMBO_TO_PREF.get(combo_index).copied().unwrap_or(0)
}

fn size_pref_to_combo(pref_value: usize) -> usize {
    SIZE_COMBO_TO_PREF
        .iter()
        .position(|&value| value == pref_value)
        .unwrap_or(2)
}

const FIELDS: &[(Preference, &str, &[&str])] = &[
    (Preference::Theme, "settings-field-theme", &[]),
    (Preference::Language, "settings-field-language", &[]),
    (
        Preference::Layout,
        "settings-field-layout",
        &[
            "settings-layout-horizontal",
            "settings-layout-vertical-list",
            "settings-layout-vertical-stack",
            "settings-layout-radial",
        ],
    ),
    (
        Preference::Content,
        "settings-field-content",
        &[
            "settings-content-both",
            "settings-content-icon",
            "settings-content-label",
        ],
    ),
    (
        Preference::Size,
        "settings-field-size",
        &[
            "settings-size-xs",
            "settings-size-sm",
            "settings-size-md",
            "settings-size-lg",
            "settings-size-xl",
        ],
    ),
    (Preference::Search, "settings-field-search", &[]),
    (Preference::Translation, "settings-field-translation", &[]),
    (Preference::Transform, "settings-field-transform", &[]),
];

pub(super) fn open(owner: HWND) -> Result<()> {
    // SAFETY: All HWNDs and class resources belong to the application's UI thread.
    unsafe {
        let existing = WINDOW.with(Cell::get);
        if !existing.is_invalid() {
            if FADE.with(Cell::get).is_some_and(|(_, closing)| closing) {
                start_settings_fade(existing, false);
            }
            let _ = ShowWindow(existing, SW_RESTORE);
            let _ = SetForegroundWindow(existing);
            menu::refresh_msix_startup_async(existing, STARTUP_SYNC);
            return Ok(());
        }
        OWNER.with(|slot| slot.set(owner));
        let module = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = w!("VelliumTextActionsSettings");
        let big_icon = menu::app_icon_large().unwrap_or_default();
        let small_icon = menu::titlebar_icon().unwrap_or_default();
        let definition = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: module,
            lpszClassName: class,
            hbrBackground: HBRUSH::default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: big_icon,
            hIconSm: small_icon,
            ..Default::default()
        };
        RegisterClassExW(&definition);
        let title = menu::wide(&i18n::t("settings-window-title"));
        let style = SETTINGS_STYLE;
        let rect = settings_rect(style);
        let hwnd = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            class,
            PCWSTR(title.as_ptr()),
            style,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            None,
            None,
            Some(module),
            None,
        )?;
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
        WINDOW.with(|slot| slot.set(hwnd));
        if let Err(error) = populate(hwnd) {
            WINDOW.with(|slot| slot.set(HWND::default()));
            let _ = DestroyWindow(hwnd);
            return Err(error);
        }
        apply_theme(hwnd);
        menu::refresh_msix_startup_async(hwnd, STARTUP_SYNC);
        if animations_enabled() {
            start_settings_fade(hwnd, false);
        }
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        Ok(())
    }
}

fn compute_settings_size(
    work_w: i32,
    work_h: i32,
    chrome_w: i32,
    chrome_h: i32,
    dpi: u32,
) -> (i32, i32, f64) {
    let scale = f64::from(compute_clamped_dialog_scale(
        (work_w, work_h),
        (chrome_w, chrome_h),
        (WIDTH as f32, HEIGHT as f32),
        340,
        dpi,
    ));
    let client_w = (f64::from(WIDTH) * scale).round() as i32;
    let client_h = (f64::from(HEIGHT) * scale).round() as i32;
    (client_w + chrome_w, client_h + chrome_h, scale)
}

unsafe fn settings_window_rect(
    monitor: HMONITOR,
    dpi: u32,
    style: WINDOW_STYLE,
    anchor: Option<POINT>,
) -> RECT {
    // SAFETY: Queries monitor work area and non-client frame metrics for our settings window.
    unsafe {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(monitor, &mut info).as_bool() {
            info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };
        let eff_dpi = dpi.max(96);
        let mut chrome = RECT::default();
        let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, WS_EX_CONTROLPARENT, eff_dpi);
        let chrome_w = (chrome.right - chrome.left).max(0);
        let chrome_h = (chrome.bottom - chrome.top).max(0);
        let (width, height, _) = compute_settings_size(
            work.right - work.left,
            work.bottom - work.top,
            chrome_w,
            chrome_h,
            eff_dpi,
        );
        let (x, y) = if let Some(pt) = anchor {
            (
                pt.x.clamp(work.left, (work.right - width).max(work.left)),
                pt.y.clamp(work.top, (work.bottom - height).max(work.top)),
            )
        } else {
            (
                work.left + ((work.right - work.left - width) / 2).max(0),
                work.top + ((work.bottom - work.top - height) / 2).max(0),
            )
        };
        RECT {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        }
    }
}

fn settings_rect(style: WINDOW_STYLE) -> RECT {
    // SAFETY: Read the work area and DPI for the monitor containing the tray click.
    unsafe {
        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        let mut dpi = 96;
        let mut vertical = 96;
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut vertical);
        settings_window_rect(monitor, dpi, style, None)
    }
}

fn populate(hwnd: HWND) -> Result<()> {
    // SAFETY: Native controls receive valid parent handles and synchronously copied labels.
    unsafe {
        let mut bounds = RECT::default();
        GetClientRect(hwnd, &mut bounds)?;
        let scale = settings_scale(hwnd, bounds);
        let px = |value: i32| (f64::from(value) * scale).round() as i32;
        let font = CreateFontW(
            -px(13).max(8),
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            w!("Segoe UI Variable"),
        );
        FONT.with(|slot| slot.set(font));
        let rtl = i18n::is_rtl();
        let control =
            |class, label: &str, id: usize, style: WINDOW_STYLE, rect: (i32, i32, i32, i32)| {
                let title = menu::wide(label);
                let (raw_x, y, w, h) = rect;
                let x = if rtl { WIDTH - raw_x - w } else { raw_x };
                let ex_style = if rtl && is_combo_id(id) {
                    WS_EX_RTLREADING | WS_EX_LEFTSCROLLBAR
                } else {
                    WINDOW_EX_STYLE(0)
                };
                let child = CreateWindowExW(
                    ex_style,
                    class,
                    PCWSTR(title.as_ptr()),
                    WS_CHILD | WS_VISIBLE | style,
                    px(x),
                    px(y),
                    px(w),
                    px(h),
                    Some(hwnd),
                    Some(HMENU(id as _)),
                    None,
                    None,
                )?;
                SendMessageW(
                    child,
                    WM_SETFONT,
                    Some(WPARAM(font.0 as usize)),
                    Some(LPARAM(1)),
                );
                let custom = if is_combo_id(id) {
                    Some(ControlFace::Combo)
                } else if is_picker_id(id) {
                    Some(ControlFace::Picker)
                } else if id == 301 {
                    Some(ControlFace::Swatches)
                } else if id == ID_ENABLED || id == ID_STARTUP {
                    Some(ControlFace::ToggleButton)
                } else if (200..208).contains(&id) {
                    Some(ControlFace::Check)
                } else if (ID_RESTORE..=ID_ABOUT).contains(&id) {
                    Some(ControlFace::Button)
                } else if id != 300 {
                    Some(ControlFace::Label)
                } else {
                    None
                };
                if let Some(kind) = custom {
                    let _ = SetWindowSubclass(child, Some(themed_control), kind as usize, 0);
                }
                Ok::<HWND, windows::core::Error>(child)
            };
        for (id, key, bounds) in [
            (401, "settings-section-appearance", (32, 56, 286, 24)),
            (402, "settings-section-behavior", (362, 56, 286, 24)),
        ] {
            control(w!("STATIC"), &i18n::t(key), id, WINDOW_STYLE(0), bounds)?;
        }
        let combo_height_px: std::cell::Cell<Option<i32>> = std::cell::Cell::new(None);
        let mut picker_slots: Vec<(HWND, i32, i32)> = Vec::new();
        // Create Appearance column controls first (Theme, Layout, Content, Size, Accent),
        // then Behavior column controls (Language, Search, Translation, Transform, More) so
        // Tab order follows each visual column cleanly.
        let appearance_fields = [(0, 0), (2, 1), (3, 2), (4, 3)];
        let behavior_fields = [(1, 0), (5, 1), (6, 2), (7, 3)];
        let mut create_field_pair = |column: i32, field_list: &[(usize, i32)]| -> Result<()> {
            for &(index, row) in field_list {
                let (pref, label_key, choices) = FIELDS[index];
                let x = 32 + 330 * column;
                let y = 86 + 50 * row;
                control(
                    w!("STATIC"),
                    &i18n::t(label_key),
                    500 + index,
                    WINDOW_STYLE(0),
                    (x, y, 286, 18),
                )?;
                let ctrl_id = 100 + index;
                if is_picker_id(ctrl_id) {
                    let summary = match ctrl_id {
                        100 => theme_summary(),
                        101 => language_summary(),
                        105 => search_summary(),
                        106 => translate_summary(),
                        _ => transform_summary(),
                    };
                    let picker = control(
                        w!("BUTTON"),
                        &summary,
                        ctrl_id,
                        WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
                        (x, y + 19, 286, 26),
                    )?;
                    picker_slots.push((picker, x, y + 19));
                    register_tooltip_tool(hwnd, picker, &summary);
                    continue;
                }
                let list = control(
                    w!("COMBOBOX"),
                    "",
                    ctrl_id,
                    WS_TABSTOP
                        | WS_VSCROLL
                        | WINDOW_STYLE(
                            (CBS_DROPDOWNLIST | CBS_HASSTRINGS | CBS_OWNERDRAWFIXED) as u32,
                        ),
                    (x, y + 19, 286, 290),
                )?;
                let (closed_h, dropdown_h) = current_combo_item_heights(hwnd);
                SendMessageW(
                    list,
                    CB_SETITEMHEIGHT,
                    Some(WPARAM(usize::MAX)),
                    Some(LPARAM(closed_h as isize)),
                );
                SendMessageW(
                    list,
                    CB_SETITEMHEIGHT,
                    Some(WPARAM(0)),
                    Some(LPARAM(dropdown_h as isize)),
                );
                if combo_height_px.get().is_none() {
                    let mut rc = RECT::default();
                    if GetWindowRect(list, &mut rc).is_ok() && rc.bottom > rc.top {
                        combo_height_px.set(Some(rc.bottom - rc.top));
                    }
                }
                for &option_key in choices {
                    let text = menu::wide(&i18n::t(option_key));
                    SendMessageW(
                        list,
                        CB_ADDSTRING,
                        None,
                        Some(LPARAM(text.as_ptr() as isize)),
                    );
                }
                let selected_index = match pref {
                    Preference::Size => size_pref_to_combo(pref.get()),
                    Preference::Layout => layout_pref_to_combo(pref.get()),
                    _ => pref.get(),
                }
                .min(choices.len().saturating_sub(1));
                SendMessageW(list, CB_SETCURSEL, Some(WPARAM(selected_index)), None);
            }
            Ok(())
        };
        let create_row5_picker = |column: i32,
                                  label_id: usize,
                                  label_key: &str,
                                  ctrl_id: usize,
                                  summary: String|
         -> Result<()> {
            let x = 32 + 330 * column;
            let y = 86 + 50 * 4;
            control(
                w!("STATIC"),
                &i18n::t(label_key),
                label_id,
                WINDOW_STYLE(0),
                (x, y, 286, 18),
            )?;
            let picker = control(
                w!("BUTTON"),
                &summary,
                ctrl_id,
                WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
                (x, y + 19, 286, 26),
            )?;
            if let Some(target_h) = combo_height_px.get() {
                let picker_x = if rtl { WIDTH - x - 286 } else { x };
                let _ = SetWindowPos(
                    picker,
                    None,
                    px(picker_x),
                    px(y + 19),
                    px(286),
                    target_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            register_tooltip_tool(hwnd, picker, &summary);
            Ok(())
        };
        create_field_pair(0, &appearance_fields)?;
        create_row5_picker(0, 508, "settings-field-accent", ID_ACCENT, accent_summary())?;
        create_field_pair(1, &behavior_fields)?;
        create_row5_picker(1, 509, "settings-field-more", ID_MORE, more_summary())?;
        if let Some(target_h) = combo_height_px.get() {
            for (picker, x, top_y) in picker_slots {
                let picker_x = if rtl { WIDTH - x - 286 } else { x };
                let _ = SetWindowPos(
                    picker,
                    None,
                    px(picker_x),
                    px(top_y),
                    px(286),
                    target_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
        control(
            w!("STATIC"),
            &i18n::t("settings-section-visible"),
            403,
            WINDOW_STYLE(0),
            (32, 368, 300, 24),
        )?;
        let check = WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32);
        for (index, action) in ACTIONS.into_iter().enumerate() {
            let x = 32 + 156 * (index % 4) as i32;
            let y = 396 + 28 * (index / 4) as i32;
            let item = control(
                w!("BUTTON"),
                &action.label(false),
                200 + index,
                check,
                (x, y, 148, 24),
            )?;
            set_check(item, menu::visible(index));
        }
        sync_visible_action_checks(hwnd);
        control(
            w!("STATIC"),
            &i18n::t("settings-section-preview"),
            404,
            WINDOW_STYLE(0),
            (32, 480, 260, 24),
        )?;
        control(
            w!("STATIC"),
            &i18n::t("settings-backdrop"),
            411,
            SS_RIGHT_STYLE,
            (378, 480, 122, 24),
        )?;
        let active_bg = menu::preview_backdrop();
        PREVIEW_BG.with(|slot| slot.set(active_bg));
        let swatch_label = swatch_accessible_label(active_bg);
        let swatch_ctrl = control(
            w!("STATIC"),
            &swatch_label,
            301,
            SS_NOTIFY_STYLE | WS_TABSTOP,
            (508, 480, 140, 24),
        )?;
        register_tooltip_tool(hwnd, swatch_ctrl, &swatch_label);
        control(w!("STATIC"), "", 300, PREVIEW_STYLE, (32, 508, 616, 188))?;
        let footer = footer_control_rects();
        let enabled_label = i18n::t("settings-enabled");
        let enabled = control(
            w!("BUTTON"),
            &enabled_label,
            ID_ENABLED,
            check,
            footer.enabled,
        )?;
        set_check(
            enabled,
            menu::ENABLED.load(std::sync::atomic::Ordering::Relaxed),
        );
        register_tooltip_tool(hwnd, enabled, &enabled_label);
        let startup_label = i18n::t("settings-startup");
        let startup = control(
            w!("BUTTON"),
            &startup_label,
            ID_STARTUP,
            check,
            footer.startup,
        )?;
        set_check(startup, menu::has_startup_entry());
        register_tooltip_tool(hwnd, startup, &startup_label);
        let push_style = WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32);
        let clipboard_summary = clipboard_history::settings_button_summary();
        let clipboard_btn = control(
            w!("BUTTON"),
            &clipboard_summary,
            ID_CLIPBOARD,
            push_style,
            footer.clipboard,
        )?;
        register_tooltip_tool(hwnd, clipboard_btn, &clipboard_summary);
        let restore_label = i18n::t("settings-restore");
        let restore_btn = control(
            w!("BUTTON"),
            &restore_label,
            ID_RESTORE,
            push_style,
            footer.restore,
        )?;
        register_tooltip_tool(hwnd, restore_btn, &restore_label);
        let about_label = i18n::t("settings-about");
        let about_btn = control(
            w!("BUTTON"),
            &about_label,
            ID_ABOUT,
            push_style,
            footer.about,
        )?;
        register_tooltip_tool(hwnd, about_btn, &about_label);
    }
    Ok(())
}

unsafe fn set_check(hwnd: HWND, checked: bool) {
    // SAFETY: hwnd is a native check box on the current UI thread.
    unsafe { SendMessageW(hwnd, BM_SETCHECK, Some(WPARAM(usize::from(checked))), None) };
}

unsafe fn sync_visible_action_checks(hwnd: HWND) {
    let checked_count = (0..ACTIONS.len()).filter(|&i| menu::visible(i)).count();
    // SAFETY: Updates enabled state solely for our owned visible-action checkboxes.
    unsafe {
        for index in 0..ACTIONS.len() {
            if let Ok(item) = GetDlgItem(Some(hwnd), 200 + index as i32) {
                let allow_toggle = checked_count > 1 || !menu::visible(index);
                let _ = EnableWindow(item, allow_toggle);
                let _ = InvalidateRect(Some(item), None, false);
            }
        }
    }
}

unsafe fn destroy_swatch_tooltip() {
    let tip = SWATCH_TIP.with(|slot| slot.replace(HWND::default()));
    if !tip.is_invalid() {
        // SAFETY: Destroys only the tooltip HWND owned by this settings dialog.
        let _ = unsafe { DestroyWindow(tip) };
    }
}

unsafe fn style_tooltip_window(tip: HWND, high_contrast: bool) {
    if tip.is_invalid() {
        return;
    }
    let dark = i32::from(!high_contrast);
    // SAFETY: Applies dark/High-Contrast visual theme strictly to our owned tooltip HWND.
    unsafe {
        if high_contrast {
            let _ = SetWindowTheme(tip, w!(""), None);
        } else {
            let _ = SetWindowTheme(tip, w!("DarkMode_Explorer"), None);
        }
        let _ = DwmSetWindowAttribute(
            tip,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark as *const i32).cast(),
            size_of::<i32>() as u32,
        );
    }
}

fn tooltip_flags() -> TOOLTIP_FLAGS {
    let mut flags = TTF_IDISHWND | TTF_SUBCLASS;
    if i18n::is_rtl() {
        flags |= TTF_RTLREADING;
    }
    flags
}

unsafe fn ensure_settings_tooltip(parent: HWND) -> Option<HWND> {
    let existing = SWATCH_TIP.with(Cell::get);
    if !existing.is_invalid() {
        return Some(existing);
    }
    // SAFETY: Creates one owned standard Win32 tooltip window for Settings controls.
    unsafe {
        COMMON_CONTROLS_INIT.call_once(|| {
            let icc = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_WIN95_CLASSES,
            };
            let _ = InitCommonControlsEx(&icc);
        });
        let module = GetModuleHandleW(None).ok()?;
        let tip = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            TOOLTIPS_CLASSW,
            PCWSTR::null(),
            WINDOW_STYLE(WS_POPUP.0 | TTS_NOPREFIX | TTS_ALWAYSTIP),
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            Some(parent),
            None,
            Some(HINSTANCE(module.0)),
            None,
        )
        .ok()?;
        style_tooltip_window(tip, crate::ui_common::high_contrast_enabled());
        SWATCH_TIP.with(|slot| slot.set(tip));
        Some(tip)
    }
}

unsafe fn register_tooltip_tool(parent: HWND, target_hwnd: HWND, text: &str) {
    // SAFETY: Registers one owned child control with our owned settings tooltip window.
    unsafe {
        let Some(tip) = ensure_settings_tooltip(parent) else {
            return;
        };
        let mut wide = menu::wide(text);
        let info = TTTOOLINFOW {
            cbSize: TTTOOLINFOW_V2_SIZE,
            uFlags: tooltip_flags(),
            hwnd: parent,
            uId: target_hwnd.0 as usize,
            lpszText: PWSTR(wide.as_mut_ptr()),
            ..Default::default()
        };
        SendMessageW(
            tip,
            TTM_ADDTOOLW,
            None,
            Some(LPARAM((&info as *const TTTOOLINFOW) as isize)),
        );
    }
}

unsafe fn update_tooltip_text(parent: HWND, target_hwnd: HWND, text: &str) {
    let tip = SWATCH_TIP.with(Cell::get);
    if tip.is_invalid() {
        return;
    }
    let mut wide = menu::wide(text);
    // SAFETY: Updates tooltip copy for an already registered owned child control.
    unsafe {
        let info = TTTOOLINFOW {
            cbSize: TTTOOLINFOW_V2_SIZE,
            uFlags: tooltip_flags(),
            hwnd: parent,
            uId: target_hwnd.0 as usize,
            lpszText: PWSTR(wide.as_mut_ptr()),
            ..Default::default()
        };
        SendMessageW(
            tip,
            TTM_UPDATETIPTEXTW,
            None,
            Some(LPARAM((&info as *const TTTOOLINFOW) as isize)),
        );
    }
}

unsafe fn select_preview_backdrop(swatch_hwnd: HWND, chosen: usize) {
    let clamped = chosen.min(PREVIEW_BACKDROPS.len() - 1);
    let prev = PREVIEW_BG.with(Cell::get);
    if !menu::set_preview_backdrop(clamped) {
        PREVIEW_BG.with(|slot| slot.set(prev));
        OWNER.with(|owner| menu::notify_save_failed(owner.get()));
        return;
    }
    PREVIEW_BG.with(|slot| slot.set(clamped));
    let label = swatch_accessible_label(clamped);
    let wide = menu::wide(&label);
    // SAFETY: Updates accessible caption and tooltip on our owned swatch control.
    unsafe {
        let _ = DefWindowProcW(
            swatch_hwnd,
            WM_SETTEXT,
            WPARAM(0),
            LPARAM(wide.as_ptr() as isize),
        );
        if let Ok(parent) = GetParent(swatch_hwnd) {
            update_tooltip_text(parent, swatch_hwnd, &label);
            invalidate_preview(parent);
        }
        let _ = InvalidateRect(Some(swatch_hwnd), None, false);
    }
}

fn notify_toolbar_theme() {
    let owner = OWNER.with(Cell::get);
    if !owner.is_invalid() {
        // SAFETY: Notifies our owned hidden toolbar window to refresh its surface if visible.
        let _ = unsafe { PostMessageW(Some(owner), WM_THEMECHANGED, WPARAM(0), LPARAM(0)) };
    }
}

fn rebuild(hwnd: HWND, close_pickers: bool) {
    if close_pickers {
        theme_picker::close();
        language_picker::close();
        search_picker::close();
        translate_picker::close();
        transform_picker::close();
        accent_picker::close();
        more_picker::close();
        clipboard_picker::close();
    }
    // SAFETY: Enumerate and destroy only this owned window's controls, replacing their font.
    unsafe {
        destroy_swatch_tooltip();
        HOVERED.with(|slot| slot.set(HWND::default()));
        SWATCH_HOVER.with(|slot| slot.set(None));
        CAPTION_HOVER.with(|slot| slot.set(None));
        CAPTION_PRESSED.with(|slot| slot.set(None));
        CAPTION_TRACKING.with(|slot| slot.set(false));
        let _ = EnumChildWindows(Some(hwnd), Some(destroy_child), LPARAM(0));
        release_font();
        let title = menu::wide(&i18n::t("settings-window-title"));
        let _ = SetWindowTextW(hwnd, PCWSTR(title.as_ptr()));
        if populate(hwnd).is_err() {
            let _ = DestroyWindow(hwnd);
            return;
        }
        apply_theme(hwnd);
    }
}

extern "system" fn destroy_child(hwnd: HWND, _: LPARAM) -> windows::core::BOOL {
    // SAFETY: EnumChildWindows supplies a child HWND of the settings window.
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
    true.into()
}

fn release_font() {
    let font = FONT.with(|slot| slot.replace(HFONT::default()));
    if !font.is_invalid() {
        // SAFETY: All controls have been destroyed before their owned font is released.
        let _ = unsafe { DeleteObject(font.into()) };
    }
}

pub(super) fn close() {
    let hwnd = WINDOW.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Closes only our owned settings window on the UI thread.
        let _ = unsafe { DestroyWindow(hwnd) };
    }
}

pub(super) fn sync_enabled() {
    let hwnd = WINDOW.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Updates only the owned Enabled checkbox inside our live settings window.
        unsafe {
            if let Ok(check) = GetDlgItem(Some(hwnd), ID_ENABLED as i32) {
                set_check(check, menu::is_enabled());
                let _ = InvalidateRect(Some(check), None, false);
            }
        }
    }
}

pub(super) fn refresh_wallpaper_visuals() {
    let hwnd = WINDOW.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Refreshes our owned Theme picker button and Preview canvas on wallpaper change.
        unsafe {
            if let Ok(picker) = GetDlgItem(Some(hwnd), 100) {
                let summary_text = theme_summary();
                let summary = menu::wide(&summary_text);
                let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                update_tooltip_text(hwnd, picker, &summary_text);
                let _ = InvalidateRect(Some(picker), None, false);
            }
            invalidate_preview(hwnd);
        }
    }
}

pub(super) fn refresh_system_accent() {
    let hwnd = WINDOW.with(Cell::get);
    if !hwnd.is_invalid() {
        apply_theme(hwnd);
        invalidate_preview(hwnd);
    }
    super::about::invalidate();
    theme_picker::invalidate();
    language_picker::invalidate();
    search_picker::invalidate();
    translate_picker::invalidate();
    transform_picker::invalidate();
    more_picker::invalidate();
    clipboard_picker::invalidate();
    accent_picker::refresh_system_accent();
}

pub(super) fn sync_startup() {
    let hwnd = WINDOW.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Updates only the owned Start-with-Windows checkbox inside our live settings window.
        unsafe {
            if let Ok(check) = GetDlgItem(Some(hwnd), ID_STARTUP as i32) {
                set_check(check, menu::has_startup_entry());
                let _ = InvalidateRect(Some(check), None, false);
            }
        }
    }
}

pub(super) fn dispatch(message: &mut MSG) -> bool {
    let hwnd = WINDOW.with(Cell::get);
    if hwnd.is_invalid() {
        return false;
    }
    // SAFETY: The settings HWND and the message are owned by the current message loop.
    unsafe {
        if message.message == WM_KEYDOWN
            && message.wParam.0 == VK_ESCAPE.0 as usize
            && (message.hwnd == hwnd || IsChild(hwnd, message.hwnd).as_bool())
        {
            let focus = GetFocus();
            let combo_dropped =
                !focus.is_invalid() && SendMessageW(focus, CB_GETDROPPEDSTATE, None, None).0 != 0;
            if !combo_dropped {
                let _ = DestroyWindow(hwnd);
                return true;
            }
        }
        IsDialogMessageW(hwnd, message).as_bool()
    }
}

const fn rgb(red: u8, green: u8, blue: u8) -> COLORREF {
    COLORREF((red as u32) | ((green as u32) << 8) | ((blue as u32) << 16))
}

const fn d2d_rect(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

#[derive(Clone, Copy)]
struct Palette {
    background: D2D1_COLOR_F,
    section: D2D1_COLOR_F,
    control: D2D1_COLOR_F,
    control_hover: D2D1_COLOR_F,
    control_pressed: D2D1_COLOR_F,
    outline: D2D1_COLOR_F,
    check_outline: D2D1_COLOR_F,
    text: D2D1_COLOR_F,
    button_text: D2D1_COLOR_F,
    muted: D2D1_COLOR_F,
    disabled: D2D1_COLOR_F,
    accent: D2D1_COLOR_F,
    accent_text: D2D1_COLOR_F,
    popup_bg: D2D1_COLOR_F,
    popup_bg_ref: COLORREF,
    popup_text: D2D1_COLOR_F,
    popup_text_ref: COLORREF,
    section_ref: COLORREF,
    background_ref: COLORREF,
    high_contrast: bool,
}

#[derive(Clone, Copy)]
struct PreviewPalette {
    stage_top_left: D2D1_COLOR_F,
    stage_outline: D2D1_COLOR_F,
    wedge: D2D1_COLOR_F,
    wedge_active: D2D1_COLOR_F,
    wedge_disabled: D2D1_COLOR_F,
    rim: D2D1_COLOR_F,
    accent_arc: D2D1_COLOR_F,
    hub: D2D1_COLOR_F,
    ink: D2D1_COLOR_F,
    active_ink: D2D1_COLOR_F,
    disabled_ink: D2D1_COLOR_F,
    text_shadow: D2D1_COLOR_F,
    sheen: D2D1_COLOR_F,
}

fn system_palette() -> Palette {
    // SAFETY: Read system colors without modifying Windows settings.
    unsafe {
        let window_ref = COLORREF(GetSysColor(COLOR_WINDOW));
        let face_ref = COLORREF(GetSysColor(COLOR_BTNFACE));
        let text_ref = COLORREF(GetSysColor(COLOR_WINDOWTEXT));
        let btn_text_ref = COLORREF(GetSysColor(COLOR_BTNTEXT));
        let accent_ref = COLORREF(GetSysColor(COLOR_HIGHLIGHT));
        let accent_text_ref = COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT));
        let disabled_ref = COLORREF(GetSysColor(COLOR_GRAYTEXT));
        let window = from_colorref(window_ref, 1.0);
        let face = from_colorref(face_ref, 1.0);
        let text = from_colorref(text_ref, 1.0);
        let button_text = from_colorref(btn_text_ref, 1.0);
        let accent = from_colorref(accent_ref, 1.0);
        let accent_text = from_colorref(accent_text_ref, 1.0);
        let disabled = from_colorref(disabled_ref, 1.0);
        Palette {
            background: window,
            section: window,
            control: face,
            control_hover: accent,
            control_pressed: accent,
            outline: text,
            check_outline: text,
            text,
            button_text,
            muted: text,
            disabled,
            accent,
            accent_text,
            popup_bg: window,
            popup_bg_ref: window_ref,
            popup_text: text,
            popup_text_ref: text_ref,
            section_ref: window_ref,
            background_ref: window_ref,
            high_contrast: true,
        }
    }
}

fn amoled_palette() -> Palette {
    let accent_ref = menu::effective_accent_colorref();
    let accent_text_ref = menu::effective_accent_text_colorref();
    let bg_ref = rgb(0, 0, 0);
    let section_ref = rgb(10, 10, 13);
    let popup_bg_ref = rgb(16, 16, 20);
    let text_ref = rgb(245, 245, 247);
    Palette {
        background: rgba(0, 0, 0, 1.0),
        section: rgba(10, 10, 13, 1.0),
        control: rgba(20, 20, 24, 1.0),
        control_hover: rgba(30, 30, 36, 1.0),
        control_pressed: rgba(14, 14, 18, 1.0),
        outline: rgba(34, 34, 42, 1.0),
        check_outline: rgba(126, 126, 138, 1.0),
        text: rgba(245, 245, 247, 1.0),
        button_text: rgba(245, 245, 247, 1.0),
        muted: rgba(148, 148, 160, 1.0),
        disabled: rgba(148, 148, 160, 1.0),
        accent: from_colorref(accent_ref, 1.0),
        accent_text: from_colorref(accent_text_ref, 1.0),
        popup_bg: rgba(16, 16, 20, 1.0),
        popup_bg_ref,
        popup_text: rgba(245, 245, 247, 1.0),
        popup_text_ref: text_ref,
        section_ref,
        background_ref: bg_ref,
        high_contrast: false,
    }
}

fn preview_palette(
    preset: ThemePreset,
    custom_opacity: Option<u8>,
    transparent: bool,
    colors: Palette,
    backdrop_index: usize,
) -> PreviewPalette {
    if colors.high_contrast {
        // SAFETY: Standard read-only High Contrast disabled text color query.
        let disabled_ink = from_colorref(COLORREF(unsafe { GetSysColor(COLOR_GRAYTEXT) }), 1.0);
        return PreviewPalette {
            stage_top_left: colors.control,
            stage_outline: colors.outline,
            wedge: colors.background,
            wedge_active: colors.accent,
            wedge_disabled: colors.background,
            rim: colors.text,
            accent_arc: colors.accent,
            hub: colors.background,
            ink: colors.text,
            active_ink: colors.accent_text,
            disabled_ink,
            text_shadow: rgba(0, 0, 0, 0.0),
            sheen: rgba(0, 0, 0, 0.0),
        };
    }
    let stage = preview_backdrop(backdrop_index);
    // Drive the preview directly from the exact same surface resolver as the live toolbar
    // so Preview == Live in every theme and opacity setting.
    let ts = resolve_theme_surface_for_preset(
        preset,
        custom_opacity,
        transparent,
        transparent,
        menu::custom_accent_rgb(),
    );
    PreviewPalette {
        stage_top_left: stage.top_left,
        stage_outline: stage.outline,
        wedge: ts.surface,
        wedge_active: ts.hover,
        wedge_disabled: ts.empty_wedge,
        rim: ts.rim,
        accent_arc: ts.arc_hover,
        hub: ts.hub,
        ink: ts.ink,
        active_ink: ts.active_ink,
        disabled_ink: ts.disabled_ink,
        text_shadow: ts.text_shadow,
        sheen: ts.sheen,
    }
}

fn palette() -> Palette {
    PALETTE.with(|colors| colors.get().unwrap_or_else(amoled_palette))
}

fn apply_theme(hwnd: HWND) {
    // SAFETY: The settings HWND is owned by this thread and attribute arguments are sized correctly.
    unsafe {
        // The settings popup is always pure AMOLED black (unless Windows High Contrast is enabled).
        // Selected themes apply exclusively to the preview and the floating toolbar.
        clear_system_backdrop(hwnd);
        let high_contrast = apply_amoled_chrome(hwnd, rgb(30, 30, 36));
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
        let colors = if high_contrast {
            system_palette()
        } else {
            amoled_palette()
        };
        PALETTE.with(|palette| palette.set(Some(colors)));
        for id in [102, 103, 104] {
            if let Ok(combo) = GetDlgItem(Some(hwnd), id) {
                style_combobox_dropdown(combo, high_contrast);
            }
        }
        style_tooltip_window(SWATCH_TIP.with(Cell::get), high_contrast);
        let _ = RedrawWindow(
            Some(hwnd),
            None,
            None,
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
        );
    }
}

fn settings_scale(hwnd: HWND, bounds: RECT) -> f64 {
    // SAFETY: Reads the DPI of the live settings window without changing its state.
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    (f64::from(dpi) / 96.0)
        .min(f64::from(bounds.right.max(1)) / f64::from(WIDTH))
        .min(f64::from(bounds.bottom.max(1)) / f64::from(HEIGHT))
        .max(0.5)
}

fn window_scale() -> f32 {
    let hwnd = WINDOW.with(Cell::get);
    if hwnd.is_invalid() {
        return 1.0;
    }
    let mut bounds = RECT::default();
    // SAFETY: Reads client bounds of our live settings window.
    if unsafe { GetClientRect(hwnd, &mut bounds) }.is_ok() {
        settings_scale(hwnd, bounds).max(0.5) as f32
    } else {
        1.0
    }
}

fn combo_item_heights(scale: f32, edge_px: i32) -> (i32, i32) {
    let scale = scale.max(0.5);
    let row_pitch = (50.0 * scale).floor() as i32;
    let combo_top = (19.0 * scale).round() as i32;
    let min_gap = (3.0 * scale).round().max(2.0) as i32;
    let border_overhead = (edge_px.max(1) * 2 + 2).max(4);
    let max_closed_item = (row_pitch - combo_top - min_gap - border_overhead).max(12);
    let desired_closed = (22.0 * scale).round().max(12.0) as i32;
    let closed_h = desired_closed.min(max_closed_item);
    let dropdown_h = (28.0 * scale).round().max(22.0) as i32;
    (closed_h, dropdown_h)
}

fn current_combo_item_heights(hwnd: HWND) -> (i32, i32) {
    let scale = window_scale();
    // SAFETY: Read-only DPI and standard edge metric queries for our settings HWND.
    let edge_px = unsafe {
        let dpi = if hwnd.is_invalid() {
            96
        } else {
            GetDpiForWindow(hwnd).max(96)
        };
        let e = GetSystemMetricsForDpi(SM_CYEDGE, dpi);
        if e > 0 {
            e
        } else {
            GetSystemMetrics(SM_CYEDGE).max(2)
        }
    };
    combo_item_heights(scale, edge_px)
}

struct TextFormats {
    scale: f32,
    titlebar: IDWriteTextFormat,
    titlebar_muted: IDWriteTextFormat,
    heading: IDWriteTextFormat,
    field: IDWriteTextFormat,
    body: IDWriteTextFormat,
    body_center: IDWriteTextFormat,
    muted_right: IDWriteTextFormat,
    preview_normal: IDWriteTextFormat,
    preview_radial: IDWriteTextFormat,
    preview_compact: IDWriteTextFormat,
    preview_tiny: IDWriteTextFormat,
    preview_list_normal: IDWriteTextFormat,
    preview_list_compact: IDWriteTextFormat,
    preview_list_tiny: IDWriteTextFormat,
    preview_hub: IDWriteTextFormat,
}

impl TextFormats {
    fn new(write: &IDWriteFactory, scale: f32) -> Result<Self> {
        let locale_w = i18n::bcp47_wide();
        let rtl = i18n::is_rtl();
        let make = |size: f32, weight: DWRITE_FONT_WEIGHT, align: DWRITE_TEXT_ALIGNMENT| {
            // SAFETY: DirectWrite factory and static strings live throughout format creation.
            unsafe {
                let format = write.CreateTextFormat(
                    w!("Segoe UI Variable"),
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    (size * scale).max(7.0),
                    PCWSTR(locale_w.as_ptr()),
                )?;
                format.SetTextAlignment(align)?;
                format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                if rtl {
                    let _ = format.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
                }
                format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                let ellipsis = write.CreateEllipsisTrimmingSign(&format)?;
                format.SetTrimming(
                    &DWRITE_TRIMMING {
                        granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                        delimiter: 0,
                        delimiterCount: 0,
                    },
                    &ellipsis,
                )?;
                Ok::<IDWriteTextFormat, windows::core::Error>(format)
            }
        };
        Ok(Self {
            scale,
            titlebar: make(
                12.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?,
            titlebar_muted: make(
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
            )?,
            heading: make(
                15.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?,
            field: make(
                12.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?,
            body: make(
                13.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?,
            body_center: make(
                13.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?,
            muted_right: make(
                12.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
            )?,
            preview_normal: make(
                11.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?,
            preview_radial: make(
                10.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?,
            preview_compact: make(8.8, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER)?,
            preview_tiny: make(7.7, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_TEXT_ALIGNMENT_CENTER)?,
            preview_list_normal: make(
                11.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?,
            preview_list_compact: make(
                9.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?,
            preview_list_tiny: make(
                8.2,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
            )?,
            preview_hub: make(
                10.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
            )?,
        })
    }
}

struct PreviewWheelCache {
    key: (u32, u32, u32, u32, usize, u32, u32),
    wedges: Vec<ID2D1PathGeometry>,
    arcs: Vec<ID2D1PathGeometry>,
}

impl PreviewWheelCache {
    fn build(
        factory: &ID2D1Factory,
        center: Vector2,
        inner_r: f32,
        outer_r: f32,
        count: usize,
        gap: f32,
        arc_width: f32,
    ) -> Option<Self> {
        if count < 2 {
            return None;
        }
        let mut wedges = Vec::with_capacity(count);
        let mut arcs = Vec::with_capacity(count);
        let arc_r = (outer_r - arc_width * 0.45).max(inner_r + 1.0);
        for index in 0..count {
            wedges.push(create_wedge(factory, center, inner_r, outer_r, index, count, gap).ok()?);
            arcs.push(create_outer_arc(factory, center, arc_r, index, count, gap).ok()?);
        }
        Some(Self {
            key: (
                center.X.to_bits(),
                center.Y.to_bits(),
                inner_r.to_bits(),
                outer_r.to_bits(),
                count,
                gap.to_bits(),
                arc_width.to_bits(),
            ),
            wedges,
            arcs,
        })
    }
}

struct Renderer {
    factory: ID2D1Factory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    backdrop_brushes: [Option<ID2D1LinearGradientBrush>; PREVIEW_BACKDROPS.len()],
    stroke_round: ID2D1StrokeStyle,
    write: IDWriteFactory,
    formats: TextFormats,
    buffer: DibBuffer,
    wheel_cache: RefCell<Option<PreviewWheelCache>>,
    recreate_streak: u8,
}

impl Renderer {
    fn create_backdrop_brushes(
        target: &ID2D1DCRenderTarget,
    ) -> [Option<ID2D1LinearGradientBrush>; PREVIEW_BACKDROPS.len()] {
        // SAFETY: Target is a live single-threaded Direct2D render target on the UI thread.
        unsafe {
            std::array::from_fn(|index| {
                let b = PREVIEW_BACKDROPS[index];
                let stops = [
                    D2D1_GRADIENT_STOP {
                        position: 0.0,
                        color: b.top_left,
                    },
                    D2D1_GRADIENT_STOP {
                        position: 1.0,
                        color: b.bottom_right,
                    },
                ];
                let collection = target
                    .CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
                    .ok()?;
                target
                    .CreateLinearGradientBrush(
                        &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                            startPoint: Vector2::default(),
                            endPoint: Vector2 { X: 100.0, Y: 100.0 },
                        },
                        None,
                        &collection,
                    )
                    .ok()
            })
        }
    }

    fn new(scale: f32) -> Result<Self> {
        // SAFETY: Direct2D, DirectWrite, and scratch GDI DC stay on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let backdrop_brushes = Self::create_backdrop_brushes(&target);
            let stroke_round = create_round_stroke_style(&factory)?;
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let formats = TextFormats::new(&write, scale)?;
            let buffer = DibBuffer::new()?;
            Ok(Self {
                factory,
                target,
                brush,
                backdrop_brushes,
                stroke_round,
                write,
                formats,
                buffer,
                wheel_cache: RefCell::new(None),
                recreate_streak: 0,
            })
        }
    }

    fn ensure_scale(&mut self, scale: f32) {
        if (self.formats.scale - scale).abs() > 0.01
            && let Ok(formats) = TextFormats::new(&self.write, scale)
        {
            self.formats = formats;
        }
    }

    fn render_to_dc(
        &mut self,
        dc: HDC,
        dest: RECT,
        scale: f32,
        draw: impl FnOnce(&Self, f32, f32),
    ) -> PaintStatus {
        let width = dest.right - dest.left;
        let height = dest.bottom - dest.top;
        if !self.buffer.ensure_at_least(width, height) {
            return PaintStatus::Failed;
        }
        self.ensure_scale(scale);
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        // SAFETY: buffer.dc() holds a valid 32-bit DIBSection of at least width x height pixels.
        unsafe {
            if self.target.BindDC(self.buffer.dc(), &local).is_err() {
                return PaintStatus::Failed;
            }
            self.target.BeginDraw();
            self.target.SetTransform(&Matrix3x2::identity());
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            draw(self, width as f32, height as f32);
            let finish = self.target.EndDraw(None, None);
            if let Err(err) = finish {
                if err.code() == D2DERR_RECREATE_TARGET
                    && self.recreate_streak < 2
                    && let Ok((target, brush)) = create_bgra_dc_target(&self.factory)
                {
                    self.recreate_streak += 1;
                    self.backdrop_brushes = Self::create_backdrop_brushes(&target);
                    self.target = target;
                    self.brush = brush;
                    return PaintStatus::Recreated;
                }
                return PaintStatus::Failed;
            }
            self.recreate_streak = 0;
            if BitBlt(
                dc,
                dest.left,
                dest.top,
                width,
                height,
                Some(self.buffer.dc()),
                0,
                0,
                SRCCOPY,
            )
            .is_ok()
            {
                PaintStatus::Drawn
            } else {
                PaintStatus::Failed
            }
        }
    }

    fn clear(&self, color: D2D1_COLOR_F) {
        // SAFETY: Called only between BeginDraw and EndDraw.
        unsafe {
            self.target.Clear(Some(&color));
        }
    }

    fn fill_round_rect(
        &self,
        rect: D2D_RECT_F,
        radius: f32,
        fill: D2D1_COLOR_F,
        outline: D2D1_COLOR_F,
        stroke_width: f32,
    ) {
        // SAFETY: Called only between BeginDraw and EndDraw.
        unsafe {
            let rounded = D2D1_ROUNDED_RECT {
                rect,
                radiusX: radius,
                radiusY: radius,
            };
            if fill.a > 0.0 {
                self.brush.SetColor(&fill);
                self.target.FillRoundedRectangle(&rounded, &self.brush);
            }
            if stroke_width > 0.0 && outline.a > 0.0 {
                let inset = stroke_width * 0.5;
                let border = D2D1_ROUNDED_RECT {
                    rect: d2d_rect(
                        rect.left + inset,
                        rect.top + inset,
                        rect.right - inset,
                        rect.bottom - inset,
                    ),
                    radiusX: (radius - inset).max(0.0),
                    radiusY: (radius - inset).max(0.0),
                };
                self.brush.SetColor(&outline);
                self.target
                    .DrawRoundedRectangle(&border, &self.brush, stroke_width, None);
            }
        }
    }

    fn fill_backdrop_round_rect(
        &self,
        backdrop_index: usize,
        rect: D2D_RECT_F,
        radius: f32,
        fallback_fill: D2D1_COLOR_F,
        outline: D2D1_COLOR_F,
        use_gradient: bool,
    ) {
        // SAFETY: Called only between BeginDraw and EndDraw using cached device-bound gradient brushes.
        unsafe {
            let rounded = D2D1_ROUNDED_RECT {
                rect,
                radiusX: radius,
                radiusY: radius,
            };
            if use_gradient
                && let Some(grad) = self
                    .backdrop_brushes
                    .get(backdrop_index)
                    .and_then(Option::as_ref)
            {
                grad.SetStartPoint(Vector2 {
                    X: rect.left,
                    Y: rect.top,
                });
                grad.SetEndPoint(Vector2 {
                    X: rect.right,
                    Y: rect.bottom,
                });
                self.target.FillRoundedRectangle(&rounded, grad);
            } else {
                self.brush.SetColor(&fallback_fill);
                self.target.FillRoundedRectangle(&rounded, &self.brush);
            }
            if outline.a > 0.0 {
                let border = D2D1_ROUNDED_RECT {
                    rect: d2d_rect(
                        rect.left + 0.5,
                        rect.top + 0.5,
                        rect.right - 0.5,
                        rect.bottom - 0.5,
                    ),
                    radiusX: (radius - 0.5).max(0.0),
                    radiusY: (radius - 0.5).max(0.0),
                };
                self.brush.SetColor(&outline);
                self.target
                    .DrawRoundedRectangle(&border, &self.brush, 1.0, None);
            }
        }
    }

    fn fill_circle(
        &self,
        center: Vector2,
        radius: f32,
        fill: D2D1_COLOR_F,
        outline: D2D1_COLOR_F,
        stroke_width: f32,
    ) {
        // SAFETY: Called only between BeginDraw and EndDraw.
        unsafe {
            let ellipse = D2D1_ELLIPSE {
                point: center,
                radiusX: radius,
                radiusY: radius,
            };
            if fill.a > 0.0 {
                self.brush.SetColor(&fill);
                self.target.FillEllipse(&ellipse, &self.brush);
            }
            if stroke_width > 0.0 && outline.a > 0.0 {
                let inset = stroke_width * 0.5;
                let border = D2D1_ELLIPSE {
                    point: center,
                    radiusX: (radius - inset).max(0.5),
                    radiusY: (radius - inset).max(0.5),
                };
                self.brush.SetColor(&outline);
                self.target
                    .DrawEllipse(&border, &self.brush, stroke_width, None);
            }
        }
    }

    fn draw_wheel_wedge(
        &self,
        spec: WedgeSpec,
        fill: D2D1_COLOR_F,
        rim: D2D1_COLOR_F,
        accent_arc: Option<(D2D1_COLOR_F, f32)>,
        arc_width: f32,
    ) {
        let WedgeSpec {
            center,
            inner_r,
            outer_r,
            index,
            count,
            gap,
        } = spec;
        let key = (
            center.X.to_bits(),
            center.Y.to_bits(),
            inner_r.to_bits(),
            outer_r.to_bits(),
            count,
            gap.to_bits(),
            arc_width.to_bits(),
        );
        let mut cache = self.wheel_cache.borrow_mut();
        if cache.as_ref().is_none_or(|c| c.key != key) {
            *cache = PreviewWheelCache::build(
                &self.factory,
                center,
                inner_r,
                outer_r,
                count,
                gap,
                arc_width,
            );
        }
        // SAFETY: Called only between BeginDraw and EndDraw using cached geometries on this UI thread.
        unsafe {
            if let Some(cached) = cache.as_ref() {
                if let Some(geometry) = cached.wedges.get(index) {
                    self.brush.SetColor(&fill);
                    self.target.FillGeometry(geometry, &self.brush, None);
                    self.brush.SetColor(&rim);
                    self.target.DrawGeometry(geometry, &self.brush, 1.0, None);
                }
                if let Some((arc_color, width)) = accent_arc
                    && let Some(arc_geo) = cached.arcs.get(index)
                {
                    self.brush.SetColor(&arc_color);
                    self.target
                        .DrawGeometry(arc_geo, &self.brush, width, Some(&self.stroke_round));
                }
            }
        }
    }

    fn draw_text(
        &self,
        text: &[u16],
        format: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        if text.is_empty() {
            return;
        }
        // SAFETY: Called only between BeginDraw and EndDraw; text slice lives through DrawText.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                text,
                format,
                &bounds,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn draw_line(&self, from: Vector2, to: Vector2, color: D2D1_COLOR_F, width: f32) {
        // SAFETY: Called only between BeginDraw and EndDraw.
        unsafe {
            self.brush.SetColor(&color);
            self.target
                .DrawLine(from, to, &self.brush, width, Some(&self.stroke_round));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PaintStatus {
    Drawn,
    Recreated,
    Failed,
}

#[derive(Clone, Copy)]
struct WedgeSpec {
    center: Vector2,
    inner_r: f32,
    outer_r: f32,
    index: usize,
    count: usize,
    gap: f32,
}

fn with_renderer(
    hwnd: HWND,
    dc: HDC,
    dest: RECT,
    scale: f32,
    draw: impl FnOnce(&Renderer, f32, f32),
) -> bool {
    let status = RENDERER.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = Renderer::new(scale).ok();
        }
        if let Some(renderer) = slot.as_mut() {
            renderer.render_to_dc(dc, dest, scale, draw)
        } else {
            PaintStatus::Failed
        }
    });
    if status == PaintStatus::Recreated && !hwnd.is_invalid() {
        // SAFETY: Schedule a clean repaint on our owned window after D2DERR_RECREATE_TARGET.
        let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
    }
    status == PaintStatus::Drawn
}

fn paint_sections(hwnd: HWND, dc: HDC, bounds: RECT) {
    let colors = palette();
    let scale = settings_scale(hwnd, bounds) as f32;
    let px = |value: i32| value as f32 * scale;
    let stroke = if colors.high_contrast {
        (1.5 * scale).max(1.0)
    } else {
        1.0
    };
    let rtl = i18n::is_rtl();
    let cap_hover = CAPTION_HOVER.with(Cell::get);
    let cap_pressed = CAPTION_PRESSED.with(Cell::get);
    let painted = with_renderer(hwnd, dc, bounds, scale, |renderer, width, height| {
        renderer.clear(colors.background);

        // Seamless custom AMOLED titlebar with app emblem, title, "Auto-saved | — ×".
        let tb = titlebar_layout(width, scale, rtl);
        // SAFETY: Called strictly inside active Direct2D BeginDraw..EndDraw.
        unsafe {
            draw_app_emblem(
                &renderer.target,
                &renderer.brush,
                &renderer.stroke_round,
                tb.emblem_x,
                tb.emblem_y,
                tb.emblem_k,
                1.2,
                colors.text,
            );
        }
        i18n::with_wide("settings-window-title", |title_w| {
            renderer.draw_text(title_w, &renderer.formats.titlebar, tb.title, colors.text);
        });
        i18n::with_wide("settings-auto-saved", |saved_w| {
            renderer.draw_text(
                saved_w,
                &renderer.formats.titlebar_muted,
                tb.auto_saved,
                colors.muted,
            );
        });
        // Subtle vertical "|" separator between "Auto-saved" and Minimize button.
        let sep_color = if colors.high_contrast {
            colors.outline
        } else {
            rgba(255, 255, 255, 0.18)
        };
        renderer.draw_line(
            Vector2 {
                X: tb.divider_x,
                Y: 11.0 * scale,
            },
            Vector2 {
                X: tb.divider_x,
                Y: 27.0 * scale,
            },
            sep_color,
            (1.0 * scale).max(1.0),
        );

        // Minimize button
        let min_hover = cap_hover == Some(CaptionBtn::Minimize);
        let min_press = cap_pressed == Some(CaptionBtn::Minimize) && min_hover;
        let (min_fill, min_ink) = if colors.high_contrast {
            if min_hover || min_press {
                (colors.accent, colors.accent_text)
            } else {
                (rgba(0, 0, 0, 0.0), colors.text)
            }
        } else if min_press {
            (rgba(255, 255, 255, 0.14), colors.text)
        } else if min_hover {
            (rgba(255, 255, 255, 0.09), colors.text)
        } else {
            (rgba(0, 0, 0, 0.0), colors.muted)
        };
        if min_fill.a > 0.0 {
            renderer.fill_round_rect(tb.minimize, 0.0, min_fill, rgba(0, 0, 0, 0.0), 0.0);
        }
        let min_cx = (tb.minimize.left + tb.minimize.right) * 0.5;
        let min_cy = (tb.minimize.top + tb.minimize.bottom) * 0.5;
        renderer.draw_line(
            Vector2 {
                X: min_cx - 5.0 * scale,
                Y: min_cy,
            },
            Vector2 {
                X: min_cx + 5.0 * scale,
                Y: min_cy,
            },
            min_ink,
            (1.25 * scale).max(1.0),
        );

        // Close button
        let close_hover = cap_hover == Some(CaptionBtn::Close);
        let close_press = cap_pressed == Some(CaptionBtn::Close) && close_hover;
        let (close_fill, close_ink) = if colors.high_contrast {
            if close_hover || close_press {
                (colors.accent, colors.accent_text)
            } else {
                (rgba(0, 0, 0, 0.0), colors.text)
            }
        } else if close_press {
            (rgba(165, 34, 22, 1.0), rgba(255, 255, 255, 1.0))
        } else if close_hover {
            (rgba(196, 43, 28, 1.0), rgba(255, 255, 255, 1.0))
        } else {
            (rgba(0, 0, 0, 0.0), colors.muted)
        };
        if close_fill.a > 0.0 {
            renderer.fill_round_rect(tb.close, 0.0, close_fill, rgba(0, 0, 0, 0.0), 0.0);
        }
        let close_cx = (tb.close.left + tb.close.right) * 0.5;
        let close_cy = (tb.close.top + tb.close.bottom) * 0.5;
        let arm = 4.5 * scale;
        let x_w = (1.25 * scale).max(1.0);
        renderer.draw_line(
            Vector2 {
                X: close_cx - arm,
                Y: close_cy - arm,
            },
            Vector2 {
                X: close_cx + arm,
                Y: close_cy + arm,
            },
            close_ink,
            x_w,
        );
        renderer.draw_line(
            Vector2 {
                X: close_cx + arm,
                Y: close_cy - arm,
            },
            Vector2 {
                X: close_cx - arm,
                Y: close_cy + arm,
            },
            close_ink,
            x_w,
        );

        let radius = 12.0 * scale;
        for (left, top, right, bottom) in SECTIONS {
            renderer.fill_round_rect(
                d2d_rect(px(left), px(top), px(right), px(bottom)),
                radius,
                colors.section,
                colors.outline,
                stroke,
            );
        }
        let frame_outline = if colors.high_contrast {
            colors.outline
        } else {
            rgba(40, 40, 50, 1.0)
        };
        renderer.fill_round_rect(
            d2d_rect(0.0, 0.0, width, height),
            8.0 * scale,
            rgba(0, 0, 0, 0.0),
            frame_outline,
            stroke,
        );
    });
    if !painted {
        // SAFETY: Live DC from WM_PAINT.
        unsafe {
            FillRect(dc, &bounds, brush(dc, colors.background_ref));
        }
    }
}

fn invalidate_preview(hwnd: HWND) {
    // SAFETY: The preview is an owned standard static child window.
    if let Ok(preview) = unsafe { GetDlgItem(Some(hwnd), 300) } {
        let _ = unsafe { InvalidateRect(Some(preview), None, false) };
    }
}

fn brush(dc: HDC, color: COLORREF) -> HBRUSH {
    // SAFETY: The stock brush is never deleted; its color is scoped to this DC.
    unsafe {
        let _ = SetDCBrushColor(dc, color);
        HBRUSH(GetStockObject(DC_BRUSH).0)
    }
}

fn style_combobox_dropdown(combo: HWND, high_contrast: bool) {
    // SAFETY: Queries the owned ComboBox dropdown HWND and applies native dark theme & border.
    unsafe {
        let mut info = COMBOBOXINFO {
            cbSize: size_of::<COMBOBOXINFO>() as u32,
            ..Default::default()
        };
        if GetComboBoxInfo(combo, &mut info).is_err() || info.hwndList.is_invalid() {
            return;
        }
        let list = info.hwndList;
        if high_contrast {
            let _ = SetWindowTheme(list, w!(""), None);
            let dark = 0_i32;
            let border = COLORREF(DWMWA_COLOR_DEFAULT);
            let _ = DwmSetWindowAttribute(
                list,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark as *const i32).cast(),
                size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                list,
                DWMWA_BORDER_COLOR,
                (&border as *const COLORREF).cast(),
                size_of::<COLORREF>() as u32,
            );
        } else {
            let _ = SetWindowTheme(list, w!("DarkMode_Explorer"), None);
            let dark = 1_i32;
            let border = rgb(36, 36, 44);
            let corner = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                list,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark as *const i32).cast(),
                size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                list,
                DWMWA_BORDER_COLOR,
                (&border as *const COLORREF).cast(),
                size_of::<COLORREF>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                list,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
                size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            );
        }
    }
}

fn draw_preview(item: &DRAWITEMSTRUCT) {
    let colors = palette();
    let backdrop_idx = PREVIEW_BG.with(Cell::get);
    let preview_colors = preview_palette(
        menu::active_theme(),
        menu::custom_glass_opacity(),
        !colors.high_contrast && glass::transparency_enabled() && glass::host_backdrop_supported(),
        colors,
        backdrop_idx,
    );
    let has_searches = menu::enabled_search_count() > 0;
    let has_translates = menu::effective_translate_count() > 0;
    let has_transforms = menu::selected_transform_count() > 0;
    let has_more = menu::selected_more_count() > 0;
    let action_enabled = |action: Action| match action {
        Action::Search => has_searches,
        Action::Translate => has_translates,
        Action::Transform => has_transforms,
        Action::More => has_more,
        _ => true,
    };
    let actions: Vec<_> = ACTIONS
        .into_iter()
        .enumerate()
        .filter(|&(index, _)| menu::visible(index))
        .map(|(_, action)| action)
        .collect();
    let area = item.rcItem;
    let dc = item.hDC;
    let scale = window_scale();
    let mode = Preference::Content.get();
    let toolbar_layout = menu::toolbar_layout();
    let size_preset = Preference::Size.get();
    let rtl = i18n::is_rtl();
    with_renderer(item.hwndItem, dc, area, scale, |renderer, width, height| {
        renderer.clear(colors.section);
        let stage = d2d_rect(0.0, 0.0, width, height);
        renderer.fill_backdrop_round_rect(
            backdrop_idx,
            stage,
            10.0 * scale,
            preview_colors.stage_top_left,
            preview_colors.stage_outline,
            !colors.high_contrast,
        );
        if actions.is_empty() {
            i18n::with_wide("settings-section-visible", |message| {
                renderer.draw_text(
                    message,
                    &renderer.formats.body_center,
                    stage,
                    preview_colors.ink,
                );
            });
            return;
        }
        let local_area = RECT {
            left: 0,
            top: 0,
            right: width.round() as i32,
            bottom: height.round() as i32,
        };
        let layout = preview_layout(
            local_area,
            actions.len(),
            size_preset,
            mode,
            toolbar_layout,
            rtl,
            scale,
        );
        let active_index = actions
            .iter()
            .position(|&action| action == Action::Copy && action_enabled(action))
            .or_else(|| actions.iter().position(|&action| action_enabled(action)));
        if layout.kind == ToolbarLayout::Radial {
            let center = Vector2 {
                X: (layout.frame.left + layout.frame.right) as f32 * 0.5,
                Y: (layout.frame.top + layout.frame.bottom) as f32 * 0.5,
            };
            let gap = (3.0 * scale).max(2.0);
            let arc_w = (2.6 * scale).max(2.0);
            let count = actions.len();
            for (index, &action) in actions.iter().enumerate() {
                let enabled = action_enabled(action);
                let active = active_index == Some(index);
                let fill = if active {
                    preview_colors.wedge_active
                } else if !enabled {
                    preview_colors.wedge_disabled
                } else {
                    preview_colors.wedge
                };
                let arc = active.then_some((preview_colors.accent_arc, arc_w));
                renderer.draw_wheel_wedge(
                    WedgeSpec {
                        center,
                        inner_r: layout.inner_radius,
                        outer_r: layout.outer_radius,
                        index,
                        count,
                        gap,
                    },
                    fill,
                    preview_colors.rim,
                    arc,
                    arc_w,
                );
            }
            let hub_r = (layout.inner_radius - gap).max(10.0 * scale);
            renderer.fill_circle(center, hub_r, preview_colors.hub, preview_colors.rim, 1.0);
            if glass::should_draw_hub_emblem(size_preset, active_index.is_some()) {
                let k = (hub_r * 0.92 / 12.0).clamp(0.42 * scale, 1.05 * scale);
                if preview_colors.text_shadow.a > 0.0 {
                    // SAFETY: Called strictly inside active Direct2D BeginDraw..EndDraw.
                    unsafe {
                        draw_app_emblem(
                            &renderer.target,
                            &renderer.brush,
                            &renderer.stroke_round,
                            center.X - 12.0 * k,
                            center.Y - 12.0 * k + 1.0,
                            k,
                            (1.1 * scale).max(1.0),
                            preview_colors.text_shadow,
                        );
                    }
                }
                // SAFETY: Called strictly inside active Direct2D BeginDraw..EndDraw.
                unsafe {
                    draw_app_emblem(
                        &renderer.target,
                        &renderer.brush,
                        &renderer.stroke_round,
                        center.X - 12.0 * k,
                        center.Y - 12.0 * k,
                        k,
                        (1.1 * scale).max(1.0),
                        preview_colors.ink,
                    );
                }
            } else if let Some(&active_action) = active_index.and_then(|idx| actions.get(idx)) {
                let hub_pad = 3.0 * scale;
                let hub_fmt = if size_preset == 1 && mode == 1 {
                    &renderer.formats.preview_tiny
                } else if size_preset == 1 || mode == 1 {
                    &renderer.formats.preview_compact
                } else {
                    &renderer.formats.preview_hub
                };
                i18n::with_wide(active_action.label_key(false), |hub_label| {
                    renderer.draw_text(
                        hub_label,
                        hub_fmt,
                        d2d_rect(
                            center.X - hub_r + hub_pad,
                            center.Y - hub_r + hub_pad,
                            center.X + hub_r - hub_pad,
                            center.Y + hub_r - hub_pad,
                        ),
                        preview_colors.ink,
                    );
                });
            }
        } else {
            let shell_radius = if layout.kind.is_vertical() {
                10.0 * scale
            } else {
                12.0 * scale
            };
            renderer.fill_round_rect(
                d2d_rect(
                    layout.frame.left as f32,
                    layout.frame.top as f32,
                    layout.frame.right as f32,
                    layout.frame.bottom as f32,
                ),
                shell_radius,
                preview_colors.wedge,
                preview_colors.rim,
                1.0,
            );
            if preview_colors.sheen.a > 0.0 {
                let sheen_bottom =
                    (layout.frame.top as f32 + 1.5 * scale).min(layout.frame.bottom as f32);
                renderer.fill_round_rect(
                    d2d_rect(
                        layout.frame.left as f32 + shell_radius * 0.6,
                        layout.frame.top as f32 + 0.5,
                        layout.frame.right as f32 - shell_radius * 0.6,
                        sheen_bottom,
                    ),
                    0.5,
                    preview_colors.sheen,
                    rgba(0, 0, 0, 0.0),
                    0.0,
                );
            }
            if let Some(active_cell) = active_index.and_then(|idx| layout.cells.get(idx)) {
                let (hl_rect, hl_radius) = if layout.kind.is_vertical() {
                    (
                        d2d_rect(
                            active_cell.left as f32,
                            active_cell.top as f32 + 0.5 * scale,
                            active_cell.right as f32,
                            active_cell.bottom as f32 - 0.5 * scale,
                        ),
                        6.0 * scale,
                    )
                } else {
                    (
                        d2d_rect(
                            active_cell.left as f32 + 2.0 * scale,
                            active_cell.top as f32,
                            active_cell.right as f32 - 2.0 * scale,
                            active_cell.bottom as f32,
                        ),
                        8.0 * scale,
                    )
                };
                renderer.fill_round_rect(
                    hl_rect,
                    hl_radius,
                    preview_colors.wedge_active,
                    rgba(0, 0, 0, 0.0),
                    0.0,
                );
            }
        }
        let first_cell_h = layout
            .cells
            .first()
            .map_or(24.0 * scale, |c| (c.bottom - c.top) as f32);
        let text_fmt = match layout.kind {
            ToolbarLayout::Radial => {
                if size_preset == 4 && actions.len() >= 6 {
                    &renderer.formats.preview_tiny
                } else if actions.len() >= 6 || size_preset == 1 || size_preset == 4 {
                    &renderer.formats.preview_compact
                } else {
                    &renderer.formats.preview_radial
                }
            }
            ToolbarLayout::VerticalList => {
                if size_preset == 4 || first_cell_h < 19.5 * scale {
                    &renderer.formats.preview_list_tiny
                } else if size_preset == 1 || first_cell_h < 23.0 * scale {
                    &renderer.formats.preview_list_compact
                } else {
                    &renderer.formats.preview_list_normal
                }
            }
            ToolbarLayout::VerticalStack => {
                if size_preset == 4 || first_cell_h < 25.0 * scale {
                    &renderer.formats.preview_tiny
                } else if size_preset == 1 || first_cell_h < 32.0 * scale {
                    &renderer.formats.preview_compact
                } else {
                    &renderer.formats.preview_normal
                }
            }
            ToolbarLayout::Horizontal => {
                if size_preset == 4 {
                    &renderer.formats.preview_tiny
                } else if size_preset == 1 {
                    &renderer.formats.preview_compact
                } else {
                    &renderer.formats.preview_normal
                }
            }
        };
        let icon_px = layout.icon_size;
        let icon_scale = icon_px / 20.0;
        let stroke_w = (1.45 * icon_scale).max(1.0);
        let is_radial = layout.kind == ToolbarLayout::Radial;
        let is_vlist = layout.kind == ToolbarLayout::VerticalList;
        let is_vstack = layout.kind == ToolbarLayout::VerticalStack;
        for (index, (action, cell)) in actions.into_iter().zip(layout.cells).enumerate() {
            let left = cell.left as f32;
            let top = cell.top as f32;
            let right = cell.right as f32;
            let bottom = cell.bottom as f32;
            let enabled = action_enabled(action);
            let item_color = if active_index == Some(index) {
                preview_colors.active_ink
            } else if !enabled {
                preview_colors.disabled_ink
            } else {
                preview_colors.ink
            };
            if mode != 2 {
                let icon_x = if is_vlist && mode == 0 {
                    let pad = 7.0 * scale;
                    if rtl {
                        right - pad - icon_px
                    } else {
                        left + pad
                    }
                } else {
                    (left + right - icon_px) * 0.5
                };
                let icon_y = if mode == 1 || (is_vlist && mode == 0) {
                    (top + bottom - icon_px) * 0.5
                } else if is_radial {
                    top + 0.5 * scale
                } else {
                    top + 1.0 * scale
                };
                for path in icon_paths(action, false) {
                    for segment in path.windows(2) {
                        let pt = |(x, y): (i32, i32)| Vector2 {
                            X: icon_x + x as f32 * icon_scale,
                            Y: icon_y + y as f32 * icon_scale,
                        };
                        renderer.draw_line(pt(segment[0]), pt(segment[1]), item_color, stroke_w);
                    }
                }
            }
            if mode != 1 {
                let text_rect = if is_vlist {
                    let pad = 7.0 * scale;
                    if mode == 0 {
                        let gap = 6.0 * scale;
                        if rtl {
                            d2d_rect(left + pad, top, right - pad - icon_px - gap, bottom)
                        } else {
                            d2d_rect(left + pad + icon_px + gap, top, right - pad, bottom)
                        }
                    } else {
                        d2d_rect(left + pad, top, right - pad, bottom)
                    }
                } else {
                    let text_top = if mode == 0 {
                        top + icon_px + (if is_vstack || is_radial { 1.0 } else { 1.5 }) * scale
                    } else {
                        top
                    };
                    d2d_rect(left, text_top, right, bottom)
                };
                i18n::with_wide(action.label_key(false), |label| {
                    if active_index != Some(index) && preview_colors.text_shadow.a > 0.0 {
                        renderer.draw_text(
                            label,
                            text_fmt,
                            d2d_rect(
                                text_rect.left,
                                text_rect.top + 1.0,
                                text_rect.right,
                                text_rect.bottom + 1.0,
                            ),
                            preview_colors.text_shadow,
                        );
                    }
                    renderer.draw_text(label, text_fmt, text_rect, item_color);
                });
            }
        }
    });
}

struct PreviewGeometry {
    frame: RECT,
    cells: Vec<RECT>,
    kind: ToolbarLayout,
    inner_radius: f32,
    outer_radius: f32,
    icon_size: f32,
}

fn preview_layout(
    area: RECT,
    count: usize,
    size_preset: usize,
    mode: usize,
    toolbar_layout: ToolbarLayout,
    rtl: bool,
    scale: f32,
) -> PreviewGeometry {
    let scale = scale.max(0.5);
    let area_w = (area.right - area.left).max(1) as f32;
    let area_h = (area.bottom - area.top).max(1) as f32;
    let center_x = (area.left + area.right) as f32 * 0.5;
    let center_y = (area.top + area.bottom) as f32 * 0.5;
    if toolbar_layout == ToolbarLayout::Radial && count > 1 {
        // Ascending radial diameters mapped to storage IDs [Normal, Small, Large, XL, XS]:
        // 114 -> 130 -> 148 -> 164 -> 180 (+16..18 DIP per step, zero clamping at 100%),
        // compacted smoothly for Icon-only (0.86x) and Label-only (0.94x) to mirror live wheels.
        let mode_factor = match mode {
            1 => 0.86_f32,
            2 => 0.94_f32,
            _ => 1.0,
        };
        let desired_d =
            [148.0_f32, 130.0, 164.0, 180.0, 114.0][size_preset.min(4)] * mode_factor * scale;
        let max_d = (area_h - 8.0 * scale).min(area_w - 16.0 * scale).max(32.0);
        let diameter = desired_d.min(max_d);
        let outer_r = diameter * 0.5;
        let inner_ratio = if mode == 1 { 0.36 } else { 0.34 };
        let inner_r = (outer_r * inner_ratio).max(16.0 * scale);
        let mid_r = (inner_r + outer_r) * 0.5;
        let band = (outer_r - inner_r).max(10.0);
        let compact = count >= 6 || size_preset == 4 || size_preset == 1;
        let base_icon = if mode == 1 {
            match size_preset {
                4 => 11.5,
                1 => 13.0,
                2 => 15.5,
                3 => 17.0,
                _ if count >= 6 => 13.5,
                _ => 15.0,
            }
        } else {
            match size_preset {
                4 => 9.5,
                1 => 10.5,
                2 => 12.0,
                3 => 13.0,
                _ if count >= 6 => 10.5,
                _ => 11.5,
            }
        };
        let icon_size = base_icon * scale;
        let sector_chord =
            (2.0 * mid_r * (std::f32::consts::PI / count as f32).sin() - 5.0 * scale).max(14.0);
        let cell_w = match mode {
            1 => (icon_size + 4.0 * scale).min(sector_chord),
            _ => {
                let desired = if compact { 44.0 } else { 52.0 } * scale;
                desired.min(sector_chord).min(band * 1.15)
            }
        };
        let cell_h = match mode {
            0 => (icon_size + (if compact { 15.0 } else { 16.5 }) * scale).min(band - 4.0 * scale),
            1 => (icon_size + 4.0 * scale).min(band - 4.0 * scale),
            _ => (if compact { 16.0 } else { 18.0 } * scale).min(band - 4.0 * scale),
        };
        let hw = cell_w * 0.5;
        let hh = cell_h * 0.5;
        let safe_outer = (outer_r - 3.0 * scale).max(mid_r);
        let mut ring_r = mid_r;
        for index in 0..count {
            let angle = std::f64::consts::TAU * index as f64 / count as f64;
            let (s, c) = angle.sin_cos();
            let s = s.abs() as f32;
            let c = c.abs() as f32;
            let b = s * hw + c * hh;
            let q = hw * hw + hh * hh - safe_outer * safe_outer;
            let max_r = (-b + (b * b - q).max(0.0).sqrt()).max(inner_r);
            ring_r = ring_r.min(max_r);
        }
        let half_d = outer_r.round() as i32;
        let cx_i = center_x.round() as i32;
        let cy_i = center_y.round() as i32;
        let frame = RECT {
            left: cx_i - half_d,
            top: cy_i - half_d,
            right: cx_i + half_d,
            bottom: cy_i + half_d,
        };
        let cells = (0..count)
            .map(|index| {
                let angle = std::f64::consts::TAU * index as f64 / count as f64;
                let (sin, cos) = angle.sin_cos();
                let x = center_x + sin as f32 * ring_r;
                let y = center_y - cos as f32 * ring_r;
                RECT {
                    left: (x - hw).round() as i32,
                    top: (y - hh).round() as i32,
                    right: (x + hw).round() as i32,
                    bottom: (y + hh).round() as i32,
                }
            })
            .collect();
        return PreviewGeometry {
            frame,
            cells,
            kind: ToolbarLayout::Radial,
            inner_radius: inner_r,
            outer_radius: outer_r,
            icon_size,
        };
    }
    if toolbar_layout.is_vertical() {
        let count_f = count.max(1) as f32;
        let is_list = toolbar_layout == ToolbarLayout::VerticalList;
        let desired_w = if is_list {
            match mode {
                1 => [38.0_f32, 34.0, 44.0, 50.0, 29.0][size_preset.min(4)],
                2 => [128.0_f32, 112.0, 146.0, 164.0, 96.0][size_preset.min(4)],
                _ => [146.0_f32, 128.0, 166.0, 186.0, 110.0][size_preset.min(4)],
            }
        } else {
            match mode {
                1 => [40.0_f32, 35.0, 46.0, 52.0, 30.0][size_preset.min(4)],
                _ => [64.0_f32, 56.0, 74.0, 84.0, 48.0][size_preset.min(4)],
            }
        } * scale;
        let pill_w = desired_w.min((area_w - 24.0 * scale).max(24.0));
        let desired_row_h = if is_list {
            match mode {
                1 => [23.0_f32, 20.0, 26.0, 28.5, 17.0][size_preset.min(4)],
                2 => [22.5_f32, 19.5, 25.5, 28.0, 16.5][size_preset.min(4)],
                _ => [24.0_f32, 21.0, 27.0, 29.5, 18.0][size_preset.min(4)],
            }
        } else {
            match mode {
                1 => [25.0_f32, 22.0, 28.5, 32.0, 19.0][size_preset.min(4)],
                2 => [23.5_f32, 20.5, 26.5, 30.0, 18.0][size_preset.min(4)],
                _ => [30.0_f32, 26.5, 34.0, 38.0, 23.0][size_preset.min(4)],
            }
        } * scale;
        let pad_x = (if is_list { 5.0 } else { 4.0 } * scale).round();
        let pad_y = (if is_list { 4.5 } else { 4.0 } * scale).round();
        let max_inner_h = (area_h - 8.0 * scale - pad_y * 2.0).max(count_f * 14.0 * scale);
        let row_h = desired_row_h.min(max_inner_h / count_f).max(14.0 * scale);
        let pill_h = (row_h * count_f + pad_y * 2.0).min(area_h - 6.0 * scale);
        let frame_left = (center_x - pill_w * 0.5).round() as i32;
        let frame_top = (center_y - pill_h * 0.5).round() as i32;
        let frame = RECT {
            left: frame_left,
            top: frame_top,
            right: frame_left + pill_w.round() as i32,
            bottom: frame_top + pill_h.round() as i32,
        };
        let pad_x_i = pad_x as i32;
        let pad_y_i = pad_y as i32;
        let inner_h = (frame.bottom - frame.top - pad_y_i * 2).max(count as i32) as f32;
        let actual_row_h = inner_h / count_f;
        let icon_size = if mode == 1 {
            (actual_row_h * 0.62).clamp(9.0 * scale, 16.5 * scale)
        } else if is_list {
            (actual_row_h * 0.56).clamp(8.5 * scale, 14.0 * scale)
        } else {
            (actual_row_h * 0.38).clamp(7.5 * scale, 13.5 * scale)
        };
        let cells = (0..count)
            .map(|index| RECT {
                left: frame.left + pad_x_i,
                top: frame.top + pad_y_i + (index as f32 * actual_row_h).round() as i32,
                right: frame.right - pad_x_i,
                bottom: frame.top + pad_y_i + ((index + 1) as f32 * actual_row_h).round() as i32,
            })
            .collect();
        return PreviewGeometry {
            frame,
            cells,
            kind: toolbar_layout,
            inner_radius: 0.0,
            outer_radius: 0.0,
            icon_size,
        };
    }
    let count_f = count.max(1) as f32;
    // Ascending steps [Normal, Small, Large, XL, XS]: 44 -> 51 -> 58 -> 66 -> 74
    // so all 5 presets stay strictly distinct even with all 8 actions enabled.
    let base_step = [58.0_f32, 51.0, 66.0, 74.0, 44.0][size_preset.min(4)] * scale;
    let desired_step = if mode == 1 {
        base_step * 0.65
    } else {
        base_step
    };
    let padding_x = 12.0 * scale;
    let step = ((area_w - padding_x * 2.0) / count_f)
        .min(desired_step)
        .max(16.0);
    let pill_w = step * count_f + 12.0 * scale;
    let base_h = [48.0_f32, 42.0, 56.0, 64.0, 36.0][size_preset.min(4)] * scale;
    let desired_h = if mode == 0 { base_h } else { base_h * 0.78 };
    let pill_h = desired_h.min((area_h - 14.0 * scale).max(20.0));
    let frame_left = (center_x - pill_w * 0.5).round() as i32;
    let frame_top = (center_y - pill_h * 0.5).round() as i32;
    let frame = RECT {
        left: frame_left,
        top: frame_top,
        right: frame_left + pill_w.round() as i32,
        bottom: frame_top + pill_h.round() as i32,
    };
    let compact = size_preset == 1 || size_preset == 4;
    let tiny = size_preset == 4;
    let inner_pad_x = (6.0 * scale).round() as i32;
    let inner_pad_y = (if tiny {
        3.0
    } else if compact {
        4.0
    } else {
        5.0
    } * scale)
        .round() as i32;
    let icon_size = if mode == 1 {
        if tiny {
            14.0
        } else if compact {
            16.0
        } else {
            18.0
        }
    } else if tiny {
        11.0
    } else if compact {
        13.5
    } else {
        16.0
    } * scale;
    let cells = (0..count)
        .map(|index| {
            let visual = if rtl {
                count.saturating_sub(1).saturating_sub(index)
            } else {
                index
            };
            let left = frame.left + inner_pad_x + (visual as f32 * step).round() as i32;
            let right = frame.left + inner_pad_x + ((visual + 1) as f32 * step).round() as i32;
            RECT {
                left,
                top: frame.top + inner_pad_y,
                right,
                bottom: frame.bottom - inner_pad_y,
            }
        })
        .collect();
    PreviewGeometry {
        frame,
        cells,
        kind: ToolbarLayout::Horizontal,
        inner_radius: 0.0,
        outer_radius: 0.0,
        icon_size,
    }
}

#[derive(Clone, Copy)]
#[repr(usize)]
enum ControlFace {
    Combo = 1,
    Picker,
    Swatches,
    Check,
    ToggleButton,
    Button,
    Label,
}

fn swatch_rect(index: usize, width: f32, height: f32, scale: f32, rtl: bool) -> D2D_RECT_F {
    let count = PREVIEW_BACKDROPS.len() as f32;
    let size = (16.5 * scale).min(height - 7.0 * scale).max(10.0);
    let gap = 8.0 * scale;
    let total_w = count * size + (count - 1.0) * gap;
    let visual_index = if rtl {
        PREVIEW_BACKDROPS
            .len()
            .saturating_sub(1)
            .saturating_sub(index)
    } else {
        index
    };
    let start_x = if rtl {
        3.0 * scale
    } else {
        (width - total_w - 3.0 * scale).max(3.0 * scale)
    };
    let left = start_x + visual_index as f32 * (size + gap);
    let top = (height - size) * 0.5;
    d2d_rect(left, top, left + size, top + size)
}

fn swatch_hit(x: f32, y: f32, width: f32, height: f32, scale: f32, rtl: bool) -> Option<usize> {
    let pad = 3.0 * scale;
    (0..PREVIEW_BACKDROPS.len()).find(|&index| {
        let rc = swatch_rect(index, width, height, scale, rtl);
        x >= rc.left - pad && x <= rc.right + pad && y >= rc.top - pad && y <= rc.bottom + pad
    })
}

unsafe extern "system" fn themed_control(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    // SAFETY: The subclass is installed only on this settings window's native controls.
    unsafe {
        if id == ControlFace::Swatches as usize {
            match message {
                WM_PAINT => {
                    let mut paint = PAINTSTRUCT::default();
                    let dc = BeginPaint(hwnd, &mut paint);
                    paint_control(hwnd, dc, id);
                    let _ = EndPaint(hwnd, &paint);
                    return LRESULT(0);
                }
                WM_PRINTCLIENT => {
                    paint_control(hwnd, HDC(wp.0 as _), id);
                    return LRESULT(0);
                }
                WM_ERASEBKGND => return LRESULT(1),
                WM_MOUSEMOVE => {
                    let mut bounds = RECT::default();
                    if GetClientRect(hwnd, &mut bounds).is_ok() {
                        let px = i32::from((lp.0 & 0xffff) as i16) as f32;
                        let py = i32::from(((lp.0 >> 16) & 0xffff) as i16) as f32;
                        let hit = swatch_hit(
                            px,
                            py,
                            (bounds.right - bounds.left) as f32,
                            (bounds.bottom - bounds.top) as f32,
                            window_scale(),
                            i18n::is_rtl(),
                        );
                        if SWATCH_HOVER.with(Cell::get) != hit {
                            SWATCH_HOVER.with(|slot| slot.set(hit));
                            let mut track = TRACKMOUSEEVENT {
                                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                                dwFlags: TME_LEAVE,
                                hwndTrack: hwnd,
                                dwHoverTime: 0,
                            };
                            let _ = TrackMouseEvent(&mut track);
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                    return LRESULT(0);
                }
                WM_MOUSELEAVE => {
                    if SWATCH_HOVER.with(|slot| slot.replace(None)).is_some() {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    return LRESULT(0);
                }
                WM_GETDLGCODE => {
                    if lp.0 != 0 {
                        let msg = &*(lp.0 as *const MSG);
                        if msg.message == WM_KEYDOWN
                            && matches!(
                                VIRTUAL_KEY(msg.wParam.0 as u16),
                                VK_LEFT
                                    | VK_RIGHT
                                    | VK_UP
                                    | VK_DOWN
                                    | VK_HOME
                                    | VK_END
                                    | VK_SPACE
                                    | VK_RETURN
                            )
                        {
                            return LRESULT(DLGC_WANTMESSAGE as isize);
                        }
                    }
                    return LRESULT(DLGC_WANTARROWS as isize);
                }
                WM_SETFOCUS | WM_KILLFOCUS => {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                    return LRESULT(0);
                }
                WM_KEYDOWN => {
                    let count = PREVIEW_BACKDROPS.len();
                    let cur = PREVIEW_BG.with(Cell::get);
                    let rtl = i18n::is_rtl();
                    let next = match VIRTUAL_KEY(wp.0 as u16) {
                        VK_LEFT => Some(if rtl {
                            (cur + 1) % count
                        } else {
                            (cur + count - 1) % count
                        }),
                        VK_RIGHT => Some(if rtl {
                            (cur + count - 1) % count
                        } else {
                            (cur + 1) % count
                        }),
                        VK_UP => Some((cur + count - 1) % count),
                        VK_DOWN | VK_SPACE | VK_RETURN => Some((cur + 1) % count),
                        VK_HOME => Some(0),
                        VK_END => Some(count - 1),
                        _ => None,
                    };
                    if let Some(chosen) = next {
                        select_preview_backdrop(hwnd, chosen);
                        return LRESULT(0);
                    }
                    return DefSubclassProc(hwnd, message, wp, lp);
                }
                WM_LBUTTONDOWN => {
                    let _ = SetFocus(Some(hwnd));
                    let mut bounds = RECT::default();
                    if GetClientRect(hwnd, &mut bounds).is_ok() {
                        let px = i32::from((lp.0 & 0xffff) as i16) as f32;
                        let py = i32::from(((lp.0 >> 16) & 0xffff) as i16) as f32;
                        if let Some(chosen) = swatch_hit(
                            px,
                            py,
                            (bounds.right - bounds.left) as f32,
                            (bounds.bottom - bounds.top) as f32,
                            window_scale(),
                            i18n::is_rtl(),
                        ) {
                            select_preview_backdrop(hwnd, chosen);
                        }
                    }
                    return LRESULT(0);
                }
                WM_NCDESTROY => {
                    SWATCH_HOVER.with(|slot| slot.set(None));
                    let _ = RemoveWindowSubclass(hwnd, Some(themed_control), id);
                    return DefSubclassProc(hwnd, message, wp, lp);
                }
                _ => return DefSubclassProc(hwnd, message, wp, lp),
            }
        }
        match message {
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut paint);
                paint_control(hwnd, dc, id);
                let _ = EndPaint(hwnd, &paint);
                LRESULT(0)
            }
            WM_PRINTCLIENT => {
                paint_control(hwnd, HDC(wp.0 as _), id);
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_MOUSEMOVE if id != ControlFace::Label as usize => {
                let prev = HOVERED.with(Cell::get);
                if prev != hwnd {
                    HOVERED.with(|slot| slot.set(hwnd));
                    if !prev.is_invalid() {
                        let _ = InvalidateRect(Some(prev), None, false);
                    }
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut track);
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                let result = DefSubclassProc(hwnd, message, wp, lp);
                if (id == ControlFace::Check as usize || id == ControlFace::ToggleButton as usize)
                    && GetCapture() == hwnd
                {
                    let _ = RedrawWindow(Some(hwnd), None, None, RDW_INVALIDATE | RDW_UPDATENOW);
                }
                result
            }
            WM_MOUSELEAVE if id != ControlFace::Label as usize => {
                if HOVERED.with(Cell::get) == hwnd {
                    HOVERED.with(|slot| slot.set(HWND::default()));
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                DefSubclassProc(hwnd, message, wp, lp)
            }
            WM_GETDLGCODE
                if id == ControlFace::Button as usize || id == ControlFace::Picker as usize =>
            {
                if lp.0 != 0 {
                    let msg = &*(lp.0 as *const MSG);
                    if msg.message == WM_KEYDOWN && VIRTUAL_KEY(msg.wParam.0 as u16) == VK_RETURN {
                        return LRESULT(DLGC_WANTMESSAGE as isize);
                    }
                }
                LRESULT(DLGC_BUTTON as isize)
            }
            WM_KEYDOWN
                if (id == ControlFace::Button as usize || id == ControlFace::Picker as usize)
                    && VIRTUAL_KEY(wp.0 as u16) == VK_RETURN =>
            {
                if (lp.0 & (1 << 30)) == 0 {
                    SendMessageW(hwnd, BM_CLICK, None, None);
                }
                LRESULT(0)
            }
            WM_SETTEXT if id != ControlFace::Combo as usize => {
                // Update text via DefWindowProcW so ButtonWndProc never paints classic Win32 white chrome.
                let result = DefWindowProcW(hwnd, message, wp, lp);
                let _ = InvalidateRect(Some(hwnd), None, false);
                result
            }
            WM_NCDESTROY => {
                if HOVERED.with(Cell::get) == hwnd {
                    HOVERED.with(|slot| slot.set(HWND::default()));
                }
                let _ = RemoveWindowSubclass(hwnd, Some(themed_control), id);
                DefSubclassProc(hwnd, message, wp, lp)
            }
            _ => {
                let result = DefSubclassProc(hwnd, message, wp, lp);
                if matches!(
                    message,
                    WM_SETFOCUS
                        | WM_KILLFOCUS
                        | WM_LBUTTONDOWN
                        | WM_LBUTTONUP
                        | WM_LBUTTONDBLCLK
                        | WM_CAPTURECHANGED
                        | WM_ENABLE
                        | WM_KEYDOWN
                        | WM_KEYUP
                        | WM_CHAR
                        | WM_MOUSEWHEEL
                        | WM_UPDATEUISTATE
                        | BM_SETCHECK
                        | BM_SETSTATE
                        | CB_SETCURSEL
                        | CB_SHOWDROPDOWN
                ) {
                    // BS_OWNERDRAW buttons/pickers never paint classic Win32 GetDC chrome, so coalesce
                    // their repaints via InvalidateRect; keep synchronous RDW_UPDATENOW for Check/Combo
                    // where standard controls paint directly on state changes.
                    if id == ControlFace::Button as usize || id == ControlFace::Picker as usize {
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    } else {
                        let _ =
                            RedrawWindow(Some(hwnd), None, None, RDW_INVALIDATE | RDW_UPDATENOW);
                    }
                }
                result
            }
        }
    }
}

unsafe fn read_control_text<'a>(hwnd: HWND, stack: &'a mut [u16; 160]) -> Cow<'a, [u16]> {
    // SAFETY: Caller supplies a live child control HWND on the UI thread.
    unsafe {
        let needed = GetWindowTextLengthW(hwnd);
        if needed <= 0 {
            return Cow::Borrowed(&[]);
        }
        let needed = needed as usize;
        if needed < stack.len() {
            let len = GetWindowTextW(hwnd, stack).max(0) as usize;
            Cow::Borrowed(&stack[..len])
        } else {
            let mut heap = vec![0_u16; needed + 1];
            let len = GetWindowTextW(hwnd, &mut heap).max(0) as usize;
            heap.truncate(len);
            Cow::Owned(heap)
        }
    }
}

fn paint_control(hwnd: HWND, dc: HDC, id: usize) {
    let colors = palette();
    // SAFETY: hwnd, its message and painting DC are owned by our native subclass.
    unsafe {
        let mut bounds = RECT::default();
        if GetClientRect(hwnd, &mut bounds).is_err() {
            return;
        }
        let scale = window_scale();
        if id == ControlFace::Swatches as usize {
            let active = PREVIEW_BG.with(Cell::get);
            let hovered = SWATCH_HOVER.with(Cell::get);
            let focused = GetFocus() == hwnd;
            with_renderer(hwnd, dc, bounds, scale, |renderer, width, height| {
                renderer.clear(colors.section);
                if focused {
                    renderer.fill_round_rect(
                        d2d_rect(0.5, 0.5, width - 0.5, height - 0.5),
                        6.0 * scale,
                        rgba(0, 0, 0, 0.0),
                        colors.accent,
                        if colors.high_contrast { 2.0 } else { 1.4 },
                    );
                }
                let rtl = i18n::is_rtl();
                for (index, swatch) in PREVIEW_BACKDROPS.iter().enumerate() {
                    let rc = swatch_rect(index, width, height, scale, rtl);
                    let radius = (rc.right - rc.left) * 0.5;
                    let is_active = index == active;
                    let is_hover = hovered == Some(index);
                    if is_active || is_hover {
                        let pad = 2.0 * scale;
                        let ring =
                            d2d_rect(rc.left - pad, rc.top - pad, rc.right + pad, rc.bottom + pad);
                        let ring_color = if is_active && focused {
                            colors.accent
                        } else if is_active {
                            colors.text
                        } else if colors.high_contrast {
                            colors.accent
                        } else {
                            rgba(180, 180, 198, 0.72)
                        };
                        renderer.fill_round_rect(
                            ring,
                            radius + pad,
                            rgba(0, 0, 0, 0.0),
                            ring_color,
                            (1.5 * scale).max(1.0),
                        );
                    }
                    let inner = d2d_rect(
                        rc.left + 1.0 * scale,
                        rc.top + 1.0 * scale,
                        rc.right - 1.0 * scale,
                        rc.bottom - 1.0 * scale,
                    );
                    renderer.fill_backdrop_round_rect(
                        index,
                        inner,
                        (radius - 1.0 * scale).max(2.0),
                        swatch.top_left,
                        if colors.high_contrast {
                            colors.text
                        } else {
                            rgba(255, 255, 255, 0.22)
                        },
                        true,
                    );
                }
            });
            return;
        }
        if id == ControlFace::Label as usize {
            let ctrl_id = GetDlgCtrlID(hwnd);
            let mut stack = [0_u16; 160];
            let label = read_control_text(hwnd, &mut stack);
            with_renderer(hwnd, dc, bounds, scale, |renderer, width, height| {
                renderer.clear(colors.section);
                let (format, color) = match ctrl_id {
                    401..=404 => (&renderer.formats.heading, colors.text),
                    411 => (&renderer.formats.muted_right, colors.muted),
                    _ => (&renderer.formats.field, colors.muted),
                };
                renderer.draw_text(&label, format, d2d_rect(0.0, 0.0, width, height), color);
            });
            return;
        }
        let is_combo = id == ControlFace::Combo as usize;
        let is_picker = id == ControlFace::Picker as usize;
        let is_check = id == ControlFace::Check as usize;
        let is_toggle_button = id == ControlFace::ToggleButton as usize;
        let state = if !is_combo {
            SendMessageW(hwnd, BM_GETSTATE, None, None).0
        } else {
            0
        };
        let focused = GetFocus() == hwnd;
        let hovered = HOVERED.with(Cell::get) == hwnd;
        let selected = state & BST_CHECKED.0 as isize != 0;
        let pressed = state & BST_PUSHED as isize != 0;
        let mut stack = [0_u16; 160];
        let label: Cow<'_, [u16]> = if !is_combo {
            read_control_text(hwnd, &mut stack)
        } else {
            let item = SendMessageW(hwnd, CB_GETCURSEL, None, None).0;
            if item >= 0 {
                Cow::Owned(option_label(hwnd, item as usize).unwrap_or_default())
            } else {
                Cow::Borrowed(&[])
            }
        };
        with_renderer(hwnd, dc, bounds, scale, |renderer, width, height| {
            let rtl = i18n::is_rtl();
            renderer.clear(colors.section);
            let focus_width = if colors.high_contrast { 2.0 } else { 1.5 };
            if is_check {
                let enabled = IsWindowEnabled(hwnd).as_bool();
                if focused && enabled {
                    renderer.fill_round_rect(
                        d2d_rect(0.5, 0.5, width - 0.5, height - 0.5),
                        5.0 * scale,
                        rgba(0, 0, 0, 0.0),
                        colors.accent,
                        focus_width,
                    );
                }
                let edge = 16.0 * scale;
                let left = if rtl {
                    width - 3.0 * scale - edge
                } else {
                    3.0 * scale
                };
                let top = (height - edge) * 0.5;
                let box_rect = d2d_rect(left, top, left + edge, top + edge);
                let muted_box = if colors.high_contrast {
                    colors.background
                } else {
                    rgba(52, 54, 64, 1.0)
                };
                let fill = if !enabled {
                    muted_box
                } else if selected {
                    colors.accent
                } else if colors.high_contrast {
                    colors.background
                } else if pressed {
                    colors.control_pressed
                } else if hovered {
                    colors.control_hover
                } else {
                    colors.control
                };
                let (border, box_stroke) = if !enabled {
                    (
                        if colors.high_contrast {
                            colors.disabled
                        } else {
                            colors.outline
                        },
                        1.0,
                    )
                } else if colors.high_contrast {
                    if selected {
                        (colors.text, 1.5)
                    } else if hovered || pressed {
                        (colors.accent, 2.0)
                    } else {
                        (colors.check_outline, 1.25)
                    }
                } else if selected {
                    (colors.accent, 1.0)
                } else if hovered || pressed {
                    (colors.accent, 1.25)
                } else {
                    (colors.check_outline, 1.0)
                };
                renderer.fill_round_rect(box_rect, 4.0 * scale, fill, border, box_stroke);
                if selected {
                    let p0 = Vector2 {
                        X: left + edge * 0.24,
                        Y: top + edge * 0.52,
                    };
                    let p1 = Vector2 {
                        X: left + edge * 0.43,
                        Y: top + edge * 0.72,
                    };
                    let p2 = Vector2 {
                        X: left + edge * 0.77,
                        Y: top + edge * 0.30,
                    };
                    let mark_w = (1.75 * scale).max(1.25);
                    let mark_color = if enabled {
                        colors.accent_text
                    } else {
                        colors.disabled
                    };
                    renderer.draw_line(p0, p1, mark_color, mark_w);
                    renderer.draw_line(p1, p2, mark_color, mark_w);
                }
                let text_bounds = if rtl {
                    d2d_rect(
                        4.0 * scale,
                        0.0,
                        (left - 8.0 * scale).max(4.0 * scale),
                        height,
                    )
                } else {
                    d2d_rect(left + edge + 8.0 * scale, 0.0, width - 4.0 * scale, height)
                };
                let label_color = if enabled {
                    colors.text
                } else {
                    colors.disabled
                };
                renderer.draw_text(&label, &renderer.formats.body, text_bounds, label_color);
            } else {
                let fill = if pressed {
                    colors.control_pressed
                } else if hovered {
                    colors.control_hover
                } else {
                    colors.control
                };
                let border = if colors.high_contrast && focused && (hovered || pressed) {
                    colors.text
                } else if focused {
                    colors.accent
                } else {
                    colors.outline
                };
                let text_color = if colors.high_contrast && (hovered || pressed) {
                    colors.accent_text
                } else {
                    colors.button_text
                };
                renderer.fill_round_rect(
                    d2d_rect(0.0, 0.0, width, height),
                    6.0 * scale,
                    fill,
                    border,
                    if focused { focus_width } else { 1.0 },
                );
                if colors.high_contrast && focused && (hovered || pressed) {
                    let inset = 2.0 * scale;
                    renderer.fill_round_rect(
                        d2d_rect(inset, inset, width - inset, height - inset),
                        (6.0 * scale - inset).max(2.0),
                        rgba(0, 0, 0, 0.0),
                        colors.accent_text,
                        1.5,
                    );
                }
                if is_combo {
                    let dropped = SendMessageW(hwnd, CB_GETDROPPEDSTATE, None, None).0 != 0;
                    let cx = if rtl {
                        13.0 * scale
                    } else {
                        width - 13.0 * scale
                    };
                    let cy = height * 0.5;
                    let arm = 3.5 * scale;
                    let drop = if dropped { -2.0 * scale } else { 2.0 * scale };
                    let pen_w = (1.35 * scale).max(1.0);
                    renderer.draw_line(
                        Vector2 {
                            X: cx - arm,
                            Y: cy - drop,
                        },
                        Vector2 {
                            X: cx,
                            Y: cy + drop,
                        },
                        text_color,
                        pen_w,
                    );
                    renderer.draw_line(
                        Vector2 {
                            X: cx,
                            Y: cy + drop,
                        },
                        Vector2 {
                            X: cx + arm,
                            Y: cy - drop,
                        },
                        text_color,
                        pen_w,
                    );
                    let text_bounds = if rtl {
                        d2d_rect(26.0 * scale, 0.0, width - 10.0 * scale, height)
                    } else {
                        d2d_rect(10.0 * scale, 0.0, width - 26.0 * scale, height)
                    };
                    renderer.draw_text(&label, &renderer.formats.body, text_bounds, text_color);
                } else if is_picker {
                    let ctrl_id = GetDlgCtrlID(hwnd);
                    let is_accent_picker = ctrl_id == ID_ACCENT as i32;
                    let is_theme_picker = ctrl_id == 100;
                    let cx = if rtl {
                        11.5 * scale
                    } else {
                        width - 11.5 * scale
                    };
                    let cy = height * 0.5;
                    let dx = if rtl { -2.2 * scale } else { 2.2 * scale };
                    let dy = 3.6 * scale;
                    let pen_w = (1.35 * scale).max(1.0);
                    renderer.draw_line(
                        Vector2 {
                            X: cx - dx,
                            Y: cy - dy,
                        },
                        Vector2 { X: cx + dx, Y: cy },
                        text_color,
                        pen_w,
                    );
                    renderer.draw_line(
                        Vector2 { X: cx + dx, Y: cy },
                        Vector2 {
                            X: cx - dx,
                            Y: cy + dy,
                        },
                        text_color,
                        pen_w,
                    );
                    let mut text_lead = 10.0 * scale;
                    if is_accent_picker || is_theme_picker {
                        let dot_r = 6.0 * scale;
                        let dot_cx = if rtl {
                            width - 10.0 * scale - dot_r
                        } else {
                            10.0 * scale + dot_r
                        };
                        let (sw_fill, sw_rim) = if colors.high_contrast {
                            (colors.accent, text_color)
                        } else if is_accent_picker {
                            let sw_rgb = menu::effective_accent_rgb();
                            (
                                rgba(sw_rgb.0, sw_rgb.1, sw_rgb.2, 1.0),
                                rgba(255, 255, 255, 0.30),
                            )
                        } else {
                            let preset = menu::active_theme();
                            let sw_rgb = preset.base_tint_rgb();
                            let rim_rgb = preset.swatch_accent_rgb();
                            (
                                rgba(sw_rgb.0, sw_rgb.1, sw_rgb.2, 1.0),
                                rgba(rim_rgb.0, rim_rgb.1, rim_rgb.2, 0.85),
                            )
                        };
                        renderer.fill_circle(
                            Vector2 { X: dot_cx, Y: cy },
                            dot_r,
                            sw_fill,
                            sw_rim,
                            (1.25 * scale).max(1.0),
                        );
                        text_lead = 28.0 * scale;
                    }
                    let text_bounds = if rtl {
                        d2d_rect(22.0 * scale, 0.0, width - text_lead, height)
                    } else {
                        d2d_rect(text_lead, 0.0, width - 22.0 * scale, height)
                    };
                    renderer.draw_text(&label, &renderer.formats.body, text_bounds, text_color);
                } else if is_toggle_button {
                    let edge = 15.0 * scale;
                    let pad = 10.0 * scale;
                    let left = if rtl { width - pad - edge } else { pad };
                    let top = (height - edge) * 0.5;
                    let box_rect = d2d_rect(left, top, left + edge, top + edge);
                    let hc_active = colors.high_contrast && (hovered || pressed);
                    let box_fill = if hc_active {
                        if selected {
                            colors.accent_text
                        } else {
                            colors.accent
                        }
                    } else if selected {
                        colors.accent
                    } else if colors.high_contrast {
                        colors.background
                    } else {
                        rgba(12, 12, 16, 1.0)
                    };
                    let (box_border, box_stroke) = if hc_active {
                        (colors.accent_text, 1.5)
                    } else if colors.high_contrast {
                        if selected {
                            (colors.text, 1.5)
                        } else {
                            (colors.check_outline, 1.25)
                        }
                    } else if selected || hovered || pressed {
                        (colors.accent, 1.15)
                    } else {
                        (colors.check_outline, 1.0)
                    };
                    renderer.fill_round_rect(
                        box_rect,
                        4.0 * scale,
                        box_fill,
                        box_border,
                        box_stroke,
                    );
                    if selected {
                        let p0 = Vector2 {
                            X: left + edge * 0.24,
                            Y: top + edge * 0.52,
                        };
                        let p1 = Vector2 {
                            X: left + edge * 0.43,
                            Y: top + edge * 0.72,
                        };
                        let p2 = Vector2 {
                            X: left + edge * 0.77,
                            Y: top + edge * 0.30,
                        };
                        let mark_w = (1.75 * scale).max(1.25);
                        let mark_color = if hc_active {
                            colors.accent
                        } else {
                            colors.accent_text
                        };
                        renderer.draw_line(p0, p1, mark_color, mark_w);
                        renderer.draw_line(p1, p2, mark_color, mark_w);
                    }
                    let text_bounds = if rtl {
                        d2d_rect(pad, 0.0, (left - 8.0 * scale).max(pad), height)
                    } else {
                        d2d_rect(left + edge + 8.0 * scale, 0.0, width - pad, height)
                    };
                    renderer.draw_text(&label, &renderer.formats.body, text_bounds, text_color);
                } else {
                    renderer.draw_text(
                        &label,
                        &renderer.formats.body_center,
                        d2d_rect(8.0 * scale, 0.0, width - 8.0 * scale, height),
                        text_color,
                    );
                }
            }
        });
    }
}

fn option_label(hwnd: HWND, index: usize) -> Option<Vec<u16>> {
    // SAFETY: Read only from an owned native combo box; CB_GETLBTEXTLEN includes sufficient capacity.
    unsafe {
        let index = WPARAM(index);
        let length = SendMessageW(hwnd, CB_GETLBTEXTLEN, Some(index), None).0;
        if !(0..512).contains(&length) {
            return None;
        }
        let mut label = vec![0_u16; length as usize + 1];
        let copied = SendMessageW(
            hwnd,
            CB_GETLBTEXT,
            Some(index),
            Some(LPARAM(label.as_mut_ptr() as isize)),
        )
        .0;
        if copied < 0 {
            return None;
        }
        label.truncate(copied as usize);
        Some(label)
    }
}

fn committed_combo_index(ctrl_id: usize) -> Option<usize> {
    let &(pref, _, _) = ctrl_id.checked_sub(100).and_then(|i| FIELDS.get(i))?;
    Some(match pref {
        Preference::Size => size_pref_to_combo(pref.get()),
        Preference::Layout => layout_pref_to_combo(pref.get()),
        _ => pref.get(),
    })
}

fn draw_option(item: &DRAWITEMSTRUCT) {
    // Closed ComboBox face (ODS_COMBOBOXEDIT) is painted by themed_control's WM_PAINT with
    // rounded borders and dropdown chevron; defer to full repaint so wheel/type-ahead never
    // overwrites the closed face with flat dropdown list chrome.
    if item.itemState.0 & ODS_COMBOBOXEDIT.0 != 0 {
        // SAFETY: Invalidates only our owned ComboBox child HWND on the UI thread.
        let _ = unsafe { InvalidateRect(Some(item.hwndItem), None, false) };
        return;
    }
    let colors = palette();
    let selected = item.itemState.0 & ODS_SELECTED.0 != 0;
    let focused = item.itemState.0 & ODS_FOCUS.0 != 0;
    let is_current =
        committed_combo_index(item.CtlID as usize).is_some_and(|idx| item.itemID == idx as u32);
    let color = if colors.high_contrast && selected {
        colors.accent_text
    } else {
        colors.popup_text
    };
    let scale = window_scale();
    let label = (item.itemID != u32::MAX)
        .then(|| option_label(item.hwndItem, item.itemID as usize))
        .flatten();
    let mut combo_info = COMBOBOXINFO {
        cbSize: size_of::<COMBOBOXINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: Queries the owned ComboBox's dropdown list HWND so target recreation invalidates it.
    let repaint_hwnd = unsafe {
        if GetComboBoxInfo(item.hwndItem, &mut combo_info).is_ok()
            && !combo_info.hwndList.is_invalid()
        {
            combo_info.hwndList
        } else {
            item.hwndItem
        }
    };
    with_renderer(
        repaint_hwnd,
        item.hDC,
        item.rcItem,
        scale,
        |renderer, width, height| {
            let row_bg = if colors.high_contrast && selected {
                colors.accent
            } else {
                colors.popup_bg
            };
            renderer.clear(row_bg);
            if selected && !colors.high_contrast {
                let inset_x = 4.0 * scale;
                let inset_y = 1.5 * scale;
                renderer.fill_round_rect(
                    d2d_rect(inset_x, inset_y, width - inset_x, height - inset_y),
                    6.0 * scale,
                    colors.control_hover,
                    rgba(0, 0, 0, 0.0),
                    0.0,
                );
            } else if focused && !selected {
                let inset_x = 4.0 * scale;
                let inset_y = 1.5 * scale;
                renderer.fill_round_rect(
                    d2d_rect(inset_x, inset_y, width - inset_x, height - inset_y),
                    if colors.high_contrast {
                        0.0
                    } else {
                        6.0 * scale
                    },
                    rgba(0, 0, 0, 0.0),
                    colors.accent,
                    1.0,
                );
            }
            let rtl = i18n::is_rtl();
            if is_current {
                let cx = if rtl {
                    15.0 * scale
                } else {
                    width - 15.0 * scale
                };
                let cy = height * 0.5;
                let check_c = if colors.high_contrast && selected {
                    colors.accent_text
                } else {
                    colors.accent
                };
                let pen_w = (1.6 * scale).max(1.2);
                renderer.draw_line(
                    Vector2 {
                        X: cx - 4.0 * scale,
                        Y: cy + 0.3 * scale,
                    },
                    Vector2 {
                        X: cx - 1.1 * scale,
                        Y: cy + 3.2 * scale,
                    },
                    check_c,
                    pen_w,
                );
                renderer.draw_line(
                    Vector2 {
                        X: cx - 1.1 * scale,
                        Y: cy + 3.2 * scale,
                    },
                    Vector2 {
                        X: cx + 4.2 * scale,
                        Y: cy - 3.0 * scale,
                    },
                    check_c,
                    pen_w,
                );
            }
            if let Some(ref text) = label {
                let text_bounds = if rtl {
                    d2d_rect(26.0 * scale, 0.0, width - 10.0 * scale, height)
                } else {
                    d2d_rect(10.0 * scale, 0.0, width - 26.0 * scale, height)
                };
                renderer.draw_text(text, &renderer.formats.body, text_bounds, color);
            }
        },
    );
}

extern "system" fn window_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: This procedure handles messages only for our settings HWND.
    unsafe {
        match message {
            WM_COMMAND => {
                let id = wp.0 & 0xffff;
                let notification = wp.0 >> 16;
                if notification == CBN_SELCHANGE as usize
                    && is_combo_id(id)
                    && let Some(&(pref, _, _)) = id.checked_sub(100).and_then(|id| FIELDS.get(id))
                {
                    let selected = SendMessageW(HWND(lp.0 as _), CB_GETCURSEL, None, None).0;
                    if selected >= 0 {
                        let stored = match pref {
                            Preference::Size => size_combo_to_pref(selected as usize),
                            Preference::Layout => layout_combo_to_pref(selected as usize),
                            _ => selected as usize,
                        };
                        if pref.set(stored) {
                            let combo_hwnd = HWND(lp.0 as _);
                            let _ = InvalidateRect(Some(combo_hwnd), None, false);
                            let mut cinfo = COMBOBOXINFO {
                                cbSize: size_of::<COMBOBOXINFO>() as u32,
                                ..Default::default()
                            };
                            if GetComboBoxInfo(combo_hwnd, &mut cinfo).is_ok()
                                && !cinfo.hwndList.is_invalid()
                            {
                                let _ = InvalidateRect(Some(cinfo.hwndList), None, false);
                            }
                            invalidate_preview(hwnd);
                            if matches!(
                                pref,
                                Preference::Theme
                                    | Preference::Layout
                                    | Preference::Content
                                    | Preference::Size
                            ) {
                                notify_toolbar_theme();
                            }
                        } else {
                            let current = match pref {
                                Preference::Size => size_pref_to_combo(pref.get()),
                                Preference::Layout => layout_pref_to_combo(pref.get()),
                                _ => pref.get(),
                            };
                            SendMessageW(
                                HWND(lp.0 as _),
                                CB_SETCURSEL,
                                Some(WPARAM(current)),
                                None,
                            );
                            let _ = InvalidateRect(Some(HWND(lp.0 as _)), None, false);
                            OWNER.with(|owner| menu::notify_save_failed(owner.get()));
                        }
                    }
                } else if matches!(notification as u32, CBN_CLOSEUP | CBN_DROPDOWN)
                    && is_combo_id(id)
                {
                    let _ = InvalidateRect(Some(HWND(lp.0 as _)), None, false);
                } else if notification == BN_CLICKED as usize {
                    match id {
                        ID_ENABLED => {
                            OWNER.with(|owner| {
                                menu::set_enabled(owner.get(), !menu::is_enabled());
                            });
                        }
                        ID_STARTUP => {
                            let startup_ctrl = HWND(lp.0 as _);
                            OWNER.with(|owner| {
                                menu::toggle_startup_async(
                                    owner.get(),
                                    hwnd,
                                    STARTUP_SYNC,
                                    menu::has_startup_entry(),
                                );
                            });
                            // For unpackaged installs, update immediately from registry; for MSIX,
                            // wait for async STARTUP_SYNC rather than snapping back to stale state.
                            if !menu::is_msix_packaged() {
                                set_check(startup_ctrl, menu::has_startup_entry());
                            }
                        }
                        ID_RESTORE => {
                            // Close all modeless pickers BEFORE restoring defaults (discarding any
                            // unpersisted slider/color drag) so stale dialogs can never stay open
                            // or write back old theme/accent values on WM_DESTROY.
                            theme_picker::discard_and_close();
                            accent_picker::discard_and_close();
                            clipboard_picker::close();
                            language_picker::close();
                            search_picker::close();
                            translate_picker::close();
                            transform_picker::close();
                            more_picker::close();
                            let owner_hwnd = OWNER.with(Cell::get);
                            let prev_pref = menu::language_preference();
                            let needs_restart =
                                menu::restore_defaults(owner_hwnd, hwnd, STARTUP_SYNC);
                            PREVIEW_BG.with(|slot| slot.set(menu::preview_backdrop()));
                            super::about::invalidate();
                            notify_toolbar_theme();
                            if needs_restart {
                                if i18n::preflight_preference(i18n::SYSTEM_PREF).is_err() {
                                    let _ = menu::save_language_preference(&prev_pref);
                                    menu::show_tray_toast(
                                        owner_hwnd,
                                        &i18n::t("toast-lang-preflight-failed"),
                                        true,
                                    );
                                    let _ =
                                        PostMessageW(Some(hwnd), REBUILD_UI, WPARAM(0), LPARAM(0));
                                } else if std::env::current_exe()
                                    .ok()
                                    .is_some_and(|path| path.is_file())
                                {
                                    crate::request_language_restart(owner_hwnd, prev_pref);
                                } else {
                                    let _ = menu::save_language_preference(&prev_pref);
                                    menu::show_tray_toast(
                                        owner_hwnd,
                                        &i18n::t("toast-lang-restart-failed"),
                                        true,
                                    );
                                    let _ =
                                        PostMessageW(Some(hwnd), REBUILD_UI, WPARAM(0), LPARAM(0));
                                }
                            } else {
                                let _ = PostMessageW(Some(hwnd), REBUILD_UI, WPARAM(0), LPARAM(0));
                            }
                        }
                        ID_ABOUT => {
                            super::about::open(hwnd);
                        }
                        ID_CLIPBOARD => {
                            clipboard_picker::open(hwnd, CLIPBOARD_CHANGED);
                        }
                        100 => {
                            let _ = theme_picker::open(hwnd, THEME_CHANGED);
                        }
                        101 => {
                            language_picker::open(hwnd, LANGUAGE_SELECTED);
                        }
                        105 => {
                            search_picker::open(hwnd, SEARCH_CHANGED);
                        }
                        106 => {
                            translate_picker::open(hwnd, TRANSLATE_CHANGED);
                        }
                        107 => {
                            transform_picker::open(hwnd, TRANSFORM_CHANGED);
                        }
                        ID_ACCENT => {
                            accent_picker::open(hwnd, ACCENT_CHANGED);
                        }
                        ID_MORE => {
                            more_picker::open(hwnd, MORE_CHANGED);
                        }
                        200..=207 => {
                            OWNER.with(|owner| {
                                let _ = menu::toggle_visibility(owner.get(), id - 200);
                            });
                            set_check(HWND(lp.0 as _), menu::visible(id - 200));
                            sync_visible_action_checks(hwnd);
                            invalidate_preview(hwnd);
                            notify_toolbar_theme();
                        }
                        _ => {}
                    }
                }
                LRESULT(0)
            }
            LANGUAGE_SELECTED => {
                if let Some(new_pref) = language_picker::pref_from_wparam(wp.0) {
                    let owner_hwnd = OWNER.with(Cell::get);
                    let prev_pref = menu::language_preference();
                    let prev_active = i18n::active().tag;
                    match i18n::preflight_preference(new_pref) {
                        Err(_) => {
                            menu::show_tray_toast(
                                owner_hwnd,
                                &i18n::t("toast-lang-preflight-failed"),
                                true,
                            );
                        }
                        Ok(target_locale) => {
                            if target_locale.tag == prev_active {
                                if !new_pref.eq_ignore_ascii_case(&prev_pref) {
                                    if menu::save_language_preference(new_pref) {
                                        if let Ok(picker) = GetDlgItem(Some(hwnd), 101) {
                                            let summary_text = language_summary();
                                            let summary = menu::wide(&summary_text);
                                            let _ =
                                                SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                                            update_tooltip_text(hwnd, picker, &summary_text);
                                            let _ = InvalidateRect(Some(picker), None, false);
                                        }
                                    } else {
                                        menu::notify_save_failed(owner_hwnd);
                                    }
                                }
                            } else {
                                let exe_ready = std::env::current_exe()
                                    .ok()
                                    .is_some_and(|path| path.is_file());
                                if !exe_ready {
                                    menu::show_tray_toast(
                                        owner_hwnd,
                                        &i18n::t("toast-lang-restart-failed"),
                                        true,
                                    );
                                } else if menu::save_language_preference(new_pref) {
                                    crate::request_language_restart(owner_hwnd, prev_pref);
                                } else {
                                    menu::notify_save_failed(owner_hwnd);
                                }
                            }
                        }
                    }
                }
                LRESULT(0)
            }
            SEARCH_CHANGED => {
                if let Ok(picker) = GetDlgItem(Some(hwnd), 105) {
                    let summary_text = search_summary();
                    let summary = menu::wide(&summary_text);
                    let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                    update_tooltip_text(hwnd, picker, &summary_text);
                    let _ = InvalidateRect(Some(picker), None, false);
                }
                invalidate_preview(hwnd);
                LRESULT(0)
            }
            TRANSLATE_CHANGED => {
                if let Ok(picker) = GetDlgItem(Some(hwnd), 106) {
                    let summary_text = translate_summary();
                    let summary = menu::wide(&summary_text);
                    let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                    update_tooltip_text(hwnd, picker, &summary_text);
                    let _ = InvalidateRect(Some(picker), None, false);
                }
                invalidate_preview(hwnd);
                LRESULT(0)
            }
            TRANSFORM_CHANGED => {
                if let Ok(picker) = GetDlgItem(Some(hwnd), 107) {
                    let summary_text = transform_summary();
                    let summary = menu::wide(&summary_text);
                    let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                    update_tooltip_text(hwnd, picker, &summary_text);
                    let _ = InvalidateRect(Some(picker), None, false);
                }
                invalidate_preview(hwnd);
                LRESULT(0)
            }
            THEME_CHANGED => {
                if let Ok(picker) = GetDlgItem(Some(hwnd), 100) {
                    let summary_text = theme_summary();
                    let summary = menu::wide(&summary_text);
                    let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                    update_tooltip_text(hwnd, picker, &summary_text);
                    let _ = InvalidateRect(Some(picker), None, false);
                }
                invalidate_preview(hwnd);
                theme_picker::invalidate();
                notify_toolbar_theme();
                LRESULT(0)
            }
            ACCENT_CHANGED => {
                if let Ok(picker) = GetDlgItem(Some(hwnd), ID_ACCENT as i32) {
                    let summary_text = accent_summary();
                    let summary = menu::wide(&summary_text);
                    let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                    update_tooltip_text(hwnd, picker, &summary_text);
                }
                apply_theme(hwnd);
                invalidate_preview(hwnd);
                super::about::invalidate();
                theme_picker::invalidate();
                language_picker::invalidate();
                search_picker::invalidate();
                translate_picker::invalidate();
                transform_picker::invalidate();
                more_picker::invalidate();
                clipboard_picker::invalidate();
                notify_toolbar_theme();
                LRESULT(0)
            }
            CLIPBOARD_CHANGED => {
                if let Ok(picker) = GetDlgItem(Some(hwnd), ID_CLIPBOARD as i32) {
                    let summary_text = clipboard_history::settings_button_summary();
                    let summary = menu::wide(&summary_text);
                    let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                    update_tooltip_text(hwnd, picker, &summary_text);
                    let _ = InvalidateRect(Some(picker), None, false);
                }
                let owner_hwnd = OWNER.with(Cell::get);
                if !owner_hwnd.is_invalid() {
                    let _ = PostMessageW(
                        Some(owner_hwnd),
                        super::CLIPBOARD_CONFIG_SYNC,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
                LRESULT(0)
            }
            MORE_CHANGED => {
                if let Ok(picker) = GetDlgItem(Some(hwnd), ID_MORE as i32) {
                    let summary_text = more_summary();
                    let summary = menu::wide(&summary_text);
                    let _ = SetWindowTextW(picker, PCWSTR(summary.as_ptr()));
                    update_tooltip_text(hwnd, picker, &summary_text);
                    let _ = InvalidateRect(Some(picker), None, false);
                }
                invalidate_preview(hwnd);
                LRESULT(0)
            }
            WM_NCHITTEST => {
                let mut pt = POINT {
                    x: (lp.0 & 0xFFFF) as i16 as i32,
                    y: ((lp.0 >> 16) & 0xFFFF) as i16 as i32,
                };
                if ScreenToClient(hwnd, &mut pt).as_bool() {
                    let mut bounds = RECT::default();
                    if GetClientRect(hwnd, &mut bounds).is_ok() {
                        let scale = settings_scale(hwnd, bounds) as f32;
                        let title_h = (TITLEBAR_H as f32 * scale).round() as i32;
                        if pt.y >= 0 && pt.y < title_h {
                            let hit_btn = titlebar_hit_button(
                                bounds.right as f32,
                                scale,
                                i18n::is_rtl(),
                                pt.x as f32,
                                pt.y as f32,
                            );
                            return LRESULT(if hit_btn.is_some() {
                                HTCLIENT as isize
                            } else {
                                HTCAPTION as isize
                            });
                        }
                    }
                }
                LRESULT(HTCLIENT as isize)
            }
            WM_MOUSEMOVE => {
                if !CAPTION_TRACKING.with(Cell::get) {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    if TrackMouseEvent(&mut tme).is_ok() {
                        CAPTION_TRACKING.with(|slot| slot.set(true));
                    }
                }
                let mut bounds = RECT::default();
                if GetClientRect(hwnd, &mut bounds).is_ok() {
                    let scale = settings_scale(hwnd, bounds) as f32;
                    let x = (lp.0 & 0xFFFF) as i16 as f32;
                    let y = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                    let hit = titlebar_hit_button(bounds.right as f32, scale, i18n::is_rtl(), x, y);
                    let prev = CAPTION_HOVER.with(|c| c.replace(hit));
                    if prev != hit {
                        let bar = RECT {
                            left: 0,
                            top: 0,
                            right: bounds.right,
                            bottom: (TITLEBAR_H as f32 * scale).ceil() as i32 + 1,
                        };
                        let _ = InvalidateRect(Some(hwnd), Some(&bar), false);
                    }
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                CAPTION_TRACKING.with(|slot| slot.set(false));
                if CAPTION_HOVER.with(|c| c.replace(None)).is_some() {
                    let mut bounds = RECT::default();
                    let _ = GetClientRect(hwnd, &mut bounds);
                    let scale = settings_scale(hwnd, bounds) as f32;
                    let bar = RECT {
                        left: 0,
                        top: 0,
                        right: bounds.right,
                        bottom: (TITLEBAR_H as f32 * scale).ceil() as i32 + 1,
                    };
                    let _ = InvalidateRect(Some(hwnd), Some(&bar), false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let mut bounds = RECT::default();
                if GetClientRect(hwnd, &mut bounds).is_ok() {
                    let scale = settings_scale(hwnd, bounds) as f32;
                    let x = (lp.0 & 0xFFFF) as i16 as f32;
                    let y = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                    let hit = titlebar_hit_button(bounds.right as f32, scale, i18n::is_rtl(), x, y);
                    CAPTION_PRESSED.with(|c| c.set(hit));
                    if hit.is_some() {
                        SetCapture(hwnd);
                        let bar = RECT {
                            left: 0,
                            top: 0,
                            right: bounds.right,
                            bottom: (TITLEBAR_H as f32 * scale).ceil() as i32 + 1,
                        };
                        let _ = InvalidateRect(Some(hwnd), Some(&bar), false);
                    }
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let pressed = CAPTION_PRESSED.with(|c| c.replace(None));
                release_capture_if_owned(hwnd);
                if let Some(btn) = pressed {
                    let mut bounds = RECT::default();
                    let _ = GetClientRect(hwnd, &mut bounds);
                    let scale = settings_scale(hwnd, bounds) as f32;
                    let x = (lp.0 & 0xFFFF) as i16 as f32;
                    let y = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                    let hit = titlebar_hit_button(bounds.right as f32, scale, i18n::is_rtl(), x, y);
                    let bar = RECT {
                        left: 0,
                        top: 0,
                        right: bounds.right,
                        bottom: (TITLEBAR_H as f32 * scale).ceil() as i32 + 1,
                    };
                    let _ = InvalidateRect(Some(hwnd), Some(&bar), false);
                    if hit == Some(btn) {
                        match btn {
                            CaptionBtn::Minimize => {
                                CAPTION_HOVER.with(|c| c.set(None));
                                CAPTION_TRACKING.with(|c| c.set(false));
                                let _ = ShowWindow(hwnd, SW_MINIMIZE);
                            }
                            CaptionBtn::Close => {
                                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                            }
                        }
                    }
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                if CAPTION_PRESSED.with(|c| c.replace(None)).is_some() {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            REBUILD_UI => {
                rebuild(hwnd, true);
                LRESULT(0)
            }
            WM_ACTIVATE => {
                if (wp.0 & 0xFFFF) as u32 != WA_INACTIVE {
                    menu::refresh_msix_startup_async(hwnd, STARTUP_SYNC);
                }
                DefWindowProcW(hwnd, message, wp, lp)
            }
            m if m == WM_DWMCOLORIZATIONCOLORCHANGED => {
                refresh_system_accent();
                LRESULT(0)
            }
            STARTUP_SYNC => {
                if let Ok(check) = GetDlgItem(Some(hwnd), ID_STARTUP as i32) {
                    set_check(check, menu::has_startup_entry());
                    let _ = InvalidateRect(Some(check), None, false);
                }
                if wp.0 != 0 {
                    menu::open_windows_startup_settings(hwnd);
                }
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut paint);
                let mut bounds = RECT::default();
                if GetClientRect(hwnd, &mut bounds).is_ok() {
                    paint_sections(hwnd, dc, bounds);
                }
                let _ = EndPaint(hwnd, &paint);
                LRESULT(0)
            }
            WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let dc = HDC(wp.0 as _);
                let colors = palette();
                let _ = SetTextColor(dc, colors.popup_text_ref);
                let _ = SetBkColor(dc, colors.section_ref);
                LRESULT(brush(dc, colors.section_ref).0 as isize)
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                let dc = HDC(wp.0 as _);
                let colors = palette();
                let _ = SetTextColor(dc, colors.popup_text_ref);
                let _ = SetBkColor(dc, colors.popup_bg_ref);
                LRESULT(brush(dc, colors.popup_bg_ref).0 as isize)
            }
            WM_MEASUREITEM if is_combo_id(wp.0) => {
                let measure = &mut *(lp.0 as *mut MEASUREITEMSTRUCT);
                let (closed_h, _) = current_combo_item_heights(hwnd);
                measure.itemHeight = closed_h as u32;
                LRESULT(1)
            }
            WM_DRAWITEM if is_combo_id(wp.0) => {
                draw_option(&*(lp.0 as *const DRAWITEMSTRUCT));
                LRESULT(1)
            }
            WM_DRAWITEM if matches!(wp.0, ID_RESTORE..=ID_ABOUT) || is_picker_id(wp.0) => {
                let item = &*(lp.0 as *const DRAWITEMSTRUCT);
                let face = if is_picker_id(wp.0) {
                    ControlFace::Picker as usize
                } else {
                    ControlFace::Button as usize
                };
                paint_control(item.hwndItem, item.hDC, face);
                LRESULT(1)
            }
            WM_DRAWITEM if wp.0 == 300 => {
                draw_preview(&*(lp.0 as *const DRAWITEMSTRUCT));
                LRESULT(1)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_DWMCOMPOSITIONCHANGED => {
                crate::ui_common::refresh_high_contrast_cache();
                menu::refresh_system_theme_cache();
                glass::refresh_transparency_cache();
                apply_theme(hwnd);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                if IsIconic(hwnd).as_bool() {
                    PENDING_REBUILD.with(|flag| flag.set(true));
                    return LRESULT(0);
                }
                if lp.0 == 0 {
                    return LRESULT(0);
                }
                let dpi = ((wp.0 & 0xffff) as u32).max(96);
                let suggested = &*(lp.0 as *const RECT);
                let monitor = MonitorFromRect(suggested, MONITOR_DEFAULTTONEAREST);
                let bounds = settings_window_rect(
                    monitor,
                    dpi,
                    SETTINGS_STYLE,
                    Some(POINT {
                        x: suggested.left,
                        y: suggested.top,
                    }),
                );
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    bounds.left,
                    bounds.top,
                    bounds.right - bounds.left,
                    bounds.bottom - bounds.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                rebuild(hwnd, false);
                LRESULT(0)
            }
            WM_SIZE => {
                if wp.0 != SIZE_MINIMIZED as usize
                    && PENDING_REBUILD.with(|flag| flag.replace(false))
                {
                    let dpi = GetDpiForWindow(hwnd).max(96);
                    let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                    let mut cur = RECT::default();
                    let anchor = GetWindowRect(hwnd, &mut cur).is_ok().then_some(POINT {
                        x: cur.left,
                        y: cur.top,
                    });
                    let bounds = settings_window_rect(monitor, dpi, SETTINGS_STYLE, anchor);
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        bounds.left,
                        bounds.top,
                        bounds.right - bounds.left,
                        bounds.bottom - bounds.top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    rebuild(hwnd, false);
                }
                LRESULT(0)
            }
            WM_CLOSE => {
                if animations_enabled() && IsWindowVisible(hwnd).as_bool() {
                    if FADE.with(Cell::get).is_none_or(|(_, closing)| !closing) {
                        start_settings_fade(hwnd, true);
                    }
                    return LRESULT(0);
                }
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == FADE_TIMER => {
                if let Some((started, closing)) = FADE.with(Cell::get) {
                    let dur = if closing { FADE_CLOSE_MS } else { FADE_OPEN_MS };
                    let raw = (started.elapsed().as_secs_f32() * 1000.0 / dur).clamp(0.0, 1.0);
                    let eased = if closing {
                        1.0 - (1.0 - raw).powi(2)
                    } else {
                        1.0 - (1.0 - raw).powi(3)
                    };
                    if raw >= 1.0 {
                        if closing {
                            let _ = KillTimer(Some(hwnd), FADE_TIMER);
                            FADE.with(|f| f.set(None));
                            let _ = DestroyWindow(hwnd);
                        } else {
                            finish_settings_open_fade(hwnd);
                        }
                    } else {
                        let alpha = if closing {
                            ((1.0 - eased) * 255.0).round() as u8
                        } else {
                            (eased * 255.0).round() as u8
                        };
                        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA);
                    }
                } else {
                    let _ = KillTimer(Some(hwnd), FADE_TIMER);
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), FADE_TIMER);
                FADE.with(|f| f.set(None));
                theme_picker::close();
                language_picker::close();
                search_picker::close();
                translate_picker::close();
                transform_picker::close();
                accent_picker::close();
                more_picker::close();
                clipboard_picker::close();
                super::about::close_if_owned_by(hwnd);
                destroy_swatch_tooltip();
                HOVERED.with(|slot| slot.set(HWND::default()));
                SWATCH_HOVER.with(|slot| slot.set(None));
                CAPTION_HOVER.with(|slot| slot.set(None));
                CAPTION_PRESSED.with(|slot| slot.set(None));
                CAPTION_TRACKING.with(|slot| slot.set(false));
                PENDING_REBUILD.with(|slot| slot.set(false));
                let _ = EnumChildWindows(Some(hwnd), Some(destroy_child), LPARAM(0));
                release_font();
                RENDERER.with(|slot| *slot.borrow_mut() = None);
                WINDOW.with(|slot| slot.set(HWND::default()));
                PALETTE.with(|colors| colors.set(None));
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wp, lp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_reflects_horizontal_and_radial_layouts() {
        let area = RECT {
            left: 0,
            top: 0,
            right: 616,
            bottom: 188,
        };
        let horizontal = preview_layout(area, 5, 0, 2, ToolbarLayout::Horizontal, false, 1.0);
        let radial = preview_layout(area, 5, 0, 2, ToolbarLayout::Radial, false, 1.0);
        assert_eq!(horizontal.kind, ToolbarLayout::Horizontal);
        assert_eq!(radial.kind, ToolbarLayout::Radial);
        assert!(radial.inner_radius > 0.0 && radial.outer_radius > radial.inner_radius);
        assert!(
            horizontal.frame.right - horizontal.frame.left
                > horizontal.frame.bottom - horizontal.frame.top
        );
        assert_eq!(
            radial.frame.right - radial.frame.left,
            radial.frame.bottom - radial.frame.top
        );
        assert!(
            horizontal
                .cells
                .windows(2)
                .all(|pair| pair[0].top == pair[1].top)
        );
        assert!(
            radial
                .cells
                .windows(2)
                .any(|pair| pair[0].top != pair[1].top)
        );
        for cell in horizontal.cells.into_iter().chain(radial.cells) {
            assert!(cell.left >= area.left && cell.right <= area.right);
            assert!(cell.top >= area.top && cell.bottom <= area.bottom);
        }
    }

    #[test]
    fn radial_wheel_keeps_every_cell_inside_outer_ring_and_clear_of_hub() {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let area = RECT {
                left: 0,
                top: 0,
                right: (616.0 * scale).round() as i32,
                bottom: (188.0 * scale).round() as i32,
            };
            for count in 2..=8 {
                for size_preset in 0..=4 {
                    for mode in 0..=2 {
                        let layout = preview_layout(
                            area,
                            count,
                            size_preset,
                            mode,
                            ToolbarLayout::Radial,
                            false,
                            scale,
                        );
                        assert_eq!(layout.kind, ToolbarLayout::Radial);
                        let cx = (layout.frame.left + layout.frame.right) as f32 * 0.5;
                        let cy = (layout.frame.top + layout.frame.bottom) as f32 * 0.5;
                        assert!(layout.frame.left >= area.left);
                        assert!(layout.frame.right <= area.right);
                        assert!(layout.frame.top >= area.top);
                        assert!(layout.frame.bottom <= area.bottom);
                        for cell in &layout.cells {
                            let mx = (cell.left + cell.right) as f32 * 0.5;
                            let my = (cell.top + cell.bottom) as f32 * 0.5;
                            let center_dist = ((mx - cx).powi(2) + (my - cy).powi(2)).sqrt();
                            assert!(
                                center_dist > layout.inner_radius
                                    && center_dist < layout.outer_radius,
                                "cell center dist {center_dist} not inside ring ({}, {})",
                                layout.inner_radius,
                                layout.outer_radius
                            );
                            for (x, y) in [
                                (cell.left as f32, cell.top as f32),
                                (cell.right as f32, cell.top as f32),
                                (cell.left as f32, cell.bottom as f32),
                                (cell.right as f32, cell.bottom as f32),
                            ] {
                                let dist = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
                                assert!(
                                    dist <= layout.outer_radius - 1.5 * scale,
                                    "corner ({x},{y}) exceeded outer_radius {} (dist={dist}) for count={count} size={size_preset} mode={mode} scale={scale}",
                                    layout.outer_radius
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn vertical_previews_stay_inside_stage_and_unclipped_across_all_sizes() {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let area = RECT {
                left: 0,
                top: 0,
                right: (616.0 * scale).round() as i32,
                bottom: (188.0 * scale).round() as i32,
            };
            for kind in [ToolbarLayout::VerticalList, ToolbarLayout::VerticalStack] {
                for count in 1..=8 {
                    for size_preset in 0..=4 {
                        for mode in 0..=2 {
                            let layout =
                                preview_layout(area, count, size_preset, mode, kind, false, scale);
                            assert_eq!(layout.kind, kind);
                            assert!(
                                layout.frame.left >= area.left && layout.frame.right <= area.right
                            );
                            assert!(
                                layout.frame.top >= area.top && layout.frame.bottom <= area.bottom
                            );
                            assert_eq!(layout.cells.len(), count);
                            for pair in layout.cells.windows(2) {
                                assert_eq!(pair[0].left, pair[1].left);
                                assert!(pair[0].bottom <= pair[1].top + 1);
                            }
                            for cell in &layout.cells {
                                let cell_h = (cell.bottom - cell.top) as f32;
                                assert!(
                                    cell.left >= layout.frame.left
                                        && cell.right <= layout.frame.right
                                );
                                assert!(
                                    cell.top >= layout.frame.top
                                        && cell.bottom <= layout.frame.bottom
                                );
                                if kind == ToolbarLayout::VerticalStack && mode == 0 {
                                    let text_h = cell_h - (layout.icon_size + 1.0 * scale);
                                    assert!(
                                        text_h >= 10.0 * scale,
                                        "vertical stack text height {text_h} too small for count={count} size={size_preset} scale={scale}"
                                    );
                                } else if mode != 2 {
                                    assert!(cell_h >= layout.icon_size);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn settings_popup_stays_amoled_black_while_preview_reflects_each_theme_and_backdrop() {
        let popup = amoled_palette();
        assert_eq!(popup.background.r, 0.0);
        assert_eq!(popup.background.g, 0.0);
        assert_eq!(popup.background.b, 0.0);
        assert_eq!(popup.background.a, 1.0);

        let glass_preview = preview_palette(ThemePreset::Glass, None, true, popup, 0);
        let ocean_preview = preview_palette(ThemePreset::Ocean, None, true, popup, 1);
        let light_glass_preview = preview_palette(ThemePreset::LightGlass, None, true, popup, 3);
        let custom_dense = preview_palette(ThemePreset::Glass, Some(50), true, popup, 0);
        let white_preview = preview_palette(ThemePreset::White, None, false, popup, 4);
        let black_preview = preview_palette(ThemePreset::Amoled, None, false, popup, 0);
        let win10_glass = preview_palette(ThemePreset::Glass, None, false, popup, 0);
        assert!((glass_preview.wedge.a - 0.40).abs() < 0.01);
        assert!(ocean_preview.wedge.a > glass_preview.wedge.a);
        assert!(custom_dense.wedge.a > glass_preview.wedge.a);
        assert!(ocean_preview.wedge.b > ocean_preview.wedge.r);
        assert!(glass_preview.ink.r > 0.9);
        assert!(light_glass_preview.ink.r < 0.2);
        assert_ne!(
            glass_preview.stage_top_left.r,
            ocean_preview.stage_top_left.r
        );
        assert_eq!(white_preview.wedge.r, 1.0);
        assert_eq!(black_preview.wedge.r, 0.0);
        // Opaque fallback for Windows 10 / Transparency-Off stays distinct from pure black.
        assert_ne!(win10_glass.wedge.b, black_preview.wedge.b);
        for combo in 0..5 {
            assert_eq!(size_pref_to_combo(size_combo_to_pref(combo)), combo);
        }
        for combo in 0..4 {
            assert_eq!(layout_pref_to_combo(layout_combo_to_pref(combo)), combo);
        }
        assert_eq!(layout_combo_to_pref(0), 0);
        assert_eq!(layout_combo_to_pref(1), 2);
        assert_eq!(layout_combo_to_pref(2), 3);
        assert_eq!(layout_combo_to_pref(3), 1);
        assert_eq!(size_combo_to_pref(0), 4);
        assert_eq!(size_combo_to_pref(2), 0);
    }

    #[test]
    fn preview_size_presets_scale_monotonically_and_mirror_in_rtl() {
        let area = RECT {
            left: 0,
            top: 0,
            right: 616,
            bottom: 188,
        };
        let ordered = [4_usize, 1, 0, 2, 3]; // XS < SM < MD < LG < XL
        let radial_d: Vec<i32> = ordered
            .iter()
            .map(|&preset| {
                let g = preview_layout(area, 8, preset, 0, ToolbarLayout::Radial, false, 1.0);
                g.frame.right - g.frame.left
            })
            .collect();
        let horiz_w: Vec<i32> = ordered
            .iter()
            .map(|&preset| {
                let g = preview_layout(area, 8, preset, 0, ToolbarLayout::Horizontal, false, 1.0);
                g.frame.right - g.frame.left
            })
            .collect();
        let vlist_w: Vec<i32> = ordered
            .iter()
            .map(|&preset| {
                let g = preview_layout(area, 8, preset, 0, ToolbarLayout::VerticalList, false, 1.0);
                g.frame.right - g.frame.left
            })
            .collect();
        let vstack_w: Vec<i32> = ordered
            .iter()
            .map(|&preset| {
                let g =
                    preview_layout(area, 8, preset, 0, ToolbarLayout::VerticalStack, false, 1.0);
                g.frame.right - g.frame.left
            })
            .collect();
        for pair in radial_d.windows(2) {
            assert!(
                pair[0] < pair[1],
                "radial sizes must strictly grow: {radial_d:?}"
            );
        }
        for pair in horiz_w.windows(2) {
            assert!(
                pair[0] < pair[1],
                "horizontal 8-action sizes must strictly grow: {horiz_w:?}"
            );
        }
        for pair in vlist_w.windows(2) {
            assert!(
                pair[0] < pair[1],
                "vertical list 8-action widths must strictly grow: {vlist_w:?}"
            );
        }
        for pair in vstack_w.windows(2) {
            assert!(
                pair[0] < pair[1],
                "vertical stack 8-action widths must strictly grow: {vstack_w:?}"
            );
        }
        let ltr = preview_layout(area, 5, 0, 0, ToolbarLayout::Horizontal, false, 1.0);
        let rtl = preview_layout(area, 5, 0, 0, ToolbarLayout::Horizontal, true, 1.0);
        assert!(ltr.cells[0].left < ltr.cells[4].left);
        assert!(rtl.cells[0].left > rtl.cells[4].left);
        // Radial preview also compacts for Icon-only and Label-only modes to match live wheels.
        let r_both = preview_layout(area, 6, 0, 0, ToolbarLayout::Radial, false, 1.0);
        let r_label = preview_layout(area, 6, 0, 2, ToolbarLayout::Radial, false, 1.0);
        let r_icon = preview_layout(area, 6, 0, 1, ToolbarLayout::Radial, false, 1.0);
        assert!(r_icon.outer_radius < r_label.outer_radius);
        assert!(r_label.outer_radius < r_both.outer_radius);
    }

    #[test]
    fn settings_window_scaling_preserves_aspect_ratio_and_avoids_dialog_id_collisions() {
        assert_ne!(ID_ENABLED, IDOK.0 as usize);
        assert_ne!(ID_STARTUP, IDCANCEL.0 as usize);
        let (win_w, win_h, scale) = compute_settings_size(1920, 1032, 24, 58, 144);
        assert!(win_w <= 1920 && win_h <= 1032);
        let client_w = (win_w - 24) as f64;
        let client_h = (win_h - 58) as f64;
        assert!((client_w / f64::from(WIDTH) - scale).abs() < 0.01);
        assert!((client_h / f64::from(HEIGHT) - scale).abs() < 0.01);
    }

    #[test]
    fn horizontal_preview_keeps_icon_and_text_unclipped_across_all_sizes() {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let area = RECT {
                left: 0,
                top: 0,
                right: (616.0 * scale).round() as i32,
                bottom: (188.0 * scale).round() as i32,
            };
            for count in 1..=8 {
                for size_preset in 0..=4 {
                    for mode in 0..=2 {
                        let layout = preview_layout(
                            area,
                            count,
                            size_preset,
                            mode,
                            ToolbarLayout::Horizontal,
                            false,
                            scale,
                        );
                        assert_eq!(layout.kind, ToolbarLayout::Horizontal);
                        assert!(layout.frame.left >= area.left && layout.frame.right <= area.right);
                        assert!(layout.frame.top >= area.top && layout.frame.bottom <= area.bottom);
                        let min_text_h = match size_preset {
                            4 => 11.0 * scale,
                            1 => 13.0 * scale,
                            _ => 15.0 * scale,
                        };
                        for cell in &layout.cells {
                            let cell_h = (cell.bottom - cell.top) as f32;
                            if mode == 0 {
                                let text_h = cell_h - (layout.icon_size + 1.5 * scale);
                                assert!(
                                    text_h >= min_text_h,
                                    "horizontal preview text height {text_h} < {min_text_h} for count={count} size={size_preset} scale={scale}"
                                );
                            } else if mode == 1 {
                                assert!(cell_h >= layout.icon_size);
                            } else {
                                assert!(cell_h >= min_text_h);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn radial_preview_keeps_tall_script_descenders_unclipped_across_all_sizes() {
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let area = RECT {
                left: 0,
                top: 0,
                right: (616.0 * scale).round() as i32,
                bottom: (188.0 * scale).round() as i32,
            };
            for count in 2..=8 {
                for size_preset in 0..=4 {
                    for mode in 0..=2 {
                        let layout = preview_layout(
                            area,
                            count,
                            size_preset,
                            mode,
                            ToolbarLayout::Radial,
                            true,
                            scale,
                        );
                        assert_eq!(layout.kind, ToolbarLayout::Radial);
                        let min_text_h = if mode == 0 {
                            13.0 * scale
                        } else {
                            14.5 * scale
                        };
                        for cell in &layout.cells {
                            let cell_h = (cell.bottom - cell.top) as f32;
                            if mode == 0 {
                                let text_h = cell_h - (layout.icon_size + 1.0 * scale);
                                assert!(
                                    text_h >= min_text_h,
                                    "radial preview text height {text_h} < {min_text_h} for count={count} size={size_preset} scale={scale}"
                                );
                            } else if mode == 1 {
                                assert!(cell_h >= layout.icon_size);
                            } else {
                                assert!(cell_h >= min_text_h);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn preview_backdrop_swatches_mirror_order_and_hit_testing_in_rtl() {
        let ltr_first = swatch_rect(0, 140.0, 24.0, 1.0, false);
        let ltr_last = swatch_rect(PREVIEW_BACKDROPS.len() - 1, 140.0, 24.0, 1.0, false);
        let rtl_first = swatch_rect(0, 140.0, 24.0, 1.0, true);
        let rtl_last = swatch_rect(PREVIEW_BACKDROPS.len() - 1, 140.0, 24.0, 1.0, true);
        assert!(ltr_first.left < ltr_last.left);
        assert!(rtl_first.left > rtl_last.left);
        assert!(rtl_last.left <= 4.0);
        assert_eq!(
            swatch_hit(
                rtl_first.left + 4.0,
                rtl_first.top + 4.0,
                140.0,
                24.0,
                1.0,
                true
            ),
            Some(0)
        );
        assert_eq!(
            swatch_hit(
                rtl_last.left + 4.0,
                rtl_last.top + 4.0,
                140.0,
                24.0,
                1.0,
                true
            ),
            Some(PREVIEW_BACKDROPS.len() - 1)
        );
    }

    #[test]
    fn combobox_closed_height_never_overlaps_next_row_across_laptop_resolutions_and_dpis() {
        for (work_w, work_h, dpi) in [
            (1920, 1040, 96_u32),
            (1920, 1032, 120),
            (1920, 1020, 144),
            (1366, 728, 96),
            (1366, 720, 120),
            (1280, 680, 96),
            (1280, 672, 120),
            (1024, 708, 144),
        ] {
            let chrome_w = (16.0 * dpi as f32 / 96.0).round() as i32;
            let chrome_h = (39.0 * dpi as f32 / 96.0).round() as i32;
            let (_, _, scale) = compute_settings_size(work_w, work_h, chrome_w, chrome_h, dpi);
            let edge_px = (2.0 * dpi as f32 / 96.0).round().max(2.0) as i32;
            let (closed_item_h, dropdown_item_h) = combo_item_heights(scale as f32, edge_px);
            let border_overhead = edge_px * 2 + 2;
            let row_pitch = (50.0 * scale).floor() as i32;
            let combo_end = (19.0 * scale).round() as i32 + closed_item_h + border_overhead;
            assert!(
                row_pitch - combo_end >= 2,
                "ComboBox overlapped next row label at {work_w}x{work_h}@{dpi}dpi (scale={scale:.3}, gap={})",
                row_pitch - combo_end
            );
            assert!(
                dropdown_item_h >= 20,
                "dropdown list must stay readable for tall scripts"
            );
        }
        // Visible actions 4-column grid aligns symmetrically with 32..648 section content bounds.
        assert_eq!(32 + 156 * 3 + 148, 648);
    }

    #[test]
    fn footer_controls_span_full_card_in_balanced_two_plus_three_grid() {
        let f = footer_control_rects();
        let (card_l, card_t, card_r, card_b) = SECTIONS[4];
        let inner_l = card_l + 16;
        let inner_r = card_r - 16;
        // Row 1: 2 equal wide checkboxes (Enabled | Start with Windows) spanning inner_l..inner_r.
        assert_eq!(f.enabled.0, inner_l);
        assert_eq!(f.enabled.2, f.startup.2);
        assert_eq!(f.startup.0 + f.startup.2, inner_r);
        assert_eq!(f.enabled.1, f.startup.1);
        assert_eq!(f.enabled.3, f.startup.3);
        let gap_row1 = f.startup.0 - (f.enabled.0 + f.enabled.2);
        assert!(gap_row1 >= 8);
        // Row 2: 3 equal-width action buttons (Clipboard | Restore | About) spanning inner_l..inner_r.
        assert_eq!(f.clipboard.0, inner_l);
        assert_eq!(f.clipboard.2, f.restore.2);
        assert_eq!(f.restore.2, f.about.2);
        assert_eq!(f.about.0 + f.about.2, inner_r);
        assert_eq!(f.clipboard.1, f.restore.1);
        assert_eq!(f.restore.1, f.about.1);
        assert_eq!(f.clipboard.3, f.restore.3);
        assert_eq!(f.restore.3, f.about.3);
        let gap1 = f.restore.0 - (f.clipboard.0 + f.clipboard.2);
        let gap2 = f.about.0 - (f.restore.0 + f.restore.2);
        assert_eq!(gap1, gap2);
        assert!(gap1 >= 8);
        // Both rows share identical button height and symmetric top/bottom padding inside card.
        assert_eq!(f.enabled.3, f.clipboard.3);
        let top_pad = f.enabled.1 - card_t;
        let bottom_pad = card_b - (f.clipboard.1 + f.clipboard.3);
        let row_gap = f.clipboard.1 - (f.enabled.1 + f.enabled.3);
        assert_eq!(top_pad, bottom_pad);
        assert!(row_gap >= 6);
        // RTL mirroring preserves exact bounds and outer alignment.
        let rtl_x = |r: (i32, i32, i32, i32)| WIDTH - r.0 - r.2;
        assert_eq!(rtl_x(f.startup), inner_l);
        assert_eq!(rtl_x(f.enabled) + f.enabled.2, inner_r);
        assert_eq!(rtl_x(f.about), inner_l);
        assert_eq!(rtl_x(f.clipboard) + f.clipboard.2, inner_r);
    }

    #[test]
    fn custom_titlebar_places_auto_saved_before_divider_and_mirrors_in_rtl() {
        let ltr = titlebar_layout(WIDTH as f32, 1.0, false);
        assert!(ltr.emblem_x < ltr.title.left);
        assert!(ltr.title.right <= ltr.auto_saved.left);
        assert!(ltr.auto_saved.right < ltr.divider_x);
        assert!(ltr.divider_x < ltr.minimize.left);
        assert_eq!(ltr.minimize.right, ltr.close.left);
        assert_eq!(ltr.close.right, WIDTH as f32);
        assert_eq!(
            titlebar_hit_button(WIDTH as f32, 1.0, false, ltr.minimize.left + 10.0, 16.0),
            Some(CaptionBtn::Minimize)
        );
        assert_eq!(
            titlebar_hit_button(WIDTH as f32, 1.0, false, ltr.close.left + 10.0, 16.0),
            Some(CaptionBtn::Close)
        );
        assert_eq!(
            titlebar_hit_button(WIDTH as f32, 1.0, false, ltr.title.left + 10.0, 16.0),
            None
        );

        let rtl = titlebar_layout(WIDTH as f32, 1.0, true);
        assert_eq!(rtl.close.left, 0.0);
        assert_eq!(rtl.close.right, rtl.minimize.left);
        assert!(rtl.minimize.right < rtl.divider_x);
        assert!(rtl.divider_x < rtl.auto_saved.left);
        assert!(rtl.auto_saved.right <= rtl.title.left);
        assert!(rtl.title.right < rtl.emblem_x);
        // Five-row Appearance and Behavior cards fit all 5 rows comfortably inside SECTIONS[0..=1].
        let fifth_row_bottom = 86 + 50 * 4 + 19 + 26;
        assert!(fifth_row_bottom < SECTIONS[0].3);
        assert!(fifth_row_bottom < SECTIONS[1].3);
        // Custom hex accent summary is wrapped in Unicode LRM so RTL locales never reverse `#`.
        assert_eq!(
            format_accent_summary(Some((0xF7, 0x63, 0x0C))),
            "\u{200E}#F7630C\u{200E}"
        );
    }
}
