//! Local desktop wallpaper dominant-hue sampler for the adaptive Wallpaper glass theme.
//! Reads only the active Windows wallpaper file locally via WIC (zero network access,
//! bounded file-size cap, coalesced background refresh).
use std::path::{Path, PathBuf};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, SystemTime};
use windows::{
    Win32::{
        Foundation::{GENERIC_READ, HWND, LPARAM, WPARAM},
        Graphics::{
            Gdi::{COLOR_DESKTOP, GetSysColor},
            Imaging::{
                CLSID_WICImagingFactory, GUID_WICPixelFormat32bppBGRA, IWICImagingFactory,
                WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant,
                WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnLoad,
            },
        },
        System::Com::{
            CLSCTX_INPROC_SERVER, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance,
            CoInitializeEx, CoTaskMemFree, CoUninitialize,
        },
        UI::{
            Shell::{DesktopWallpaper, IDesktopWallpaper},
            WindowsAndMessaging::{
                PostMessageW, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
                SystemParametersInfoW,
            },
        },
    },
    core::PCWSTR,
};

const SAMPLE_PX: u32 = 64;
const HUE_BINS: usize = 24;
const MIN_CHROMA_WEIGHT: f32 = 0.02;
const MIN_ACCENT_LIGHTNESS: f32 = 150.0;
const MAX_WALLPAPER_BYTES: u64 = 64 * 1024 * 1024;
const NEUTRAL_TINT: (u8, u8, u8) = (0x1E, 0x1E, 0x21);
const NEUTRAL_ACCENT: (u8, u8, u8) = (0xE4, 0xE4, 0xEA);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WallpaperPalette {
    pub(crate) tint_rgb: (u8, u8, u8),
    pub(crate) accent_rgb: (u8, u8, u8),
}

impl Default for WallpaperPalette {
    fn default() -> Self {
        Self {
            tint_rgb: NEUTRAL_TINT,
            accent_rgb: NEUTRAL_ACCENT,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
enum LastSource {
    File(PathBuf, Option<SystemTime>),
    Solid((u8, u8, u8)),
}

#[derive(Clone, PartialEq, Eq)]
enum WallpaperSource {
    File(PathBuf),
    Solid((u8, u8, u8)),
}

static CURRENT_PALETTE: Mutex<WallpaperPalette> = Mutex::new(WallpaperPalette {
    tint_rgb: NEUTRAL_TINT,
    accent_rgb: NEUTRAL_ACCENT,
});
static LAST_SOURCE: Mutex<Option<LastSource>> = Mutex::new(None);
static REFRESH_RUNNING: AtomicBool = AtomicBool::new(false);
static PENDING_REFRESH: Mutex<Option<(isize, u32, u64)>> = Mutex::new(None);

pub(crate) fn current_palette() -> WallpaperPalette {
    CURRENT_PALETTE
        .lock()
        .map(|guard| *guard)
        .unwrap_or_default()
}

/// Triggers a coalesced, non-blocking background sample of the active desktop wallpaper.
/// When a new dominant palette is extracted, posts `notify_msg` to `notify_hwnd` (if valid).
pub(crate) fn refresh_async(notify_hwnd: HWND, notify_msg: u32, delay_ms: u64) {
    let incoming = (notify_hwnd.0 as isize, notify_msg, delay_ms);
    if let Ok(mut pending) = PENDING_REFRESH.lock() {
        // Preserve a valid notify target if a later trigger passes an empty HWND, otherwise
        // prefer the newest caller's target and delay.
        *pending = Some(match *pending {
            Some((prev_hwnd, prev_msg, _)) if incoming.0 == 0 && prev_hwnd != 0 => {
                (prev_hwnd, prev_msg, incoming.2)
            }
            _ => incoming,
        });
    }
    if REFRESH_RUNNING
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("vellium-wallpaper".into())
        .spawn(move || {
            loop {
                let job = PENDING_REFRESH
                    .lock()
                    .ok()
                    .and_then(|mut pending| pending.take());
                let Some((hwnd_raw, msg, wait_ms)) = job else {
                    REFRESH_RUNNING.store(false, Ordering::Release);
                    let has_more = PENDING_REFRESH
                        .lock()
                        .ok()
                        .is_some_and(|pending| pending.is_some());
                    if !has_more
                        || REFRESH_RUNNING
                            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                            .is_err()
                    {
                        break;
                    }
                    continue;
                };
                if wait_ms > 0 {
                    std::thread::sleep(Duration::from_millis(wait_ms));
                }
                if sample_active_wallpaper_once() && hwnd_raw != 0 && msg != 0 {
                    // SAFETY: Posts a private application notification to our own UI window.
                    unsafe {
                        let _ =
                            PostMessageW(Some(HWND(hwnd_raw as *mut _)), msg, WPARAM(0), LPARAM(0));
                    }
                }
            }
        });
    if spawned.is_err() {
        REFRESH_RUNNING.store(false, Ordering::Release);
        if let Ok(mut pending) = PENDING_REFRESH.lock() {
            *pending = None;
        }
    }
}

/// Synchronously samples the active wallpaper (or Solid Color desktop background) once;
/// returns `true` if the cached palette changed.
pub(crate) fn sample_active_wallpaper_once() -> bool {
    let Some(source) = active_wallpaper_source() else {
        return false;
    };
    let (stamp, next) = match source {
        WallpaperSource::Solid(rgb) => {
            let stamp = LastSource::Solid(rgb);
            if let Ok(seen) = LAST_SOURCE.lock()
                && seen.as_ref() == Some(&stamp)
            {
                return false;
            }
            let bgra = [rgb.2, rgb.1, rgb.0, 255];
            (stamp, extract_palette_from_bgra(&bgra))
        }
        WallpaperSource::File(path) => {
            let stamp = LastSource::File(
                path.clone(),
                std::fs::metadata(&path).and_then(|m| m.modified()).ok(),
            );
            if let Ok(seen) = LAST_SOURCE.lock()
                && seen.as_ref() == Some(&stamp)
            {
                return false;
            }
            let Some(bgra) = decode_wallpaper_bgra(&path, SAMPLE_PX) else {
                return false;
            };
            (stamp, extract_palette_from_bgra(&bgra))
        }
    };
    if let Ok(mut seen) = LAST_SOURCE.lock() {
        *seen = Some(stamp);
    }
    if let Ok(mut slot) = CURRENT_PALETTE.lock() {
        if *slot == next {
            return false;
        }
        *slot = next;
        return true;
    }
    false
}

fn desktop_solid_rgb() -> (u8, u8, u8) {
    // SAFETY: Standard read-only Win32 desktop background color query (0x00BBGGRR).
    let raw = unsafe { GetSysColor(COLOR_DESKTOP) };
    (
        (raw & 0xFF) as u8,
        ((raw >> 8) & 0xFF) as u8,
        ((raw >> 16) & 0xFF) as u8,
    )
}

fn query_idesktop_wallpaper() -> Option<WallpaperSource> {
    // SAFETY: Read-only COM query to IDesktopWallpaper for Windows 11 Slideshow/Spotlight/Solid support.
    unsafe {
        let com_init = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| -> Option<WallpaperSource> {
            let desktop: IDesktopWallpaper =
                CoCreateInstance(&DesktopWallpaper, None, CLSCTX_LOCAL_SERVER).ok()?;
            let mut path_opt = None;
            if let Ok(pwstr) = desktop.GetWallpaper(PCWSTR::null()) {
                let raw = pwstr.to_string().ok();
                CoTaskMemFree(Some(pwstr.0.cast()));
                path_opt = raw;
            }
            // Per-monitor distinct wallpapers leave `GetWallpaper(null)` empty; fall back to
            // monitor 0's device path before concluding the desktop uses a Solid Color.
            if path_opt.as_deref().is_none_or(str::is_empty)
                && let Ok(count) = desktop.GetMonitorDevicePathCount()
                && count > 0
                && let Ok(mon_pwstr) = desktop.GetMonitorDevicePathAt(0)
            {
                let mon_res = desktop.GetWallpaper(PCWSTR(mon_pwstr.0));
                CoTaskMemFree(Some(mon_pwstr.0.cast()));
                if let Ok(pwstr) = mon_res {
                    let raw = pwstr.to_string().ok();
                    CoTaskMemFree(Some(pwstr.0.cast()));
                    if raw.as_deref().is_some_and(|s| !s.is_empty()) {
                        path_opt = raw;
                    }
                }
            }
            if let Some(raw) = path_opt {
                if raw.is_empty() {
                    if let Ok(color) = desktop.GetBackgroundColor() {
                        let c = color.0;
                        return Some(WallpaperSource::Solid((
                            (c & 0xFF) as u8,
                            ((c >> 8) & 0xFF) as u8,
                            ((c >> 16) & 0xFF) as u8,
                        )));
                    }
                    return Some(WallpaperSource::Solid(desktop_solid_rgb()));
                }
                let candidate = PathBuf::from(raw);
                if candidate.is_file() {
                    return Some(WallpaperSource::File(candidate));
                }
            }
            None
        })();
        if com_init {
            CoUninitialize();
        }
        result
    }
}

fn active_wallpaper_source() -> Option<WallpaperSource> {
    let mut buf = [0_u16; 520];
    // SAFETY: Standard read-only SPI_GETDESKWALLPAPER query into our bounded stack buffer.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
    };
    if ok {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        if len > 0 {
            let candidate = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
            if candidate.is_file() {
                return Some(WallpaperSource::File(candidate));
            }
        }
    }
    // Always consult IDesktopWallpaper before assuming Solid Color: Windows 11 Slideshow,
    // Spotlight, and per-monitor wallpapers can leave SPI_GETDESKWALLPAPER empty.
    if let Some(src) = query_idesktop_wallpaper() {
        return Some(src);
    }
    if ok {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        if len == 0 {
            return Some(WallpaperSource::Solid(desktop_solid_rgb()));
        }
    }
    let appdata = std::env::var_os("APPDATA")?;
    let transcoded = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Themes")
        .join("TranscodedWallpaper");
    transcoded
        .is_file()
        .then_some(WallpaperSource::File(transcoded))
}

fn decode_wallpaper_bgra(path: &Path, max_dim: u32) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_WALLPAPER_BYTES {
        return None;
    }
    let wide_path: Vec<u16> = path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: Creates thread-local COM/WIC objects solely to decode a single bounded local image.
    unsafe {
        let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let com_init = com_hr.is_ok();
        let result = (|| -> Option<Vec<u8>> {
            let factory: IWICImagingFactory =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
            let decoder = factory
                .CreateDecoderFromFilename(
                    PCWSTR(wide_path.as_ptr()),
                    None,
                    GENERIC_READ,
                    WICDecodeMetadataCacheOnLoad,
                )
                .ok()?;
            let frame = decoder.GetFrame(0).ok()?;
            let mut src_w = 0_u32;
            let mut src_h = 0_u32;
            frame.GetSize(&mut src_w, &mut src_h).ok()?;
            if src_w == 0 || src_h == 0 {
                return None;
            }
            let longest = src_w.max(src_h).max(1);
            let dst_w = ((u64::from(src_w) * u64::from(max_dim)) / u64::from(longest))
                .clamp(1, u64::from(max_dim)) as u32;
            let dst_h = ((u64::from(src_h) * u64::from(max_dim)) / u64::from(longest))
                .clamp(1, u64::from(max_dim)) as u32;
            let scaler = factory.CreateBitmapScaler().ok()?;
            scaler
                .Initialize(&frame, dst_w, dst_h, WICBitmapInterpolationModeFant)
                .ok()?;
            let converter = factory.CreateFormatConverter().ok()?;
            converter
                .Initialize(
                    &scaler,
                    &GUID_WICPixelFormat32bppBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeCustom,
                )
                .ok()?;
            let stride = dst_w.checked_mul(4)?;
            let total = (stride as usize).checked_mul(dst_h as usize)?;
            let mut pixels = vec![0_u8; total];
            converter
                .CopyPixels(std::ptr::null(), stride, &mut pixels)
                .ok()?;
            Some(pixels)
        })();
        if com_init {
            CoUninitialize();
        }
        result
    }
}

fn rgb_to_hsv_unit(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta <= 1e-6 {
        0.0
    } else if (max - r).abs() <= 1e-6 {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() <= 1e-6 {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let sat = if max <= 1e-6 { 0.0 } else { delta / max };
    (
        hue.rem_euclid(360.0),
        sat.clamp(0.0, 1.0),
        max.clamp(0.0, 1.0),
    )
}

fn hsv_to_rgb_u8(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let v = v.clamp(0.0, 1.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0).floor() as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let to8 = |f: f32| ((f + m).clamp(0.0, 1.0) * 255.0).round() as u8;
    (to8(r), to8(g), to8(b))
}

fn perceived_lightness(rgb: (u8, u8, u8)) -> f32 {
    0.299 * f32::from(rgb.0) + 0.587 * f32::from(rgb.1) + 0.114 * f32::from(rgb.2)
}

fn dominant_hue_and_sat(bgra: &[u8]) -> Option<(f32, f32)> {
    let mut bins = [(0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32); HUE_BINS];
    let mut count = 0.0_f32;
    for px in bgra.as_chunks::<4>().0 {
        let (h, s, v) = rgb_to_hsv_unit(
            f32::from(px[2]) / 255.0,
            f32::from(px[1]) / 255.0,
            f32::from(px[0]) / 255.0,
        );
        let weight = s * v;
        let idx = ((h / 360.0) * HUE_BINS as f32) as usize % HUE_BINS;
        let rad = h.to_radians();
        let b = &mut bins[idx];
        b.0 += weight;
        b.1 += rad.sin() * weight;
        b.2 += rad.cos() * weight;
        b.3 += s * weight;
        count += 1.0;
    }
    let total_w: f32 = bins.iter().map(|b| b.0).sum();
    if count == 0.0 || total_w / count < MIN_CHROMA_WEIGHT {
        return None;
    }
    let best = (0..HUE_BINS)
        .map(|i| {
            [HUE_BINS - 1, 0, 1]
                .into_iter()
                .map(|d| bins[(i + d) % HUE_BINS])
                .fold((0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32), |a, b| {
                    (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3)
                })
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    if best.0 <= 1e-6 {
        return None;
    }
    let hue = best.1.atan2(best.2).to_degrees().rem_euclid(360.0);
    let sat = (best.3 / best.0).clamp(0.0, 1.0);
    Some((hue, sat))
}

pub(crate) fn extract_palette_from_bgra(bgra: &[u8]) -> WallpaperPalette {
    let Some((hue, sat)) = dominant_hue_and_sat(bgra) else {
        return WallpaperPalette::default();
    };
    let tint_rgb = hsv_to_rgb_u8(hue, sat.clamp(0.30, 0.60), 0.17);
    let mut accent_rgb = (0xFF, 0xFF, 0xFF);
    for step in 0..=20 {
        let s = (sat.clamp(0.45, 0.75) - 0.05 * step as f32).max(0.0);
        let cand = hsv_to_rgb_u8(hue, s, 1.0);
        if perceived_lightness(cand) >= MIN_ACCENT_LIGHTNESS {
            accent_rgb = cand;
            break;
        }
    }
    WallpaperPalette {
        tint_rgb,
        accent_rgb,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_bgra(r: u8, g: u8, b: u8, n: usize) -> Vec<u8> {
        [b, g, r, 255].repeat(n)
    }

    #[test]
    fn extracts_dominant_blue_hue_and_readable_dark_tint() {
        let px = [solid_bgra(210, 120, 40, 20), solid_bgra(24, 96, 215, 80)].concat();
        let pal = extract_palette_from_bgra(&px);
        assert!(pal.tint_rgb.2 > pal.tint_rgb.0);
        assert!(pal.accent_rgb.2 > pal.accent_rgb.0);
        assert!(perceived_lightness(pal.tint_rgb) < 60.0);
        assert!(perceived_lightness(pal.accent_rgb) >= MIN_ACCENT_LIGHTNESS);
    }

    #[test]
    fn greyscale_and_empty_wallpapers_fall_back_to_neutral_glass() {
        assert_eq!(extract_palette_from_bgra(&[]), WallpaperPalette::default());
        assert_eq!(
            extract_palette_from_bgra(&solid_bgra(96, 96, 96, 64)),
            WallpaperPalette::default()
        );
    }

    #[test]
    fn every_hue_yields_dark_glass_tint_and_bright_accent() {
        for h in (0..360).step_by(5) {
            let (r, g, b) = hsv_to_rgb_u8(h as f32, 0.9, 0.9);
            let pal = extract_palette_from_bgra(&solid_bgra(r, g, b, 16));
            assert!(
                perceived_lightness(pal.tint_rgb) < 60.0,
                "hue {h} tint too bright: {:?}",
                pal.tint_rgb
            );
            assert!(
                perceived_lightness(pal.accent_rgb) >= MIN_ACCENT_LIGHTNESS,
                "hue {h} accent too dark: {:?}",
                pal.accent_rgb
            );
        }
    }

    #[test]
    fn red_wraparound_near_zero_degrees_stays_red() {
        let px = [solid_bgra(220, 20, 40, 16), solid_bgra(220, 40, 20, 16)].concat();
        let pal = extract_palette_from_bgra(&px);
        assert!(pal.accent_rgb.0 > pal.accent_rgb.1 && pal.accent_rgb.0 > pal.accent_rgb.2);
    }
}
