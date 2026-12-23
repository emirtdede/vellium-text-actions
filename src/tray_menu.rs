//! Custom Windows 11 Fluent dark system tray popup menu rendered with Direct2D and
//! per-pixel alpha layered presentation (`UpdateLayeredWindow`) so there is no harsh
//! Win32 menu border, checkmarks align cleanly on the trailing edge without shifting
//! leading labels, and open/close transitions animate smoothly.

use crate::{i18n, menu, ui_common};
use std::{
    cell::{Cell, RefCell},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute},
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI},
            Input::KeyboardAndMouse::{
                GetKeyState, SetFocus, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
                VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
            },
            Shell::{NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect},
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

pub(super) const TRAY_CMD: u32 = WM_APP + 21;
pub(super) const TRAY_STARTUP_SYNC: u32 = WM_APP + 22;

pub(super) const CMD_SETTINGS: usize = 1;
pub(super) const CMD_TOGGLE_ENABLED: usize = 2;
pub(super) const CMD_TOGGLE_STARTUP: usize = 3;
pub(super) const CMD_ABOUT: usize = 4;
pub(super) const CMD_EXIT: usize = 5;

const CLASS_NAME: PCWSTR = w!("VelliumTextActionsTrayMenu");
const ANIM_TIMER: usize = 1;
const ANIM_TICK_MS: u32 = 16;
const OPEN_ANIM_MS: f32 = 160.0;
const CLOSE_ANIM_MS: f32 = 105.0;
const TOGGLE_DEBOUNCE_MS: u64 = 160;

const SHADOW_PAD: f32 = 14.0;
const CARD_RADIUS: f32 = 8.0;
const PILL_RADIUS: f32 = 5.0;
const PILL_INSET_X: f32 = 5.0;
const PILL_INSET_Y: f32 = 2.0;
const PAD_X: f32 = 16.0;
const CARD_PAD_TOP: f32 = 6.0;
const CARD_PAD_BOTTOM: f32 = 6.0;
const HEADER_H: f32 = 28.0;
const ROW_H: f32 = 34.0;
const SEP_H: f32 = 11.0;
const CHECK_ZONE: f32 = 26.0;
const CHECK_GAP: f32 = 14.0;
const MIN_CARD_W: f32 = 220.0;
const MAX_CARD_W: f32 = 340.0;
const WORK_MARGIN_DIP: f32 = 8.0;
const ANCHOR_GAP_DIP: f32 = 8.0;

#[derive(Clone, Debug, PartialEq, Eq)]
enum EntryKind {
    Header,
    Action { cmd: usize, checkable: bool },
    Separator,
}

#[derive(Clone, Debug)]
struct MenuEntry {
    kind: EntryKind,
    label: String,
    checked: bool,
}

impl MenuEntry {
    fn is_interactive(&self) -> bool {
        matches!(self.kind, EntryKind::Action { .. })
    }

    fn command(&self) -> Option<usize> {
        match self.kind {
            EntryKind::Action { cmd, .. } => Some(cmd),
            _ => None,
        }
    }

    fn is_checkable(&self) -> bool {
        matches!(
            self.kind,
            EntryKind::Action {
                checkable: true,
                ..
            }
        )
    }

    fn height(&self) -> f32 {
        match self.kind {
            EntryKind::Header => HEADER_H,
            EntryKind::Action { .. } => ROW_H,
            EntryKind::Separator => SEP_H,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RowLayout {
    text_left: f32,
    text_right: f32,
    check_center_x: f32,
}

/// Computes horizontal row layout so EVERY row starts at the exact same leading X edge,
/// while checkmarks sit cleanly on the trailing edge (right in LTR, left in RTL).
fn compute_row_layout(card_w: f32, checkable: bool, rtl: bool) -> RowLayout {
    let trailing_reserve = if checkable {
        PAD_X + CHECK_ZONE + CHECK_GAP
    } else {
        PAD_X
    };
    if rtl {
        let text_left = trailing_reserve.min(card_w - PAD_X);
        let text_right = (card_w - PAD_X).max(text_left);
        RowLayout {
            text_left,
            text_right,
            check_center_x: PAD_X + CHECK_ZONE * 0.45,
        }
    } else {
        let text_left = PAD_X;
        let text_right = (card_w - trailing_reserve).max(text_left);
        RowLayout {
            text_left,
            text_right,
            check_center_x: card_w - PAD_X - CHECK_ZONE * 0.45,
        }
    }
}

fn ease_out_cubic(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0);
    let inv = 1.0 - clamped;
    1.0 - inv * inv * inv
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct MenuPlacement {
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    expand_from_bottom: bool,
}

fn compute_menu_placement(
    cursor: POINT,
    work: RECT,
    card_w: f32,
    card_h: f32,
    scale: f32,
    rtl: bool,
) -> MenuPlacement {
    let shadow_px = (SHADOW_PAD * scale).round() as i32;
    let card_px_w = (card_w * scale).round() as i32;
    let card_px_h = (card_h * scale).round() as i32;
    let margin = (WORK_MARGIN_DIP * scale).round() as i32;
    let gap = (ANCHOR_GAP_DIP * scale).round() as i32;

    let min_x = work.left + margin;
    let max_x = (work.right - margin - card_px_w).max(min_x);
    let desired_x = if rtl { cursor.x - card_px_w } else { cursor.x };
    let card_x = desired_x.clamp(min_x, max_x);

    let min_y = work.top + margin;
    let max_y = (work.bottom - margin - card_px_h).max(min_y);
    let above_y = cursor.y - gap - card_px_h;
    let (card_y, expand_from_bottom) = if above_y >= min_y {
        (above_y.clamp(min_y, max_y), true)
    } else {
        ((cursor.y + gap).clamp(min_y, max_y), false)
    };

    MenuPlacement {
        win_x: card_x - shadow_px,
        win_y: card_y - shadow_px,
        win_w: card_px_w + shadow_px * 2,
        win_h: card_px_h + shadow_px * 2,
        expand_from_bottom,
    }
}

#[derive(Clone, Copy)]
struct TrayPalette {
    hc: bool,
    surface: D2D1_COLOR_F,
    hover: D2D1_COLOR_F,
    pressed: D2D1_COLOR_F,
    text: D2D1_COLOR_F,
    hover_text: D2D1_COLOR_F,
    header: D2D1_COLOR_F,
    separator: D2D1_COLOR_F,
    check: D2D1_COLOR_F,
    hover_check: D2D1_COLOR_F,
    border: Option<D2D1_COLOR_F>,
    focus_ring: D2D1_COLOR_F,
}

impl TrayPalette {
    fn current(hc: bool) -> Self {
        if hc {
            // SAFETY: Standard read-only Windows High Contrast system color queries.
            unsafe {
                let win = ui_common::colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOW)), 1.0);
                let text = ui_common::colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0);
                let hl = ui_common::colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHT)), 1.0);
                let hl_text =
                    ui_common::colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)), 1.0);
                return Self {
                    hc: true,
                    surface: win,
                    hover: hl,
                    pressed: hl,
                    text,
                    hover_text: hl_text,
                    header: text,
                    separator: text,
                    check: text,
                    hover_check: hl_text,
                    border: Some(text),
                    focus_ring: hl_text,
                };
            }
        }
        let (ar, ag, ab) = menu::effective_amoled_accent_rgb();
        let accent = ui_common::rgba_u8(ar, ag, ab, 1.0);
        Self {
            hc: false,
            // Matches Windows 11 dark Fluent menu surface (#202020) with ZERO outer border line.
            surface: ui_common::rgba_u8(32, 32, 32, 1.0),
            hover: ui_common::rgba_u8(255, 255, 255, 0.085),
            pressed: ui_common::rgba_u8(255, 255, 255, 0.055),
            text: ui_common::rgba_u8(243, 243, 243, 1.0),
            hover_text: ui_common::rgba_u8(255, 255, 255, 1.0),
            header: ui_common::rgba_u8(158, 158, 158, 1.0),
            separator: ui_common::rgba_u8(255, 255, 255, 0.095),
            check: accent,
            hover_check: accent,
            border: None,
            focus_ring: ui_common::rgba_u8(255, 255, 255, 0.34),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnimPhase {
    Opening,
    Idle,
    Closing,
}

struct MenuState {
    owner: HWND,
    scale: f32,
    rtl: bool,
    card_w: f32,
    card_h: f32,
    expand_from_bottom: bool,
    entries: Vec<MenuEntry>,
    row_tops: Vec<f32>,
    hover: Option<usize>,
    pressed: Option<usize>,
    focus: Option<usize>,
    keyboard_focus: bool,
    tracking_mouse: bool,
    anim_phase: AnimPhase,
    anim_start: Instant,
    anim_progress: f32,
    close_start_progress: f32,
}

impl MenuState {
    fn entry_at(&self, lx: f32, ly: f32) -> Option<usize> {
        let cx = lx - SHADOW_PAD;
        let cy = ly - SHADOW_PAD;
        if cx < 0.0 || cx > self.card_w || cy < 0.0 || cy > self.card_h {
            return None;
        }
        for (idx, (entry, &top)) in self.entries.iter().zip(&self.row_tops).enumerate() {
            if entry.is_interactive() && cy >= top && cy < top + entry.height() {
                return Some(idx);
            }
        }
        None
    }

    fn point_in_card(&self, lx: f32, ly: f32) -> bool {
        let cx = lx - SHADOW_PAD;
        let cy = ly - SHADOW_PAD;
        cx >= 0.0 && cx <= self.card_w && cy >= 0.0 && cy <= self.card_h
    }

    fn first_interactive(&self) -> Option<usize> {
        self.entries.iter().position(MenuEntry::is_interactive)
    }

    fn last_interactive(&self) -> Option<usize> {
        self.entries.iter().rposition(MenuEntry::is_interactive)
    }

    fn step_interactive(&self, current: Option<usize>, backward: bool) -> Option<usize> {
        let indices: Vec<usize> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(idx, e)| e.is_interactive().then_some(idx))
            .collect();
        if indices.is_empty() {
            return None;
        }
        match current.and_then(|cur| indices.iter().position(|&i| i == cur)) {
            Some(pos) if backward => {
                Some(indices[if pos == 0 { indices.len() - 1 } else { pos - 1 }])
            }
            Some(pos) => Some(indices[(pos + 1) % indices.len()]),
            None if backward => indices.last().copied(),
            None => indices.first().copied(),
        }
    }
}

struct TrayPainter {
    factory: ID2D1Factory,
    write: IDWriteFactory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke_round: ID2D1StrokeStyle,
    layer: Option<ID2D1Layer>,
    header_fmt: IDWriteTextFormat,
    item_fmt: IDWriteTextFormat,
    wide_buf: RefCell<Vec<u16>>,
    buffer: ui_common::DibBuffer,
}

impl TrayPainter {
    fn new(locale_tag: &str, rtl: bool) -> Result<Self> {
        // SAFETY: Creates Direct2D/DirectWrite resources confined to the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = ui_common::create_bgra_dc_target(&factory)?;
            let stroke_round = ui_common::create_round_stroke_style(&factory)?;
            let layer = target.CreateLayer(None).ok();
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let locale_w = menu::wide(locale_tag);
            let make_fmt = |size: f32| -> Result<IDWriteTextFormat> {
                let fmt = write.CreateTextFormat(
                    w!("Segoe UI Variable"),
                    None,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale_w.as_ptr()),
                )?;
                let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
                let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
                let _ = fmt.SetReadingDirection(if rtl {
                    DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
                } else {
                    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
                });
                let _ = fmt.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
                if let Ok(ellipsis) = write.CreateEllipsisTrimmingSign(&fmt) {
                    let _ = fmt.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            delimiter: 0,
                            delimiterCount: 0,
                        },
                        &ellipsis,
                    );
                }
                Ok(fmt)
            };
            let header_fmt = make_fmt(12.0)?;
            let item_fmt = make_fmt(13.0)?;
            let buffer = ui_common::DibBuffer::new()?;
            Ok(Self {
                factory,
                write,
                target,
                brush,
                stroke_round,
                layer,
                header_fmt,
                item_fmt,
                wide_buf: RefCell::new(Vec::with_capacity(64)),
                buffer,
            })
        }
    }

    fn measure_text(&self, text: &str, fmt: &IDWriteTextFormat) -> f32 {
        let wide: Vec<u16> = text.encode_utf16().collect();
        if wide.is_empty() {
            return 0.0;
        }
        // SAFETY: Shared DirectWrite factory on the UI thread; reads text width metrics only.
        unsafe {
            if let Ok(layout) = self.write.CreateTextLayout(&wide, fmt, 640.0, ROW_H) {
                let mut metrics = DWRITE_TEXT_METRICS::default();
                if layout.GetMetrics(&mut metrics).is_ok() {
                    return metrics.widthIncludingTrailingWhitespace.ceil();
                }
            }
        }
        0.0
    }

    fn measure_card_width(&self, entries: &[MenuEntry]) -> f32 {
        let mut max_w = MIN_CARD_W;
        for entry in entries {
            let w = match entry.kind {
                EntryKind::Header => {
                    PAD_X * 2.0 + self.measure_text(&entry.label, &self.header_fmt)
                }
                EntryKind::Action { checkable, .. } => {
                    let text_w = self.measure_text(&entry.label, &self.item_fmt);
                    if checkable {
                        PAD_X * 2.0 + text_w + CHECK_GAP + CHECK_ZONE
                    } else {
                        PAD_X * 2.0 + text_w + 8.0
                    }
                }
                EntryKind::Separator => 0.0,
            };
            max_w = max_w.max(w);
        }
        max_w.clamp(MIN_CARD_W, MAX_CARD_W).ceil()
    }

    fn draw_text(
        &self,
        text: &str,
        fmt: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        let mut wide = self.wide_buf.borrow_mut();
        wide.clear();
        wide.extend(text.encode_utf16());
        // SAFETY: Active Direct2D BeginDraw..EndDraw block on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                &wide,
                fmt,
                &bounds,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn draw_checkmark(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        // SAFETY: Active Direct2D BeginDraw..EndDraw block on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            let p0 = Vector2 {
                X: cx - 4.2,
                Y: cy + 0.2,
            };
            let p1 = Vector2 {
                X: cx - 1.1,
                Y: cy + 3.4,
            };
            let p2 = Vector2 {
                X: cx + 4.6,
                Y: cy - 3.1,
            };
            self.target
                .DrawLine(p0, p1, &self.brush, 1.75, Some(&self.stroke_round));
            self.target
                .DrawLine(p1, p2, &self.brush, 1.75, Some(&self.stroke_round));
        }
    }

    fn render(&mut self, hwnd: HWND, st: &MenuState) {
        let scale = st.scale;
        let shadow_px = (SHADOW_PAD * scale).round() as i32;
        let card_px_w = (st.card_w * scale).round() as i32;
        let card_px_h = (st.card_h * scale).round() as i32;
        let px_w = card_px_w + shadow_px * 2;
        let px_h = card_px_h + shadow_px * 2;
        if px_w <= 0 || px_h <= 0 || !self.buffer.ensure_exact(px_w, px_h) {
            return;
        }
        let local = RECT {
            left: 0,
            top: 0,
            right: px_w,
            bottom: px_h,
        };
        let hc = ui_common::high_contrast_enabled();
        let pal = TrayPalette::current(hc);
        let p = st.anim_progress.clamp(0.0, 1.0);
        let (vis_frac, slide_y, global_alpha) = match st.anim_phase {
            AnimPhase::Opening => {
                let e = ease_out_cubic(p);
                let slide = if st.expand_from_bottom {
                    (1.0 - e) * 7.0
                } else {
                    -(1.0 - e) * 7.0
                };
                (0.68 + 0.32 * e, slide, (e * 1.18).min(1.0))
            }
            AnimPhase::Idle => (1.0, 0.0, 1.0),
            AnimPhase::Closing => {
                let e = ease_out_cubic(p);
                let slide = if st.expand_from_bottom {
                    (1.0 - e) * 5.0
                } else {
                    -(1.0 - e) * 5.0
                };
                (0.80 + 0.20 * e, slide, e)
            }
        };

        let vis_h = (st.card_h * vis_frac).max(CARD_RADIUS * 2.0 + 2.0);
        let card_left = SHADOW_PAD;
        let card_right = SHADOW_PAD + st.card_w;
        let (card_top, card_bottom) = if st.expand_from_bottom {
            (SHADOW_PAD + st.card_h - vis_h, SHADOW_PAD + st.card_h)
        } else {
            (SHADOW_PAD, SHADOW_PAD + vis_h)
        };
        let card_rect = D2D_RECT_F {
            left: card_left,
            top: card_top,
            right: card_right,
            bottom: card_bottom,
        };
        let card_rr = D2D1_ROUNDED_RECT {
            rect: card_rect,
            radiusX: CARD_RADIUS,
            radiusY: CARD_RADIUS,
        };

        // SAFETY: Renders premultiplied BGRA pixels into owned DibBuffer and presents via ULW_ALPHA.
        unsafe {
            for attempt in 0..2 {
                if self.target.BindDC(self.buffer.dc(), &local).is_err() {
                    return;
                }
                self.target.BeginDraw();
                self.target.SetTransform(&Matrix3x2 {
                    M11: scale,
                    M22: scale,
                    ..Default::default()
                });
                self.target
                    .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                self.target.Clear(Some(&D2D1_COLOR_F::default()));

                // Soft multi-layer ambient drop shadow (no hard outer border line).
                if !pal.hc {
                    for (spread, dy, alpha) in [
                        (10.0_f32, 4.5_f32, 0.11_f32),
                        (6.5, 3.0, 0.14),
                        (3.5, 1.5, 0.17),
                        (1.2, 0.6, 0.18),
                    ] {
                        self.brush.SetColor(&ui_common::rgba_u8(0, 0, 0, alpha));
                        self.target.FillRoundedRectangle(
                            &D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: card_rect.left - spread,
                                    top: card_rect.top + dy - spread * 0.55,
                                    right: card_rect.right + spread,
                                    bottom: card_rect.bottom + dy + spread * 0.65,
                                },
                                radiusX: CARD_RADIUS + spread * 0.5,
                                radiusY: CARD_RADIUS + spread * 0.5,
                            },
                            &self.brush,
                        );
                    }
                }

                // Menu card fill (#202020 in normal dark Fluent mode).
                self.brush.SetColor(&pal.surface);
                self.target.FillRoundedRectangle(&card_rr, &self.brush);

                // Clip contents inside the animated rounded card silhouette.
                let clip_geo = self.factory.CreateRoundedRectangleGeometry(&card_rr).ok();
                let clipped = if let (Some(geo), Some(lay)) = (&clip_geo, &self.layer) {
                    let mut params = D2D1_LAYER_PARAMETERS {
                        contentBounds: card_rect,
                        geometricMask: std::mem::ManuallyDrop::new(Some(geo.clone().into())),
                        maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        maskTransform: Matrix3x2::identity(),
                        opacity: 1.0,
                        opacityBrush: std::mem::ManuallyDrop::new(None),
                        layerOptions: D2D1_LAYER_OPTIONS_NONE,
                    };
                    self.target.PushLayer(&params, lay);
                    // Direct2D PushLayer borrows geometricMask without taking COM ownership; drop
                    // the extra cloned ManuallyDrop reference immediately while `clip_geo` stays live.
                    std::mem::ManuallyDrop::drop(&mut params.geometricMask);
                    true
                } else {
                    false
                };

                for (idx, (entry, &raw_top)) in st.entries.iter().zip(&st.row_tops).enumerate() {
                    let top = SHADOW_PAD + raw_top + slide_y;
                    let bottom = top + entry.height();
                    match entry.kind {
                        EntryKind::Header => {
                            let layout = compute_row_layout(st.card_w, false, st.rtl);
                            self.draw_text(
                                &entry.label,
                                &self.header_fmt,
                                D2D_RECT_F {
                                    left: card_left + layout.text_left,
                                    top,
                                    right: card_left + layout.text_right,
                                    bottom,
                                },
                                pal.header,
                            );
                        }
                        EntryKind::Separator => {
                            let y = ((top + bottom) * 0.5).floor() + 0.5;
                            self.brush.SetColor(&pal.separator);
                            self.target.DrawLine(
                                Vector2 { X: card_left, Y: y },
                                Vector2 {
                                    X: card_right,
                                    Y: y,
                                },
                                &self.brush,
                                1.0,
                                None,
                            );
                        }
                        EntryKind::Action { checkable, .. } => {
                            let is_pressed = st.pressed == Some(idx);
                            let is_active = st.hover == Some(idx)
                                || (st.keyboard_focus && st.focus == Some(idx));
                            let pill_rect = D2D_RECT_F {
                                left: card_left + PILL_INSET_X,
                                top: top + PILL_INSET_Y,
                                right: card_right - PILL_INSET_X,
                                bottom: bottom - PILL_INSET_Y,
                            };
                            if is_pressed || is_active {
                                self.brush.SetColor(&if is_pressed {
                                    pal.pressed
                                } else {
                                    pal.hover
                                });
                                self.target.FillRoundedRectangle(
                                    &D2D1_ROUNDED_RECT {
                                        rect: pill_rect,
                                        radiusX: PILL_RADIUS,
                                        radiusY: PILL_RADIUS,
                                    },
                                    &self.brush,
                                );
                            }
                            if st.keyboard_focus && st.focus == Some(idx) {
                                self.brush.SetColor(&pal.focus_ring);
                                self.target.DrawRoundedRectangle(
                                    &D2D1_ROUNDED_RECT {
                                        rect: D2D_RECT_F {
                                            left: pill_rect.left + 0.5,
                                            top: pill_rect.top + 0.5,
                                            right: pill_rect.right - 0.5,
                                            bottom: pill_rect.bottom - 0.5,
                                        },
                                        radiusX: PILL_RADIUS,
                                        radiusY: PILL_RADIUS,
                                    },
                                    &self.brush,
                                    if pal.hc { 1.5 } else { 1.0 },
                                    None,
                                );
                            }

                            let layout = compute_row_layout(st.card_w, checkable, st.rtl);
                            let text_color = if is_active || is_pressed {
                                pal.hover_text
                            } else {
                                pal.text
                            };
                            self.draw_text(
                                &entry.label,
                                &self.item_fmt,
                                D2D_RECT_F {
                                    left: card_left + layout.text_left,
                                    top,
                                    right: card_left + layout.text_right,
                                    bottom,
                                },
                                text_color,
                            );

                            if checkable && entry.checked {
                                let check_color = if is_active || is_pressed {
                                    pal.hover_check
                                } else {
                                    pal.check
                                };
                                self.draw_checkmark(
                                    card_left + layout.check_center_x,
                                    (top + bottom) * 0.5,
                                    check_color,
                                );
                            }
                        }
                    }
                }

                if clipped {
                    self.target.PopLayer();
                }

                // Only draw an outer card outline in Windows High Contrast mode.
                if let Some(border) = pal.border {
                    self.brush.SetColor(&border);
                    self.target.DrawRoundedRectangle(
                        &D2D1_ROUNDED_RECT {
                            rect: D2D_RECT_F {
                                left: card_rect.left + 0.75,
                                top: card_rect.top + 0.75,
                                right: card_rect.right - 0.75,
                                bottom: card_rect.bottom - 0.75,
                            },
                            radiusX: (CARD_RADIUS - 0.75).max(0.0),
                            radiusY: (CARD_RADIUS - 0.75).max(0.0),
                        },
                        &self.brush,
                        1.5,
                        None,
                    );
                }

                if let Err(err) = self.target.EndDraw(None, None) {
                    if err.code() == D2DERR_RECREATE_TARGET
                        && let Ok((target, brush)) = ui_common::create_bgra_dc_target(&self.factory)
                    {
                        self.layer = target.CreateLayer(None).ok();
                        self.target = target;
                        self.brush = brush;
                        if attempt == 0 {
                            continue;
                        }
                    }
                    return;
                }
                break;
            }

            let alpha_byte = (global_alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
            let size = SIZE { cx: px_w, cy: px_h };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: alpha_byte,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                hwnd,
                None,
                None,
                Some(&size),
                Some(self.buffer.dc()),
                Some(&src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
    }
}

thread_local! {
    static MENU_HWND: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<Option<MenuState>> = const { RefCell::new(None) };
    static PAINTER: RefCell<Option<TrayPainter>> = const { RefCell::new(None) };
    static LAST_DEACTIVATED: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn build_entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry {
            kind: EntryKind::Header,
            label: "Vellium Text Actions".to_owned(),
            checked: false,
        },
        MenuEntry {
            kind: EntryKind::Action {
                cmd: CMD_SETTINGS,
                checkable: false,
            },
            label: i18n::t("tray-settings"),
            checked: false,
        },
        MenuEntry {
            kind: EntryKind::Action {
                cmd: CMD_TOGGLE_ENABLED,
                checkable: true,
            },
            label: i18n::t("tray-enabled"),
            checked: menu::is_enabled(),
        },
        MenuEntry {
            kind: EntryKind::Action {
                cmd: CMD_TOGGLE_STARTUP,
                checkable: true,
            },
            label: i18n::t("settings-startup"),
            checked: menu::has_startup_entry(),
        },
        MenuEntry {
            kind: EntryKind::Separator,
            label: String::new(),
            checked: false,
        },
        MenuEntry {
            kind: EntryKind::Action {
                cmd: CMD_ABOUT,
                checkable: false,
            },
            label: i18n::t("tray-about"),
            checked: false,
        },
        MenuEntry {
            kind: EntryKind::Separator,
            label: String::new(),
            checked: false,
        },
        MenuEntry {
            kind: EntryKind::Action {
                cmd: CMD_EXIT,
                checkable: false,
            },
            label: i18n::t("tray-exit"),
            checked: false,
        },
    ]
}

fn compute_vertical_layout(entries: &[MenuEntry]) -> (Vec<f32>, f32) {
    let mut y = CARD_PAD_TOP;
    let mut tops = Vec::with_capacity(entries.len());
    for entry in entries {
        tops.push(y);
        y += entry.height();
    }
    (tops, y + CARD_PAD_BOTTOM)
}

fn monitor_work_and_scale(owner: HWND, pt: POINT) -> (RECT, f32) {
    // SAFETY: Standard read-only Win32 monitor/DPI queries on the UI thread.
    unsafe {
        let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if !monitor.is_invalid() && GetMonitorInfoW(monitor, &mut info).as_bool() {
            info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };
        let mut dpi_x = 0_u32;
        let mut dpi_y = 0_u32;
        let scale = if !monitor.is_invalid()
            && GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok()
            && dpi_x >= 96
        {
            (dpi_x as f32 / 96.0).max(1.0)
        } else {
            let dpi = GetDpiForWindow(owner);
            (if dpi == 0 { 96 } else { dpi } as f32 / 96.0).max(1.0)
        };
        (work, scale)
    }
}

fn paint_current(hwnd: HWND) {
    STATE.with(|s_cell| {
        let s_ref = s_cell.borrow();
        let Some(st) = s_ref.as_ref() else {
            return;
        };
        PAINTER.with(|p_cell| {
            if let Some(painter) = p_cell.borrow_mut().as_mut() {
                painter.render(hwnd, st);
            }
        });
    });
}

fn start_close(hwnd: HWND, immediate: bool) {
    if hwnd.is_invalid() {
        return;
    }
    if immediate || !ui_common::animations_enabled() {
        // SAFETY: Destroys our owned tray popup window on the UI thread.
        unsafe {
            let _ = KillTimer(Some(hwnd), ANIM_TIMER);
            let _ = DestroyWindow(hwnd);
        }
        return;
    }
    let already_closing = STATE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let Some(st) = slot.as_mut() else {
            return true;
        };
        if st.anim_phase == AnimPhase::Closing {
            return true;
        }
        let current = match st.anim_phase {
            AnimPhase::Opening => ease_out_cubic(st.anim_progress).max(0.25),
            AnimPhase::Idle => 1.0,
            AnimPhase::Closing => st.anim_progress,
        };
        st.anim_phase = AnimPhase::Closing;
        st.anim_progress = current;
        st.close_start_progress = current;
        st.anim_start = Instant::now();
        st.hover = None;
        st.pressed = None;
        false
    });
    if !already_closing {
        // SAFETY: Drives smooth 105ms close dissolve on our owned tray popup HWND.
        unsafe {
            let _ = SetTimer(Some(hwnd), ANIM_TIMER, ANIM_TICK_MS, None);
        }
        paint_current(hwnd);
    }
}

fn activate_entry(hwnd: HWND, idx: usize) {
    let outcome = STATE.with(|cell| {
        let mut slot = cell.borrow_mut();
        let st = slot.as_mut()?;
        if st.anim_phase == AnimPhase::Closing {
            return None;
        }
        let owner = st.owner;
        let entry = st.entries.get_mut(idx)?;
        let cmd = entry.command()?;
        let checkable = entry.is_checkable();
        if checkable {
            entry.checked = !entry.checked;
        }
        Some((owner, cmd, checkable))
    });
    let Some((owner, cmd, checkable)) = outcome else {
        return;
    };
    if checkable {
        // Let the user visibly see the trailing checkmark flip as the flyout fades out cleanly.
        paint_current(hwnd);
        start_close(hwnd, false);
    } else {
        start_close(hwnd, true);
    }
    // SAFETY: Posts a lightweight command message to our own main window (avoids re-entrancy).
    unsafe {
        let _ = PostMessageW(Some(owner), TRAY_CMD, WPARAM(cmd), LPARAM(0));
    }
}

pub(super) fn close() {
    let existing = MENU_HWND.with(Cell::get);
    if !existing.is_invalid() {
        start_close(existing, true);
    }
}

pub(super) fn toggle(owner: HWND, from_keyboard: bool) {
    let existing = MENU_HWND.with(Cell::get);
    if !existing.is_invalid() {
        let is_closing = STATE.with(|cell| {
            cell.borrow()
                .as_ref()
                .is_some_and(|st| st.anim_phase == AnimPhase::Closing)
        });
        if !is_closing {
            start_close(existing, false);
            return;
        }
        if LAST_DEACTIVATED
            .with(Cell::get)
            .is_some_and(|at| at.elapsed() < Duration::from_millis(TOGGLE_DEBOUNCE_MS))
        {
            LAST_DEACTIVATED.with(|cell| cell.set(None));
            return;
        }
        start_close(existing, true);
    }
    if LAST_DEACTIVATED
        .with(Cell::get)
        .is_some_and(|at| at.elapsed() < Duration::from_millis(TOGGLE_DEBOUNCE_MS))
    {
        LAST_DEACTIVATED.with(|cell| cell.set(None));
        return;
    }

    let entries = build_entries();
    let (row_tops, card_h) = compute_vertical_layout(&entries);
    let rtl = i18n::is_rtl();
    let Ok(painter) = TrayPainter::new(i18n::active().tag, rtl) else {
        let _ = super::settings::open(owner);
        return;
    };
    let card_w = painter.measure_card_width(&entries);

    // SAFETY: Creates our own layered topmost popup menu on the UI thread.
    unsafe {
        let mut cursor = POINT::default();
        let anchored_to_icon = if from_keyboard {
            let id = NOTIFYICONIDENTIFIER {
                cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
                hWnd: owner,
                uID: 1,
                guidItem: windows::core::GUID::zeroed(),
            };
            if let Ok(icon_rc) = Shell_NotifyIconGetRect(&id)
                && (icon_rc.right > icon_rc.left || icon_rc.bottom > icon_rc.top)
            {
                cursor = POINT {
                    x: (icon_rc.left + icon_rc.right) / 2,
                    y: icon_rc.top,
                };
                true
            } else {
                false
            }
        } else {
            false
        };
        if !anchored_to_icon {
            let _ = GetCursorPos(&mut cursor);
        }
        let (work, scale) = monitor_work_and_scale(owner, cursor);
        let placement = compute_menu_placement(cursor, work, card_w, card_h, scale, rtl);

        let Ok(module_handle) = GetModuleHandleW(None) else {
            return;
        };
        let module = HINSTANCE(module_handle.0);
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(menu_wnd_proc),
            hInstance: module,
            lpszClassName: CLASS_NAME,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let Ok(hwnd) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED,
            CLASS_NAME,
            w!(""),
            WS_POPUP | WS_CLIPSIBLINGS,
            placement.win_x,
            placement.win_y,
            placement.win_w,
            placement.win_h,
            Some(owner),
            None,
            Some(module),
            None,
        ) else {
            return;
        };

        let disable_dwm_anim = 1_i32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&disable_dwm_anim as *const i32).cast(),
            size_of::<i32>() as u32,
        );

        let animate = ui_common::animations_enabled();
        let initial_focus = from_keyboard
            .then(|| entries.iter().position(MenuEntry::is_interactive))
            .flatten();
        STATE.with(|cell| {
            *cell.borrow_mut() = Some(MenuState {
                owner,
                scale,
                rtl,
                card_w,
                card_h,
                expand_from_bottom: placement.expand_from_bottom,
                entries,
                row_tops,
                hover: initial_focus,
                pressed: None,
                focus: initial_focus,
                keyboard_focus: from_keyboard,
                tracking_mouse: false,
                anim_phase: if animate {
                    AnimPhase::Opening
                } else {
                    AnimPhase::Idle
                },
                anim_start: Instant::now(),
                anim_progress: if animate { 0.0 } else { 1.0 },
                close_start_progress: 1.0,
            });
        });
        PAINTER.with(|cell| *cell.borrow_mut() = Some(painter));
        MENU_HWND.with(|cell| cell.set(hwnd));

        paint_current(hwnd);
        // Show before SetForegroundWindow so Windows activates the popup reliably even when
        // invoked from the Windows 11 hidden tray overflow flyout (ensuring outside clicks dismiss it).
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
        menu::refresh_msix_startup_async(hwnd, TRAY_STARTUP_SYNC);
        if animate {
            let _ = SetTimer(Some(hwnd), ANIM_TIMER, ANIM_TICK_MS, None);
        }
    }
}

extern "system" fn menu_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Processes Win32 window messages exclusively for our owned tray popup HWND.
    unsafe {
        match msg {
            WM_ACTIVATE => {
                if (wp.0 & 0xFFFF) as u32 == WA_INACTIVE {
                    LAST_DEACTIVATED.with(|cell| cell.set(Some(Instant::now())));
                    start_close(hwnd, false);
                }
                LRESULT(0)
            }
            WM_KILLFOCUS | WM_CANCELMODE => {
                start_close(hwnd, false);
                LRESULT(0)
            }
            WM_TIMER if wp.0 == ANIM_TIMER => {
                let mut should_destroy = false;
                let mut stop_timer = false;
                STATE.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let Some(st) = slot.as_mut() else {
                        stop_timer = true;
                        return;
                    };
                    match st.anim_phase {
                        AnimPhase::Opening => {
                            let elapsed = st.anim_start.elapsed().as_secs_f32() * 1000.0;
                            let next = (elapsed / OPEN_ANIM_MS).clamp(0.0, 1.0);
                            st.anim_progress = next;
                            if next >= 1.0 {
                                st.anim_phase = AnimPhase::Idle;
                                stop_timer = true;
                            }
                        }
                        AnimPhase::Closing => {
                            let elapsed = st.anim_start.elapsed().as_secs_f32() * 1000.0;
                            let next = (st.close_start_progress * (1.0 - elapsed / CLOSE_ANIM_MS))
                                .clamp(0.0, 1.0);
                            st.anim_progress = next;
                            if next <= 0.0 {
                                stop_timer = true;
                                should_destroy = true;
                            }
                        }
                        AnimPhase::Idle => {
                            stop_timer = true;
                        }
                    }
                });
                if stop_timer {
                    let _ = KillTimer(Some(hwnd), ANIM_TIMER);
                }
                if should_destroy {
                    let _ = DestroyWindow(hwnd);
                } else {
                    paint_current(hwnd);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let mut need_track = false;
                let mut dirty = false;
                STATE.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let Some(st) = slot.as_mut() else {
                        return;
                    };
                    if st.anim_phase == AnimPhase::Closing {
                        return;
                    }
                    if !st.tracking_mouse {
                        st.tracking_mouse = true;
                        need_track = true;
                    }
                    let lx = px / st.scale;
                    let ly = py / st.scale;
                    let hit = st.entry_at(lx, ly);
                    if st.hover != hit {
                        st.hover = hit;
                        if hit.is_some() {
                            st.focus = hit;
                            st.keyboard_focus = false;
                        }
                        dirty = true;
                    }
                });
                if need_track {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                }
                if dirty {
                    paint_current(hwnd);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let dirty = STATE.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let Some(st) = slot.as_mut() else {
                        return false;
                    };
                    st.tracking_mouse = false;
                    st.hover.take().is_some() || st.pressed.take().is_some()
                });
                if dirty {
                    paint_current(hwnd);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let (outside, dirty) = STATE.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let Some(st) = slot.as_mut() else {
                        return (true, false);
                    };
                    if st.anim_phase == AnimPhase::Closing {
                        return (false, false);
                    }
                    let lx = px / st.scale;
                    let ly = py / st.scale;
                    if !st.point_in_card(lx, ly) {
                        return (true, false);
                    }
                    let hit = st.entry_at(lx, ly);
                    st.pressed = hit;
                    st.hover = hit;
                    st.keyboard_focus = false;
                    (false, hit.is_some())
                });
                if outside {
                    start_close(hwnd, false);
                } else if dirty {
                    paint_current(hwnd);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let invoked = STATE.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let st = slot.as_mut()?;
                    if st.anim_phase == AnimPhase::Closing {
                        return None;
                    }
                    let lx = px / st.scale;
                    let ly = py / st.scale;
                    let hit = st.entry_at(lx, ly);
                    let prev = st.pressed.take();
                    if prev.is_some() && prev == hit {
                        hit
                    } else {
                        None
                    }
                });
                if let Some(idx) = invoked {
                    activate_entry(hwnd, idx);
                } else {
                    paint_current(hwnd);
                }
                LRESULT(0)
            }
            WM_RBUTTONDOWN => {
                let px = (lp.0 & 0xFFFF) as i16 as f32;
                let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
                let outside = STATE.with(|cell| {
                    cell.borrow()
                        .as_ref()
                        .is_none_or(|st| !st.point_in_card(px / st.scale, py / st.scale))
                });
                if outside {
                    start_close(hwnd, false);
                }
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                match vk {
                    VK_ESCAPE => {
                        start_close(hwnd, false);
                        return LRESULT(0);
                    }
                    VK_DOWN | VK_UP | VK_TAB | VK_HOME | VK_END => {
                        let shift = GetKeyState(i32::from(VK_SHIFT.0)) < 0;
                        let dirty = STATE.with(|cell| {
                            let mut slot = cell.borrow_mut();
                            let Some(st) = slot.as_mut() else {
                                return false;
                            };
                            if st.anim_phase == AnimPhase::Closing {
                                return false;
                            }
                            let next = match vk {
                                VK_HOME => st.first_interactive(),
                                VK_END => st.last_interactive(),
                                VK_UP => st.step_interactive(st.focus.or(st.hover), true),
                                VK_DOWN => st.step_interactive(st.focus.or(st.hover), false),
                                _ => st.step_interactive(st.focus.or(st.hover), shift),
                            };
                            if next.is_some() {
                                st.focus = next;
                                st.hover = next;
                                st.keyboard_focus = true;
                                true
                            } else {
                                false
                            }
                        });
                        if dirty {
                            paint_current(hwnd);
                        }
                        return LRESULT(0);
                    }
                    VK_RETURN | VK_SPACE => {
                        let target = STATE.with(|cell| {
                            let slot = cell.borrow();
                            let st = slot.as_ref()?;
                            st.focus.or(st.hover).or_else(|| {
                                (vk == VK_RETURN).then(|| st.first_interactive()).flatten()
                            })
                        });
                        if let Some(idx) = target {
                            activate_entry(hwnd, idx);
                        }
                        return LRESULT(0);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
                ui_common::refresh_high_contrast_cache();
                paint_current(hwnd);
                LRESULT(0)
            }
            m if m == TRAY_STARTUP_SYNC => {
                let checked = menu::has_startup_entry();
                let changed = STATE.with(|cell| {
                    let mut slot = cell.borrow_mut();
                    let Some(st) = slot.as_mut() else {
                        return false;
                    };
                    if let Some(entry) = st
                        .entries
                        .iter_mut()
                        .find(|e| e.command() == Some(CMD_TOGGLE_STARTUP))
                        && entry.checked != checked
                    {
                        entry.checked = checked;
                        return true;
                    }
                    false
                });
                if changed {
                    paint_current(hwnd);
                }
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), ANIM_TIMER);
                if MENU_HWND.with(Cell::get) == hwnd {
                    MENU_HWND.with(|cell| cell.set(HWND(std::ptr::null_mut())));
                }
                STATE.with(|cell| *cell.borrow_mut() = None);
                PAINTER.with(|cell| *cell.borrow_mut() = None);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trailing_checkmark_preserves_identical_leading_edge_for_all_rows() {
        let card_w = 240.0;
        let plain_ltr = compute_row_layout(card_w, false, false);
        let check_ltr = compute_row_layout(card_w, true, false);
        // Leading text edge must be IDENTICAL whether checkable or not (zero left indentation shift).
        assert_eq!(plain_ltr.text_left, check_ltr.text_left);
        assert_eq!(plain_ltr.text_left, PAD_X);
        // Checkmark sits strictly on the right trailing edge past the text box.
        assert!(check_ltr.check_center_x > check_ltr.text_right);
        assert!(check_ltr.check_center_x < card_w);

        // RTL mirrors cleanly: leading edge on the right stays flush; checkmark moves to the left edge.
        let plain_rtl = compute_row_layout(card_w, false, true);
        let check_rtl = compute_row_layout(card_w, true, true);
        assert_eq!(plain_rtl.text_right, check_rtl.text_right);
        assert_eq!(plain_rtl.text_right, card_w - PAD_X);
        assert!(check_rtl.check_center_x < check_rtl.text_left);
        assert!(check_rtl.check_center_x > 0.0);
    }

    #[test]
    fn menu_placement_opens_upward_from_bottom_taskbar_and_downward_from_top() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        // Bottom-right taskbar right-click opens upward and clamps inside right monitor edge.
        let bottom =
            compute_menu_placement(POINT { x: 1890, y: 1044 }, work, 240.0, 220.0, 1.0, false);
        assert!(bottom.expand_from_bottom);
        let card_right = bottom.win_x + SHADOW_PAD as i32 + 240;
        let card_bottom = bottom.win_y + SHADOW_PAD as i32 + 220;
        assert!(card_right <= work.right - WORK_MARGIN_DIP as i32);
        assert!(card_bottom <= work.bottom - WORK_MARGIN_DIP as i32);

        // Top taskbar right-click opens downward without clipping above work.top.
        let top = compute_menu_placement(POINT { x: 1800, y: 20 }, work, 240.0, 220.0, 1.0, false);
        assert!(!top.expand_from_bottom);
        let top_card_y = top.win_y + SHADOW_PAD as i32;
        assert!(top_card_y >= work.top + WORK_MARGIN_DIP as i32);
    }

    #[test]
    fn dark_fluent_tray_palette_matches_borderless_charcoal_spec() {
        let pal = TrayPalette::current(false);
        assert!(!pal.hc);
        assert!(pal.border.is_none());
        assert!((pal.surface.r - 32.0 / 255.0).abs() < 0.001);
        assert!((pal.surface.g - 32.0 / 255.0).abs() < 0.001);
        assert!((pal.surface.b - 32.0 / 255.0).abs() < 0.001);
    }
}
