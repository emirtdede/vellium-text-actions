//! Shared Win32, DWM, GDI double-buffer, and Direct2D helpers used across native UI surfaces.
use crate::menu;
use std::sync::atomic::{AtomicU8, Ordering};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Dwm::*,
            Dxgi::Common::*,
            Gdi::*,
        },
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            Controls::MARGINS,
            HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow},
            Input::KeyboardAndMouse::{GetCapture, ReleaseCapture},
            WindowsAndMessaging::*,
        },
    },
    core::Result,
};
use windows_numerics::Vector2;

pub(crate) const AMOLED_BORDER_DARK: COLORREF = COLORREF(0x0024_1E1E);

pub(crate) const fn rgba_u8(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

/// Canonical color and translucency tokens shared by the live toolbar, radial wheel,
/// sub-wheel, and Settings preview so every surface stays visually identical and readable.
#[derive(Clone, Copy)]
pub(crate) struct ThemeSurface {
    pub surface: D2D1_COLOR_F,
    pub sheen: D2D1_COLOR_F,
    pub text_shadow: D2D1_COLOR_F,
    pub hover: D2D1_COLOR_F,
    pub confirmed: D2D1_COLOR_F,
    pub empty_wedge: D2D1_COLOR_F,
    pub rim: D2D1_COLOR_F,
    pub rim_hover: D2D1_COLOR_F,
    pub arc_hover: D2D1_COLOR_F,
    pub arc_confirmed: D2D1_COLOR_F,
    pub hub: D2D1_COLOR_F,
    pub hub_hover: D2D1_COLOR_F,
    pub hub_rim: D2D1_COLOR_F,
    pub hub_rim_hover: D2D1_COLOR_F,
    pub ink: D2D1_COLOR_F,
    pub active_ink: D2D1_COLOR_F,
    pub disabled_ink: D2D1_COLOR_F,
    pub confirmed_ink: D2D1_COLOR_F,
    pub info_ink: D2D1_COLOR_F,
    pub emblem_ink: D2D1_COLOR_F,
    pub pager_fill: D2D1_COLOR_F,
    pub pager_border: D2D1_COLOR_F,
    pub pager_disabled_fill: D2D1_COLOR_F,
    pub pager_disabled_border: D2D1_COLOR_F,
    #[cfg(test)]
    pub is_light: bool,
    #[cfg(test)]
    pub glass_active: bool,
}

pub(crate) const LIGHT_INK: D2D1_COLOR_F = rgba_u8(28, 28, 30, 1.0);
pub(crate) const LIGHT_CONFIRMED_INK: D2D1_COLOR_F = rgba_u8(6, 96, 48, 1.0);
pub(crate) const DARK_INK: D2D1_COLOR_F = rgba_u8(255, 255, 255, 1.0);
pub(crate) const DARK_CONFIRMED_INK: D2D1_COLOR_F = rgba_u8(158, 255, 199, 1.0);

pub(crate) fn theme_wants_backdrop(preset: menu::ThemePreset, custom_opacity: Option<u8>) -> bool {
    menu::effective_opacity_pct(preset, custom_opacity) < menu::OPACITY_MAX
}

pub(crate) fn resolve_active_theme_surface(
    backdrop_available: bool,
    transparency_enabled: bool,
) -> ThemeSurface {
    resolve_theme_surface_for_preset(
        menu::active_theme(),
        menu::custom_glass_opacity(),
        backdrop_available,
        transparency_enabled,
        menu::custom_accent_rgb(),
    )
}

fn srgb_f_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn luminance_d2d(c: D2D1_COLOR_F) -> f32 {
    0.2126 * srgb_f_to_linear(c.r) + 0.7152 * srgb_f_to_linear(c.g) + 0.0722 * srgb_f_to_linear(c.b)
}

fn blend_over_d2d(fg: D2D1_COLOR_F, bg: D2D1_COLOR_F) -> D2D1_COLOR_F {
    let a = fg.a.clamp(0.0, 1.0);
    D2D1_COLOR_F {
        r: fg.r * a + bg.r * (1.0 - a),
        g: fg.g * a + bg.g * (1.0 - a),
        b: fg.b * a + bg.b * (1.0 - a),
        a: 1.0,
    }
}

fn contrast_d2d(a: D2D1_COLOR_F, b: D2D1_COLOR_F) -> f32 {
    let la = luminance_d2d(a);
    let lb = luminance_d2d(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn derive_light_accent_arc(rgb: (u8, u8, u8)) -> (u8, u8, u8) {
    let white = (255, 255, 255);
    if menu::contrast_ratio_rgb(rgb, white) >= 4.6 {
        return rgb;
    }
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    let mut best = (30, 36, 48);
    for _ in 0..14 {
        let mid = (lo + hi) * 0.5;
        let cand = (
            (f32::from(rgb.0) * mid).round() as u8,
            (f32::from(rgb.1) * mid).round() as u8,
            (f32::from(rgb.2) * mid).round() as u8,
        );
        if menu::contrast_ratio_rgb(cand, white) >= 4.6 {
            best = cand;
            lo = mid;
        } else {
            hi = mid;
        }
    }
    best
}

fn derive_dark_accent_hover(rgb: (u8, u8, u8), alpha: f32, solid_gray: bool) -> D2D1_COLOR_F {
    let (br, bg, bb, mix) = if solid_gray {
        (28.0_f32, 32.0_f32, 40.0_f32, 0.56_f32)
    } else {
        (14.0_f32, 18.0_f32, 26.0_f32, 0.62_f32)
    };
    let base_r = (br + (f32::from(rgb.0) - br) * mix).clamp(0.0, 255.0);
    let base_g = (bg + (f32::from(rgb.1) - bg) * mix).clamp(0.0, 255.0);
    let base_b = (bb + (f32::from(rgb.2) - bb) * mix).clamp(0.0, 255.0);
    let white = rgba_u8(255, 255, 255, 1.0);
    let initial = D2D1_COLOR_F {
        r: base_r / 255.0,
        g: base_g / 255.0,
        b: base_b / 255.0,
        a: alpha,
    };
    if contrast_d2d(white, blend_over_d2d(initial, white)) >= 5.0 {
        return initial;
    }
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    for _ in 0..14 {
        let mid = (lo + hi) * 0.5;
        let cand = D2D1_COLOR_F {
            r: (base_r * mid) / 255.0,
            g: (base_g * mid) / 255.0,
            b: (base_b * mid) / 255.0,
            a: alpha,
        };
        if contrast_d2d(white, blend_over_d2d(cand, white)) >= 5.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    D2D1_COLOR_F {
        r: (base_r * lo) / 255.0,
        g: (base_g * lo) / 255.0,
        b: (base_b * lo) / 255.0,
        a: alpha,
    }
}

fn derive_light_accent_hover(rgb: (u8, u8, u8), alpha: f32) -> D2D1_COLOR_F {
    let black = rgba_u8(0, 0, 0, 1.0);
    let ink = rgba_u8(12, 16, 24, 1.0);
    let mut mix = 0.26_f32;
    for _ in 0..8 {
        let r = (255.0 + (f32::from(rgb.0) - 255.0) * mix).clamp(0.0, 255.0);
        let g = (255.0 + (f32::from(rgb.1) - 255.0) * mix).clamp(0.0, 255.0);
        let b = (255.0 + (f32::from(rgb.2) - 255.0) * mix).clamp(0.0, 255.0);
        let cand = D2D1_COLOR_F {
            r: r / 255.0,
            g: g / 255.0,
            b: b / 255.0,
            a: alpha,
        };
        if contrast_d2d(ink, blend_over_d2d(cand, black)) >= 5.0 {
            return cand;
        }
        mix *= 0.72;
    }
    rgba_u8(236, 240, 246, alpha)
}

pub(crate) fn resolve_theme_surface_for_preset(
    preset: menu::ThemePreset,
    custom_opacity: Option<u8>,
    backdrop_available: bool,
    transparency_enabled: bool,
    custom_accent: Option<(u8, u8, u8)>,
) -> ThemeSurface {
    let eff_pct = menu::effective_opacity_pct(preset, custom_opacity);
    let wants_glass = eff_pct < menu::OPACITY_MAX;
    let glass_active = wants_glass && backdrop_available && transparency_enabled;
    let light_mode = preset.is_light();
    let (br, bg, bb) = preset.base_tint_rgb();
    let effective_accent = custom_accent.or_else(|| preset.signature_accent_rgb());

    let (surface, hub, empty_wedge, rim, sheen, text_shadow) = if glass_active {
        let alpha = (f32::from(eff_pct) / 100.0).clamp(0.20, 0.98);
        let hub_alpha = (alpha + 0.06).min(0.96);
        let empty_alpha = (alpha * 0.62).max(0.16);
        let is_smoked_glass = preset == menu::ThemePreset::SmokedGlass;
        let rim = if is_smoked_glass {
            // Calm frosted smoked-glass edge (no bright white glass rim).
            rgba_u8(255, 255, 255, 0.08)
        } else if light_mode {
            if alpha <= 0.45 {
                rgba_u8(15, 23, 42, 0.25)
            } else {
                rgba_u8(15, 23, 42, 0.20)
            }
        } else if alpha <= 0.45 {
            rgba_u8(255, 255, 255, 0.30)
        } else {
            rgba_u8(255, 255, 255, 0.24)
        };
        let sheen = if is_smoked_glass {
            rgba_u8(0, 0, 0, 0.0)
        } else if light_mode {
            rgba_u8(255, 255, 255, 0.34)
        } else if alpha <= 0.45 {
            rgba_u8(255, 255, 255, 0.12)
        } else {
            rgba_u8(255, 255, 255, 0.09)
        };
        let text_shadow = if is_smoked_glass {
            rgba_u8(0, 0, 0, 0.48)
        } else if alpha <= 0.45 {
            if light_mode {
                rgba_u8(255, 255, 255, 0.78)
            } else {
                rgba_u8(0, 0, 0, 0.76)
            }
        } else if alpha < 0.65 {
            if light_mode {
                rgba_u8(255, 255, 255, 0.60)
            } else {
                rgba_u8(0, 0, 0, 0.56)
            }
        } else {
            rgba_u8(0, 0, 0, 0.0)
        };
        (
            rgba_u8(br, bg, bb, alpha),
            rgba_u8(br, bg, bb, hub_alpha),
            rgba_u8(br, bg, bb, empty_alpha),
            rim,
            sheen,
            text_shadow,
        )
    } else {
        // Solid surface OR Windows 10 / Transparency-Off fallback preserving each preset's unique tint.
        let hub_rgb = if light_mode {
            (
                br.saturating_sub(8),
                bg.saturating_sub(7),
                bb.saturating_sub(5),
            )
        } else if preset == menu::ThemePreset::Amoled {
            (8, 8, 11)
        } else {
            (
                br.saturating_sub(5),
                bg.saturating_sub(5),
                bb.saturating_sub(5),
            )
        };
        let empty_rgb = if light_mode {
            (
                br.saturating_sub(12),
                bg.saturating_sub(10),
                bb.saturating_sub(7),
            )
        } else if preset == menu::ThemePreset::Amoled {
            (6, 6, 8)
        } else {
            (
                br.saturating_sub(7),
                bg.saturating_sub(7),
                bb.saturating_sub(7),
            )
        };
        let rim = if light_mode {
            rgba_u8(186, 196, 210, 1.0)
        } else if preset == menu::ThemePreset::Amoled {
            rgba_u8(64, 64, 74, 1.0)
        } else {
            rgba_u8(
                br.saturating_add(48),
                bg.saturating_add(48),
                bb.saturating_add(52),
                1.0,
            )
        };
        (
            rgba_u8(br, bg, bb, 1.0),
            rgba_u8(hub_rgb.0, hub_rgb.1, hub_rgb.2, 1.0),
            rgba_u8(empty_rgb.0, empty_rgb.1, empty_rgb.2, 0.86),
            rim,
            rgba_u8(0, 0, 0, 0.0),
            rgba_u8(0, 0, 0, 0.0),
        )
    };

    let (hover, confirmed, hub_hover, rim_hover) = if let Some(accent_rgb) = effective_accent {
        if glass_active {
            if light_mode {
                let arc = derive_light_accent_arc(accent_rgb);
                (
                    derive_light_accent_hover(accent_rgb, 0.88),
                    rgba_u8(214, 245, 228, 0.90),
                    derive_light_accent_hover(accent_rgb, 0.90),
                    rgba_u8(arc.0, arc.1, arc.2, 0.62),
                )
            } else {
                let hover_alpha = ((f32::from(eff_pct) / 100.0) + 0.24).clamp(0.76, 0.90);
                let hub_alpha = (hover_alpha + 0.04).min(0.94);
                let bright = menu::amoled_readable_accent_rgb(accent_rgb);
                (
                    derive_dark_accent_hover(accent_rgb, hover_alpha, false),
                    rgba_u8(10, 74, 46, 0.88),
                    derive_dark_accent_hover(accent_rgb, hub_alpha, false),
                    rgba_u8(bright.0, bright.1, bright.2, 0.78),
                )
            }
        } else if light_mode {
            let arc = derive_light_accent_arc(accent_rgb);
            (
                derive_light_accent_hover(accent_rgb, 1.0),
                rgba_u8(214, 246, 228, 1.0),
                derive_light_accent_hover(accent_rgb, 1.0),
                rgba_u8(arc.0, arc.1, arc.2, 0.60),
            )
        } else {
            let fill = derive_dark_accent_hover(accent_rgb, 1.0, preset == menu::ThemePreset::Gray);
            let bright = menu::amoled_readable_accent_rgb(accent_rgb);
            (
                fill,
                if preset == menu::ThemePreset::Gray {
                    rgba_u8(26, 78, 56, 1.0)
                } else {
                    rgba_u8(16, 68, 46, 1.0)
                },
                fill,
                rgba_u8(bright.0, bright.1, bright.2, 0.78),
            )
        }
    } else if glass_active {
        if light_mode {
            (
                rgba_u8(218, 236, 255, 0.88),
                rgba_u8(214, 245, 228, 0.90),
                rgba_u8(218, 236, 255, 0.90),
                rgba_u8(0, 103, 192, 0.58),
            )
        } else {
            let hover_alpha = ((f32::from(eff_pct) / 100.0) + 0.24).clamp(0.76, 0.90);
            let hub_alpha = (hover_alpha + 0.04).min(0.94);
            (
                rgba_u8(16, 78, 148, hover_alpha),
                rgba_u8(10, 74, 46, 0.88),
                rgba_u8(16, 78, 148, hub_alpha),
                rgba_u8(130, 214, 255, 0.72),
            )
        }
    } else if light_mode {
        (
            rgba_u8(224, 239, 255, 1.0),
            rgba_u8(214, 246, 228, 1.0),
            rgba_u8(224, 239, 255, 1.0),
            rgba_u8(0, 103, 192, 0.56),
        )
    } else if preset == menu::ThemePreset::Gray {
        (
            rgba_u8(44, 72, 108, 1.0),
            rgba_u8(26, 78, 56, 1.0),
            rgba_u8(44, 72, 108, 1.0),
            rgba_u8(92, 206, 255, 0.72),
        )
    } else {
        (
            rgba_u8(20, 51, 87, 1.0),
            rgba_u8(16, 68, 46, 1.0),
            rgba_u8(20, 51, 87, 1.0),
            rgba_u8(92, 206, 255, 0.72),
        )
    };

    let (arc_hover, arc_confirmed, hub_rim_hover) = if let Some(accent_rgb) = effective_accent {
        if light_mode {
            let arc = derive_light_accent_arc(accent_rgb);
            (
                rgba_u8(arc.0, arc.1, arc.2, 0.98),
                rgba_u8(10, 122, 62, 0.98),
                rgba_u8(arc.0, arc.1, arc.2, 0.95),
            )
        } else {
            let bright = menu::amoled_readable_accent_rgb(accent_rgb);
            (
                rgba_u8(bright.0, bright.1, bright.2, 0.98),
                rgba_u8(82, 240, 162, 0.98),
                rgba_u8(bright.0, bright.1, bright.2, 0.95),
            )
        }
    } else if light_mode {
        (
            rgba_u8(0, 103, 192, 0.98),
            rgba_u8(10, 122, 62, 0.98),
            rgba_u8(0, 103, 192, 0.95),
        )
    } else {
        (
            rgba_u8(92, 206, 255, 0.98),
            rgba_u8(82, 240, 162, 0.98),
            rgba_u8(92, 206, 255, 0.95),
        )
    };

    let (ink, active_ink, disabled_ink, confirmed_ink, info_ink, emblem_ink) = if light_mode {
        (
            LIGHT_INK,
            rgba_u8(12, 16, 24, 1.0),
            if glass_active && eff_pct <= 45 {
                rgba_u8(20, 26, 36, 0.58)
            } else {
                rgba_u8(20, 26, 36, 0.46)
            },
            LIGHT_CONFIRMED_INK,
            if glass_active && eff_pct < 70 {
                rgba_u8(26, 34, 48, 1.0)
            } else if glass_active {
                rgba_u8(36, 44, 58, 1.0)
            } else {
                rgba_u8(82, 92, 108, 1.0)
            },
            rgba_u8(16, 20, 28, 0.74),
        )
    } else {
        (
            DARK_INK,
            rgba_u8(255, 255, 255, 1.0),
            if glass_active && eff_pct <= 45 {
                rgba_u8(250, 252, 255, 0.60)
            } else {
                rgba_u8(250, 252, 255, 0.50)
            },
            DARK_CONFIRMED_INK,
            if glass_active && eff_pct <= 60 {
                rgba_u8(242, 246, 255, 1.0)
            } else if glass_active {
                rgba_u8(224, 230, 242, 1.0)
            } else {
                rgba_u8(176, 184, 198, 1.0)
            },
            rgba_u8(255, 255, 255, 0.82),
        )
    };

    let (pager_fill, pager_border, pager_disabled_fill, pager_disabled_border) = if glass_active {
        if light_mode {
            (
                rgba_u8(255, 255, 255, if eff_pct <= 45 { 0.68 } else { 0.42 }),
                rgba_u8(15, 23, 42, 0.24),
                if eff_pct <= 45 {
                    rgba_u8(255, 255, 255, 0.24)
                } else {
                    rgba_u8(0, 0, 0, 0.0)
                },
                rgba_u8(15, 23, 42, 0.14),
            )
        } else {
            (
                rgba_u8(10, 16, 28, if eff_pct <= 45 { 0.66 } else { 0.36 }),
                rgba_u8(255, 255, 255, 0.28),
                if eff_pct <= 45 {
                    rgba_u8(10, 16, 28, 0.24)
                } else {
                    rgba_u8(0, 0, 0, 0.0)
                },
                rgba_u8(255, 255, 255, 0.15),
            )
        }
    } else if light_mode {
        (
            rgba_u8(236, 240, 247, 1.0),
            rgba_u8(176, 186, 202, 1.0),
            rgba_u8(0, 0, 0, 0.0),
            rgba_u8(216, 222, 232, 1.0),
        )
    } else if preset == menu::ThemePreset::Amoled {
        (
            rgba_u8(24, 26, 34, 1.0),
            rgba_u8(74, 76, 90, 1.0),
            rgba_u8(0, 0, 0, 0.0),
            rgba_u8(38, 40, 48, 1.0),
        )
    } else {
        (
            rgba_u8(
                br.saturating_add(16),
                bg.saturating_add(18),
                bb.saturating_add(22),
                1.0,
            ),
            rgba_u8(
                br.saturating_add(58),
                bg.saturating_add(60),
                bb.saturating_add(66),
                1.0,
            ),
            rgba_u8(0, 0, 0, 0.0),
            rgba_u8(
                br.saturating_add(26),
                bg.saturating_add(28),
                bb.saturating_add(34),
                1.0,
            ),
        )
    };

    ThemeSurface {
        surface,
        sheen,
        text_shadow,
        hover,
        confirmed,
        empty_wedge,
        rim,
        rim_hover,
        arc_hover,
        arc_confirmed,
        hub,
        hub_hover,
        hub_rim: rim,
        hub_rim_hover,
        ink,
        active_ink,
        disabled_ink,
        confirmed_ink,
        info_ink,
        emblem_ink,
        pager_fill,
        pager_border,
        pager_disabled_fill,
        pager_disabled_border,
        #[cfg(test)]
        is_light: light_mode,
        #[cfg(test)]
        glass_active,
    }
}

pub(crate) fn colorref_to_d2d(color: COLORREF, alpha: f32) -> D2D1_COLOR_F {
    let v = color.0;
    D2D1_COLOR_F {
        r: (v & 0xFF) as f32 / 255.0,
        g: ((v >> 8) & 0xFF) as f32 / 255.0,
        b: ((v >> 16) & 0xFF) as f32 / 255.0,
        a: alpha,
    }
}

pub(crate) fn compute_clamped_dialog_scale(
    work_size: (i32, i32),
    chrome_size: (i32, i32),
    logical_size: (f32, f32),
    min_avail: i32,
    dpi: u32,
) -> f32 {
    let avail_w = (work_size.0 - chrome_size.0 - 16).max(min_avail) as f32;
    let avail_h = (work_size.1 - chrome_size.1 - 16).max(min_avail) as f32;
    (dpi.max(96) as f32 / 96.0)
        .min(avail_w / logical_size.0)
        .min(avail_h / logical_size.1)
        .max(0.5)
}

pub(crate) unsafe fn release_capture_if_owned(hwnd: HWND) {
    // SAFETY: Releases OS mouse capture only if `hwnd` currently owns it.
    unsafe {
        if GetCapture() == hwnd {
            let _ = ReleaseCapture();
        }
    }
}

/// Safely finishes a `WM_LBUTTONUP` press/drag cycle on a custom-painted Win32 dialog.
///
/// Win32 `ReleaseCapture()` synchronously re-enters `WndProc` with `WM_CAPTURECHANGED`, which
/// clears `pressed` / `dragging` state. Calling `extract` strictly BEFORE `release_capture_if_owned`
/// guarantees `pressed` is always read and taken before `WM_CAPTURECHANGED` can wipe it, and that
/// any `RefCell` borrow inside `extract` is already dropped before re-entrant `WM_CAPTURECHANGED`.
pub(crate) unsafe fn finish_pointer_capture<T>(hwnd: HWND, extract: impl FnOnce() -> T) -> T {
    let extracted = extract();
    // SAFETY: Caller invokes this from `WM_LBUTTONUP` on an owned dialog HWND.
    unsafe { release_capture_if_owned(hwnd) };
    extracted
}

pub(crate) unsafe fn create_bgra_dc_target(
    factory: &ID2D1Factory,
) -> Result<(ID2D1DCRenderTarget, ID2D1SolidColorBrush)> {
    let props = D2D1_RENDER_TARGET_PROPERTIES {
        r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        usage: D2D1_RENDER_TARGET_USAGE_NONE,
        minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
    };
    // SAFETY: Caller supplies a live single-threaded Direct2D factory on the UI thread.
    unsafe {
        let target = factory.CreateDCRenderTarget(&props)?;
        let brush = target.CreateSolidColorBrush(&rgba_u8(255, 255, 255, 1.0), None)?;
        Ok((target, brush))
    }
}

pub(crate) unsafe fn create_round_stroke_style(factory: &ID2D1Factory) -> Result<ID2D1StrokeStyle> {
    // SAFETY: Caller supplies a live Direct2D factory on the UI thread.
    unsafe {
        factory.CreateStrokeStyle(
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
        )
    }
}

// 0 = uninitialized, 1 = disabled, 2 = enabled
static HIGH_CONTRAST_CACHE: AtomicU8 = AtomicU8::new(0);

fn query_high_contrast_spi() -> bool {
    let mut contrast = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: Standard read-only SPI_GETHIGHCONTRAST query with exact struct size.
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some((&mut contrast as *mut HIGHCONTRASTW).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && contrast.dwFlags.contains(HCF_HIGHCONTRASTON)
    }
}

pub(crate) fn refresh_high_contrast_cache() -> bool {
    let active = query_high_contrast_spi();
    HIGH_CONTRAST_CACHE.store(if active { 2 } else { 1 }, Ordering::Release);
    active
}

pub(crate) fn high_contrast_enabled() -> bool {
    match HIGH_CONTRAST_CACHE.load(Ordering::Acquire) {
        1 => false,
        2 => true,
        _ => refresh_high_contrast_cache(),
    }
}

pub(crate) fn animations_enabled() -> bool {
    let mut enabled = windows::core::BOOL(0);
    // SAFETY: Standard read-only SPI_GETCLIENTAREAANIMATION query.
    unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut enabled as *mut windows::core::BOOL).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && enabled.as_bool()
    }
}

pub(crate) unsafe fn clear_system_backdrop(hwnd: HWND) {
    // SAFETY: Clears DWM backdrop and frame margins strictly on our owned window HWND.
    unsafe {
        let _ = DwmExtendFrameIntoClientArea(hwnd, &MARGINS::default());
        let none = DWMSBT_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&none.0 as *const i32).cast(),
            size_of::<i32>() as u32,
        );
    }
}

/// Canonical AMOLED + High Contrast palette tokens shared across Direct2D picker dialogs.
#[derive(Clone, Copy)]
pub(crate) struct DialogPalette {
    pub hc: bool,
    pub bg: D2D1_COLOR_F,
    pub card_bg: D2D1_COLOR_F,
    pub card_border: D2D1_COLOR_F,
    pub row_hover: D2D1_COLOR_F,
    pub ctrl_bg: D2D1_COLOR_F,
    pub ctrl_hover: D2D1_COLOR_F,
    pub ctrl_pressed: D2D1_COLOR_F,
    pub ctrl_disabled: D2D1_COLOR_F,
    pub border: D2D1_COLOR_F,
    pub border_muted: D2D1_COLOR_F,
    pub text: D2D1_COLOR_F,
    pub btn_text: D2D1_COLOR_F,
    pub muted: D2D1_COLOR_F,
    pub disabled: D2D1_COLOR_F,
    pub accent: D2D1_COLOR_F,
    pub accent_text: D2D1_COLOR_F,
    pub error_text: D2D1_COLOR_F,
    pub error_border: D2D1_COLOR_F,
    pub badge_bg: D2D1_COLOR_F,
    pub scroll_thumb: D2D1_COLOR_F,
    pub scroll_thumb_hover: D2D1_COLOR_F,
}

impl DialogPalette {
    pub(crate) fn current(hc: bool) -> Self {
        if hc {
            // SAFETY: Standard read-only Windows High Contrast system color queries.
            unsafe {
                let win = colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOW)), 1.0);
                let face = colorref_to_d2d(COLORREF(GetSysColor(COLOR_BTNFACE)), 1.0);
                let text = colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0);
                let btn_text = colorref_to_d2d(COLORREF(GetSysColor(COLOR_BTNTEXT)), 1.0);
                let disabled = colorref_to_d2d(COLORREF(GetSysColor(COLOR_GRAYTEXT)), 1.0);
                let hl = colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHT)), 1.0);
                let hl_text = colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)), 1.0);
                return Self {
                    hc: true,
                    bg: win,
                    card_bg: win,
                    card_border: text,
                    row_hover: hl,
                    ctrl_bg: face,
                    ctrl_hover: hl,
                    ctrl_pressed: hl,
                    ctrl_disabled: win,
                    border: text,
                    border_muted: disabled,
                    text,
                    btn_text,
                    muted: text,
                    disabled,
                    accent: hl,
                    accent_text: hl_text,
                    error_text: text,
                    error_border: text,
                    badge_bg: win,
                    scroll_thumb: text,
                    scroll_thumb_hover: hl,
                };
            }
        }
        let accent = colorref_to_d2d(menu::effective_accent_colorref(), 1.0);
        let accent_text = colorref_to_d2d(menu::effective_accent_text_colorref(), 1.0);
        Self {
            hc: false,
            bg: rgba_u8(0, 0, 0, 1.0),
            card_bg: rgba_u8(10, 10, 13, 1.0),
            card_border: rgba_u8(36, 36, 44, 1.0),
            row_hover: rgba_u8(29, 29, 36, 1.0),
            ctrl_bg: rgba_u8(20, 20, 24, 1.0),
            ctrl_hover: rgba_u8(32, 32, 38, 1.0),
            ctrl_pressed: rgba_u8(14, 14, 18, 1.0),
            ctrl_disabled: rgba_u8(15, 15, 18, 1.0),
            border: rgba_u8(40, 40, 50, 1.0),
            border_muted: rgba_u8(30, 30, 38, 1.0),
            text: rgba_u8(245, 245, 247, 1.0),
            btn_text: rgba_u8(245, 245, 247, 1.0),
            muted: rgba_u8(164, 164, 178, 1.0),
            disabled: rgba_u8(88, 88, 102, 1.0),
            accent,
            accent_text,
            error_text: rgba_u8(255, 128, 128, 1.0),
            error_border: rgba_u8(239, 68, 68, 1.0),
            badge_bg: rgba_u8(30, 30, 38, 1.0),
            scroll_thumb: rgba_u8(255, 255, 255, 0.28),
            scroll_thumb_hover: rgba_u8(255, 255, 255, 0.44),
        }
    }

    pub(crate) fn focus_ring(&self, on_highlight: bool) -> D2D1_COLOR_F {
        if self.hc && on_highlight {
            self.accent_text
        } else {
            self.accent
        }
    }
}

/// Shared primary footer button geometry across all secondary AMOLED dialogs.
pub(crate) const DIALOG_PRIMARY_BTN_W: f32 = 104.0;
pub(crate) const DIALOG_PRIMARY_BTN_H: f32 = 32.0;
pub(crate) const DIALOG_PRIMARY_BTN_RADIUS: f32 = 7.0;

/// Shared minimal vertical scrollbar thumb geometry across all scrollable AMOLED dialogs.
pub(crate) const DIALOG_SCROLLBAR_THUMB_W: f32 = 4.0;
pub(crate) const DIALOG_SCROLLBAR_THUMB_R: f32 = 2.0;

/// Draws the canonical minimal floating vertical scrollbar thumb used across AMOLED dialogs.
///
/// # Safety
/// Must be called only inside an active `BeginDraw`..`EndDraw` block on a live D2D target.
pub(crate) unsafe fn draw_dialog_scrollbar(
    target: &ID2D1DCRenderTarget,
    brush: &ID2D1SolidColorBrush,
    x: f32,
    thumb_top: f32,
    thumb_h: f32,
    active: bool,
    pal: &DialogPalette,
) {
    let color = if active {
        pal.scroll_thumb_hover
    } else {
        pal.scroll_thumb
    };
    // SAFETY: Caller guarantees active BeginDraw..EndDraw on a live target & brush.
    unsafe {
        brush.SetColor(&color);
        target.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: x,
                    top: thumb_top,
                    right: x + DIALOG_SCROLLBAR_THUMB_W,
                    bottom: thumb_top + thumb_h,
                },
                radiusX: DIALOG_SCROLLBAR_THUMB_R,
                radiusY: DIALOG_SCROLLBAR_THUMB_R,
            },
            brush,
        );
    }
}

/// Wraps each literal LTR token (such as `#RRGGBB`, `#0078D4`, `https://`, `{query}`) in Unicode
/// Left-to-Right Isolate + Left-to-Right Mark (`U+2066 U+200E`..`U+200E U+2069`) so leading/trailing
/// weak punctuation like `#` resolves strictly LTR in DirectWrite RTL paragraphs.
pub(crate) fn isolate_ltr_tokens(text: &str, tokens: &[&str]) -> String {
    let mut out = text.to_owned();
    for &tok in tokens {
        if out.contains(tok) {
            let isolated = format!("\u{2066}\u{200E}{tok}\u{200E}\u{2069}");
            out = out.replace(tok, &isolated);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn handle_dialog_dpi_changed_with_max(
    hwnd: HWND,
    wp: WPARAM,
    lp: LPARAM,
    logical_size: (f32, f32),
    max_logical_size: (f32, f32),
    min_avail: i32,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
) -> Option<(u32, f32)> {
    if lp.0 == 0 {
        return None;
    }
    let dpi = ((wp.0 & 0xffff) as u32).max(96);
    // SAFETY: Caller forwards valid WM_DPICHANGED arguments for an owned dialog HWND.
    unsafe {
        let suggested = &*(lp.0 as *const RECT);
        let monitor = MonitorFromRect(suggested, MONITOR_DEFAULTTONEAREST);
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
        let mut chrome = RECT::default();
        let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, ex_style, dpi);
        let chrome_w = (chrome.right - chrome.left).max(0);
        let chrome_h = (chrome.bottom - chrome.top).max(0);
        let scale = compute_clamped_dialog_scale(
            (work.right - work.left, work.bottom - work.top),
            (chrome_w, chrome_h),
            (
                logical_size.0.max(max_logical_size.0),
                logical_size.1.max(max_logical_size.1),
            ),
            min_avail,
            dpi,
        );
        let win_w = (logical_size.0 * scale).round() as i32 + chrome_w;
        let win_h = (logical_size.1 * scale).round() as i32 + chrome_h;
        let x = suggested
            .left
            .clamp(work.left, (work.right - win_w).max(work.left));
        let y = suggested
            .top
            .clamp(work.top, (work.bottom - win_h).max(work.top));
        let _ = SetWindowPos(
            hwnd,
            None,
            x,
            y,
            win_w,
            win_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        let _ = apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
        Some((dpi, scale))
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn handle_dialog_dpi_changed(
    hwnd: HWND,
    wp: WPARAM,
    lp: LPARAM,
    logical_size: (f32, f32),
    min_avail: i32,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
) -> Option<(u32, f32)> {
    // SAFETY: Caller forwards valid WM_DPICHANGED arguments for an owned dialog HWND.
    unsafe {
        handle_dialog_dpi_changed_with_max(
            hwnd,
            wp,
            lp,
            logical_size,
            logical_size,
            min_avail,
            style,
            ex_style,
        )
    }
}

pub(crate) unsafe fn apply_amoled_chrome(hwnd: HWND, border_dark: COLORREF) -> bool {
    let hc = refresh_high_contrast_cache();
    let dark = i32::from(!hc);
    // SAFETY: Applies DWM dark/AMOLED caption attributes strictly to our owned dialog HWND.
    unsafe {
        let dpi = GetDpiForWindow(hwnd).max(96);
        let small_icon = menu::titlebar_icon_for_dpi(dpi).unwrap_or_default();
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_SMALL as usize)),
            Some(LPARAM(small_icon.0 as isize)),
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark as *const i32).cast(),
            size_of::<i32>() as u32,
        );
        let (caption, border, text) = if hc {
            (
                COLORREF(DWMWA_COLOR_DEFAULT),
                COLORREF(DWMWA_COLOR_DEFAULT),
                COLORREF(DWMWA_COLOR_DEFAULT),
            )
        } else {
            (COLORREF(0x0000_0000), border_dark, COLORREF(0x00F7_F5F5))
        };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            (&caption as *const COLORREF).cast(),
            size_of::<COLORREF>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&border as *const COLORREF).cast(),
            size_of::<COLORREF>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            (&text as *const COLORREF).cast(),
            size_of::<COLORREF>() as u32,
        );
    }
    hc
}

pub(crate) fn sector_angles(index: usize, count: usize, radius: f32, gap: f32) -> (f64, f64) {
    let step = std::f64::consts::TAU / count.max(2) as f64;
    let mid = -std::f64::consts::FRAC_PI_2 + index as f64 * step;
    let delta = ((gap * 0.5) / radius.max(1.0)).clamp(0.0, 0.45) as f64;
    let half_gap = delta.asin().min(step * 0.42);
    (mid - step * 0.5 + half_gap, mid + step * 0.5 - half_gap)
}

pub(crate) fn on_circle(center: Vector2, radius: f32, angle: f64) -> Vector2 {
    let (sin, cos) = angle.sin_cos();
    Vector2 {
        X: center.X + cos as f32 * radius,
        Y: center.Y + sin as f32 * radius,
    }
}

/// Builds a wheel sector wedge (`count >= 2`) or a full 360-degree annulus (`count == 1`).
pub(crate) fn create_wedge(
    factory: &ID2D1Factory,
    center: Vector2,
    inner_r: f32,
    outer_r: f32,
    index: usize,
    count: usize,
    gap: f32,
) -> Result<ID2D1PathGeometry> {
    // SAFETY: PathGeometry and sink stay confined to this Direct2D factory on the UI thread.
    unsafe {
        let geometry = factory.CreatePathGeometry()?;
        let sink = geometry.Open()?;
        if count <= 1 {
            let top_out = Vector2 {
                X: center.X,
                Y: center.Y - outer_r,
            };
            let bottom_out = Vector2 {
                X: center.X,
                Y: center.Y + outer_r,
            };
            let out_size = D2D_SIZE_F {
                width: outer_r,
                height: outer_r,
            };
            sink.BeginFigure(top_out, D2D1_FIGURE_BEGIN_FILLED);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: bottom_out,
                size: out_size,
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: top_out,
                size: out_size,
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);

            let top_in = Vector2 {
                X: center.X,
                Y: center.Y - inner_r,
            };
            let bottom_in = Vector2 {
                X: center.X,
                Y: center.Y + inner_r,
            };
            let in_size = D2D_SIZE_F {
                width: inner_r,
                height: inner_r,
            };
            sink.BeginFigure(top_in, D2D1_FIGURE_BEGIN_FILLED);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: bottom_in,
                size: in_size,
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: top_in,
                size: in_size,
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        } else {
            let (a0_out, a1_out) = sector_angles(index, count, outer_r, gap);
            let (a0_in, a1_in) = sector_angles(index, count, inner_r, gap);
            let large_out = if (a1_out - a0_out) > std::f64::consts::PI {
                D2D1_ARC_SIZE_LARGE
            } else {
                D2D1_ARC_SIZE_SMALL
            };
            let large_in = if (a1_in - a0_in) > std::f64::consts::PI {
                D2D1_ARC_SIZE_LARGE
            } else {
                D2D1_ARC_SIZE_SMALL
            };
            sink.BeginFigure(on_circle(center, outer_r, a0_out), D2D1_FIGURE_BEGIN_FILLED);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: on_circle(center, outer_r, a1_out),
                size: D2D_SIZE_F {
                    width: outer_r,
                    height: outer_r,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: large_out,
            });
            sink.AddLine(on_circle(center, inner_r, a1_in));
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: on_circle(center, inner_r, a0_in),
                size: D2D_SIZE_F {
                    width: inner_r,
                    height: inner_r,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE,
                arcSize: large_in,
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }
        sink.Close()?;
        Ok(geometry)
    }
}

/// Builds a wheel sector outer accent arc (`count >= 2`) or full 360-degree ring (`count == 1`).
pub(crate) fn create_outer_arc(
    factory: &ID2D1Factory,
    center: Vector2,
    radius: f32,
    index: usize,
    count: usize,
    gap: f32,
) -> Result<ID2D1PathGeometry> {
    // SAFETY: PathGeometry and sink stay confined to this Direct2D factory on the UI thread.
    unsafe {
        let geometry = factory.CreatePathGeometry()?;
        let sink = geometry.Open()?;
        if count <= 1 {
            let top = Vector2 {
                X: center.X,
                Y: center.Y - radius,
            };
            let bottom = Vector2 {
                X: center.X,
                Y: center.Y + radius,
            };
            let size = D2D_SIZE_F {
                width: radius,
                height: radius,
            };
            sink.BeginFigure(top, D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: bottom,
                size,
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: top,
                size,
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: D2D1_ARC_SIZE_SMALL,
            });
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        } else {
            let (a0, a1) = sector_angles(index, count, radius, gap);
            let large = if (a1 - a0) > std::f64::consts::PI {
                D2D1_ARC_SIZE_LARGE
            } else {
                D2D1_ARC_SIZE_SMALL
            };
            sink.BeginFigure(on_circle(center, radius, a0), D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: on_circle(center, radius, a1),
                size: D2D_SIZE_F {
                    width: radius,
                    height: radius,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: large,
            });
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
        }
        sink.Close()?;
        Ok(geometry)
    }
}

/// Canonical `assets/logo.svg` monochrome glyph (viewBox `0 0 24 24`).
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn draw_app_emblem(
    target: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    stroke: &ID2D1StrokeStyle,
    ox: f32,
    oy: f32,
    k: f32,
    stroke_min: f32,
    color: D2D1_COLOR_F,
) {
    // SAFETY: Caller invokes only inside BeginDraw..EndDraw on a live Direct2D render target.
    unsafe {
        let stroke_w = (1.9 * k).max(stroke_min);
        brush.SetColor(&color);
        target.DrawRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: ox + 2.5 * k,
                    top: oy + 4.5 * k,
                    right: ox + 21.5 * k,
                    bottom: oy + 15.0 * k,
                },
                radiusX: 4.25 * k,
                radiusY: 4.25 * k,
            },
            brush,
            stroke_w,
            Some(stroke),
        );
        for dot_x in [7.4_f32, 12.0, 16.6] {
            target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 {
                        X: ox + dot_x * k,
                        Y: oy + 9.75 * k,
                    },
                    radiusX: 1.35 * k,
                    radiusY: 1.35 * k,
                },
                brush,
            );
        }
        target.DrawLine(
            Vector2 {
                X: ox + 6.5 * k,
                Y: oy + 19.25 * k,
            },
            Vector2 {
                X: ox + 17.5 * k,
                Y: oy + 19.25 * k,
            },
            brush,
            stroke_w,
            Some(stroke),
        );
    }
}

/// Owned 32-bit top-down BGRA DIBSection + memory DC for flicker-free Direct2D painting.
pub(crate) struct DibBuffer {
    mem_dc: HDC,
    bitmap: HBITMAP,
    old_bitmap: HGDIOBJ,
    size: (i32, i32),
}

impl Drop for DibBuffer {
    fn drop(&mut self) {
        // SAFETY: All GDI handles were created and owned exclusively by this DibBuffer.
        unsafe {
            if !self.mem_dc.is_invalid() {
                if !self.old_bitmap.is_invalid() {
                    let _ = SelectObject(self.mem_dc, self.old_bitmap);
                }
                if !self.bitmap.is_invalid() {
                    let _ = DeleteObject(self.bitmap.into());
                }
                let _ = DeleteDC(self.mem_dc);
            }
        }
    }
}

impl DibBuffer {
    pub(crate) fn new() -> Result<Self> {
        // SAFETY: Allocates a memory DC confined to the calling UI thread.
        let mem_dc = unsafe { CreateCompatibleDC(None) };
        if mem_dc.is_invalid() {
            return Err(windows::core::Error::from_hresult(E_FAIL));
        }
        Ok(Self {
            mem_dc,
            bitmap: HBITMAP::default(),
            old_bitmap: HGDIOBJ::default(),
            size: (0, 0),
        })
    }

    pub(crate) fn dc(&self) -> HDC {
        self.mem_dc
    }

    pub(crate) fn ensure_at_least(&mut self, width: i32, height: i32) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        if self.size.0 >= width && self.size.1 >= height && !self.bitmap.is_invalid() {
            return true;
        }
        self.allocate(self.size.0.max(width), self.size.1.max(height))
    }

    pub(crate) fn ensure_exact(&mut self, width: i32, height: i32) -> bool {
        if width <= 0 || height <= 0 {
            return false;
        }
        if self.size == (width, height) && !self.bitmap.is_invalid() {
            return true;
        }
        self.allocate(width, height)
    }

    fn allocate(&mut self, target_w: i32, target_h: i32) -> bool {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: target_w,
                biHeight: -target_h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        // SAFETY: Creates a 32-bit top-down DIBSection owned exclusively by this buffer.
        unsafe {
            let mut bits = std::ptr::null_mut();
            let Ok(next) =
                CreateDIBSection(Some(self.mem_dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
            else {
                return false;
            };
            if next.is_invalid() {
                return false;
            }
            let prev = SelectObject(self.mem_dc, next.into());
            if prev.is_invalid() || prev.0 as isize == GDI_ERROR as isize {
                let _ = DeleteObject(next.into());
                return false;
            }
            if self.old_bitmap.is_invalid() {
                self.old_bitmap = prev;
            }
            if !self.bitmap.is_invalid() {
                let _ = DeleteObject(self.bitmap.into());
            }
            self.bitmap = next;
            self.size = (target_w, target_h);
            true
        }
    }
}

/// Ensures every secondary native dialog shares the canonical `"Vellium Text Actions · <Title>"`
/// caption format without modifying existing 73-locale FTL keys.
pub(crate) fn format_dialog_title(title: &str) -> String {
    const PREFIX: &str = "Vellium Text Actions";
    if title.starts_with(PREFIX) {
        title.to_owned()
    } else {
        format!("{PREFIX} · {title}")
    }
}

/// Extended window style for secondary Direct2D dialogs: enables native DWM RTL titlebar
/// mirroring (`X` on left, icon and caption on right) in RTL locales.
pub(crate) fn dialog_ex_style() -> WINDOW_EX_STYLE {
    if crate::i18n::is_rtl() {
        WS_EX_LAYOUTRTL
    } else {
        WINDOW_EX_STYLE(0)
    }
}

/// Blits an already-mirrored Direct2D DIB buffer into a dialog's `WM_PAINT` `HDC` without
/// letting GDI double-mirror it when `WS_EX_LAYOUTRTL` is set on the window.
pub(crate) unsafe fn blit_dialog_buffer(dc: HDC, width: i32, height: i32, src: HDC) {
    // SAFETY: Caller supplies live destination and source HDCs sized at least width x height.
    unsafe {
        let prev = GetLayout(dc);
        let rtl_dc = prev != GDI_ERROR as u32 && (prev & LAYOUT_RTL.0) != 0;
        if rtl_dc {
            let _ = SetLayout(dc, DC_LAYOUT(0));
        }
        let _ = BitBlt(dc, 0, 0, width, height, Some(src), 0, 0, SRCCOPY);
        if rtl_dc {
            let _ = SetLayout(dc, DC_LAYOUT(prev));
        }
    }
}

/// Extracts client-space mouse coordinates from `lParam` in physical LTR pixels (`0 = left edge`)
/// even when the window uses `WS_EX_LAYOUTRTL` for native RTL titlebar chrome.
pub(crate) unsafe fn client_mouse_xy(hwnd: HWND, lp: LPARAM) -> (f32, f32) {
    let mut px = (lp.0 & 0xFFFF) as i16 as f32;
    let py = ((lp.0 >> 16) & 0xFFFF) as i16 as f32;
    // SAFETY: Read-only extended style and client rect query on our owned dialog HWND.
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex & WS_EX_LAYOUTRTL.0) != 0 {
            let mut rc = RECT::default();
            if GetClientRect(hwnd, &mut rc).is_ok() {
                px = (rc.right - rc.left) as f32 - px;
            }
        }
    }
    (px, py)
}

/// Editable single-line UTF-8 text input state shared across Direct2D picker dialogs.
#[derive(Default, Clone, Debug)]
pub(crate) struct TextInput {
    pub value: String,
    pub caret: usize,
    pub select_all: bool,
}

impl TextInput {
    pub(crate) fn clear(&mut self) {
        self.value.clear();
        self.caret = 0;
        self.select_all = false;
    }

    pub(crate) fn char_len(&self) -> usize {
        self.value.chars().count()
    }

    fn byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map_or(self.value.len(), |(b, _)| b)
    }

    pub(crate) fn utf16_offset(&self, char_idx: usize) -> u32 {
        self.value
            .chars()
            .take(char_idx)
            .map(char::len_utf16)
            .sum::<usize>() as u32
    }

    pub(crate) fn insert_str(&mut self, s: &str, max_chars: usize) {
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

    pub(crate) fn insert_str_max_bytes(&mut self, s: &str, max_bytes: usize) {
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

    pub(crate) fn backspace(&mut self) {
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

    pub(crate) fn delete(&mut self) {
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

    pub(crate) fn move_left(&mut self) {
        if self.select_all {
            self.caret = 0;
            self.select_all = false;
        } else {
            self.caret = self.caret.saturating_sub(1);
        }
    }

    pub(crate) fn move_right(&mut self) {
        let len = self.char_len();
        if self.select_all {
            self.caret = len;
            self.select_all = false;
        } else {
            self.caret = (self.caret + 1).min(len);
        }
    }

    /// Moves the caret one visual step left, honoring RTL reading direction for localized fields.
    pub(crate) fn move_visual_left(&mut self, rtl_field: bool) {
        if rtl_field {
            self.move_right();
        } else {
            self.move_left();
        }
    }

    /// Moves the caret one visual step right, honoring RTL reading direction for localized fields.
    pub(crate) fn move_visual_right(&mut self, rtl_field: bool) {
        if rtl_field {
            self.move_left();
        } else {
            self.move_right();
        }
    }

    pub(crate) fn move_home(&mut self) {
        self.caret = 0;
        self.select_all = false;
    }

    pub(crate) fn move_end(&mut self) {
        self.caret = self.char_len();
        self.select_all = false;
    }
}

pub(crate) struct TextInputDrawCtx<'a> {
    pub target: &'a ID2D1DCRenderTarget,
    pub brush: &'a ID2D1SolidColorBrush,
    pub write: &'a IDWriteFactory,
    pub display_fmt: &'a IDWriteTextFormat,
    pub edit_fmt: &'a IDWriteTextFormat,
    pub wide_buf: &'a mut Vec<u16>,
    pub pal: &'a DialogPalette,
    pub focus_ring: D2D1_COLOR_F,
}

/// Paints a DirectWrite-measured text input with proportional caret, RTL support, High Contrast
/// selection tokens, and automatic horizontal scrolling around the caret.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn draw_dialog_text_input(
    ctx: &mut TextInputDrawCtx<'_>,
    r: D2D_RECT_F,
    input: &TextInput,
    placeholder: &str,
    focused: bool,
    hovered: bool,
    rtl: bool,
    is_url: bool,
) {
    let pal = ctx.pal;
    let hc = pal.hc;
    let rr = D2D1_ROUNDED_RECT {
        rect: r,
        radiusX: 6.0,
        radiusY: 6.0,
    };
    // SAFETY: Caller invokes only inside an active Direct2D BeginDraw..EndDraw pass.
    unsafe {
        ctx.brush
            .SetColor(&if hc { pal.bg } else { rgba_u8(18, 18, 24, 1.0) });
        ctx.target.FillRoundedRectangle(&rr, ctx.brush);
        if focused && input.select_all && !input.value.is_empty() {
            let sel_bg = if hc {
                pal.accent
            } else {
                rgba_u8(
                    (pal.accent.r * 255.0) as u8,
                    (pal.accent.g * 255.0) as u8,
                    (pal.accent.b * 255.0) as u8,
                    0.28,
                )
            };
            ctx.brush.SetColor(&sel_bg);
            ctx.target.FillRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: r.left + 4.0,
                        top: r.top + 4.0,
                        right: r.right - 4.0,
                        bottom: r.bottom - 4.0,
                    },
                    radiusX: 4.0,
                    radiusY: 4.0,
                },
                ctx.brush,
            );
        }
        ctx.brush.SetColor(&if focused {
            ctx.focus_ring
        } else if hovered {
            if hc {
                pal.accent
            } else {
                rgba_u8(72, 72, 86, 1.0)
            }
        } else {
            pal.card_border
        });
        ctx.target
            .DrawRoundedRectangle(&rr, ctx.brush, if focused { 1.5 } else { 1.0 }, None);

        let text_rc = D2D_RECT_F {
            left: r.left + 8.0,
            top: r.top,
            right: r.right - 8.0,
            bottom: r.bottom,
        };
        let inner_w = (text_rc.right - text_rc.left).max(1.0);
        let inner_h = (text_rc.bottom - text_rc.top).max(1.0);
        let is_rtl_field = rtl && !is_url;
        if input.value.is_empty() {
            let ph_rc = if focused {
                if is_rtl_field {
                    D2D_RECT_F {
                        left: text_rc.left,
                        top: text_rc.top,
                        right: text_rc.right - 5.0,
                        bottom: text_rc.bottom,
                    }
                } else {
                    D2D_RECT_F {
                        left: text_rc.left + 5.0,
                        top: text_rc.top,
                        right: text_rc.right,
                        bottom: text_rc.bottom,
                    }
                }
            } else {
                text_rc
            };
            ctx.brush
                .SetColor(&if hc { pal.disabled } else { pal.muted });
            ctx.wide_buf.clear();
            ctx.wide_buf.extend(placeholder.encode_utf16());
            ctx.target.DrawText(
                ctx.wide_buf,
                ctx.display_fmt,
                &ph_rc,
                ctx.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            if focused {
                let cx = if is_rtl_field {
                    text_rc.right - 1.0
                } else {
                    text_rc.left + 1.0
                };
                ctx.brush.SetColor(&pal.text);
                ctx.target.DrawLine(
                    Vector2 {
                        X: cx,
                        Y: r.top + 6.0,
                    },
                    Vector2 {
                        X: cx,
                        Y: r.bottom - 6.0,
                    },
                    ctx.brush,
                    1.5,
                    None,
                );
            }
        } else if focused {
            ctx.wide_buf.clear();
            ctx.wide_buf.extend(input.value.encode_utf16());
            let utf16_caret = input.utf16_offset(input.caret);
            if let Ok(layout) =
                ctx.write
                    .CreateTextLayout(ctx.wide_buf, ctx.edit_fmt, inner_w, inner_h)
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
                ctx.target
                    .PushAxisAlignedClip(&text_rc, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
                let ink = if hc && input.select_all {
                    pal.accent_text
                } else {
                    pal.text
                };
                ctx.brush.SetColor(&ink);
                ctx.target.DrawTextLayout(
                    Vector2 {
                        X: text_rc.left + shift_x,
                        Y: text_rc.top,
                    },
                    &layout,
                    ctx.brush,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                );
                let draw_cx = (text_rc.left + caret_x + shift_x)
                    .clamp(text_rc.left + 0.75, text_rc.right - 0.75);
                ctx.target.DrawLine(
                    Vector2 {
                        X: draw_cx,
                        Y: r.top + 6.0,
                    },
                    Vector2 {
                        X: draw_cx,
                        Y: r.bottom - 6.0,
                    },
                    ctx.brush,
                    1.5,
                    None,
                );
                ctx.target.PopAxisAlignedClip();
            }
        } else {
            ctx.brush.SetColor(&pal.text);
            ctx.wide_buf.clear();
            ctx.wide_buf.extend(input.value.encode_utf16());
            ctx.target.DrawText(
                ctx.wide_buf,
                ctx.display_fmt,
                &text_rc,
                ctx.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }
}

/// Maps a logical client X click inside a Direct2D text input rect `r` to a UTF-8 character index,
/// matching `draw_dialog_text_input`'s horizontal scroll offset and RTL/URL layout.
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn hit_test_text_input_caret(
    write: &IDWriteFactory,
    edit_fmt: &IDWriteTextFormat,
    r: D2D_RECT_F,
    input: &TextInput,
    click_x: f32,
    was_focused: bool,
    rtl: bool,
    is_url: bool,
) -> usize {
    let char_len = input.char_len();
    if char_len == 0 {
        return 0;
    }
    let text_left = r.left + 8.0;
    let text_right = r.right - 8.0;
    let inner_w = (text_right - text_left).max(1.0);
    let inner_h = (r.bottom - r.top).max(1.0);
    let is_rtl_field = rtl && !is_url;
    let wide: Vec<u16> = input.value.encode_utf16().collect();
    // SAFETY: Shared DirectWrite factory on the UI thread; read-only hit testing.
    unsafe {
        let Ok(layout) = write.CreateTextLayout(&wide, edit_fmt, inner_w, inner_h) else {
            return char_len;
        };
        let shift_x = if was_focused {
            let mut caret_x = if is_rtl_field { inner_w } else { 0.0 };
            let mut caret_y = 0.0_f32;
            let mut htm = DWRITE_HIT_TEST_METRICS::default();
            let _ = layout.HitTestTextPosition(
                input.utf16_offset(input.caret),
                false,
                &mut caret_x,
                &mut caret_y,
                &mut htm,
            );
            if is_rtl_field {
                (2.0 - caret_x).max(0.0)
            } else {
                -((caret_x - (inner_w - 2.0)).max(0.0))
            }
        } else {
            0.0
        };
        let rel_x = click_x - (text_left + shift_x);
        let mut is_trailing = windows::core::BOOL(0);
        let mut is_inside = windows::core::BOOL(0);
        let mut htm = DWRITE_HIT_TEST_METRICS::default();
        if layout
            .HitTestPoint(
                rel_x,
                inner_h * 0.5,
                &mut is_trailing,
                &mut is_inside,
                &mut htm,
            )
            .is_err()
        {
            return char_len;
        }
        let utf16_pos = if is_trailing.as_bool() {
            htm.textPosition.saturating_add(htm.length)
        } else {
            htm.textPosition
        } as usize;
        let mut acc = 0_usize;
        for (idx, ch) in input.value.chars().enumerate() {
            if acc >= utf16_pos {
                return idx;
            }
            acc += ch.len_utf16();
        }
        char_len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_title_helper_normalizes_product_prefix_idempotently() {
        assert_eq!(
            format_dialog_title("Vurgu rengi"),
            "Vellium Text Actions · Vurgu rengi"
        );
        assert_eq!(
            format_dialog_title("Vellium Text Actions · Çeviri"),
            "Vellium Text Actions · Çeviri"
        );
    }

    #[test]
    fn isolate_ltr_tokens_wraps_hex_codes_for_rtl_and_palette_separates_muted_from_disabled() {
        let ar = "أدخل رمز #RRGGBB أو اختر #0078D4";
        let iso = isolate_ltr_tokens(ar, &["#RRGGBB", "#0078D4"]);
        assert!(iso.contains("\u{2066}\u{200E}#RRGGBB\u{200E}\u{2069}"));
        assert!(iso.contains("\u{2066}\u{200E}#0078D4\u{200E}\u{2069}"));
        let pal = DialogPalette::current(false);
        assert!(
            pal.muted.r - pal.disabled.r >= 0.25,
            "enabled muted ghost ink must stay clearly brighter than disabled ink"
        );
    }

    #[test]
    fn single_item_radial_wedge_and_outer_arc_build_full_annulus() {
        // SAFETY: Creates a local single-threaded Direct2D factory strictly for geometry testing.
        unsafe {
            let factory: ID2D1Factory =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).expect("d2d factory");
            let center = Vector2 { X: 100.0, Y: 100.0 };
            let wedge = create_wedge(&factory, center, 36.0, 90.0, 0, 1, 4.0)
                .expect("1-item wedge geometry");
            let arc =
                create_outer_arc(&factory, center, 90.0, 0, 1, 4.0).expect("1-item arc geometry");
            let bounds = wedge.GetBounds(None).expect("wedge bounds");
            assert!((bounds.left - 10.0).abs() < 1.0);
            assert!((bounds.right - 190.0).abs() < 1.0);
            assert!((bounds.top - 10.0).abs() < 1.0);
            assert!((bounds.bottom - 190.0).abs() < 1.0);
            assert!(
                !wedge
                    .FillContainsPoint(center, None, 0.25)
                    .expect("center hit")
                    .as_bool(),
                "annulus center hole must remain unfilled"
            );
            assert!(
                wedge
                    .FillContainsPoint(Vector2 { X: 100.0, Y: 40.0 }, None, 0.25)
                    .expect("ring body hit")
                    .as_bool(),
                "annulus ring body must be filled"
            );
            let arc_bounds = arc
                .GetWidenedBounds(2.0, None, None, 0.25)
                .expect("arc stroked bounds");
            assert!((arc_bounds.right - arc_bounds.left - 182.0).abs() < 1.5);
            assert!((arc_bounds.bottom - arc_bounds.top - 182.0).abs() < 1.5);
        }
    }

    #[test]
    fn text_input_visual_navigation_mirrors_in_rtl_and_hc_cache_is_consistent() {
        let mut inp = TextInput::default();
        inp.insert_str("abc", 10);
        assert_eq!(inp.caret, 3);
        inp.move_visual_left(false);
        assert_eq!(inp.caret, 2);
        inp.move_visual_right(false);
        assert_eq!(inp.caret, 3);
        // In RTL fields, visual right moves toward logical start (0) and visual left toward end.
        inp.move_visual_right(true);
        assert_eq!(inp.caret, 2);
        inp.move_visual_left(true);
        assert_eq!(inp.caret, 3);

        let refreshed = refresh_high_contrast_cache();
        assert_eq!(high_contrast_enabled(), refreshed);
    }

    #[test]
    fn all_mouse_up_handlers_extract_pressed_before_release_capture() {
        fn collect_rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect_rs_files(&path, out);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    out.push(path);
                }
            }
        }

        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        collect_rs_files(&src_dir, &mut files);
        assert!(!files.is_empty());

        let mut violations = Vec::new();
        for path in files {
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            let lines: Vec<&str> = content.lines().collect();
            for (idx, line) in lines.iter().enumerate() {
                if !line.trim_start().starts_with("WM_LBUTTONUP =>") {
                    continue;
                }
                let mut depth = 0_i32;
                let mut saw_open = false;
                let mut body = String::new();
                for &arm_line in &lines[idx..] {
                    let code = arm_line.split("//").next().unwrap_or("");
                    body.push_str(code);
                    body.push('\n');
                    for ch in code.chars() {
                        if ch == '{' {
                            depth += 1;
                            saw_open = true;
                        } else if ch == '}' {
                            depth -= 1;
                        }
                    }
                    if saw_open && depth <= 0 {
                        break;
                    }
                }
                if body.contains("finish_pointer_capture(") {
                    continue;
                }
                let rel_pos = body
                    .find("release_capture_if_owned(")
                    .or_else(|| body.find("ReleaseCapture("));
                let Some(rel_pos) = rel_pos else {
                    continue;
                };
                let take_pos = [
                    body.find(".take()"),
                    body.find(".replace(None)"),
                    body.find("std::mem::take("),
                ]
                .into_iter()
                .flatten()
                .min();
                match take_pos {
                    Some(t) if t < rel_pos => {}
                    _ => violations.push(format!("{}:{}", path.display(), idx + 1)),
                }
            }
        }
        assert!(
            violations.is_empty(),
            "WM_LBUTTONUP must extract pressed state BEFORE ReleaseCapture()/release_capture_if_owned() (or use finish_pointer_capture): {violations:?}"
        );
    }
}
