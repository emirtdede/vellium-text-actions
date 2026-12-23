//! AMOLED black Theme & Transparency picker dialog with 12 visual theme swatch cards
//! (Wallpaper, Glass, Light Glass, Mono, Ocean, Forest, Sunset, Rose, Violet, AMOLED, White, Gray),
//! interactive 20%..100% opacity slider with -/+ steppers, live preview sync, RTL, DPI, and High Contrast support.
use super::{
    i18n, menu,
    menu::{ALL_THEMES, OPACITY_MAX, OPACITY_MIN, OPACITY_STEP, ThemePreset},
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_PRIMARY_BTN_H, DIALOG_PRIMARY_BTN_RADIUS, DIALOG_PRIMARY_BTN_W,
        DialogPalette, DibBuffer, apply_amoled_chrome, blit_dialog_buffer, client_mouse_xy,
        compute_clamped_dialog_scale, create_bgra_dc_target, dialog_ex_style,
        finish_pointer_capture, format_dialog_title, handle_dialog_dpi_changed,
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
                VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SHIFT,
                VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: i32 = 540;
const LOGICAL_H: i32 = 432;
const MARGIN: f32 = 16.0;
const GRID_TOP: f32 = 16.0;
const GRID_COLS: usize = 4;
const GRID_ROWS: usize = 3;
const CARD_GAP_X: f32 = 10.0;
const CARD_GAP_Y: f32 = 10.0;
const CARD_W: f32 =
    (LOGICAL_W as f32 - MARGIN * 2.0 - CARD_GAP_X * (GRID_COLS as f32 - 1.0)) / GRID_COLS as f32;
const CARD_H: f32 = 72.0;

const OPACITY_CARD_TOP: f32 =
    GRID_TOP + GRID_ROWS as f32 * CARD_H + (GRID_ROWS as f32 - 1.0) * CARD_GAP_Y + 14.0;
const OPACITY_CARD_H: f32 = 104.0;
const FOOTER_TOP: f32 = OPACITY_CARD_TOP + OPACITY_CARD_H + 14.0;
const FOOTER_BOTTOM: f32 = FOOTER_TOP + DIALOG_PRIMARY_BTN_H;
const STEP_BTN_W: f32 = 30.0;
const STEP_BTN_H: f32 = 28.0;
const RESET_BTN_W: f32 = 198.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit {
    Card(usize),
    StepMinus,
    SliderTrack,
    StepPlus,
    ResetOpacity,
    DoneBtn,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FocusTarget {
    Card(usize),
    StepMinus,
    SliderTrack,
    StepPlus,
    ResetOpacity,
    DoneBtn,
}

struct State {
    owner: HWND,
    scale: f32,
    on_change_msg: u32,
    preset: ThemePreset,
    custom_opacity: Option<u8>,
    hover: Option<Hit>,
    pressed: Option<Hit>,
    focus: Option<FocusTarget>,
    dragging_slider: bool,
    tracking_mouse: bool,
    dirty_registry: bool,
    recreate_streak: u8,
    last_notified: Option<(ThemePreset, Option<u8>)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            owner: HWND::default(),
            scale: 1.0,
            on_change_msg: 0,
            preset: ThemePreset::Glass,
            custom_opacity: None,
            hover: None,
            pressed: None,
            focus: None,
            dragging_slider: false,
            tracking_mouse: false,
            dirty_registry: false,
            recreate_streak: 0,
            last_notified: None,
        }
    }
}

thread_local! {
    static DIALOG: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<State> = RefCell::new(State::default());
    static PAINTER: RefCell<Option<DialogPainter>> = const { RefCell::new(None) };
}

fn rect(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

fn rrect(left: f32, top: f32, right: f32, bottom: f32, radius: f32) -> D2D1_ROUNDED_RECT {
    D2D1_ROUNDED_RECT {
        rect: rect(left, top, right, bottom),
        radiusX: radius,
        radiusY: radius,
    }
}

fn hit_in(x: f32, y: f32, r: D2D_RECT_F) -> bool {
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

fn card_rect(index: usize, rtl: bool) -> D2D_RECT_F {
    let col = index % GRID_COLS;
    let row = index / GRID_COLS;
    let left = MARGIN + col as f32 * (CARD_W + CARD_GAP_X);
    let top = GRID_TOP + row as f32 * (CARD_H + CARD_GAP_Y);
    mirror_rect(rect(left, top, left + CARD_W, top + CARD_H), rtl)
}

fn opacity_card_rect() -> D2D_RECT_F {
    rect(
        MARGIN,
        OPACITY_CARD_TOP,
        LOGICAL_W as f32 - MARGIN,
        OPACITY_CARD_TOP + OPACITY_CARD_H,
    )
}

fn slider_row_rects(rtl: bool) -> (D2D_RECT_F, D2D_RECT_F, D2D_RECT_F) {
    let card = opacity_card_rect();
    let row_top = card.top + 38.0;
    let row_bottom = row_top + STEP_BTN_H;
    let minus = rect(
        card.left + 14.0,
        row_top,
        card.left + 14.0 + STEP_BTN_W,
        row_bottom,
    );
    let plus = rect(
        card.right - 14.0 - STEP_BTN_W,
        row_top,
        card.right - 14.0,
        row_bottom,
    );
    let track = rect(minus.right + 12.0, row_top, plus.left - 12.0, row_bottom);
    (
        mirror_rect(minus, rtl),
        mirror_rect(track, rtl),
        mirror_rect(plus, rtl),
    )
}

fn footer_rects(rtl: bool) -> (D2D_RECT_F, D2D_RECT_F) {
    let reset = rect(MARGIN, FOOTER_TOP, MARGIN + RESET_BTN_W, FOOTER_BOTTOM);
    let done = rect(
        LOGICAL_W as f32 - MARGIN - DIALOG_PRIMARY_BTN_W,
        FOOTER_TOP,
        LOGICAL_W as f32 - MARGIN,
        FOOTER_BOTTOM,
    );
    (mirror_rect(reset, rtl), mirror_rect(done, rtl))
}

fn snap_opacity_pct(pct: u8) -> u8 {
    let clamped = pct.clamp(OPACITY_MIN, OPACITY_MAX);
    let offset = clamped - OPACITY_MIN;
    let snapped = ((u16::from(offset) + u16::from(OPACITY_STEP) / 2) / u16::from(OPACITY_STEP))
        * u16::from(OPACITY_STEP);
    (OPACITY_MIN + snapped as u8).clamp(OPACITY_MIN, OPACITY_MAX)
}

fn opacity_from_track_x(x: f32, track: D2D_RECT_F, rtl: bool) -> u8 {
    let inner_l = track.left + 8.0;
    let inner_r = (track.right - 8.0).max(inner_l + 1.0);
    let raw_t = ((x - inner_l) / (inner_r - inner_l)).clamp(0.0, 1.0);
    let t = if rtl { 1.0 - raw_t } else { raw_t };
    let val = OPACITY_MIN as f32 + t * (OPACITY_MAX - OPACITY_MIN) as f32;
    snap_opacity_pct(val.round() as u8)
}

fn hit_is_enabled(hit: Hit, state: &State) -> bool {
    let eff = menu::effective_opacity_pct(state.preset, state.custom_opacity);
    match hit {
        Hit::Card(_) | Hit::SliderTrack | Hit::DoneBtn => true,
        Hit::StepMinus => eff > OPACITY_MIN,
        Hit::StepPlus => eff < OPACITY_MAX,
        Hit::ResetOpacity => state.custom_opacity.is_some(),
    }
}

fn complete_mouse_up(state: &mut State, mx: f32, my: f32, rtl: bool) -> (bool, Option<Hit>) {
    let current = hit_test(mx, my, rtl).filter(|&h| hit_is_enabled(h, state));
    state.hover = current;
    if state.dragging_slider {
        state.dragging_slider = false;
        state.pressed = None;
        return (true, None);
    }
    let pressed = state.pressed.take();
    let activated = pressed.filter(|&h| Some(h) == current && hit_is_enabled(h, state));
    (false, activated)
}

fn hit_test(x: f32, y: f32, rtl: bool) -> Option<Hit> {
    for idx in 0..ALL_THEMES.len() {
        if hit_in(x, y, card_rect(idx, rtl)) {
            return Some(Hit::Card(idx));
        }
    }
    let (minus, track, plus) = slider_row_rects(rtl);
    if hit_in(x, y, minus) {
        return Some(Hit::StepMinus);
    }
    if hit_in(x, y, plus) {
        return Some(Hit::StepPlus);
    }
    if hit_in(x, y, track) {
        return Some(Hit::SliderTrack);
    }
    let (reset, done) = footer_rects(rtl);
    if hit_in(x, y, reset) {
        return Some(Hit::ResetOpacity);
    }
    if hit_in(x, y, done) {
        return Some(Hit::DoneBtn);
    }
    None
}

struct DialogPainter {
    _factory: ID2D1Factory1,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    card_fmt: IDWriteTextFormat,
    section_fmt: IDWriteTextFormat,
    value_fmt: IDWriteTextFormat,
    hint_fmt: IDWriteTextFormat,
    btn_fmt: IDWriteTextFormat,
    step_fmt: IDWriteTextFormat,
    dib: DibBuffer,
}

impl DialogPainter {
    fn new() -> Result<Self> {
        let rtl = i18n::is_rtl();
        let locale_w = i18n::bcp47_wide();
        let make_fmt = |dwrite: &IDWriteFactory,
                        size: f32,
                        weight: DWRITE_FONT_WEIGHT,
                        align: DWRITE_TEXT_ALIGNMENT,
                        wrap: bool|
         -> Result<IDWriteTextFormat> {
            // SAFETY: Creates read-only DirectWrite text format objects for this UI thread.
            unsafe {
                let fmt = dwrite.CreateTextFormat(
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
                fmt.SetWordWrapping(if wrap {
                    DWRITE_WORD_WRAPPING_WRAP
                } else {
                    DWRITE_WORD_WRAPPING_NO_WRAP
                })?;
                fmt.SetReadingDirection(if rtl {
                    DWRITE_READING_DIRECTION_RIGHT_TO_LEFT
                } else {
                    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
                })?;
                let trimming = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                if let Ok(ellipsis) = dwrite.CreateEllipsisTrimmingSign(&fmt) {
                    let _ = fmt.SetTrimming(&trimming, Some(&ellipsis));
                }
                Ok(fmt)
            }
        };
        // SAFETY: Initializes single-threaded Direct2D/DirectWrite factories for this UI thread.
        unsafe {
            let factory: ID2D1Factory1 =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let card_fmt = make_fmt(
                &dwrite,
                11.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            let section_fmt = make_fmt(
                &dwrite,
                13.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let value_fmt = make_fmt(
                &dwrite,
                12.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_TRAILING,
                false,
            )?;
            let hint_fmt = make_fmt(
                &dwrite,
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let btn_fmt = make_fmt(
                &dwrite,
                13.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let step_fmt = make_fmt(
                &dwrite,
                15.0,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            Ok(Self {
                _factory: factory,
                target,
                brush,
                card_fmt,
                section_fmt,
                value_fmt,
                hint_fmt,
                btn_fmt,
                step_fmt,
                dib: DibBuffer::new()?,
            })
        }
    }

    fn paint(&mut self, hwnd: HWND, state: &State) -> bool {
        // SAFETY: Paints strictly into our owned dialog HWND client rect via DIB + Direct2D.
        unsafe {
            let mut client = RECT::default();
            if GetClientRect(hwnd, &mut client).is_err() {
                return false;
            }
            let width = (client.right - client.left).max(1);
            let height = (client.bottom - client.top).max(1);
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if hdc.is_invalid() {
                return false;
            }
            if !self.dib.ensure_exact(width, height) {
                let _ = EndPaint(hwnd, &ps);
                return false;
            }
            let mem_dc = self.dib.dc();
            let bind_rc = RECT {
                left: 0,
                top: 0,
                right: width,
                bottom: height,
            };
            if self.target.BindDC(mem_dc, &bind_rc).is_err() {
                let _ = EndPaint(hwnd, &ps);
                return false;
            }
            let scale = state.scale.max(0.5);
            let rtl = i18n::is_rtl();
            let pal = DialogPalette::current(high_contrast_enabled());
            self.target.BeginDraw();
            self.target.SetTransform(&Matrix3x2 {
                M11: scale,
                M22: scale,
                ..Default::default()
            });
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.Clear(Some(&pal.bg));
            self.draw_cards(&self.brush, state, &pal, rtl);
            self.draw_opacity_card(&self.brush, state, &pal, rtl);
            self.draw_footer(&self.brush, state, &pal, rtl);
            let hr = self.target.EndDraw(None, None);
            let recreate = hr
                .as_ref()
                .err()
                .is_some_and(|e| e.code() == D2DERR_RECREATE_TARGET);
            if hr.is_ok() {
                blit_dialog_buffer(hdc, width, height, mem_dc);
            }
            let _ = EndPaint(hwnd, &ps);
            recreate
        }
    }

    unsafe fn draw_cards(
        &self,
        brush: &ID2D1SolidColorBrush,
        state: &State,
        pal: &DialogPalette,
        rtl: bool,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw on a live target.
        unsafe {
            for (idx, preset) in ALL_THEMES.into_iter().enumerate() {
                let r = card_rect(idx, rtl);
                let selected = preset == state.preset;
                let hovered = state.hover == Some(Hit::Card(idx));
                let pressed = state.pressed == Some(Hit::Card(idx));
                let focused = state.focus == Some(FocusTarget::Card(idx));

                let (br, bg, bb) = preset.base_tint_rgb();
                let is_light = preset.is_light();
                let is_glass = preset.default_opacity_pct() < OPACITY_MAX;
                let card_fill = if pal.hc {
                    if selected { pal.accent } else { pal.card_bg }
                } else {
                    rgba(br, bg, bb, 1.0)
                };
                let card_rr = rrect(r.left, r.top, r.right, r.bottom, 10.0);
                brush.SetColor(&card_fill);
                self.target.FillRoundedRectangle(&card_rr, brush);

                // Subtle glass sheen across the top half of glass swatches so glass vs solid is unmistakable.
                if !pal.hc && is_glass {
                    let sheen_top = if is_light {
                        rgba(255, 255, 255, 0.42)
                    } else {
                        rgba(255, 255, 255, 0.14)
                    };
                    let stops = [
                        D2D1_GRADIENT_STOP {
                            position: 0.0,
                            color: sheen_top,
                        },
                        D2D1_GRADIENT_STOP {
                            position: 1.0,
                            color: rgba(255, 255, 255, 0.0),
                        },
                    ];
                    if let Ok(col) = self.target.CreateGradientStopCollection(
                        &stops,
                        D2D1_GAMMA_2_2,
                        D2D1_EXTEND_MODE_CLAMP,
                    ) && let Ok(grad) = self.target.CreateLinearGradientBrush(
                        &D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                            startPoint: Vector2 {
                                X: r.left,
                                Y: r.top,
                            },
                            endPoint: Vector2 {
                                X: r.left,
                                Y: r.top + CARD_H * 0.56,
                            },
                        },
                        None,
                        &col,
                    ) {
                        self.target.FillRoundedRectangle(&card_rr, &grad);
                    }
                }

                // Mini preview pill bar + accent dot inside card (mirrored cleanly in RTL).
                let text_col = if pal.hc {
                    if selected { pal.accent_text } else { pal.text }
                } else if is_light {
                    rgba(28, 28, 30, 1.0)
                } else {
                    rgba(248, 250, 252, 1.0)
                };
                let pill_col = if pal.hc {
                    text_col
                } else if is_light {
                    rgba(28, 28, 30, 0.78)
                } else {
                    rgba(255, 255, 255, 0.84)
                };
                let accent_rgb = preset.swatch_accent_rgb();
                let dot_col = if pal.hc {
                    text_col
                } else {
                    rgba(accent_rgb.0, accent_rgb.1, accent_rgb.2, 1.0)
                };

                let pill_rect = if rtl {
                    rrect(
                        r.right - 52.0,
                        r.top + 14.0,
                        r.right - 12.0,
                        r.top + 22.0,
                        4.0,
                    )
                } else {
                    rrect(
                        r.left + 12.0,
                        r.top + 14.0,
                        r.left + 52.0,
                        r.top + 22.0,
                        4.0,
                    )
                };
                brush.SetColor(&pill_col);
                self.target.FillRoundedRectangle(&pill_rect, brush);

                let dot_cx = if rtl { r.left + 18.0 } else { r.right - 18.0 };
                let dot = D2D1_ELLIPSE {
                    point: Vector2 {
                        X: dot_cx,
                        Y: r.top + 18.0,
                    },
                    radiusX: 5.0,
                    radiusY: 5.0,
                };
                brush.SetColor(&dot_col);
                self.target.FillEllipse(&dot, brush);

                // Theme name label (allows 2-line wrap so localized names fit across 73 languages).
                let label_rc = rect(r.left + 9.0, r.top + 28.0, r.right - 9.0, r.bottom - 5.0);
                brush.SetColor(&text_col);
                let label = menu::wide(&i18n::t(preset.label_key()));
                self.target.DrawText(
                    &label[..label.len().saturating_sub(1)],
                    &self.card_fmt,
                    &label_rc,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );

                // Subtle press darken.
                if pressed && !pal.hc {
                    brush.SetColor(&rgba(0, 0, 0, 0.22));
                    self.target.FillRoundedRectangle(&card_rr, brush);
                }

                // Card border + outer selection/focus ring.
                let inner_border = if pal.hc {
                    pal.border
                } else if is_light {
                    rgba(15, 23, 42, 0.22)
                } else {
                    rgba(255, 255, 255, 0.16)
                };
                brush.SetColor(&inner_border);
                self.target.DrawRoundedRectangle(&card_rr, brush, 1.0, None);

                if selected || focused || hovered {
                    let ring_col = if selected {
                        pal.accent
                    } else if focused {
                        pal.text
                    } else if pal.hc {
                        pal.accent
                    } else {
                        rgba(255, 255, 255, 0.42)
                    };
                    let ring_w = if selected || focused { 2.0 } else { 1.4 };
                    let outer = rrect(
                        r.left - 2.5,
                        r.top - 2.5,
                        r.right + 2.5,
                        r.bottom + 2.5,
                        12.0,
                    );
                    brush.SetColor(&ring_col);
                    self.target
                        .DrawRoundedRectangle(&outer, brush, ring_w, None);
                    if selected && focused {
                        let inner_ring = rrect(
                            r.left + 2.0,
                            r.top + 2.0,
                            r.right - 2.0,
                            r.bottom - 2.0,
                            8.0,
                        );
                        brush.SetColor(&if pal.hc { pal.accent_text } else { pal.text });
                        self.target
                            .DrawRoundedRectangle(&inner_ring, brush, 1.5, None);
                    }
                }
            }
        }
    }

    unsafe fn draw_opacity_card(
        &self,
        brush: &ID2D1SolidColorBrush,
        state: &State,
        pal: &DialogPalette,
        rtl: bool,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw on a live target.
        unsafe {
            let card = opacity_card_rect();
            let card_rr = rrect(card.left, card.top, card.right, card.bottom, 10.0);
            brush.SetColor(&pal.card_bg);
            self.target.FillRoundedRectangle(&card_rr, brush);
            brush.SetColor(&pal.card_border);
            self.target.DrawRoundedRectangle(&card_rr, brush, 1.0, None);

            // Header row: Opacity label + live value readout.
            let hdr = rect(
                card.left + 14.0,
                card.top + 8.0,
                card.right - 14.0,
                card.top + 30.0,
            );
            brush.SetColor(&pal.text);
            let title = menu::wide(&i18n::t("theme-picker-opacity"));
            self.target.DrawText(
                &title[..title.len().saturating_sub(1)],
                &self.section_fmt,
                &hdr,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            let eff = menu::effective_opacity_pct(state.preset, state.custom_opacity);
            let live_glass_ok = !pal.hc
                && crate::toolbar::glass::host_backdrop_supported()
                && crate::toolbar::glass::transparency_enabled();
            let readout = if !live_glass_ok || eff >= OPACITY_MAX {
                format!("{eff}% · {}", i18n::t("theme-picker-solid-tag"))
            } else if state.custom_opacity.is_none() {
                format!("{eff}% · {}", i18n::t("theme-picker-default-tag"))
            } else {
                format!("{eff}%")
            };
            brush.SetColor(&if live_glass_ok || pal.hc {
                pal.accent
            } else {
                pal.muted
            });
            let readout_w = menu::wide(&readout);
            self.target.DrawText(
                &readout_w[..readout_w.len().saturating_sub(1)],
                &self.value_fmt,
                &hdr,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            // Stepper buttons & interactive slider track.
            let (minus_r, track_r, plus_r) = slider_row_rects(rtl);
            for (hit, focus_t, btn_r, glyph, enabled) in [
                (
                    Hit::StepMinus,
                    FocusTarget::StepMinus,
                    minus_r,
                    "\u{2212}",
                    eff > OPACITY_MIN,
                ),
                (
                    Hit::StepPlus,
                    FocusTarget::StepPlus,
                    plus_r,
                    "+",
                    eff < OPACITY_MAX,
                ),
            ] {
                let hovered = enabled && state.hover == Some(hit);
                let pressed = enabled && state.pressed == Some(hit);
                let focused = state.focus == Some(focus_t);
                let fill = if !enabled {
                    pal.ctrl_disabled
                } else if pressed {
                    pal.ctrl_pressed
                } else if hovered {
                    pal.ctrl_hover
                } else {
                    pal.ctrl_bg
                };
                let hc_inverted = pal.hc && enabled && (hovered || pressed);
                let rr = rrect(btn_r.left, btn_r.top, btn_r.right, btn_r.bottom, 7.0);
                brush.SetColor(&fill);
                self.target.FillRoundedRectangle(&rr, brush);
                brush.SetColor(&if focused {
                    if hc_inverted {
                        pal.accent_text
                    } else {
                        pal.accent
                    }
                } else if enabled {
                    pal.border
                } else {
                    pal.border_muted
                });
                self.target
                    .DrawRoundedRectangle(&rr, brush, if focused { 1.8 } else { 1.0 }, None);
                brush.SetColor(&if !enabled {
                    if pal.hc { pal.disabled } else { pal.muted }
                } else if hc_inverted {
                    pal.accent_text
                } else {
                    pal.btn_text
                });
                let gw = menu::wide(glyph);
                self.target.DrawText(
                    &gw[..gw.len().saturating_sub(1)],
                    &self.step_fmt,
                    &btn_r,
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_CLIP,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }

            // Track bar + active fill + circular thumb.
            let track_mid_y = (track_r.top + track_r.bottom) * 0.5;
            let bar_l = track_r.left + 8.0;
            let bar_r = (track_r.right - 8.0).max(bar_l + 1.0);
            let bar_rr = rrect(bar_l, track_mid_y - 3.5, bar_r, track_mid_y + 3.5, 3.5);
            brush.SetColor(&if pal.hc {
                pal.ctrl_bg
            } else {
                rgba(42, 44, 54, 1.0)
            });
            self.target.FillRoundedRectangle(&bar_rr, brush);
            if pal.hc {
                brush.SetColor(&pal.border);
                self.target.DrawRoundedRectangle(&bar_rr, brush, 1.0, None);
            }

            let frac = (f32::from(eff - OPACITY_MIN) / f32::from(OPACITY_MAX - OPACITY_MIN))
                .clamp(0.0, 1.0);
            let thumb_x = if rtl {
                bar_r - frac * (bar_r - bar_l)
            } else {
                bar_l + frac * (bar_r - bar_l)
            };
            let active_rr = if rtl {
                rrect(thumb_x, track_mid_y - 3.5, bar_r, track_mid_y + 3.5, 3.5)
            } else {
                rrect(bar_l, track_mid_y - 3.5, thumb_x, track_mid_y + 3.5, 3.5)
            };
            brush.SetColor(&if live_glass_ok || pal.hc {
                pal.accent
            } else {
                pal.muted
            });
            self.target.FillRoundedRectangle(&active_rr, brush);

            let thumb_hot = state.dragging_slider
                || state.hover == Some(Hit::SliderTrack)
                || state.focus == Some(FocusTarget::SliderTrack);
            let thumb_r = if thumb_hot { 8.5 } else { 7.0 };
            let thumb = D2D1_ELLIPSE {
                point: Vector2 {
                    X: thumb_x,
                    Y: track_mid_y,
                },
                radiusX: thumb_r,
                radiusY: thumb_r,
            };
            brush.SetColor(&if pal.hc {
                pal.accent_text
            } else {
                rgba(255, 255, 255, 1.0)
            });
            self.target.FillEllipse(&thumb, brush);
            brush.SetColor(&pal.accent);
            self.target.DrawEllipse(&thumb, brush, 2.0, None);

            if state.focus == Some(FocusTarget::SliderTrack) {
                let focus_rr = rrect(
                    track_r.left + 1.0,
                    track_r.top + 1.0,
                    track_r.right - 1.0,
                    track_r.bottom - 1.0,
                    6.0,
                );
                brush.SetColor(&pal.accent);
                self.target
                    .DrawRoundedRectangle(&focus_rr, brush, 1.5, None);
            }

            // Hint caption.
            let hint_key = if state.preset == ThemePreset::Wallpaper {
                "theme-picker-wallpaper-hint"
            } else {
                "theme-picker-opacity-hint"
            };
            let hint_rc = rect(
                card.left + 14.0,
                card.bottom - 28.0,
                card.right - 14.0,
                card.bottom - 8.0,
            );
            brush.SetColor(&pal.muted);
            let hw = menu::wide(&i18n::t(hint_key));
            self.target.DrawText(
                &hw[..hw.len().saturating_sub(1)],
                &self.hint_fmt,
                &hint_rc,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    unsafe fn draw_footer(
        &self,
        brush: &ID2D1SolidColorBrush,
        state: &State,
        pal: &DialogPalette,
        rtl: bool,
    ) {
        // SAFETY: Called only inside BeginDraw..EndDraw on a live target.
        unsafe {
            let (reset_r, done_r) = footer_rects(rtl);

            // Reset opacity to theme default button.
            let can_reset = state.custom_opacity.is_some();
            let reset_hover = can_reset && state.hover == Some(Hit::ResetOpacity);
            let reset_press = can_reset && state.pressed == Some(Hit::ResetOpacity);
            let reset_focus = state.focus == Some(FocusTarget::ResetOpacity);
            let reset_rr = rrect(
                reset_r.left,
                reset_r.top,
                reset_r.right,
                reset_r.bottom,
                DIALOG_PRIMARY_BTN_RADIUS,
            );
            let reset_hc_inverted = pal.hc && can_reset && (reset_hover || reset_press);
            brush.SetColor(&if !can_reset {
                pal.ctrl_disabled
            } else if reset_press {
                pal.ctrl_pressed
            } else if reset_hover {
                pal.ctrl_hover
            } else {
                pal.ctrl_bg
            });
            self.target.FillRoundedRectangle(&reset_rr, brush);
            brush.SetColor(&if reset_focus {
                if reset_hc_inverted {
                    pal.accent_text
                } else {
                    pal.accent
                }
            } else if can_reset {
                pal.border
            } else {
                pal.border_muted
            });
            self.target.DrawRoundedRectangle(
                &reset_rr,
                brush,
                if reset_focus { 1.8 } else { 1.0 },
                None,
            );
            brush.SetColor(&if !can_reset {
                if pal.hc { pal.disabled } else { pal.muted }
            } else if reset_hc_inverted {
                pal.accent_text
            } else {
                pal.btn_text
            });
            let reset_text_rc = rect(
                reset_r.left + 10.0,
                reset_r.top,
                reset_r.right - 10.0,
                reset_r.bottom,
            );
            let rw = menu::wide(&i18n::t("theme-picker-reset-opacity"));
            self.target.DrawText(
                &rw[..rw.len().saturating_sub(1)],
                &self.btn_fmt,
                &reset_text_rc,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );

            // Primary Done button.
            let done_hover = state.hover == Some(Hit::DoneBtn);
            let done_press = state.pressed == Some(Hit::DoneBtn);
            let done_focus = state.focus == Some(FocusTarget::DoneBtn);
            let done_rr = rrect(
                done_r.left,
                done_r.top,
                done_r.right,
                done_r.bottom,
                DIALOG_PRIMARY_BTN_RADIUS,
            );
            let done_fill = if done_press {
                D2D1_COLOR_F {
                    r: (pal.accent.r * 0.82).clamp(0.0, 1.0),
                    g: (pal.accent.g * 0.82).clamp(0.0, 1.0),
                    b: (pal.accent.b * 0.82).clamp(0.0, 1.0),
                    a: 1.0,
                }
            } else if done_hover {
                D2D1_COLOR_F {
                    r: (pal.accent.r * 1.08).min(1.0),
                    g: (pal.accent.g * 1.08).min(1.0),
                    b: (pal.accent.b * 1.08).min(1.0),
                    a: 1.0,
                }
            } else {
                pal.accent
            };
            brush.SetColor(&done_fill);
            self.target.FillRoundedRectangle(&done_rr, brush);
            if done_focus {
                brush.SetColor(&pal.text);
                self.target.DrawRoundedRectangle(&done_rr, brush, 1.8, None);
            }
            brush.SetColor(&pal.accent_text);
            let done_text_rc = rect(
                done_r.left + 10.0,
                done_r.top,
                done_r.right - 10.0,
                done_r.bottom,
            );
            let dw = menu::wide(&i18n::t("picker-done"));
            self.target.DrawText(
                &dw[..dw.len().saturating_sub(1)],
                &self.btn_fmt,
                &done_text_rc,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

fn sync_live(state: &mut State, persist: bool) {
    let choice = (state.preset, state.custom_opacity);
    if persist {
        if menu::save_theme_and_opacity(state.preset, state.custom_opacity) {
            state.dirty_registry = false;
        } else {
            menu::notify_save_failed(state.owner);
        }
    } else {
        menu::preview_theme_and_opacity(state.preset, state.custom_opacity);
        state.dirty_registry = true;
    }
    if state.last_notified != Some(choice) {
        state.last_notified = Some(choice);
        if !state.owner.is_invalid() && state.on_change_msg != 0 {
            // SAFETY: Posts private UI notification to our own Settings owner HWND.
            unsafe {
                let _ = PostMessageW(Some(state.owner), state.on_change_msg, WPARAM(0), LPARAM(0));
            }
        }
    }
}

fn flush_pending_save(state: &mut State) {
    if state.dirty_registry {
        if menu::save_theme_and_opacity(state.preset, state.custom_opacity) {
            state.dirty_registry = false;
        } else {
            menu::notify_save_failed(state.owner);
        }
    }
}

fn step_opacity_target(preset: ThemePreset, custom_opacity: Option<u8>, delta: i16) -> Option<u8> {
    let cur = menu::effective_opacity_pct(preset, custom_opacity);
    let next = snap_opacity_pct(
        (i16::from(cur) + delta).clamp(i16::from(OPACITY_MIN), i16::from(OPACITY_MAX)) as u8,
    );
    (next != cur).then_some(next)
}

fn step_opacity(state: &mut State, delta: i16) {
    let Some(next) = step_opacity_target(state.preset, state.custom_opacity, delta) else {
        return;
    };
    state.custom_opacity = Some(next);
    if (next == OPACITY_MIN && state.focus == Some(FocusTarget::StepMinus))
        || (next == OPACITY_MAX && state.focus == Some(FocusTarget::StepPlus))
    {
        state.focus = Some(FocusTarget::SliderTrack);
    }
    sync_live(state, true);
}

fn select_preset(state: &mut State, preset: ThemePreset) {
    let prev = state.preset;
    state.preset = preset;
    // Switching to another theme adopts its own designed glass/solid opacity unless already on it.
    if prev != preset {
        state.custom_opacity = None;
    }
    if preset == ThemePreset::Wallpaper {
        super::wallpaper::refresh_async(state.owner, state.on_change_msg, 0);
    }
    sync_live(state, true);
}

fn repaint(hwnd: HWND) {
    // SAFETY: Invalidates only our own dialog HWND.
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

fn dialog_size(hwnd: HWND, style: WINDOW_STYLE, ex_style: WINDOW_EX_STYLE) -> (i32, i32, f32) {
    // SAFETY: Queries monitor work area and DPI for safe dialog clamping.
    unsafe {
        let dpi = GetDpiForWindow(hwnd).max(96);
        let mut chrome = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, ex_style, dpi);
        let chrome_w = chrome.right - chrome.left;
        let chrome_h = chrome.bottom - chrome.top;
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let (work_w, work_h) = if GetMonitorInfoW(monitor, &mut info).as_bool() {
            (
                info.rcWork.right - info.rcWork.left,
                info.rcWork.bottom - info.rcWork.top,
            )
        } else {
            (1280, 800)
        };
        let scale = compute_clamped_dialog_scale(
            (work_w, work_h),
            (chrome_w, chrome_h),
            (LOGICAL_W as f32, LOGICAL_H as f32),
            320,
            dpi,
        );
        let cw = (LOGICAL_W as f32 * scale).round() as i32;
        let ch = (LOGICAL_H as f32 * scale).round() as i32;
        (cw + chrome_w, ch + chrome_h, scale)
    }
}

pub(super) fn open(owner: HWND, on_change_msg: u32) -> Result<()> {
    // SAFETY: Creates and focuses our owned single-instance AMOLED dialog on the UI thread.
    unsafe {
        let existing = DIALOG.with(Cell::get);
        if !existing.is_invalid() && IsWindow(Some(existing)).as_bool() {
            let _ = ShowWindow(existing, SW_RESTORE);
            let _ = SetForegroundWindow(existing);
            return Ok(());
        }
        let module = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = w!("VelliumTextActionsThemePicker");
        let small_icon = menu::titlebar_icon().unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: module,
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: menu::app_icon_large().unwrap_or_default(),
            hIconSm: small_icon,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let ex_style = dialog_ex_style();
        let (w, h, scale) = dialog_size(owner, style, ex_style);

        let mut owner_rc = RECT::default();
        let (x, y) = if GetWindowRect(owner, &mut owner_rc).is_ok() {
            let monitor = MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let cx = owner_rc.left + ((owner_rc.right - owner_rc.left) - w) / 2;
            let cy = owner_rc.top + ((owner_rc.bottom - owner_rc.top) - h) / 2;
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                (
                    cx.clamp(
                        info.rcWork.left,
                        (info.rcWork.right - w).max(info.rcWork.left),
                    ),
                    cy.clamp(
                        info.rcWork.top,
                        (info.rcWork.bottom - h).max(info.rcWork.top),
                    ),
                )
            } else {
                (cx, cy)
            }
        } else {
            (CW_USEDEFAULT, CW_USEDEFAULT)
        };

        let preset = menu::active_theme();
        let custom_opacity = menu::custom_glass_opacity();
        STATE.with(|slot| {
            *slot.borrow_mut() = State {
                owner,
                scale,
                on_change_msg,
                preset,
                custom_opacity,
                hover: None,
                pressed: None,
                focus: None,
                dragging_slider: false,
                tracking_mouse: false,
                dirty_registry: false,
                recreate_streak: 0,
                last_notified: Some((preset, custom_opacity)),
            };
        });
        super::wallpaper::refresh_async(owner, on_change_msg, 0);

        let title = menu::wide(&format_dialog_title(&i18n::t("theme-picker-title")));
        let hwnd = CreateWindowExW(
            ex_style,
            class,
            PCWSTR(title.as_ptr()),
            style,
            x,
            y,
            w,
            h,
            Some(owner),
            None,
            Some(module),
            None,
        )?;
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_SMALL as usize)),
            Some(LPARAM(small_icon.0 as isize)),
        );
        let _ = apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
        DIALOG.with(|slot| slot.set(hwnd));
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        Ok(())
    }
}

pub(super) fn close() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Closes only our owned dialog HWND.
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

/// Discards any pending live-preview drag without flushing to Registry and closes the dialog.
/// Called before restoring Settings defaults so closing cannot overwrite restored preferences.
pub(super) fn discard_and_close() {
    STATE.with(|slot| {
        let mut st = slot.borrow_mut();
        st.dirty_registry = false;
        st.dragging_slider = false;
        st.pressed = None;
    });
    close();
}

pub(super) fn invalidate() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Invalidates our owned dialog HWND when wallpaper or accent updates asynchronously.
        unsafe {
            if IsWindow(Some(hwnd)).as_bool() {
                let _ = InvalidateRect(Some(hwnd), None, false);
            }
        }
    }
}

fn next_focus(
    cur: Option<FocusTarget>,
    reverse: bool,
    can_minus: bool,
    can_plus: bool,
    can_reset: bool,
) -> FocusTarget {
    let mut order = Vec::with_capacity(ALL_THEMES.len() + 5);
    for idx in 0..ALL_THEMES.len() {
        order.push(FocusTarget::Card(idx));
    }
    if can_minus {
        order.push(FocusTarget::StepMinus);
    }
    order.push(FocusTarget::SliderTrack);
    if can_plus {
        order.push(FocusTarget::StepPlus);
    }
    if can_reset {
        order.push(FocusTarget::ResetOpacity);
    }
    order.push(FocusTarget::DoneBtn);
    let pos = cur.and_then(|c| order.iter().position(|&item| item == c));
    match (pos, reverse) {
        (None, false) => order[0],
        (None, true) => *order.last().unwrap_or(&FocusTarget::DoneBtn),
        (Some(i), false) => order[(i + 1) % order.len()],
        (Some(i), true) => order[(i + order.len() - 1) % order.len()],
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Standard Win32 window procedure for our owned dialog HWND.
    unsafe {
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            WM_SETCURSOR => {
                if (lp.0 & 0xFFFF) as u32 == HTCLIENT {
                    let interactive = STATE.with(|slot| slot.borrow().hover.is_some());
                    let cursor_id = if interactive { IDC_HAND } else { IDC_ARROW };
                    if let Ok(cursor) = LoadCursorW(None, cursor_id) {
                        SetCursor(Some(cursor));
                    }
                    return LRESULT(1);
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_PAINT => {
                let mut should_repaint = false;
                PAINTER.with(|slot| {
                    let mut guard = slot.borrow_mut();
                    if guard.is_none() {
                        *guard = DialogPainter::new().ok();
                    }
                    if let Some(painter) = guard.as_mut() {
                        let recreate = STATE.with(|st| painter.paint(hwnd, &st.borrow()));
                        if recreate {
                            *guard = None;
                            should_repaint = STATE.with(|st| {
                                let mut s = st.borrow_mut();
                                if s.recreate_streak < 2 {
                                    s.recreate_streak += 1;
                                    true
                                } else {
                                    false
                                }
                            });
                        } else {
                            STATE.with(|st| st.borrow_mut().recreate_streak = 0);
                        }
                    } else {
                        let mut ps = PAINTSTRUCT::default();
                        let _ = BeginPaint(hwnd, &mut ps);
                        let _ = EndPaint(hwnd, &ps);
                    }
                });
                if should_repaint {
                    repaint(hwnd);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let rtl = i18n::is_rtl();
                let changed = STATE.with(|slot| {
                    let mut st = slot.borrow_mut();
                    if !st.tracking_mouse {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        if TrackMouseEvent(&mut tme).is_ok() {
                            st.tracking_mouse = true;
                        }
                    }
                    let (px, py) = client_mouse_xy(hwnd, lp);
                    let scale = st.scale.max(0.5);
                    let (mx, my) = (px / scale, py / scale);
                    if st.dragging_slider {
                        let (_, track, _) = slider_row_rects(rtl);
                        let pct = opacity_from_track_x(mx, track, rtl);
                        if st.custom_opacity != Some(pct) {
                            st.custom_opacity = Some(pct);
                            sync_live(&mut st, false);
                            return true;
                        }
                        return false;
                    }
                    let next = hit_test(mx, my, rtl).filter(|&h| hit_is_enabled(h, &st));
                    if st.hover != next {
                        st.hover = next;
                        return true;
                    }
                    false
                });
                if changed {
                    repaint(hwnd);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                STATE.with(|slot| {
                    let mut st = slot.borrow_mut();
                    st.tracking_mouse = false;
                    st.hover = None;
                });
                repaint(hwnd);
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let rtl = i18n::is_rtl();
                let hit = STATE.with(|slot| {
                    let mut st = slot.borrow_mut();
                    let (px, py) = client_mouse_xy(hwnd, lp);
                    let scale = st.scale.max(0.5);
                    let (mx, my) = (px / scale, py / scale);
                    let h = hit_test(mx, my, rtl).filter(|&h| hit_is_enabled(h, &st));
                    st.pressed = h;
                    if let Some(h) = h {
                        st.focus = Some(match h {
                            Hit::Card(i) => FocusTarget::Card(i),
                            Hit::StepMinus => FocusTarget::StepMinus,
                            Hit::SliderTrack => FocusTarget::SliderTrack,
                            Hit::StepPlus => FocusTarget::StepPlus,
                            Hit::ResetOpacity => FocusTarget::ResetOpacity,
                            Hit::DoneBtn => FocusTarget::DoneBtn,
                        });
                        if h == Hit::SliderTrack {
                            st.dragging_slider = true;
                            let (_, track, _) = slider_row_rects(rtl);
                            let pct = opacity_from_track_x(mx, track, rtl);
                            st.custom_opacity = Some(pct);
                            sync_live(&mut st, false);
                        }
                    }
                    h
                });
                if hit.is_some() {
                    let _ = SetCapture(hwnd);
                }
                repaint(hwnd);
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let rtl = i18n::is_rtl();
                let (px, py) = client_mouse_xy(hwnd, lp);
                // Extract `dragging_slider` and `pressed` strictly BEFORE releasing Win32 capture,
                // because `ReleaseCapture()` synchronously fires `WM_CAPTURECHANGED` which clears them.
                let (was_dragging, activated) = finish_pointer_capture(hwnd, || {
                    STATE.with(|slot| {
                        let mut st = slot.borrow_mut();
                        let scale = st.scale.max(0.5);
                        complete_mouse_up(&mut st, px / scale, py / scale, rtl)
                    })
                });
                let mut should_close = false;
                STATE.with(|slot| {
                    let mut st = slot.borrow_mut();
                    if was_dragging {
                        flush_pending_save(&mut st);
                        return;
                    }
                    if let Some(hit) = activated {
                        match hit {
                            Hit::Card(i) => {
                                if let Some(&preset) = ALL_THEMES.get(i) {
                                    select_preset(&mut st, preset);
                                }
                            }
                            Hit::StepMinus => step_opacity(&mut st, -i16::from(OPACITY_STEP)),
                            Hit::StepPlus => step_opacity(&mut st, i16::from(OPACITY_STEP)),
                            Hit::ResetOpacity => {
                                if st.custom_opacity.is_some() {
                                    st.custom_opacity = None;
                                    if st.focus == Some(FocusTarget::ResetOpacity) {
                                        st.focus = Some(FocusTarget::SliderTrack);
                                    }
                                    sync_live(&mut st, true);
                                }
                            }
                            Hit::DoneBtn => {
                                flush_pending_save(&mut st);
                                should_close = true;
                            }
                            Hit::SliderTrack => {}
                        }
                    }
                });
                if should_close {
                    let _ = DestroyWindow(hwnd);
                } else {
                    repaint(hwnd);
                }
                LRESULT(0)
            }
            WM_CANCELMODE | WM_CAPTURECHANGED => {
                STATE.with(|slot| {
                    let mut st = slot.borrow_mut();
                    st.pressed = None;
                    if st.dragging_slider {
                        st.dragging_slider = false;
                        flush_pending_save(&mut st);
                    }
                });
                repaint(hwnd);
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let vk = VIRTUAL_KEY(wp.0 as u16);
                let rtl = i18n::is_rtl();
                let shift = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                match vk {
                    VK_ESCAPE => {
                        STATE.with(|slot| flush_pending_save(&mut slot.borrow_mut()));
                        let _ = DestroyWindow(hwnd);
                        return LRESULT(0);
                    }
                    VK_TAB => {
                        STATE.with(|slot| {
                            let mut st = slot.borrow_mut();
                            let eff = menu::effective_opacity_pct(st.preset, st.custom_opacity);
                            let can_minus = eff > OPACITY_MIN;
                            let can_plus = eff < OPACITY_MAX;
                            let can_reset = st.custom_opacity.is_some();
                            st.focus =
                                Some(next_focus(st.focus, shift, can_minus, can_plus, can_reset));
                        });
                        repaint(hwnd);
                        return LRESULT(0);
                    }
                    VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_HOME | VK_END => {
                        STATE.with(|slot| {
                            let mut st = slot.borrow_mut();
                            match st.focus {
                                Some(FocusTarget::SliderTrack) => {
                                    let inc_right = !rtl;
                                    match vk {
                                        VK_LEFT => step_opacity(
                                            &mut st,
                                            if inc_right {
                                                -i16::from(OPACITY_STEP)
                                            } else {
                                                i16::from(OPACITY_STEP)
                                            },
                                        ),
                                        VK_RIGHT => step_opacity(
                                            &mut st,
                                            if inc_right {
                                                i16::from(OPACITY_STEP)
                                            } else {
                                                -i16::from(OPACITY_STEP)
                                            },
                                        ),
                                        VK_UP => step_opacity(&mut st, i16::from(OPACITY_STEP)),
                                        VK_DOWN => step_opacity(&mut st, -i16::from(OPACITY_STEP)),
                                        VK_HOME
                                            if menu::effective_opacity_pct(
                                                st.preset,
                                                st.custom_opacity,
                                            ) != OPACITY_MIN =>
                                        {
                                            st.custom_opacity = Some(OPACITY_MIN);
                                            sync_live(&mut st, true);
                                        }
                                        VK_END
                                            if menu::effective_opacity_pct(
                                                st.preset,
                                                st.custom_opacity,
                                            ) != OPACITY_MAX =>
                                        {
                                            st.custom_opacity = Some(OPACITY_MAX);
                                            sync_live(&mut st, true);
                                        }
                                        _ => {}
                                    }
                                }
                                Some(FocusTarget::Card(idx)) => {
                                    let row = idx / GRID_COLS;
                                    let col = idx % GRID_COLS;
                                    let next_idx = match vk {
                                        VK_LEFT => {
                                            if rtl {
                                                row * GRID_COLS + (col + 1) % GRID_COLS
                                            } else {
                                                row * GRID_COLS + (col + GRID_COLS - 1) % GRID_COLS
                                            }
                                        }
                                        VK_RIGHT => {
                                            if rtl {
                                                row * GRID_COLS + (col + GRID_COLS - 1) % GRID_COLS
                                            } else {
                                                row * GRID_COLS + (col + 1) % GRID_COLS
                                            }
                                        }
                                        VK_UP => {
                                            ((row + GRID_ROWS - 1) % GRID_ROWS) * GRID_COLS + col
                                        }
                                        VK_DOWN => ((row + 1) % GRID_ROWS) * GRID_COLS + col,
                                        VK_HOME => 0,
                                        VK_END => ALL_THEMES.len() - 1,
                                        _ => idx,
                                    };
                                    st.focus = Some(FocusTarget::Card(next_idx));
                                    if let Some(&preset) = ALL_THEMES.get(next_idx) {
                                        select_preset(&mut st, preset);
                                    }
                                }
                                _ => {
                                    let active_idx = ALL_THEMES
                                        .iter()
                                        .position(|&p| p == st.preset)
                                        .unwrap_or(0);
                                    st.focus = Some(FocusTarget::Card(active_idx));
                                }
                            }
                        });
                        repaint(hwnd);
                        return LRESULT(0);
                    }
                    VK_RETURN | VK_SPACE => {
                        let mut should_close = false;
                        STATE.with(|slot| {
                            let mut st = slot.borrow_mut();
                            match st.focus {
                                Some(FocusTarget::Card(i)) => {
                                    if let Some(&preset) = ALL_THEMES.get(i) {
                                        select_preset(&mut st, preset);
                                    }
                                }
                                Some(FocusTarget::StepMinus) => {
                                    step_opacity(&mut st, -i16::from(OPACITY_STEP));
                                }
                                Some(FocusTarget::StepPlus) => {
                                    step_opacity(&mut st, i16::from(OPACITY_STEP));
                                }
                                Some(FocusTarget::ResetOpacity) => {
                                    if st.custom_opacity.is_some() {
                                        st.custom_opacity = None;
                                        st.focus = Some(FocusTarget::SliderTrack);
                                        sync_live(&mut st, true);
                                    }
                                }
                                Some(FocusTarget::DoneBtn) | None if vk == VK_RETURN => {
                                    flush_pending_save(&mut st);
                                    should_close = true;
                                }
                                Some(FocusTarget::DoneBtn) => {
                                    flush_pending_save(&mut st);
                                    should_close = true;
                                }
                                _ => {}
                            }
                        });
                        if should_close {
                            let _ = DestroyWindow(hwnd);
                        } else {
                            repaint(hwnd);
                        }
                        return LRESULT(0);
                    }
                    _ => {}
                }
                DefWindowProcW(hwnd, msg, wp, lp)
            }
            WM_DPICHANGED => {
                let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
                let ex_style = dialog_ex_style();
                if let Some((_, scale)) = handle_dialog_dpi_changed(
                    hwnd,
                    wp,
                    lp,
                    (LOGICAL_W as f32, LOGICAL_H as f32),
                    320,
                    style,
                    ex_style,
                ) {
                    STATE.with(|slot| slot.borrow_mut().scale = scale);
                }
                repaint(hwnd);
                LRESULT(0)
            }
            WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_SETTINGCHANGE => {
                let _ = apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                if high_contrast_enabled() {
                    PAINTER.with(|slot| *slot.borrow_mut() = None);
                }
                repaint(hwnd);
                LRESULT(0)
            }
            WM_CLOSE => {
                STATE.with(|slot| flush_pending_save(&mut slot.borrow_mut()));
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_DESTROY => {
                release_capture_if_owned(hwnd);
                STATE.with(|slot| flush_pending_save(&mut slot.borrow_mut()));
                DIALOG.with(|slot| slot.set(HWND(std::ptr::null_mut())));
                PAINTER.with(|slot| *slot.borrow_mut() = None);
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
    fn opacity_snaps_to_5_percent_steps_within_bounds() {
        assert_eq!(snap_opacity_pct(0), OPACITY_MIN);
        assert_eq!(snap_opacity_pct(20), 20);
        assert_eq!(snap_opacity_pct(23), 25);
        assert_eq!(snap_opacity_pct(52), 50);
        assert_eq!(snap_opacity_pct(98), 100);
        assert_eq!(snap_opacity_pct(255), OPACITY_MAX);
    }

    #[test]
    fn track_hit_mapping_mirrors_cleanly_in_rtl() {
        let (_, ltr_track, _) = slider_row_rects(false);
        let (_, rtl_track, _) = slider_row_rects(true);
        assert_eq!(
            opacity_from_track_x(ltr_track.left, ltr_track, false),
            OPACITY_MIN
        );
        assert_eq!(
            opacity_from_track_x(ltr_track.right, ltr_track, false),
            OPACITY_MAX
        );
        assert_eq!(
            opacity_from_track_x(rtl_track.right, rtl_track, true),
            OPACITY_MIN
        );
        assert_eq!(
            opacity_from_track_x(rtl_track.left, rtl_track, true),
            OPACITY_MAX
        );
    }

    #[test]
    fn all_12_theme_cards_are_non_overlapping_and_inside_dialog_bounds() {
        for rtl in [false, true] {
            let rects: Vec<_> = (0..ALL_THEMES.len()).map(|i| card_rect(i, rtl)).collect();
            for (i, a) in rects.iter().enumerate() {
                assert!(a.left >= MARGIN - 0.5 && a.right <= LOGICAL_W as f32 - MARGIN + 0.5);
                assert!(a.top >= GRID_TOP - 0.5 && a.bottom < OPACITY_CARD_TOP);
                for b in &rects[i + 1..] {
                    let disjoint = a.right <= b.left
                        || b.right <= a.left
                        || a.bottom <= b.top
                        || b.bottom <= a.top;
                    assert!(disjoint, "overlapping theme cards in rtl={rtl}");
                }
            }
        }
    }

    #[test]
    fn mouse_up_activates_buttons_even_when_capture_release_fires_capturechanged() {
        let mut st = State {
            preset: ThemePreset::Glass,
            custom_opacity: Some(65),
            ..State::default()
        };
        let (minus_r, _, plus_r) = slider_row_rects(false);
        let (reset_r, done_r) = footer_rects(false);
        let ocean_r = card_rect(4, false);

        let center = |r: D2D_RECT_F| ((r.left + r.right) * 0.5, (r.top + r.bottom) * 0.5);

        for (expected, r) in [
            (Hit::Card(4), ocean_r),
            (Hit::StepMinus, minus_r),
            (Hit::StepPlus, plus_r),
            (Hit::ResetOpacity, reset_r),
            (Hit::DoneBtn, done_r),
        ] {
            let (mx, my) = center(r);
            st.pressed = Some(expected);
            let (was_dragging, activated) = complete_mouse_up(&mut st, mx, my, false);
            // Simulate synchronous WM_CAPTURECHANGED running right after extraction.
            st.pressed = None;
            st.dragging_slider = false;
            assert!(!was_dragging);
            assert_eq!(activated, Some(expected));
        }

        // Disabled Reset button must not activate when opacity is already default.
        st.custom_opacity = None;
        let (rx, ry) = center(reset_r);
        st.pressed = hit_test(rx, ry, false).filter(|&h| hit_is_enabled(h, &st));
        assert_eq!(st.pressed, None);
        let (_, activated) = complete_mouse_up(&mut st, rx, ry, false);
        assert_eq!(activated, None);
    }

    #[test]
    fn keyboard_focus_skips_disabled_steppers_and_boundary_steps_do_not_create_spurious_override() {
        // Solid theme starts at 100% (StepPlus disabled) with no custom override (Reset disabled).
        let after_slider = next_focus(Some(FocusTarget::SliderTrack), false, true, false, false);
        assert_eq!(after_slider, FocusTarget::DoneBtn);
        // At 20% minimum, StepMinus is skipped when tabbing from the last card.
        let after_last_card = next_focus(
            Some(FocusTarget::Card(ALL_THEMES.len() - 1)),
            false,
            false,
            true,
            true,
        );
        assert_eq!(after_last_card, FocusTarget::SliderTrack);
        // Stepping past boundary returns None so default solid 100% does not record custom Some(100).
        assert_eq!(
            step_opacity_target(ThemePreset::Amoled, None, i16::from(OPACITY_STEP)),
            None
        );
        assert_eq!(
            step_opacity_target(
                ThemePreset::Glass,
                Some(OPACITY_MIN),
                -i16::from(OPACITY_STEP)
            ),
            None
        );
        assert_eq!(
            step_opacity_target(ThemePreset::Amoled, None, -i16::from(OPACITY_STEP)),
            Some(95)
        );
    }
}
