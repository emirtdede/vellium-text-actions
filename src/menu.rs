//! Native menus for the toolbar and notification area.
use super::{REQUESTS, Request, Selection, copy, i18n, text};
use fluent_bundle::FluentValue;
use std::cell::{Cell, RefCell};
use std::sync::{
    Condvar, Mutex, OnceLock, RwLock,
    atomic::{
        AtomicBool, AtomicIsize, AtomicU32,
        Ordering::{Acquire, Relaxed, Release},
    },
};
use std::time::{Duration, Instant};
use windows::{
    ApplicationModel::{StartupTask, StartupTaskState},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Storage::Packaging::Appx::GetCurrentPackageFullName,
        System::{Com::*, Registry::*},
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_SELECTED, ODT_MENU},
            HiDpi::{GetDpiForMonitor, GetDpiForWindow, GetSystemMetricsForDpi, MDT_EFFECTIVE_DPI},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, PWSTR, h, w},
};

pub(super) const TRAY_EVENT: u32 = WM_APP + 4;
pub(super) const TOOL_MENU: u32 = WM_APP + 5;
pub(super) const REPLACE_FEEDBACK: u32 = WM_APP + 6;

pub(super) static ENABLED: AtomicBool = AtomicBool::new(true);
static TRAY_ICON_HWND: AtomicIsize = AtomicIsize::new(0);
// Curated zero-clutter first-run toolbar actions: Cut, Copy, Paste, Search, Translate, More
// (6 buttons on editable fields, 4 on read-only text; Delete & Transform remain 1 click away).
const DEFAULTS: u32 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 4) | (1 << 5) | (1 << 7);
const DISABLED_BIT: u32 = 1 << 30;
static PREFERENCES: AtomicU32 = AtomicU32::new(DEFAULTS);
static LANGUAGE_PREF: RwLock<String> = RwLock::new(String::new());
pub(super) const TRANSFORM_COUNT: usize = text::TRANSFORMS.len();
const ALL_TRANSFORMS_MASK: u32 = (1_u32 << TRANSFORM_COUNT) - 1;
// Curated everyday transforms (6 items fitting on 1 page without pagination):
// UPPERCASE, lowercase, Title Case, Sentence case, Trim whitespace, Remove line breaks.
const DEFAULT_TRANSFORMS_MASK: u32 =
    (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 12) | (1 << 15);
static TRANSFORM_MASK: AtomicU32 = AtomicU32::new(DEFAULT_TRANSFORMS_MASK);
static TRANSFORM_ORDER: Mutex<[u8; TRANSFORM_COUNT]> = Mutex::new(default_transform_order());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MoreItem {
    PlainCopy,
    AppendClipboard,
    QuickCalc,
    OpenLink,
    SendEmail,
    WrapQuotes,
    WrapCode,
    Transform,
    Translate,
    Search,
    Stats,
    Settings,
}

pub(super) const MORE_ITEMS: [MoreItem; 12] = [
    MoreItem::PlainCopy,
    MoreItem::AppendClipboard,
    MoreItem::QuickCalc,
    MoreItem::OpenLink,
    MoreItem::SendEmail,
    MoreItem::WrapQuotes,
    MoreItem::WrapCode,
    MoreItem::Transform,
    MoreItem::Translate,
    MoreItem::Search,
    MoreItem::Stats,
    MoreItem::Settings,
];

pub(super) const MORE_COUNT: usize = MORE_ITEMS.len();
const ALL_MORE_MASK: u32 = (1_u32 << MORE_COUNT) - 1;
// Curated More menu: 5 always-visible non-redundant items (PlainCopy, AppendClipboard, Transform,
// Stats, Settings) + 3 smart contextual items (QuickCalc, OpenLink, SendEmail).
const DEFAULT_MORE_MASK: u32 =
    (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 4) | (1 << 7) | (1 << 10) | (1 << 11);
static MORE_MASK: AtomicU32 = AtomicU32::new(DEFAULT_MORE_MASK);
static MORE_ORDER: Mutex<[u8; MORE_COUNT]> = Mutex::new(default_more_order());

const fn default_order<const N: usize>() -> [u8; N] {
    let mut order = [0_u8; N];
    let mut i = 0;
    while i < N {
        order[i] = i as u8;
        i += 1;
    }
    order
}

const fn default_more_order() -> [u8; MORE_COUNT] {
    default_order::<MORE_COUNT>()
}

impl MoreItem {
    pub(super) const fn picker_label_key(self) -> &'static str {
        match self {
            Self::PlainCopy => "panel-copy-plain",
            Self::AppendClipboard => "panel-append-clipboard",
            Self::QuickCalc => "more-item-quick-calc",
            Self::OpenLink => "panel-open-link",
            Self::SendEmail => "panel-send-email",
            Self::WrapQuotes => "panel-wrap-quotes",
            Self::WrapCode => "panel-wrap-code",
            Self::Transform => "more-item-transform",
            Self::Translate => "panel-translate-online",
            Self::Search => "action-search",
            Self::Stats => "more-item-stats",
            Self::Settings => "panel-settings",
        }
    }

    pub(super) const fn is_smart_conditional(self) -> bool {
        matches!(self, Self::QuickCalc | Self::OpenLink | Self::SendEmail)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SearchKind {
    Builtin(text::BuiltinSearch),
    Custom { name: String, template: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct SearchEntry {
    pub(super) kind: SearchKind,
    pub(super) enabled: bool,
}

impl SearchEntry {
    pub(super) fn label(&self) -> &str {
        match &self.kind {
            SearchKind::Builtin(b) => b.label(),
            SearchKind::Custom { name, .. } => name.as_str(),
        }
    }

    pub(super) fn is_custom(&self) -> bool {
        matches!(self.kind, SearchKind::Custom { .. })
    }

    pub(super) fn build_url(&self, query: &str, active_lang: &str) -> Option<String> {
        match &self.kind {
            SearchKind::Builtin(b) => b.url(query, active_lang),
            SearchKind::Custom { template, .. } => text::build_custom_search_url(template, query),
        }
    }
}

pub(super) const TRANSLATE_AUTO_TAG: &str = "auto";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TranslateService {
    Builtin(text::TranslateProvider),
    Custom(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ActiveTranslator {
    Builtin(text::TranslateProvider),
    Custom {
        index: usize,
        custom: text::CustomTranslator,
    },
}

impl ActiveTranslator {
    pub(super) fn label(&self) -> &str {
        match self {
            Self::Builtin(p) => p.label(),
            Self::Custom { custom, .. } => custom.name.as_str(),
        }
    }

    pub(super) fn service_id(&self) -> TranslateService {
        match self {
            Self::Builtin(p) => TranslateService::Builtin(*p),
            Self::Custom { index, .. } => TranslateService::Custom(*index),
        }
    }

    pub(super) fn supports(&self, bcp47: &str) -> bool {
        match self {
            Self::Builtin(p) => p.supports(bcp47),
            Self::Custom { .. } => true,
        }
    }

    pub(super) fn supports_source(&self, bcp47: &str) -> bool {
        match self {
            Self::Builtin(p) => p.supports_source(bcp47),
            Self::Custom { .. } => true,
        }
    }

    pub(super) fn uses_target(&self) -> bool {
        match self {
            Self::Builtin(_) => true,
            Self::Custom { custom, .. } => custom.uses_target(),
        }
    }

    pub(super) fn uses_source(&self) -> bool {
        match self {
            Self::Builtin(_) => true,
            Self::Custom { custom, .. } => custom.uses_source(),
        }
    }

    pub(super) fn url(&self, source_bcp47: &str, target_bcp47: &str, text: &str) -> Option<String> {
        match self {
            Self::Builtin(p) => p.url_with_source(source_bcp47, target_bcp47, text),
            Self::Custom { custom, .. } => custom.url(source_bcp47, target_bcp47, text),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ResolvedTranslateTarget {
    pub(super) tag: &'static str,
    pub(super) autonym: &'static str,
}

static SEARCH_ENTRIES: RwLock<Option<Vec<SearchEntry>>> = RwLock::new(None);
static TRANSLATE_SERVICE: RwLock<Option<TranslateService>> = RwLock::new(None);
static CUSTOM_TRANSLATORS: RwLock<Option<Vec<text::CustomTranslator>>> = RwLock::new(None);
static TRANSLATE_SOURCE: RwLock<Option<&'static str>> = RwLock::new(None);
static TRANSLATE_TARGETS: RwLock<Option<Vec<&'static str>>> = RwLock::new(None);
static THEME_CACHE_LOADED: AtomicBool = AtomicBool::new(false);
static APPS_LIGHT_THEME: AtomicBool = AtomicBool::new(false);
static SYSTEM_LIGHT_THEME: AtomicBool = AtomicBool::new(false);

fn default_search_entries() -> Vec<SearchEntry> {
    text::BUILTIN_SEARCHES
        .into_iter()
        .map(|b| SearchEntry {
            kind: SearchKind::Builtin(b),
            enabled: b == text::BuiltinSearch::Google,
        })
        .collect()
}

fn legacy_search_entries(legacy_pref: usize) -> Vec<SearchEntry> {
    text::BUILTIN_SEARCHES
        .into_iter()
        .map(|b| {
            let enabled = match legacy_pref {
                1 => b == text::BuiltinSearch::Bing,
                2 => b == text::BuiltinSearch::DuckDuckGo,
                3 => matches!(
                    b,
                    text::BuiltinSearch::Google
                        | text::BuiltinSearch::Bing
                        | text::BuiltinSearch::DuckDuckGo
                ),
                _ => b == text::BuiltinSearch::Google,
            };
            SearchEntry {
                kind: SearchKind::Builtin(b),
                enabled,
            }
        })
        .collect()
}

fn serialize_search_entries(entries: &[SearchEntry]) -> String {
    let mut out = String::new();
    for entry in entries {
        if !out.is_empty() {
            out.push('\n');
        }
        let flag = if entry.enabled { '1' } else { '0' };
        match &entry.kind {
            SearchKind::Builtin(b) => {
                out.push(flag);
                out.push_str("\tB\t");
                out.push_str(b.id());
            }
            SearchKind::Custom { name, template } => {
                out.push(flag);
                out.push_str("\tC\t");
                out.push_str(name);
                out.push('\t');
                out.push_str(template);
            }
        }
    }
    out
}

fn parse_search_entries(raw: &str) -> Vec<SearchEntry> {
    let mut entries = Vec::with_capacity(text::BUILTIN_SEARCHES.len() + text::MAX_CUSTOM_SEARCHES);
    let mut seen_builtins = [false; text::BUILTIN_SEARCHES.len()];
    let mut custom_count = 0_usize;
    for line in raw.lines() {
        let mut parts = line.split('\t');
        let Some(flag) = parts.next() else {
            continue;
        };
        let enabled = flag == "1";
        match parts.next() {
            Some("B") => {
                if let Some(id) = parts.next()
                    && let Some(b) = text::BuiltinSearch::from_id(id)
                    && let Some(idx) = text::BUILTIN_SEARCHES.iter().position(|&item| item == b)
                    && !seen_builtins[idx]
                {
                    seen_builtins[idx] = true;
                    entries.push(SearchEntry {
                        kind: SearchKind::Builtin(b),
                        enabled,
                    });
                }
            }
            Some("C") if custom_count < text::MAX_CUSTOM_SEARCHES => {
                if let (Some(name), Some(tpl), None) = (parts.next(), parts.next(), parts.next())
                    && let Ok(valid) = text::validate_custom_search(name, tpl)
                {
                    custom_count += 1;
                    entries.push(SearchEntry {
                        kind: SearchKind::Custom {
                            name: valid.name,
                            template: valid.template,
                        },
                        enabled,
                    });
                }
            }
            _ => {}
        }
    }
    for (idx, b) in text::BUILTIN_SEARCHES.into_iter().enumerate() {
        if !seen_builtins[idx] {
            entries.push(SearchEntry {
                kind: SearchKind::Builtin(b),
                enabled: false,
            });
        }
    }
    entries
}

fn default_translate_targets() -> Vec<&'static str> {
    vec![TRANSLATE_AUTO_TAG]
}

fn legacy_translate_config(legacy_pref: usize) -> (text::TranslateProvider, Vec<&'static str>) {
    match legacy_pref {
        1 => (text::TranslateProvider::Google, vec!["en"]),
        2 => (text::TranslateProvider::DeepL, vec!["tr"]),
        3 => (text::TranslateProvider::DeepL, vec!["en"]),
        _ => (text::TranslateProvider::Google, default_translate_targets()),
    }
}

fn sanitize_translate_target(tag: &str) -> Option<&'static str> {
    let clean = tag.trim();
    if clean.eq_ignore_ascii_case(TRANSLATE_AUTO_TAG) {
        return Some(TRANSLATE_AUTO_TAG);
    }
    i18n::SUPPORTED_LOCALES
        .iter()
        .find(|loc| loc.tag.eq_ignore_ascii_case(clean))
        .map(|loc| loc.tag)
}

fn parse_translate_targets(raw: &str) -> Vec<&'static str> {
    let mut targets = Vec::new();
    for part in raw.split(',') {
        if let Some(valid) = sanitize_translate_target(part)
            && !targets.contains(&valid)
        {
            targets.push(valid);
        }
    }
    targets
}

fn serialize_translate_targets(targets: &[&'static str]) -> String {
    targets.join(",")
}

fn serialize_custom_translators(items: &[text::CustomTranslator]) -> String {
    let mut out = String::new();
    for item in items {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&item.name);
        out.push('\t');
        out.push_str(&item.template);
    }
    out
}

fn parse_custom_translators(raw: &str) -> Vec<text::CustomTranslator> {
    let mut out = Vec::with_capacity(text::MAX_CUSTOM_TRANSLATORS);
    for line in raw.lines() {
        if out.len() >= text::MAX_CUSTOM_TRANSLATORS {
            break;
        }
        let mut parts = line.split('\t');
        if let (Some(name), Some(tpl), None) = (parts.next(), parts.next(), parts.next())
            && let Ok(valid) = text::validate_custom_translate(name, tpl)
        {
            out.push(valid);
        }
    }
    out
}

fn serialize_translate_service(svc: &TranslateService) -> String {
    match svc {
        TranslateService::Builtin(p) => p.id().to_owned(),
        TranslateService::Custom(idx) => format!("custom:{idx}"),
    }
}

fn parse_translate_service(raw: &str, custom_len: usize) -> Option<TranslateService> {
    let clean = raw.trim();
    if let Some(builtin) = text::TranslateProvider::from_id(clean) {
        return Some(TranslateService::Builtin(builtin));
    }
    if let Some(rest) = clean.strip_prefix("custom:")
        && let Ok(idx) = rest.parse::<usize>()
        && idx < custom_len
    {
        return Some(TranslateService::Custom(idx));
    }
    None
}

static PREVIEW_BACKDROP: AtomicU32 = AtomicU32::new(0);
pub(super) const PREVIEW_BACKDROP_COUNT: usize = 5;
const ACCENT_SYSTEM: u32 = 0;
const ACCENT_CUSTOM_FLAG: u32 = 0x0100_0000;
static ACCENT_COLOR: AtomicU32 = AtomicU32::new(ACCENT_SYSTEM);

const fn default_transform_order() -> [u8; TRANSFORM_COUNT] {
    default_order::<TRANSFORM_COUNT>()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ToolbarLayout {
    Horizontal,
    Radial,
    VerticalList,
    VerticalStack,
}

impl ToolbarLayout {
    pub(super) const fn from_pref(value: usize) -> Self {
        match value {
            1 => Self::Radial,
            2 => Self::VerticalList,
            3 => Self::VerticalStack,
            _ => Self::Horizontal,
        }
    }

    pub(super) const fn is_vertical(self) -> bool {
        matches!(self, Self::VerticalList | Self::VerticalStack)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Preference {
    Theme,
    Language,
    Layout,
    Content,
    Size,
    Search,
    Translation,
    Transform,
}

impl Preference {
    fn field(self) -> (u32, u32) {
        match self {
            Self::Theme => (26, 7),
            Self::Language => (10, 3),
            Self::Layout => (12, 1),
            Self::Content => (13, 3),
            Self::Size => (15, 3),
            Self::Search => (17, 3),
            Self::Translation => (19, 3),
            Self::Transform => (21, 31),
        }
    }

    pub(super) fn get(self) -> usize {
        let bits = PREFERENCES.load(Relaxed);
        if matches!(self, Self::Layout) {
            let low = (bits >> 12) & 1;
            let high = (bits >> 31) & 1;
            return ((high << 1) | low) as usize;
        }
        if matches!(self, Self::Size) {
            let low = (bits >> 15) & 3;
            let high = (bits >> 29) & 1;
            return ((high << 2) | low) as usize;
        }
        let (shift, mask) = self.field();
        ((bits >> shift) & mask) as usize
    }

    pub(super) fn set(self, choice: usize) -> bool {
        let old = PREFERENCES.load(Relaxed);
        if matches!(self, Self::Layout) {
            let val = (choice as u32) & 3;
            let cleared = old & !((1 << 12) | (1 << 31));
            let next = cleared | ((val & 1) << 12) | (((val >> 1) & 1) << 31);
            return save_preferences(next);
        }
        if matches!(self, Self::Size) {
            let val = (choice as u32) & 7;
            let cleared = old & !((3 << 15) | (1 << 29));
            let next = cleared | ((val & 3) << 15) | (((val >> 2) & 1) << 29);
            return save_preferences(next);
        }
        let (shift, mask) = self.field();
        save_preferences((old & !(mask << shift)) | ((choice as u32 & mask) << shift))
    }
}

pub(super) fn toolbar_layout() -> ToolbarLayout {
    ToolbarLayout::from_pref(Preference::Layout.get())
}

pub(super) fn visible(index: usize) -> bool {
    PREFERENCES.load(Relaxed) & (1 << index) != 0
}

pub(super) fn preview_backdrop() -> usize {
    (PREVIEW_BACKDROP.load(Relaxed) as usize).min(PREVIEW_BACKDROP_COUNT - 1)
}

pub(super) fn set_preview_backdrop(index: usize) -> bool {
    let clamped = index.min(PREVIEW_BACKDROP_COUNT - 1) as u32;
    // SAFETY: Writes strictly one DWORD under this application's HKCU settings key.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            w!("PreviewBackdrop"),
            REG_DWORD.0,
            Some((&clamped as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    };
    if status != ERROR_SUCCESS {
        return false;
    }
    PREVIEW_BACKDROP.store(clamped, Relaxed);
    true
}

pub(super) fn encode_accent(rgb: Option<(u8, u8, u8)>) -> u32 {
    match rgb {
        Some((r, g, b)) => {
            ACCENT_CUSTOM_FLAG | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
        }
        None => ACCENT_SYSTEM,
    }
}

pub(super) fn decode_accent(raw: u32) -> Option<(u8, u8, u8)> {
    ((raw & 0xFF00_0000) == ACCENT_CUSTOM_FLAG).then_some((
        ((raw >> 16) & 0xFF) as u8,
        ((raw >> 8) & 0xFF) as u8,
        (raw & 0xFF) as u8,
    ))
}

pub(super) fn custom_accent_rgb() -> Option<(u8, u8, u8)> {
    decode_accent(ACCENT_COLOR.load(Relaxed))
}

pub(super) fn preview_custom_accent_rgb(rgb: Option<(u8, u8, u8)>) {
    ACCENT_COLOR.store(encode_accent(rgb), Relaxed);
}

pub(super) fn set_custom_accent_rgb(rgb: Option<(u8, u8, u8)>) -> bool {
    let encoded = encode_accent(rgb);
    // SAFETY: Writes strictly one DWORD under this application's HKCU settings key.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            w!("AccentColor"),
            REG_DWORD.0,
            Some((&encoded as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    };
    if status != ERROR_SUCCESS {
        return false;
    }
    ACCENT_COLOR.store(encoded, Relaxed);
    true
}

pub(super) fn system_accent_rgb() -> (u8, u8, u8) {
    // SAFETY: Standard Win32 read-only system color lookup (COLOR_HIGHLIGHT is 0x00BBGGRR).
    let raw = unsafe { GetSysColor(COLOR_HIGHLIGHT) };
    (
        (raw & 0xFF) as u8,
        ((raw >> 8) & 0xFF) as u8,
        ((raw >> 16) & 0xFF) as u8,
    )
}

pub(super) fn effective_accent_rgb() -> (u8, u8, u8) {
    custom_accent_rgb().unwrap_or_else(system_accent_rgb)
}

pub(super) const fn rgb_to_colorref(rgb: (u8, u8, u8)) -> COLORREF {
    COLORREF((rgb.0 as u32) | ((rgb.1 as u32) << 8) | ((rgb.2 as u32) << 16))
}

pub(super) fn srgb_channel_to_linear(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub(super) fn relative_luminance_rgb(rgb: (u8, u8, u8)) -> f32 {
    0.2126 * srgb_channel_to_linear(rgb.0)
        + 0.7152 * srgb_channel_to_linear(rgb.1)
        + 0.0722 * srgb_channel_to_linear(rgb.2)
}

pub(super) fn contrast_ratio_rgb(a: (u8, u8, u8), b: (u8, u8, u8)) -> f32 {
    let la = relative_luminance_rgb(a);
    let lb = relative_luminance_rgb(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Chooses pure black or pure white for text/icons rendered directly on top of `bg`,
/// maximizing WCAG 2.1 contrast (guaranteed >= 4.58:1 for every 24-bit RGB color).
pub(super) fn accent_text_rgb(bg: (u8, u8, u8)) -> (u8, u8, u8) {
    let on_black = contrast_ratio_rgb(bg, (0, 0, 0));
    let on_white = contrast_ratio_rgb(bg, (255, 255, 255));
    if on_black > on_white {
        (0, 0, 0)
    } else {
        (255, 255, 255)
    }
}

/// Ensures an accent color used for links, badges, checkmarks, or focus rings on AMOLED dark
/// surfaces remains readable (>= 5.2:1 against #0B0B0F) even if the user selects near-black.
pub(super) fn amoled_readable_accent_rgb(rgb: (u8, u8, u8)) -> (u8, u8, u8) {
    let surface = (11, 11, 15);
    if contrast_ratio_rgb(rgb, surface) >= 5.2 {
        return rgb;
    }
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    let mut best = (210, 214, 224);
    for _ in 0..14 {
        let mid = (lo + hi) * 0.5;
        let cand = (
            (f32::from(rgb.0) + (255.0 - f32::from(rgb.0)) * mid).round() as u8,
            (f32::from(rgb.1) + (255.0 - f32::from(rgb.1)) * mid).round() as u8,
            (f32::from(rgb.2) + (255.0 - f32::from(rgb.2)) * mid).round() as u8,
        );
        if contrast_ratio_rgb(cand, surface) >= 5.2 {
            best = cand;
            hi = mid;
        } else {
            lo = mid;
        }
    }
    best
}

/// Ensures a filled accent control (checkbox/pill) stands out subtly against AMOLED dark cards
/// while still matching the user's chosen color when not near-black.
pub(super) fn effective_accent_fill_rgb() -> (u8, u8, u8) {
    let rgb = effective_accent_rgb();
    if relative_luminance_rgb(rgb) < 0.03 {
        let base = (44, 46, 56);
        (rgb.0.max(base.0), rgb.1.max(base.1), rgb.2.max(base.2))
    } else {
        rgb
    }
}

pub(super) fn effective_accent_colorref() -> COLORREF {
    rgb_to_colorref(effective_accent_fill_rgb())
}

pub(super) fn effective_accent_text_colorref() -> COLORREF {
    if custom_accent_rgb().is_some() {
        rgb_to_colorref(accent_text_rgb(effective_accent_fill_rgb()))
    } else {
        // SAFETY: Standard read-only Win32 system highlight text color lookup.
        COLORREF(unsafe { GetSysColor(COLOR_HIGHLIGHTTEXT) })
    }
}

pub(super) fn effective_amoled_accent_rgb() -> (u8, u8, u8) {
    match custom_accent_rgb() {
        Some(rgb) => amoled_readable_accent_rgb(rgb),
        None => (76, 194, 255),
    }
}

pub(super) fn parse_hex_color(input: &str) -> Option<(u8, u8, u8)> {
    let trimmed = input.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    let bytes = hex.as_bytes();
    let nibble = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    match bytes.len() {
        3 => {
            let r = nibble(bytes[0])?;
            let g = nibble(bytes[1])?;
            let b = nibble(bytes[2])?;
            Some(((r << 4) | r, (g << 4) | g, (b << 4) | b))
        }
        6 => {
            let r = (nibble(bytes[0])? << 4) | nibble(bytes[1])?;
            let g = (nibble(bytes[2])? << 4) | nibble(bytes[3])?;
            let b = (nibble(bytes[4])? << 4) | nibble(bytes[5])?;
            Some((r, g, b))
        }
        _ => None,
    }
}

pub(super) fn format_hex_color(rgb: (u8, u8, u8)) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb.0, rgb.1, rgb.2)
}

fn tray_hover_colorref() -> COLORREF {
    let Some(accent) = custom_accent_rgb() else {
        return COLORREF(0x0046_2C18); // RGB(24, 44, 70)
    };
    let mut mixed = (
        (10.0 + (f32::from(accent.0) - 10.0) * 0.30)
            .round()
            .clamp(0.0, 255.0) as u8,
        (10.0 + (f32::from(accent.1) - 10.0) * 0.30)
            .round()
            .clamp(0.0, 255.0) as u8,
        (14.0 + (f32::from(accent.2) - 14.0) * 0.30)
            .round()
            .clamp(0.0, 255.0) as u8,
    );
    let text = (245, 245, 247);
    if contrast_ratio_rgb(mixed, text) < 6.5 {
        let mut lo = 0.0_f32;
        let mut hi = 1.0_f32;
        for _ in 0..12 {
            let mid = (lo + hi) * 0.5;
            let cand = (
                (f32::from(mixed.0) * mid).round() as u8,
                (f32::from(mixed.1) * mid).round() as u8,
                (f32::from(mixed.2) * mid).round() as u8,
            );
            if contrast_ratio_rgb(cand, text) >= 6.5 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        mixed = (
            (f32::from(mixed.0) * lo).round() as u8,
            (f32::from(mixed.1) * lo).round() as u8,
            (f32::from(mixed.2) * lo).round() as u8,
        );
    }
    rgb_to_colorref(mixed)
}

pub(super) fn refresh_system_theme_cache() {
    let apps_light = read_dword(
        w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
        w!("AppsUseLightTheme"),
    ) == Some(1);
    let system_light = read_dword(
        w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
        w!("SystemUsesLightTheme"),
    ) == Some(1);
    APPS_LIGHT_THEME.store(apps_light, Relaxed);
    SYSTEM_LIGHT_THEME.store(system_light, Relaxed);
    THEME_CACHE_LOADED.store(true, Relaxed);
}

pub(super) fn light_surface() -> bool {
    match Preference::Theme.get() {
        1 | 5 => false,
        2 => true,
        _ => {
            if !THEME_CACHE_LOADED.load(Relaxed) {
                refresh_system_theme_cache();
            }
            APPS_LIGHT_THEME.load(Relaxed)
        }
    }
}

pub(super) fn language_preference() -> String {
    if let Ok(guard) = LANGUAGE_PREF.read()
        && !guard.is_empty()
    {
        return guard.clone();
    }
    i18n::SYSTEM_PREF.to_owned()
}

pub(super) fn save_language_preference(pref: &str) -> bool {
    save_language_preference_inner(pref, true)
}

fn save_language_preference_inner(pref: &str, sync_legacy_pref: bool) -> bool {
    let clean = i18n::sanitize_preference(pref);
    if !write_reg_sz(SETTINGS_KEY, w!("Language"), clean) {
        return false;
    }
    if let Ok(mut guard) = LANGUAGE_PREF.write() {
        *guard = clean.to_owned();
    }
    if sync_legacy_pref {
        // Keep legacy 2-bit Preferences field synced for tr/en/system backward compatibility.
        let legacy_lang = match clean {
            "tr" => 1,
            "en" => 2,
            _ => 0,
        };
        let _ = Preference::Language.set(legacy_lang);
    }
    true
}

/// Persists ONLY the installer-selected language tag without invoking `load_settings()` or
/// mutating global `i18n::ACTIVE` on the installer worker thread.
pub(crate) fn save_language_preference_preserving_dword(pref: &str) -> bool {
    let clean = i18n::sanitize_preference(pref);
    if !write_reg_sz(SETTINGS_KEY, w!("Language"), clean) {
        return false;
    }
    if let Ok(mut guard) = LANGUAGE_PREF.write() {
        *guard = clean.to_owned();
    }
    if let Some(existing) = read_dword(SETTINGS_KEY, w!("Preferences")) {
        let migrated = migrate_preferences(existing);
        let legacy_lang = match clean {
            "tr" => 1_u32,
            "en" => 2_u32,
            _ => 0_u32,
        };
        let next = (migrated & !(3 << 10)) | ((legacy_lang & 3) << 10);
        let _ = save_preferences(next);
    }
    true
}

pub(super) fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

pub(super) fn is_enabled() -> bool {
    ENABLED.load(Relaxed)
}

pub(super) fn set_enabled(hwnd: HWND, enabled: bool) {
    let old = PREFERENCES.load(Relaxed);
    let next = if enabled {
        old & !DISABLED_BIT
    } else {
        old | DISABLED_BIT
    };
    if save_preferences(next) {
        ENABLED.store(enabled, Relaxed);
    } else {
        notify_save_failed(hwnd);
    }
    refresh_tray_icon(hwnd);
    super::settings::sync_enabled();
}

fn select_tray_hwnd(registered: isize, fallback: HWND) -> HWND {
    if registered != 0 {
        HWND(registered as _)
    } else {
        fallback
    }
}

fn resolve_tray_hwnd(fallback: HWND) -> HWND {
    select_tray_hwnd(TRAY_ICON_HWND.load(Acquire), fallback)
}

pub(super) fn notify_save_failed(hwnd: HWND) {
    let target = resolve_tray_hwnd(hwnd);
    if target.is_invalid() {
        return;
    }
    show_tray_toast(target, &i18n::t("toast-save-failed"), true);
}

pub(super) fn show_tray_toast(hwnd: HWND, body: &str, warning: bool) {
    let target = resolve_tray_hwnd(hwnd);
    if target.is_invalid() {
        return;
    }
    let mut data = build_tray_data(target);
    data.uFlags |= NIF_INFO;
    data.dwInfoFlags =
        NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME | if warning { NIIF_WARNING } else { NIIF_INFO };
    for (target, unit) in data
        .szInfoTitle
        .iter_mut()
        .zip("Vellium Text Actions".encode_utf16())
    {
        *target = unit;
    }
    let max_body = data.szInfo.len().saturating_sub(1);
    for (target, unit) in data
        .szInfo
        .iter_mut()
        .take(max_body)
        .zip(body.encode_utf16())
    {
        *target = unit;
    }
    // SAFETY: Non-blocking native Windows tray notification scoped to our own icon.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

pub(super) fn replacement_feedback(hwnd: HWND, copied: bool) {
    let key = if copied {
        "toast-replace-copied"
    } else {
        "toast-replace-failed"
    };
    show_tray_toast(hwnd, &i18n::t(key), !copied);
}

const TRAY_WHITE_ICO: &[u8] = include_bytes!("../assets/tray-white.ico");
const TRAY_DARK_ICO: &[u8] = include_bytes!("../assets/tray-dark.ico");
const APP_ICO: &[u8] = include_bytes!("../assets/app.ico");

#[derive(Clone, Copy, PartialEq, Eq)]
enum IconKind {
    TrayWhite,
    TrayDark,
    TitlebarWhite,
    TitlebarDark,
    AppLarge,
    AppSmall,
}

thread_local! {
    static ICON_CACHE: RefCell<Vec<((IconKind, i32), HICON)>> = const { RefCell::new(Vec::new()) };
}

enum MsixStartupOp {
    Refresh {
        notify_hwnd: isize,
        notify_msg: u32,
    },
    Set {
        notify_hwnd: isize,
        notify_msg: u32,
        enable: bool,
    },
}

struct MsixStartupQueue {
    running: bool,
    pending: Option<MsixStartupOp>,
}

impl MsixStartupQueue {
    fn enqueue(&mut self, op: MsixStartupOp) -> bool {
        // Never let a passive Refresh overwrite an explicit user Set request.
        let overwrite = !matches!(
            (&self.pending, &op),
            (
                Some(MsixStartupOp::Set { .. }),
                MsixStartupOp::Refresh { .. }
            )
        );
        if overwrite {
            self.pending = Some(op);
        }
        if self.running {
            false
        } else {
            self.running = true;
            true
        }
    }

    /// Atomically clears `running` under the same lock hold if and only if `pending` is empty.
    fn try_finish(&mut self) -> bool {
        if self.pending.is_some() {
            false
        } else {
            self.running = false;
            true
        }
    }
}

static MSIX_PACKAGED: OnceLock<bool> = OnceLock::new();
static MSIX_STARTUP_ENABLED: AtomicBool = AtomicBool::new(true);
static MSIX_STARTUP_QUEUE: Mutex<MsixStartupQueue> = Mutex::new(MsixStartupQueue {
    running: false,
    pending: None,
});
static MSIX_STARTUP_IDLE: Condvar = Condvar::new();

pub(super) fn is_msix_packaged() -> bool {
    *MSIX_PACKAGED.get_or_init(|| {
        let mut length = 0_u32;
        // SAFETY: Querying required length with NULL buffer is the canonical Windows API
        // check for MSIX/AppX package identity (returns APPMODEL_ERROR_NO_PACKAGE when unpackaged).
        let err = unsafe { GetCurrentPackageFullName(&mut length, None) };
        err == ERROR_INSUFFICIENT_BUFFER || err == ERROR_SUCCESS
    })
}

fn high_contrast_light_surface() -> Option<bool> {
    let mut hc = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: Standard read-only High Contrast & system window color check.
    unsafe {
        if SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cbSize,
            Some((&mut hc as *mut HIGHCONTRASTW).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && hc.dwFlags.contains(HCF_HIGHCONTRASTON)
        {
            let bg = GetSysColor(COLOR_WINDOW);
            let r = bg & 0xFF;
            let g = (bg >> 8) & 0xFF;
            let b = (bg >> 16) & 0xFF;
            return Some((r * 299 + g * 587 + b * 114) / 1000 > 128);
        }
    }
    None
}

fn high_contrast_light_caption() -> bool {
    high_contrast_light_surface().unwrap_or(false)
}

fn light_taskbar() -> bool {
    if let Some(hc_light) = high_contrast_light_surface() {
        return hc_light;
    }
    if !THEME_CACHE_LOADED.load(Relaxed) {
        refresh_system_theme_cache();
    }
    SYSTEM_LIGHT_THEME.load(Relaxed)
}

fn select_ico_frame(ico: &[u8], target: i32) -> Option<&[u8]> {
    if ico.len() < 6 {
        return None;
    }
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if count == 0 || ico.len() < 6 + count * 16 {
        return None;
    }
    let target = target.max(1);
    let mut best_ge: Option<(i32, &[u8])> = None;
    let mut largest: Option<(i32, &[u8])> = None;
    for index in 0..count {
        let entry = &ico[6 + index * 16..6 + (index + 1) * 16];
        let dim = match entry[0] {
            0 => 256,
            v => i32::from(v),
        };
        let size = u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]) as usize;
        let offset = u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]) as usize;
        let end = offset.checked_add(size)?;
        if size == 0 || end > ico.len() {
            continue;
        }
        let frame = &ico[offset..end];
        if dim >= target && best_ge.is_none_or(|(best, _)| dim < best) {
            best_ge = Some((dim, frame));
        }
        if largest.is_none_or(|(best, _)| dim > best) {
            largest = Some((dim, frame));
        }
    }
    best_ge.or(largest).map(|(_, frame)| frame)
}

fn load_ico_frame(ico: &[u8], width: i32, height: i32) -> Option<HICON> {
    let frame = select_ico_frame(ico, width.max(height))?;
    // SAFETY: The embedded ICO frame slice lives for the entire call to CreateIconFromResourceEx.
    unsafe { CreateIconFromResourceEx(frame, true, 0x0003_0000, width, height, LR_DEFAULTCOLOR) }
        .ok()
}

fn primary_monitor_dpi() -> u32 {
    // SAFETY: Read-only query of the primary monitor's effective DPI.
    unsafe {
        let monitor = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        let mut dpi_x = 0_u32;
        let mut dpi_y = 0_u32;
        if !monitor.is_invalid()
            && GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok()
            && dpi_x >= 96
        {
            return dpi_x;
        }
        96
    }
}

fn small_icon_metrics_for_dpi(dpi: u32) -> (i32, i32) {
    let eff = dpi.max(96);
    // SAFETY: Standard Win32 DPI-aware system metric query.
    unsafe {
        let w = GetSystemMetricsForDpi(SM_CXSMICON, eff);
        let h = GetSystemMetricsForDpi(SM_CYSMICON, eff);
        if w > 0 && h > 0 {
            (w, h)
        } else {
            (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON))
        }
    }
}

fn large_icon_metrics_for_dpi(dpi: u32) -> (i32, i32) {
    let eff = dpi.max(96);
    // SAFETY: Standard Win32 DPI-aware system metric query.
    unsafe {
        let w = GetSystemMetricsForDpi(SM_CXICON, eff);
        let h = GetSystemMetricsForDpi(SM_CYICON, eff);
        if w > 0 && h > 0 {
            (w, h)
        } else {
            (GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON))
        }
    }
}

fn cached_dpi_icon(kind: IconKind, ico: &[u8], w: i32, h: i32) -> Option<HICON> {
    let target = w.max(h).max(16);
    ICON_CACHE.with(|cache| {
        let mut entries = cache.borrow_mut();
        if let Some(&(_, icon)) = entries.iter().find(|&&(k, _)| k == (kind, target)) {
            return Some(icon);
        }
        let icon = load_ico_frame(ico, w, h)?;
        entries.push(((kind, target), icon));
        Some(icon)
    })
}

pub(super) fn tray_icon() -> Option<HICON> {
    let light = light_taskbar();
    let kind = if light {
        IconKind::TrayDark
    } else {
        IconKind::TrayWhite
    };
    let (w, h) = small_icon_metrics_for_dpi(primary_monitor_dpi());
    let ico = if light { TRAY_DARK_ICO } else { TRAY_WHITE_ICO };
    cached_dpi_icon(kind, ico, w, h)
}

pub(super) fn titlebar_icon_for_dpi(dpi: u32) -> Option<HICON> {
    let light_hc = high_contrast_light_caption();
    let kind = if light_hc {
        IconKind::TitlebarDark
    } else {
        IconKind::TitlebarWhite
    };
    let (w, h) = small_icon_metrics_for_dpi(dpi);
    let ico = if light_hc {
        TRAY_DARK_ICO
    } else {
        TRAY_WHITE_ICO
    };
    cached_dpi_icon(kind, ico, w, h)
}

pub(super) fn titlebar_icon() -> Option<HICON> {
    titlebar_icon_for_dpi(primary_monitor_dpi())
}

pub(super) fn app_icon_small() -> Option<HICON> {
    let (w, h) = small_icon_metrics_for_dpi(primary_monitor_dpi());
    cached_dpi_icon(IconKind::AppSmall, APP_ICO, w, h)
}

pub(super) fn app_icon_large() -> Option<HICON> {
    let (w, h) = large_icon_metrics_for_dpi(primary_monitor_dpi());
    cached_dpi_icon(IconKind::AppLarge, APP_ICO, w, h)
}

pub(super) fn release_icon() {
    ICON_CACHE.with(|cache| {
        for (_, icon) in cache.borrow_mut().drain(..) {
            // SAFETY: All windows and the shell icon have been removed before shutdown cleanup.
            let _ = unsafe { DestroyIcon(icon) };
        }
    });
}

fn build_tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: TRAY_EVENT,
        hIcon: tray_icon().unwrap_or_default(),
        ..Default::default()
    };
    let tip = if is_enabled() {
        "Vellium Text Actions".to_owned()
    } else {
        i18n::t("tray-paused-tip")
    };
    let max_tip = data.szTip.len().saturating_sub(1);
    for (target, unit) in data.szTip.iter_mut().take(max_tip).zip(tip.encode_utf16()) {
        *target = unit;
    }
    data
}

struct TrayMenuItem {
    label: Vec<u16>,
    checked: bool,
    separator: bool,
    bold: bool,
}

struct TrayMenuGdi {
    surface_brush: HBRUSH,
    pill_brush: HBRUSH,
    sep_brush: HBRUSH,
    check_pen: HPEN,
    regular_font: HFONT,
    bold_font: HFONT,
}

impl TrayMenuGdi {
    unsafe fn new(scale: f32) -> Self {
        // SAFETY: Creates session-scoped GDI brushes, pen, and fonts released cleanly in Drop.
        unsafe {
            Self {
                surface_brush: CreateSolidBrush(COLORREF(0x000E_0A0A)), // RGB(10, 10, 14) AMOLED surface
                pill_brush: CreateSolidBrush(tray_hover_colorref()),
                sep_brush: CreateSolidBrush(COLORREF(0x002E_2424)), // RGB(36, 36, 46)
                check_pen: CreatePen(
                    PS_SOLID,
                    (1.7 * scale).round().max(1.0) as i32,
                    rgb_to_colorref(effective_amoled_accent_rgb()),
                ),
                regular_font: create_tray_menu_font(scale, false),
                bold_font: create_tray_menu_font(scale, true),
            }
        }
    }

    fn font(&self, bold: bool) -> HFONT {
        if bold {
            self.bold_font
        } else {
            self.regular_font
        }
    }
}

impl Drop for TrayMenuGdi {
    fn drop(&mut self) {
        // SAFETY: Releases every owned GDI object created for this popup menu session.
        unsafe {
            for handle in [
                HGDIOBJ(self.surface_brush.0),
                HGDIOBJ(self.pill_brush.0),
                HGDIOBJ(self.sep_brush.0),
                HGDIOBJ(self.check_pen.0),
                HGDIOBJ(self.regular_font.0),
                HGDIOBJ(self.bold_font.0),
            ] {
                if !handle.is_invalid() {
                    let _ = DeleteObject(handle);
                }
            }
        }
    }
}

thread_local! {
    static TRAY_MENU_ITEMS: RefCell<Vec<TrayMenuItem>> = const { RefCell::new(Vec::new()) };
    static TRAY_MENU_GDI: RefCell<Option<TrayMenuGdi>> = const { RefCell::new(None) };
    static TRAY_MENU_SCALE: Cell<f32> = const { Cell::new(1.0) };
}

fn dpi_scale_at_point(hwnd: HWND, pt: POINT) -> f32 {
    // SAFETY: Queries effective DPI of the monitor where TrackPopupMenuEx opens.
    unsafe {
        let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut dpi_x = 0_u32;
        let mut dpi_y = 0_u32;
        if !monitor.is_invalid()
            && GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok()
            && dpi_x >= 96
        {
            return (dpi_x as f32 / 96.0).max(1.0);
        }
        let dpi = GetDpiForWindow(hwnd);
        (if dpi == 0 { 96 } else { dpi } as f32 / 96.0).max(1.0)
    }
}

fn tray_menu_dpi_scale() -> f32 {
    TRAY_MENU_SCALE.with(Cell::get).max(1.0)
}

unsafe fn create_tray_menu_font(scale: f32, bold: bool) -> HFONT {
    // SAFETY: Standard GDI logical font creation; caller deletes the returned HFONT.
    unsafe {
        CreateFontW(
            -(13.0 * scale).round() as i32,
            0,
            0,
            0,
            if bold { FW_SEMIBOLD.0 } else { FW_NORMAL.0 } as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
            w!("Segoe UI Variable"),
        )
    }
}

pub(super) unsafe fn measure_tray_item(hwnd: HWND, measure: &mut MEASUREITEMSTRUCT) -> bool {
    if measure.CtlType != ODT_MENU {
        return false;
    }
    let idx = measure.itemData;
    TRAY_MENU_ITEMS.with(|slot| {
        let items = slot.borrow();
        let Some(item) = items.get(idx) else {
            return false;
        };
        let scale = tray_menu_dpi_scale();
        if item.separator {
            measure.itemWidth = (140.0 * scale).round() as u32;
            measure.itemHeight = (9.0 * scale).round().max(5.0) as u32;
            return true;
        }
        // SAFETY: Measures text in a temporary screen DC using cached session fonts.
        unsafe {
            let dc = GetDC(Some(hwnd));
            let mut text_w = (120.0 * scale).round() as i32;
            if !dc.is_invalid() {
                let cached_font =
                    TRAY_MENU_GDI.with(|g| g.borrow().as_ref().map(|res| res.font(item.bold)));
                let (font, owned_font) = match cached_font {
                    Some(f) if !f.is_invalid() => (f, false),
                    _ => (create_tray_menu_font(scale, item.bold), true),
                };
                let old = if !font.is_invalid() {
                    SelectObject(dc, font.into())
                } else {
                    HGDIOBJ::default()
                };
                let mut sz = SIZE::default();
                let len = item.label.len().saturating_sub(1);
                if len > 0 && GetTextExtentPoint32W(dc, &item.label[..len], &mut sz).as_bool() {
                    text_w = sz.cx;
                }
                if !old.is_invalid() {
                    let _ = SelectObject(dc, old);
                }
                if owned_font && !font.is_invalid() {
                    let _ = DeleteObject(font.into());
                }
                let _ = ReleaseDC(Some(hwnd), dc);
            }
            measure.itemWidth =
                (text_w + (56.0 * scale).round() as i32).max((164.0 * scale) as i32) as u32;
            measure.itemHeight = (32.0 * scale).round().max(24.0) as u32;
        }
        true
    })
}

#[derive(Debug, PartialEq, Eq)]
struct TrayItemLayout {
    check_x: i32,
    check_flip_x: bool,
    text_left: i32,
    text_right: i32,
    align_right: bool,
}

fn tray_item_layout(
    rc_left: i32,
    rc_right: i32,
    gutter: i32,
    trail: i32,
    rtl: bool,
    dc_rtl: bool,
) -> TrayItemLayout {
    // When TrackPopupMenuEx uses TPM_LAYOUTRTL, Windows sets LAYOUT_RTL on item.hDC so rc_left
    // is already the screen-right leading edge and DT_LEFT aligns to screen-right. Never flip
    // coordinates a second time when dc_rtl is already active.
    let manual_flip = rtl && !dc_rtl;
    if manual_flip {
        TrayItemLayout {
            check_x: rc_right - gutter / 2,
            check_flip_x: false,
            text_left: rc_left + trail,
            text_right: (rc_right - gutter).max(rc_left + trail),
            align_right: true,
        }
    } else {
        TrayItemLayout {
            check_x: rc_left + gutter / 2,
            check_flip_x: dc_rtl,
            text_left: rc_left + gutter,
            text_right: (rc_right - trail).max(rc_left + gutter),
            align_right: false,
        }
    }
}

pub(super) unsafe fn draw_tray_item(item: &DRAWITEMSTRUCT) -> bool {
    if item.CtlType != ODT_MENU {
        return false;
    }
    let idx = item.itemData;
    TRAY_MENU_ITEMS.with(|slot| {
        let items = slot.borrow();
        let Some(entry) = items.get(idx) else {
            return false;
        };
        let scale = tray_menu_dpi_scale();
        let rc = item.rcItem;
        let dc = item.hDC;
        let selected = (item.itemState.0 & ODS_SELECTED.0) != 0;
        let rtl = i18n::is_rtl();
        // SAFETY: Paints strictly into Win32's WM_DRAWITEM DC reusing session-scoped GDI objects.
        unsafe {
            let dc_rtl = (GetLayout(dc) & LAYOUT_RTL.0) != 0;
            let layout = tray_item_layout(
                rc.left,
                rc.right,
                (30.0 * scale).round() as i32,
                (16.0 * scale).round() as i32,
                rtl,
                dc_rtl,
            );
            TRAY_MENU_GDI.with(|g_slot| {
                let g_ref = g_slot.borrow();
                let (surface_brush, pill_brush, sep_brush, check_pen, font) = match g_ref.as_ref() {
                    Some(res) => (
                        res.surface_brush,
                        res.pill_brush,
                        res.sep_brush,
                        res.check_pen,
                        res.font(entry.bold),
                    ),
                    None => return,
                };
                if !surface_brush.is_invalid() {
                    FillRect(dc, &rc, surface_brush);
                }
                if selected && !entry.separator && !pill_brush.is_invalid() {
                    let old_brush = SelectObject(dc, pill_brush.into());
                    let old_pen = SelectObject(dc, GetStockObject(NULL_PEN));
                    let pad_x = (4.0 * scale).round().max(2.0) as i32;
                    let pad_y = (2.0 * scale).round().max(1.0) as i32;
                    let diam = (12.0 * scale).round().max(6.0) as i32;
                    let _ = RoundRect(
                        dc,
                        rc.left + pad_x,
                        rc.top + pad_y,
                        (rc.right - pad_x + 1).max(rc.left + pad_x + 2),
                        (rc.bottom - pad_y + 1).max(rc.top + pad_y + 2),
                        diam,
                        diam,
                    );
                    if !old_pen.is_invalid() {
                        let _ = SelectObject(dc, old_pen);
                    }
                    if !old_brush.is_invalid() {
                        let _ = SelectObject(dc, old_brush);
                    }
                }
                if entry.separator {
                    let y = (rc.top + rc.bottom) / 2;
                    let pad = (10.0 * scale).round() as i32;
                    let line_rc = RECT {
                        left: rc.left + pad,
                        top: y,
                        right: (rc.right - pad).max(rc.left + pad),
                        bottom: y + 1,
                    };
                    if !sep_brush.is_invalid() {
                        FillRect(dc, &line_rc, sep_brush);
                    }
                    return;
                }
                if entry.checked && !check_pen.is_invalid() {
                    let cx = layout.check_x;
                    let cy = (rc.top + rc.bottom) / 2;
                    let dir = if layout.check_flip_x {
                        -1.0_f32
                    } else {
                        1.0_f32
                    };
                    let old_pen = SelectObject(dc, check_pen.into());
                    let s = scale * dir;
                    let _ = MoveToEx(dc, cx - (4.0 * s).round() as i32, cy, None);
                    let _ = LineTo(
                        dc,
                        cx - (1.0 * s).round() as i32,
                        cy + (3.2 * scale).round() as i32,
                    );
                    let _ = LineTo(
                        dc,
                        cx + (4.5 * s).round() as i32,
                        cy - (3.2 * scale).round() as i32,
                    );
                    let _ = SelectObject(dc, old_pen);
                }
                let old_font = if !font.is_invalid() {
                    SelectObject(dc, font.into())
                } else {
                    HGDIOBJ::default()
                };
                SetBkMode(dc, TRANSPARENT);
                SetTextColor(dc, COLORREF(0x00F7_F5F5)); // RGB(245, 245, 247)
                let mut text_rc = RECT {
                    left: layout.text_left,
                    top: rc.top,
                    right: layout.text_right,
                    bottom: rc.bottom,
                };
                let mut label = entry.label.clone();
                let text_len = label.len().saturating_sub(1);
                let mut flags = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;
                if layout.align_right {
                    flags |= DT_RIGHT;
                } else {
                    flags |= DT_LEFT;
                }
                if rtl {
                    flags |= DT_RTLREADING;
                }
                let _ = DrawTextW(dc, &mut label[..text_len], &mut text_rc, flags);
                if !old_font.is_invalid() {
                    let _ = SelectObject(dc, old_font);
                }
            });
        }
        true
    })
}

pub(super) fn show_tray_menu(hwnd: HWND) {
    const CMD_SETTINGS: usize = 1;
    const CMD_TOGGLE: usize = 2;
    const CMD_ABOUT: usize = 3;
    const CMD_EXIT: usize = 4;

    let settings_lbl = wide(&i18n::t("tray-settings"));
    let enabled_lbl = wide(&i18n::t("tray-enabled"));
    let about_lbl = wide(&i18n::t("tray-about"));
    let exit_lbl = wide(&i18n::t("tray-exit"));
    let high_contrast = crate::ui_common::high_contrast_enabled();

    // SAFETY: Creates a temporary Win32 popup menu for our notification icon and destroys it immediately.
    let command = unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            let _ = super::settings::open(hwnd);
            return;
        };
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let scale = dpi_scale_at_point(hwnd, pt);
        TRAY_MENU_SCALE.with(|slot| slot.set(scale));
        if high_contrast {
            let _ = AppendMenuW(menu, MF_STRING, CMD_SETTINGS, PCWSTR(settings_lbl.as_ptr()));
            let check_flag = if is_enabled() {
                MF_STRING | MF_CHECKED
            } else {
                MF_STRING | MF_UNCHECKED
            };
            let _ = AppendMenuW(menu, check_flag, CMD_TOGGLE, PCWSTR(enabled_lbl.as_ptr()));
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(menu, MF_STRING, CMD_ABOUT, PCWSTR(about_lbl.as_ptr()));
            let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT, PCWSTR(exit_lbl.as_ptr()));
        } else {
            let enabled_now = is_enabled();
            let mut string_labels = [
                settings_lbl.clone(),
                enabled_lbl.clone(),
                Vec::new(),
                about_lbl.clone(),
                exit_lbl.clone(),
            ];
            TRAY_MENU_ITEMS.with(|slot| {
                let mut items = slot.borrow_mut();
                items.clear();
                items.push(TrayMenuItem {
                    label: settings_lbl,
                    checked: false,
                    separator: false,
                    bold: true,
                });
                items.push(TrayMenuItem {
                    label: enabled_lbl,
                    checked: enabled_now,
                    separator: false,
                    bold: false,
                });
                items.push(TrayMenuItem {
                    label: Vec::new(),
                    checked: false,
                    separator: true,
                    bold: false,
                });
                items.push(TrayMenuItem {
                    label: about_lbl,
                    checked: false,
                    separator: false,
                    bold: false,
                });
                items.push(TrayMenuItem {
                    label: exit_lbl,
                    checked: false,
                    separator: false,
                    bold: false,
                });
            });
            let gdi = TrayMenuGdi::new(scale);
            let surface_brush = gdi.surface_brush;
            TRAY_MENU_GDI.with(|slot| *slot.borrow_mut() = Some(gdi));
            if !surface_brush.is_invalid() {
                let info = MENUINFO {
                    cbSize: size_of::<MENUINFO>() as u32,
                    fMask: MIM_BACKGROUND | MIM_STYLE,
                    dwStyle: MNS_NOCHECK,
                    hbrBack: surface_brush,
                    ..Default::default()
                };
                let _ = SetMenuInfo(menu, &info);
            }
            for (idx, (cmd_id, is_sep, checked)) in [
                (CMD_SETTINGS, false, false),
                (CMD_TOGGLE, false, enabled_now),
                (0, true, false),
                (CMD_ABOUT, false, false),
                (CMD_EXIT, false, false),
            ]
            .into_iter()
            .enumerate()
            {
                let item_info = if is_sep {
                    MENUITEMINFOW {
                        cbSize: size_of::<MENUITEMINFOW>() as u32,
                        fMask: MIIM_FTYPE | MIIM_DATA | MIIM_STATE,
                        fType: MFT_OWNERDRAW | MFT_SEPARATOR,
                        fState: MFS_DISABLED,
                        dwItemData: idx,
                        ..Default::default()
                    }
                } else {
                    MENUITEMINFOW {
                        cbSize: size_of::<MENUITEMINFOW>() as u32,
                        fMask: MIIM_ID | MIIM_FTYPE | MIIM_STRING | MIIM_DATA | MIIM_STATE,
                        fType: MFT_OWNERDRAW,
                        fState: if checked {
                            MFS_ENABLED | MFS_CHECKED
                        } else {
                            MFS_ENABLED | MFS_UNCHECKED
                        },
                        wID: cmd_id as u32,
                        dwItemData: idx,
                        dwTypeData: PWSTR(string_labels[idx].as_mut_ptr()),
                        ..Default::default()
                    }
                };
                let _ = InsertMenuItemW(menu, idx as u32, true, &item_info);
            }
        }
        let _ = SetMenuDefaultItem(menu, CMD_SETTINGS as u32, 0);

        let _ = SetForegroundWindow(hwnd);
        let mut flags = TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY;
        if i18n::is_rtl() {
            flags |= TPM_LAYOUTRTL;
        }
        let selected = TrackPopupMenuEx(menu, flags.0, pt.x, pt.y, hwnd, None);
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        TRAY_MENU_GDI.with(|slot| *slot.borrow_mut() = None);
        TRAY_MENU_ITEMS.with(|slot| slot.borrow_mut().clear());
        selected.0 as usize
    };

    match command {
        CMD_SETTINGS => {
            let _ = super::settings::open(hwnd);
        }
        CMD_TOGGLE => {
            set_enabled(hwnd, !is_enabled());
        }
        CMD_ABOUT => {
            super::about::open(hwnd);
        }
        CMD_EXIT => {
            // SAFETY: Posts WM_CLOSE to our own toolbar window for graceful shutdown.
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        _ => {}
    }
}

pub(super) fn notify_icon(hwnd: HWND, add: bool) {
    if add {
        TRAY_ICON_HWND.store(hwnd.0 as isize, Release);
    } else {
        TRAY_ICON_HWND.store(0, Release);
    }
    let data = build_tray_data(hwnd);
    // SAFETY: The structure and owned icon remain valid throughout Shell_NotifyIconW.
    unsafe {
        let _ = Shell_NotifyIconW(if add { NIM_ADD } else { NIM_DELETE }, &data);
    }
}

pub(super) fn refresh_tray_icon(hwnd: HWND) {
    let target = resolve_tray_hwnd(hwnd);
    if target.is_invalid() {
        return;
    }
    let data = build_tray_data(target);
    // SAFETY: Updates only this process's tray icon when the Windows taskbar theme changes.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

pub(super) fn hotkey_conflict_notice(hwnd: HWND) {
    show_tray_toast(hwnd, &i18n::t("toast-hotkey-conflict"), true);
}

/// Restores all defaults atomically and returns `true` when the resolved active locale
/// changed (signaling Settings to perform a controlled restart into the system default).
pub(super) fn restore_defaults(hwnd: HWND, notify_hwnd: HWND, notify_msg: u32) -> bool {
    let prev_active = i18n::active().tag;
    let mut ok = save_preferences(DEFAULTS);
    if ok {
        ENABLED.store(true, Relaxed);
    }
    // DEFAULTS already stores legacy Preference::Language = 0 and Preference::Transform = 0.
    let lang_saved = save_language_preference_inner(i18n::SYSTEM_PREF, false);
    ok &= lang_saved;
    ok &= save_transform_mask_inner(DEFAULT_TRANSFORMS_MASK, false);
    ok &= save_transform_order(default_transform_order());
    ok &= save_more_mask(DEFAULT_MORE_MASK);
    ok &= save_more_order(default_more_order());
    ok &= save_search_entries(default_search_entries());
    ok &= save_custom_translators(Vec::new());
    ok &= set_translate_service(TranslateService::Builtin(text::TranslateProvider::Google));
    ok &= set_translate_source(TRANSLATE_AUTO_TAG);
    ok &= save_translate_targets(default_translate_targets());
    ok &= set_custom_accent_rgb(None);
    ok &= set_preview_backdrop(0);
    if !ok {
        notify_save_failed(hwnd);
    }
    refresh_tray_icon(hwnd);
    if is_msix_packaged() {
        enqueue_msix_startup(MsixStartupOp::Set {
            notify_hwnd: notify_hwnd.0 as isize,
            notify_msg,
            enable: true,
        });
    } else if write_startup_entry_for_current_exe() {
        mark_startup_default_applied();
    } else {
        show_tray_toast(hwnd, &i18n::t("toast-startup-failed"), true);
    }
    lang_saved && i18n::resolve_preference(i18n::SYSTEM_PREF).tag != prev_active
}

pub(super) fn toggle_visibility(hwnd: HWND, index: usize) -> bool {
    if index >= 8 {
        return false;
    }
    let current = PREFERENCES.load(Relaxed);
    let bit = 1_u32 << index;
    let next = current ^ bit;
    if (next & 0xFF) == 0 {
        return false;
    }
    if save_preferences(next) {
        true
    } else {
        notify_save_failed(hwnd);
        false
    }
}

pub(super) fn transform_order() -> [u8; TRANSFORM_COUNT] {
    TRANSFORM_ORDER
        .lock()
        .map(|order| *order)
        .unwrap_or_else(|_| default_transform_order())
}

pub(super) fn transform_selected(transform_index: usize) -> bool {
    transform_index < TRANSFORM_COUNT
        && (TRANSFORM_MASK.load(Relaxed) & (1 << transform_index)) != 0
}

pub(super) fn selected_transform_count() -> usize {
    (TRANSFORM_MASK.load(Relaxed) & ALL_TRANSFORMS_MASK).count_ones() as usize
}

pub(super) fn selected_transforms() -> Vec<usize> {
    let mask = TRANSFORM_MASK.load(Relaxed) & ALL_TRANSFORMS_MASK;
    let order = transform_order();
    order
        .into_iter()
        .map(usize::from)
        .filter(|&idx| (mask & (1 << idx)) != 0)
        .collect()
}

pub(super) fn all_transforms_selected() -> bool {
    (TRANSFORM_MASK.load(Relaxed) & ALL_TRANSFORMS_MASK) == ALL_TRANSFORMS_MASK
}

pub(super) fn is_default_transform_order() -> bool {
    transform_order() == default_transform_order()
}

pub(super) fn toggle_transform(transform_index: usize) -> bool {
    if transform_index >= TRANSFORM_COUNT {
        return false;
    }
    let current = TRANSFORM_MASK.load(Relaxed) & ALL_TRANSFORMS_MASK;
    let bit = 1_u32 << transform_index;
    save_transform_mask(current ^ bit)
}

pub(super) fn move_transform(position: usize, delta: isize) -> Option<usize> {
    let target = position.checked_add_signed(delta)?;
    if position >= TRANSFORM_COUNT || target >= TRANSFORM_COUNT || position == target {
        return None;
    }
    let mut order = transform_order();
    order.swap(position, target);
    save_transform_order(order).then_some(target)
}

pub(super) fn select_all_transforms() -> bool {
    save_transform_mask(ALL_TRANSFORMS_MASK)
}

pub(super) fn clear_all_transforms() -> bool {
    save_transform_mask(0)
}

pub(super) fn reset_transform_order() -> bool {
    save_transform_order(default_transform_order())
}

pub(super) fn more_order() -> [u8; MORE_COUNT] {
    MORE_ORDER
        .lock()
        .map(|order| *order)
        .unwrap_or_else(|_| default_more_order())
}

pub(super) fn more_selected(more_index: usize) -> bool {
    more_index < MORE_COUNT && (MORE_MASK.load(Relaxed) & (1 << more_index)) != 0
}

pub(super) fn selected_more_count() -> usize {
    (MORE_MASK.load(Relaxed) & ALL_MORE_MASK).count_ones() as usize
}

fn with_search_entries<R>(f: impl FnOnce(&[SearchEntry]) -> R) -> R {
    if let Ok(guard) = SEARCH_ENTRIES.read()
        && let Some(entries) = guard.as_deref()
    {
        return f(entries);
    }
    let fallback = default_search_entries();
    f(&fallback)
}

pub(super) fn search_entries() -> Vec<SearchEntry> {
    with_search_entries(|entries| entries.to_vec())
}

pub(super) fn enabled_search_entries() -> Vec<SearchEntry> {
    with_search_entries(|entries| entries.iter().filter(|e| e.enabled).cloned().collect())
}

pub(super) fn enabled_search_count() -> usize {
    with_search_entries(|entries| entries.iter().filter(|e| e.enabled).count())
}

pub(super) fn all_searches_enabled() -> bool {
    with_search_entries(|entries| !entries.is_empty() && entries.iter().all(|e| e.enabled))
}

pub(super) fn search_entries_are_reset_state(entries: &[SearchEntry]) -> bool {
    let builtins = text::BUILTIN_SEARCHES;
    if entries.len() < builtins.len() {
        return false;
    }
    for (entry, expected) in entries.iter().zip(builtins.iter()) {
        let want_enabled = *expected == text::BuiltinSearch::Google;
        if entry.enabled != want_enabled || entry.kind != SearchKind::Builtin(*expected) {
            return false;
        }
    }
    entries[builtins.len()..]
        .iter()
        .all(|e| e.is_custom() && !e.enabled)
}

pub(super) fn is_default_search_entries() -> bool {
    with_search_entries(search_entries_are_reset_state)
}

fn save_search_entries(entries: Vec<SearchEntry>) -> bool {
    let serialized = serialize_search_entries(&entries);
    if !write_reg_sz(SETTINGS_KEY, w!("SearchEngines"), &serialized) {
        return false;
    }
    if let Ok(mut slot) = SEARCH_ENTRIES.write() {
        *slot = Some(entries);
    }
    true
}

pub(super) fn toggle_search_entry(position: usize) -> bool {
    let mut entries = search_entries();
    let Some(entry) = entries.get_mut(position) else {
        return false;
    };
    entry.enabled = !entry.enabled;
    save_search_entries(entries)
}

pub(super) fn toggle_all_searches() -> bool {
    let mut entries = search_entries();
    let target = !entries.iter().all(|e| e.enabled);
    for entry in &mut entries {
        entry.enabled = target;
    }
    save_search_entries(entries)
}

pub(super) fn move_search_entry(position: usize, delta: isize) -> Option<usize> {
    let mut entries = search_entries();
    let target = position.checked_add_signed(delta)?;
    if position >= entries.len() || target >= entries.len() || position == target {
        return None;
    }
    entries.swap(position, target);
    save_search_entries(entries).then_some(target)
}

pub(super) fn add_custom_search(
    name: &str,
    template: &str,
) -> std::result::Result<usize, text::CustomSearchError> {
    let valid = text::validate_custom_search(name, template)?;
    let mut entries = search_entries();
    let custom_total = entries.iter().filter(|e| e.is_custom()).count();
    if custom_total >= text::MAX_CUSTOM_SEARCHES {
        return Err(text::CustomSearchError::LimitReached);
    }
    entries.push(SearchEntry {
        kind: SearchKind::Custom {
            name: valid.name,
            template: valid.template,
        },
        enabled: true,
    });
    let new_index = entries.len() - 1;
    if !save_search_entries(entries) {
        return Err(text::CustomSearchError::SaveFailed);
    }
    Ok(new_index)
}

pub(super) fn remove_custom_search(position: usize) -> bool {
    let mut entries = search_entries();
    if !entries.get(position).is_some_and(SearchEntry::is_custom) {
        return false;
    }
    entries.remove(position);
    save_search_entries(entries)
}

pub(super) fn reset_search_entries() -> bool {
    // Restore default built-in order and Google-only default while keeping any user custom URLs
    // intact (unchecked at the end) so users don't lose typed URLs on an accidental reset.
    let custom: Vec<SearchEntry> = with_search_entries(|entries| {
        entries
            .iter()
            .filter(|e| e.is_custom())
            .cloned()
            .map(|mut e| {
                e.enabled = false;
                e
            })
            .collect()
    });
    let mut next = default_search_entries();
    next.extend(custom);
    save_search_entries(next)
}

pub(super) fn custom_translators() -> Vec<text::CustomTranslator> {
    if let Ok(guard) = CUSTOM_TRANSLATORS.read()
        && let Some(items) = guard.as_ref()
    {
        return items.clone();
    }
    Vec::new()
}

fn save_custom_translators(items: Vec<text::CustomTranslator>) -> bool {
    let serialized = serialize_custom_translators(&items);
    if !write_reg_sz(SETTINGS_KEY, w!("CustomTranslators"), &serialized) {
        return false;
    }
    if let Ok(mut slot) = CUSTOM_TRANSLATORS.write() {
        *slot = Some(items);
    }
    true
}

pub(super) fn active_translator() -> ActiveTranslator {
    let svc = TRANSLATE_SERVICE
        .read()
        .ok()
        .and_then(|g| g.clone())
        .unwrap_or(TranslateService::Builtin(text::TranslateProvider::Google));
    match svc {
        TranslateService::Builtin(p) => ActiveTranslator::Builtin(p),
        TranslateService::Custom(index) => {
            if let Ok(guard) = CUSTOM_TRANSLATORS.read()
                && let Some(item) = guard.as_ref().and_then(|list| list.get(index))
            {
                ActiveTranslator::Custom {
                    index,
                    custom: item.clone(),
                }
            } else {
                ActiveTranslator::Builtin(text::TranslateProvider::Google)
            }
        }
    }
}

pub(super) fn set_translate_service(service: TranslateService) -> bool {
    let custom_len = CUSTOM_TRANSLATORS
        .read()
        .ok()
        .and_then(|g| g.as_ref().map(Vec::len))
        .unwrap_or(0);
    if let TranslateService::Custom(idx) = service
        && idx >= custom_len
    {
        return false;
    }
    let serialized = serialize_translate_service(&service);
    if !write_reg_sz(SETTINGS_KEY, w!("TranslateProvider"), &serialized) {
        return false;
    }
    if let Ok(mut slot) = TRANSLATE_SERVICE.write() {
        *slot = Some(service);
    }
    true
}

pub(super) fn add_custom_translator(
    name: &str,
    template: &str,
) -> Result<usize, text::CustomTranslateError> {
    let valid = text::validate_custom_translate(name, template)?;
    let previous = custom_translators();
    if previous.len() >= text::MAX_CUSTOM_TRANSLATORS {
        return Err(text::CustomTranslateError::LimitReached);
    }
    let mut items = previous.clone();
    items.push(valid);
    let new_index = items.len() - 1;
    if !save_custom_translators(items) {
        return Err(text::CustomTranslateError::SaveFailed);
    }
    if !set_translate_service(TranslateService::Custom(new_index)) {
        let _ = save_custom_translators(previous);
        return Err(text::CustomTranslateError::SaveFailed);
    }
    Ok(new_index)
}

pub(super) fn remove_custom_translator(index: usize) -> bool {
    let previous = custom_translators();
    if index >= previous.len() {
        return false;
    }
    let current = active_translator().service_id();
    let mut items = previous.clone();
    items.remove(index);
    if !save_custom_translators(items) {
        return false;
    }
    let next_service = match current {
        TranslateService::Custom(active_idx) if active_idx == index => {
            Some(TranslateService::Builtin(text::TranslateProvider::Google))
        }
        TranslateService::Custom(active_idx) if active_idx > index => {
            Some(TranslateService::Custom(active_idx - 1))
        }
        _ => None,
    };
    if let Some(svc) = next_service
        && !set_translate_service(svc)
    {
        let _ = save_custom_translators(previous);
        return false;
    }
    true
}

pub(super) fn translate_source() -> &'static str {
    TRANSLATE_SOURCE
        .read()
        .ok()
        .and_then(|g| *g)
        .unwrap_or(TRANSLATE_AUTO_TAG)
}

pub(super) fn set_translate_source(tag: &str) -> bool {
    let Some(clean) = sanitize_translate_target(tag) else {
        return false;
    };
    if !write_reg_sz(SETTINGS_KEY, w!("TranslateSource"), clean) {
        return false;
    }
    if let Ok(mut slot) = TRANSLATE_SOURCE.write() {
        *slot = Some(clean);
    }
    true
}

pub(super) fn effective_translate_source() -> &'static str {
    let src = translate_source();
    let active = active_translator();
    if active.supports_source(src) {
        src
    } else {
        TRANSLATE_AUTO_TAG
    }
}

fn with_translate_targets<R>(f: impl FnOnce(&[&'static str]) -> R) -> R {
    if let Ok(guard) = TRANSLATE_TARGETS.read()
        && let Some(targets) = guard.as_deref()
    {
        return f(targets);
    }
    f(&[TRANSLATE_AUTO_TAG])
}

fn dedup_translate_targets_for_active(
    targets: &[&'static str],
    active_tag: &str,
) -> Vec<&'static str> {
    let mut out = Vec::with_capacity(targets.len());
    let mut seen_active = false;
    for &raw in targets {
        let is_active_alias = raw == TRANSLATE_AUTO_TAG || raw == active_tag;
        if is_active_alias {
            if seen_active {
                continue;
            }
            seen_active = true;
        }
        out.push(raw);
    }
    out
}

pub(super) fn translate_targets() -> Vec<&'static str> {
    let active_tag = i18n::active().tag;
    with_translate_targets(|targets| dedup_translate_targets_for_active(targets, active_tag))
}

fn save_translate_targets(targets: Vec<&'static str>) -> bool {
    let serialized = serialize_translate_targets(&targets);
    if !write_reg_sz(SETTINGS_KEY, w!("TranslateTargets"), &serialized) {
        return false;
    }
    if let Ok(mut slot) = TRANSLATE_TARGETS.write() {
        *slot = Some(targets);
    }
    true
}

pub(super) fn toggle_translate_target(tag: &str) -> bool {
    let Some(clean) = sanitize_translate_target(tag) else {
        return false;
    };
    let mut targets = translate_targets();
    if let Some(pos) = targets.iter().position(|&existing| existing == clean) {
        targets.remove(pos);
    } else {
        let resolved = resolve_translate_tag(clean);
        if !active_translator().supports(resolved) {
            return false;
        }
        let active_tag = i18n::active().tag;
        // Avoid duplicating Auto and the currently active locale at the same time so the
        // Selected (N) count always matches the effective target list when all are supported.
        let alias = if clean == TRANSLATE_AUTO_TAG {
            Some(active_tag)
        } else if clean == active_tag {
            Some(TRANSLATE_AUTO_TAG)
        } else {
            None
        };
        if let Some(alias_tag) = alias
            && let Some(pos) = targets.iter().position(|&existing| existing == alias_tag)
        {
            targets[pos] = clean;
        } else {
            targets.push(clean);
        }
    }
    save_translate_targets(targets)
}

pub(super) fn move_translate_target(tag: &str, delta: isize) -> Option<usize> {
    let mut targets = translate_targets();
    let pos = targets.iter().position(|&existing| existing == tag)?;
    let target = pos.checked_add_signed(delta)?;
    if target >= targets.len() || pos == target {
        return None;
    }
    targets.swap(pos, target);
    save_translate_targets(targets).then_some(target)
}

pub(super) fn reset_translate_config() -> bool {
    let ok_p = set_translate_service(TranslateService::Builtin(text::TranslateProvider::Google));
    let ok_s = set_translate_source(TRANSLATE_AUTO_TAG);
    let ok_t = save_translate_targets(default_translate_targets());
    ok_p && ok_s && ok_t
}

pub(super) fn is_default_translate_config() -> bool {
    active_translator().service_id() == TranslateService::Builtin(text::TranslateProvider::Google)
        && translate_source() == TRANSLATE_AUTO_TAG
        && translate_targets() == [TRANSLATE_AUTO_TAG]
}

pub(super) fn resolve_translate_tag(tag: &str) -> &'static str {
    if tag == TRANSLATE_AUTO_TAG {
        i18n::active().tag
    } else {
        i18n::SUPPORTED_LOCALES
            .iter()
            .find(|loc| loc.tag == tag)
            .map_or("en", |loc| loc.tag)
    }
}

pub(super) fn effective_translate_targets_from(
    provider: &ActiveTranslator,
    targets: &[&'static str],
) -> Vec<ResolvedTranslateTarget> {
    let active = i18n::active();
    if !provider.uses_target() {
        return vec![ResolvedTranslateTarget {
            tag: active.tag,
            autonym: active.autonym,
        }];
    }
    let mut out = Vec::with_capacity(targets.len());
    for &raw in targets {
        let loc = if raw == TRANSLATE_AUTO_TAG {
            active
        } else if let Some(found) = i18n::SUPPORTED_LOCALES.iter().find(|l| l.tag == raw) {
            found
        } else {
            continue;
        };
        if !provider.supports(loc.tag)
            || out
                .iter()
                .any(|t: &ResolvedTranslateTarget| t.tag == loc.tag)
        {
            continue;
        }
        out.push(ResolvedTranslateTarget {
            tag: loc.tag,
            autonym: loc.autonym,
        });
    }
    out
}

pub(super) fn effective_translate_targets() -> Vec<ResolvedTranslateTarget> {
    let provider = active_translator();
    with_translate_targets(|targets| effective_translate_targets_from(&provider, targets))
}

pub(super) fn effective_translate_count() -> usize {
    let provider = active_translator();
    if !provider.uses_target() {
        return 1;
    }
    let active = i18n::active().tag;
    with_translate_targets(|targets| {
        let mut seen_tags: Vec<&'static str> = Vec::with_capacity(targets.len().min(8));
        for &raw in targets {
            let resolved = if raw == TRANSLATE_AUTO_TAG {
                active
            } else {
                raw
            };
            if provider.supports(resolved) && !seen_tags.contains(&resolved) {
                seen_tags.push(resolved);
            }
        }
        seen_tags.len()
    })
}

pub(super) fn unsupported_selected_translate_count() -> usize {
    let provider = active_translator();
    if !provider.uses_target() {
        return 0;
    }
    let active_tag = i18n::active().tag;
    with_translate_targets(|targets| {
        dedup_translate_targets_for_active(targets, active_tag)
            .into_iter()
            .filter(|&raw| !provider.supports(resolve_translate_tag(raw)))
            .count()
    })
}

pub(super) fn selected_more_items() -> Vec<MoreItem> {
    let mask = MORE_MASK.load(Relaxed) & ALL_MORE_MASK;
    let order = more_order();
    order
        .into_iter()
        .map(usize::from)
        .filter(|&idx| (mask & (1 << idx)) != 0)
        .filter_map(|idx| MORE_ITEMS.get(idx).copied())
        .collect()
}

pub(super) fn all_more_selected() -> bool {
    (MORE_MASK.load(Relaxed) & ALL_MORE_MASK) == ALL_MORE_MASK
}

pub(super) fn is_default_more_order() -> bool {
    more_order() == default_more_order()
}

pub(super) fn toggle_more_item(more_index: usize) -> bool {
    if more_index >= MORE_COUNT {
        return false;
    }
    let current = MORE_MASK.load(Relaxed) & ALL_MORE_MASK;
    let bit = 1_u32 << more_index;
    save_more_mask(current ^ bit)
}

pub(super) fn move_more_item(position: usize, delta: isize) -> Option<usize> {
    let target = position.checked_add_signed(delta)?;
    if position >= MORE_COUNT || target >= MORE_COUNT || position == target {
        return None;
    }
    let mut order = more_order();
    order.swap(position, target);
    save_more_order(order).then_some(target)
}

pub(super) fn select_all_more() -> bool {
    save_more_mask(ALL_MORE_MASK)
}

pub(super) fn clear_all_more() -> bool {
    save_more_mask(0)
}

pub(super) fn reset_more_order() -> bool {
    save_more_order(default_more_order())
}

fn validate_order<const N: usize>(raw: &[u8]) -> Option<[u8; N]> {
    if raw.len() != N {
        return None;
    }
    let mut seen = [false; N];
    let mut order = [0_u8; N];
    for (slot, &val) in order.iter_mut().zip(raw.iter()) {
        let idx = usize::from(val);
        if idx >= N || seen[idx] {
            return None;
        }
        seen[idx] = true;
        *slot = val;
    }
    Some(order)
}

fn read_order<const N: usize>(value_name: PCWSTR) -> Option<[u8; N]> {
    let mut buf = [0_u8; N];
    let mut bytes = N as u32;
    // SAFETY: Registry output is bounded strictly to N bytes.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            value_name,
            RRF_RT_REG_BINARY,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    (status == ERROR_SUCCESS && bytes as usize == N)
        .then(|| validate_order::<N>(&buf))
        .flatten()
}

fn save_order<const N: usize>(value_name: PCWSTR, order: [u8; N], target: &Mutex<[u8; N]>) -> bool {
    // SAFETY: Only this application's order bytes are written under HKCU.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            value_name,
            REG_BINARY.0,
            Some(order.as_ptr().cast()),
            order.len() as u32,
        )
    };
    if status != ERROR_SUCCESS {
        return false;
    }
    if let Ok(mut slot) = target.lock() {
        *slot = order;
    }
    true
}

fn read_more_order() -> Option<[u8; MORE_COUNT]> {
    read_order::<MORE_COUNT>(w!("MoreOrder"))
}

fn save_more_mask(mask: u32) -> bool {
    let value = mask & ALL_MORE_MASK;
    // SAFETY: Only this application's More menu mask is written under HKCU.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            w!("MoreMask"),
            REG_DWORD.0,
            Some((&value as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    };
    if status != ERROR_SUCCESS {
        return false;
    }
    MORE_MASK.store(value, Relaxed);
    true
}

fn save_more_order(order: [u8; MORE_COUNT]) -> bool {
    save_order(w!("MoreOrder"), order, &MORE_ORDER)
}

fn direct_transform() -> Option<usize> {
    let mask = TRANSFORM_MASK.load(Relaxed) & ALL_TRANSFORMS_MASK;
    (mask.count_ones() == 1).then(|| mask.trailing_zeros() as usize + 1)
}

const SETTINGS_KEY: PCWSTR = w!(r"Software\Vellium\Vellium Text Actions");
const STARTUP_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const STARTUP_NAME: PCWSTR = w!("Vellium Text Actions");
const STARTUP_DEFAULT_APPLIED: PCWSTR = w!("StartupDefaultApplied");

fn should_apply_default_startup(applied_flag: Option<u32>, has_entry: bool) -> bool {
    applied_flag.is_none() && !has_entry
}

fn mark_startup_default_applied() {
    let applied = 1_u32;
    // SAFETY: Writes strictly one DWORD flag under this application's HKCU settings key.
    unsafe {
        let _ = RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            STARTUP_DEFAULT_APPLIED,
            REG_DWORD.0,
            Some((&applied as *const u32).cast()),
            size_of::<u32>() as u32,
        );
    }
}

fn write_startup_entry_for_current_exe() -> bool {
    use std::os::windows::ffi::OsStrExt;
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let path: Vec<_> = [u16::from(b'"')]
        .into_iter()
        .chain(exe.as_os_str().encode_wide())
        .chain("\" --background".encode_utf16())
        .chain([0])
        .collect();
    // SAFETY: Writes strictly this application's per-user Run entry under HKCU.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            STARTUP_KEY,
            STARTUP_NAME,
            REG_SZ.0,
            Some(path.as_ptr().cast()),
            (path.len() * size_of::<u16>()) as u32,
        ) == ERROR_SUCCESS
    }
}

pub(super) fn ensure_default_startup() {
    if is_msix_packaged() {
        refresh_msix_startup_async(HWND::default(), 0);
        return;
    }
    let applied = read_dword(SETTINGS_KEY, STARTUP_DEFAULT_APPLIED);
    if applied.is_none() {
        let ok = if should_apply_default_startup(applied, has_startup_entry()) {
            write_startup_entry_for_current_exe()
        } else {
            true
        };
        if ok {
            mark_startup_default_applied();
        }
    }
}

pub(super) fn load_settings() {
    if let Some(value) = read_dword(SETTINGS_KEY, w!("Preferences")) {
        let migrated = migrate_preferences(value);
        PREFERENCES.store(migrated, Relaxed);
        ENABLED.store((migrated & DISABLED_BIT) == 0, Relaxed);
    } else if let Some(value @ 0..=2) = read_dword(SETTINGS_KEY, w!("Theme")) {
        let migrated = migrate_preferences(DEFAULTS | (value << 8));
        PREFERENCES.store(migrated, Relaxed);
        ENABLED.store(true, Relaxed);
    }
    let mask = match read_dword(SETTINGS_KEY, w!("TransformMask")) {
        Some(raw) => raw & ALL_TRANSFORMS_MASK,
        None => match Preference::Transform.get() {
            k if (1..=TRANSFORM_COUNT).contains(&k) => 1_u32 << (k - 1),
            _ => DEFAULT_TRANSFORMS_MASK,
        },
    };
    TRANSFORM_MASK.store(mask, Relaxed);
    if let Some(order) = read_transform_order()
        && let Ok(mut slot) = TRANSFORM_ORDER.lock()
    {
        *slot = order;
    }
    let more_mask = read_dword(SETTINGS_KEY, w!("MoreMask"))
        .map_or(DEFAULT_MORE_MASK, |raw| raw & ALL_MORE_MASK);
    MORE_MASK.store(more_mask, Relaxed);
    if let Some(order) = read_more_order()
        && let Ok(mut slot) = MORE_ORDER.lock()
    {
        *slot = order;
    }
    if let Some(backdrop) = read_dword(SETTINGS_KEY, w!("PreviewBackdrop")) {
        PREVIEW_BACKDROP.store(backdrop.min((PREVIEW_BACKDROP_COUNT - 1) as u32), Relaxed);
    }
    let stored_accent = read_dword(SETTINGS_KEY, w!("AccentColor"))
        .and_then(decode_accent)
        .map(Some)
        .unwrap_or(None);
    ACCENT_COLOR.store(encode_accent(stored_accent), Relaxed);
    // Resolve persisted BCP-47 language tag (falling back cleanly to legacy DWORD bits on first
    // upgrade), then initialize strictly the ONE active locale in the central Fluent engine.
    let stored_lang = read_reg_sz(SETTINGS_KEY, w!("Language"))
        .map(|raw| i18n::sanitize_preference(&raw))
        .unwrap_or_else(|| match Preference::Language.get() {
            1 => "tr",
            2 => "en",
            _ => i18n::SYSTEM_PREF,
        });
    if let Ok(mut guard) = LANGUAGE_PREF.write() {
        *guard = stored_lang.to_owned();
    }
    let _ = i18n::init_for_preference(stored_lang);
    refresh_system_theme_cache();
    let loaded_search = read_reg_sz_bounded(SETTINGS_KEY, w!("SearchEngines"), 8192)
        .map(|raw| parse_search_entries(&raw))
        .unwrap_or_else(|| legacy_search_entries(Preference::Search.get()));
    if let Ok(mut slot) = SEARCH_ENTRIES.write() {
        *slot = Some(loaded_search);
    }
    let (legacy_provider, legacy_targets) = legacy_translate_config(Preference::Translation.get());
    let loaded_customs = read_reg_sz_bounded(SETTINGS_KEY, w!("CustomTranslators"), 8192)
        .map(|raw| parse_custom_translators(&raw))
        .unwrap_or_default();
    let custom_len = loaded_customs.len();
    if let Ok(mut slot) = CUSTOM_TRANSLATORS.write() {
        *slot = Some(loaded_customs);
    }
    let loaded_service = read_reg_sz(SETTINGS_KEY, w!("TranslateProvider"))
        .and_then(|raw| parse_translate_service(&raw, custom_len))
        .unwrap_or(TranslateService::Builtin(legacy_provider));
    if let Ok(mut slot) = TRANSLATE_SERVICE.write() {
        *slot = Some(loaded_service);
    }
    let loaded_source = read_reg_sz(SETTINGS_KEY, w!("TranslateSource"))
        .and_then(|raw| sanitize_translate_target(&raw))
        .unwrap_or(TRANSLATE_AUTO_TAG);
    if let Ok(mut slot) = TRANSLATE_SOURCE.write() {
        *slot = Some(loaded_source);
    }
    let loaded_targets = read_reg_sz_bounded(SETTINGS_KEY, w!("TranslateTargets"), 4096)
        .map(|raw| parse_translate_targets(&raw))
        .unwrap_or(legacy_targets);
    if let Ok(mut slot) = TRANSLATE_TARGETS.write() {
        *slot = Some(loaded_targets);
    }
}

fn write_reg_sz(key: PCWSTR, name: PCWSTR, value: &str) -> bool {
    let encoded = wide(value);
    // SAFETY: Writes strictly one bounded REG_SZ preference under this app's HKCU settings key.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            REG_SZ.0,
            Some(encoded.as_ptr().cast()),
            (encoded.len() * size_of::<u16>()) as u32,
        ) == ERROR_SUCCESS
    }
}

fn read_reg_sz(key: PCWSTR, name: PCWSTR) -> Option<String> {
    read_reg_sz_bounded(key, name, 512)
}

fn read_reg_sz_bounded(key: PCWSTR, name: PCWSTR, max_bytes: u32) -> Option<String> {
    let mut bytes = 0_u32;
    // SAFETY: Queries size first, then reads one bounded REG_SZ value from HKCU.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut bytes),
        )
    };
    if status != ERROR_SUCCESS || !(2..=max_bytes).contains(&bytes) {
        return None;
    }
    let mut buf = vec![0_u16; (bytes as usize).div_ceil(2)];
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

fn read_transform_order() -> Option<[u8; TRANSFORM_COUNT]> {
    read_order::<TRANSFORM_COUNT>(w!("TransformOrder"))
}

fn save_transform_mask(mask: u32) -> bool {
    save_transform_mask_inner(mask, true)
}

fn save_transform_mask_inner(mask: u32, sync_legacy_pref: bool) -> bool {
    let value = mask & ALL_TRANSFORMS_MASK;
    // SAFETY: Only this application's transform selection mask is written to HKCU.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            w!("TransformMask"),
            REG_DWORD.0,
            Some((&value as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    };
    if status != ERROR_SUCCESS {
        return false;
    }
    TRANSFORM_MASK.store(value, Relaxed);
    if sync_legacy_pref {
        // Keep legacy single-choice preference synced when exactly one transform is active.
        let legacy = if value.count_ones() == 1 {
            value.trailing_zeros() as usize + 1
        } else {
            0
        };
        let _ = Preference::Transform.set(legacy);
    }
    true
}

fn save_transform_order(order: [u8; TRANSFORM_COUNT]) -> bool {
    save_order(w!("TransformOrder"), order, &TRANSFORM_ORDER)
}

fn migrate_preferences(value: u32) -> u32 {
    const OLD_THEME: u32 = 3 << 8;
    const THEME: u32 = 7 << 26;
    const LANGUAGE_MASK: u32 = 3 << 10;
    const CONTENT_MASK: u32 = 3 << 13;
    const SIZE_MASK: u32 = (3 << 15) | (1 << 29);
    let legacy = (value & OLD_THEME) >> 8;
    let current = (value & THEME) >> 26;
    let theme = match (current, legacy) {
        (0, 1..=2) => legacy,
        (1..=5, _) => current,
        _ => 0,
    };
    let mut cleaned = (value & !(OLD_THEME | THEME)) | (theme << 26);
    if (cleaned & 0xFF) == 0 {
        cleaned |= DEFAULTS;
    }
    if ((cleaned & LANGUAGE_MASK) >> 10) > 2 {
        cleaned &= !LANGUAGE_MASK;
    }
    if ((cleaned & CONTENT_MASK) >> 13) > 2 {
        cleaned &= !CONTENT_MASK;
    }
    let size = (((cleaned >> 29) & 1) << 2) | ((cleaned >> 15) & 3);
    if size > 4 {
        cleaned &= !SIZE_MASK;
    }
    cleaned
}

fn read_dword(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let mut value = 0_u32;
    let mut bytes = size_of::<u32>() as u32;
    // SAFETY: Registry output is confined to one correctly sized DWORD.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut bytes),
        )
    };
    (status == ERROR_SUCCESS && bytes == size_of::<u32>() as u32).then_some(value)
}

fn save_preferences(value: u32) -> bool {
    // SAFETY: Only this application's settings value is written after a menu choice.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            w!("Preferences"),
            REG_DWORD.0,
            Some((&value as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    };
    if status == ERROR_SUCCESS {
        PREFERENCES.store(value, Relaxed);
        true
    } else {
        false
    }
}

fn enqueue_msix_startup(op: MsixStartupOp) {
    let should_spawn = {
        let Ok(mut q) = MSIX_STARTUP_QUEUE.lock() else {
            return;
        };
        q.enqueue(op)
    };
    if !should_spawn {
        return;
    }
    struct RunningGuard {
        armed: bool,
    }
    impl Drop for RunningGuard {
        fn drop(&mut self) {
            if !self.armed {
                return;
            }
            let mut q = MSIX_STARTUP_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            q.running = false;
            MSIX_STARTUP_IDLE.notify_all();
        }
    }
    let spawned = std::thread::Builder::new()
        .name("msix-startup".into())
        .spawn(move || {
            // Keep `q.running = true` across CoUninitialize and atomically check-and-release
            // under a single lock hold before exit so no enqueued item can ever be stranded.
            let mut guard = RunningGuard { armed: true };
            loop {
                // SAFETY: Dedicated MTA background thread so WinRT StartupTask never blocks WH_MOUSE_LL on the UI thread.
                let init = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
                loop {
                    let next = {
                        let Ok(mut q) = MSIX_STARTUP_QUEUE.lock() else {
                            break;
                        };
                        match q.pending.take() {
                            Some(op) => op,
                            None => break,
                        }
                    };
                    match next {
                        MsixStartupOp::Refresh {
                            notify_hwnd,
                            notify_msg,
                        } => {
                            let state = StartupTask::GetAsync(h!("VelliumTextActionsStartup"))
                                .ok()
                                .and_then(|op| op.join().ok())
                                .and_then(|task| task.State().ok());
                            let enabled = matches!(
                                state,
                                Some(StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy)
                            );
                            MSIX_STARTUP_ENABLED.store(enabled, Relaxed);
                            post_msix_startup_sync(notify_hwnd, notify_msg, 0);
                        }
                        MsixStartupOp::Set {
                            notify_hwnd,
                            notify_msg,
                            enable,
                        } => {
                            let result = (|| -> Option<StartupTaskState> {
                                let task = StartupTask::GetAsync(h!("VelliumTextActionsStartup"))
                                    .ok()?
                                    .join()
                                    .ok()?;
                                if enable {
                                    task.RequestEnableAsync().ok()?.join().ok()
                                } else {
                                    let _ = task.Disable();
                                    task.State().ok()
                                }
                            })();
                            let now_enabled = matches!(
                                result,
                                Some(StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy)
                            );
                            MSIX_STARTUP_ENABLED.store(now_enabled, Relaxed);
                            let open_settings_uri = match result {
                                Some(
                                    StartupTaskState::DisabledByUser
                                    | StartupTaskState::DisabledByPolicy,
                                ) if enable => 1_usize,
                                None if enable => 1_usize,
                                _ => 0_usize,
                            };
                            post_msix_startup_sync(notify_hwnd, notify_msg, open_settings_uri);
                        }
                    }
                }
                if init {
                    // SAFETY: Matches CoInitializeEx on this background thread.
                    unsafe { CoUninitialize() };
                }
                let mut q = MSIX_STARTUP_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
                if q.try_finish() {
                    MSIX_STARTUP_IDLE.notify_all();
                    guard.armed = false;
                    break;
                }
            }
        });
    if spawned.is_err() {
        let mut q = MSIX_STARTUP_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
        q.running = false;
        MSIX_STARTUP_IDLE.notify_all();
    }
}

pub(super) fn wait_msix_startup_idle(timeout: Duration) {
    let Ok(mut guard) = MSIX_STARTUP_QUEUE.lock() else {
        return;
    };
    let deadline = Instant::now() + timeout;
    while guard.running {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        let Ok((next, _)) = MSIX_STARTUP_IDLE.wait_timeout(guard, remaining) else {
            break;
        };
        guard = next;
    }
}

fn post_msix_startup_sync(target: isize, notify_msg: u32, open_settings_uri: usize) {
    if target != 0 && notify_msg != 0 {
        // SAFETY: Posts a non-blocking refresh notification to our Settings HWND if still alive.
        unsafe {
            let hwnd = HWND(target as _);
            if IsWindow(Some(hwnd)).as_bool() {
                let _ = PostMessageW(Some(hwnd), notify_msg, WPARAM(open_settings_uri), LPARAM(0));
            }
        }
    }
}

pub(super) fn refresh_msix_startup_async(notify_hwnd: HWND, notify_msg: u32) {
    if !is_msix_packaged() {
        return;
    }
    enqueue_msix_startup(MsixStartupOp::Refresh {
        notify_hwnd: notify_hwnd.0 as isize,
        notify_msg,
    });
}

pub(super) fn open_windows_startup_settings(hwnd: HWND) {
    let uri = wide("ms-settings:startupapps");
    // SAFETY: Fixed Windows Settings URI for Startup Apps.
    let _ = unsafe {
        ShellExecuteW(
            Some(hwnd),
            w!("open"),
            PCWSTR(uri.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
}

pub(super) fn has_startup_entry() -> bool {
    if is_msix_packaged() {
        return MSIX_STARTUP_ENABLED.load(Relaxed);
    }
    let mut bytes = 0;
    // SAFETY: Only the size of this app's startup value is queried.
    (unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            STARTUP_KEY,
            STARTUP_NAME,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut bytes),
        )
    }) == ERROR_SUCCESS
}

pub(super) fn toggle_startup_async(hwnd: HWND, notify_hwnd: HWND, notify_msg: u32, enabled: bool) {
    if is_msix_packaged() {
        enqueue_msix_startup(MsixStartupOp::Set {
            notify_hwnd: notify_hwnd.0 as isize,
            notify_msg,
            enable: !enabled,
        });
        return;
    }
    toggle_startup_unpackaged(hwnd, enabled);
}

fn toggle_startup_unpackaged(hwnd: HWND, enabled: bool) {
    // SAFETY: Only this application's per-user value is touched, on a menu click.
    let success = if enabled {
        let status = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, STARTUP_KEY, STARTUP_NAME) };
        status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND
    } else {
        write_startup_entry_for_current_exe()
    };
    if success {
        mark_startup_default_applied();
    } else {
        show_tray_toast(hwnd, &i18n::t("toast-startup-failed"), true);
    }
}

fn apply_text_result(hwnd: HWND, selection: Selection, result: &str) {
    if result.contains('\0') {
        return;
    }
    let data: Vec<_> = result.encode_utf16().collect();
    if selection.editable && result.is_empty() {
        if let Some(requests) = REQUESTS.get() {
            let _ = requests.try_send(Request::Edit(
                super::Action::Delete,
                selection,
                Instant::now(),
            ));
        }
    } else if selection.editable && data.len() <= 4096 && !result.chars().any(char::is_control) {
        let received = REQUESTS.get().is_some_and(|requests| {
            requests
                .try_send(Request::Replace(selection, data.clone(), Instant::now()))
                .is_ok()
        });
        if !received {
            // SAFETY: Falls back to copying the user-requested result when worker queue is full.
            replacement_feedback(hwnd, unsafe { copy(hwnd, &data) });
        }
    } else {
        // SAFETY: Copies the user-requested result when the target is read-only or multiline.
        replacement_feedback(hwnd, unsafe { copy(hwnd, &data) });
    }
}

pub(super) fn toolbar_menu(hwnd: HWND, kind: usize, selection: Selection, selected: Option<usize>) {
    let Ok(text) = String::from_utf16(&selection.text) else {
        return;
    };
    match kind {
        1 => {
            let enabled = enabled_search_entries();
            let entry = selected
                .and_then(|id| id.checked_sub(1))
                .and_then(|idx| enabled.get(idx))
                .or_else(|| enabled.first());
            if let Some(entry) = entry
                && let Some(url) = entry.build_url(&text, i18n::active().tag)
            {
                open_browser(hwnd, &url);
            }
        }
        2 => {
            let active = active_translator();
            let source = effective_translate_source();
            let targets = effective_translate_targets();
            let target = selected
                .and_then(|id| id.checked_sub(1))
                .and_then(|idx| targets.get(idx))
                .or_else(|| targets.first());
            if let Some(target) = target
                && let Some(url) = active.url(source, target.tag, &text)
            {
                open_browser(hwnd, &url);
            }
        }
        3 => {
            let choice = selected.unwrap_or_else(|| direct_transform().unwrap_or(0));
            if let Some(&(operation, _, _)) =
                choice.checked_sub(1).and_then(|i| text::TRANSFORMS.get(i))
                && let Some(result) = text::transform(operation, &text, i18n::is_turkish_casing())
            {
                apply_text_result(hwnd, selection, &result);
            }
        }
        4 => match selected.unwrap_or(0) {
            1 => {
                if let Some(link) = safe_link(&text) {
                    open_browser(hwnd, link);
                }
            }
            2 => {
                // SAFETY: The user explicitly chose to copy the selected text.
                let copied = unsafe { copy(hwnd, &selection.text) };
                let key = if copied {
                    "toast-plain-copied"
                } else {
                    "toast-plain-failed"
                };
                show_tray_toast(hwnd, &i18n::t(key), !copied);
            }
            3 => {
                let active = active_translator();
                let source = effective_translate_source();
                if let Some(target) = effective_translate_targets().first()
                    && let Some(url) = active.url(source, target.tag, &text)
                {
                    open_browser(hwnd, &url);
                }
            }
            6 => {
                if let Some(entry) = enabled_search_entries().first()
                    && let Some(url) = entry.build_url(&text, i18n::active().tag)
                {
                    open_browser(hwnd, &url);
                }
            }
            7 => {
                let _ = super::settings::open(hwnd);
            }
            8 => {
                // SAFETY: Distinguishes empty vs plain text vs non-text/locked/oversized clipboard
                // so AppendClipboard never silently destroys images, files, or >4 MB clipboard data.
                let read = unsafe { super::read_clipboard_text_status(hwnd) };
                let existing = match read {
                    super::ClipboardReadResult::Empty => Vec::new(),
                    super::ClipboardReadResult::Text(buf) => buf,
                    super::ClipboardReadResult::BusyOrUnsupported => {
                        show_tray_toast(hwnd, &i18n::t("toast-plain-failed"), true);
                        return;
                    }
                };
                let needed = if existing.is_empty() {
                    selection.text.len()
                } else {
                    existing
                        .len()
                        .saturating_add(selection.text.len())
                        .saturating_add(2)
                };
                if needed > 2_097_152 {
                    show_tray_toast(hwnd, &i18n::t("toast-plain-failed"), true);
                    return;
                }
                let mut combined = Vec::with_capacity(needed);
                if !existing.is_empty() {
                    combined.extend_from_slice(&existing);
                    combined.push(b'\r' as u16);
                    combined.push(b'\n' as u16);
                }
                combined.extend_from_slice(&selection.text);
                // SAFETY: Writes combined plain text to clipboard on explicit user request.
                let copied = unsafe { copy(hwnd, &combined) };
                let key = if copied {
                    "toast-appended-copied"
                } else {
                    "toast-plain-failed"
                };
                show_tray_toast(hwnd, &i18n::t(key), !copied);
            }
            9 => {
                if let Some(result) = text::eval_quick_calc(&text) {
                    apply_text_result(hwnd, selection, &result);
                }
            }
            10 => {
                if let Some(email) = text::safe_email(&text) {
                    let uri = format!("mailto:{email}");
                    open_external(hwnd, &uri);
                }
            }
            11 => {
                let wrapped = text::wrap_in_quotes(&text);
                apply_text_result(hwnd, selection, &wrapped);
            }
            12 => {
                let wrapped = text::wrap_in_code(&text);
                apply_text_result(hwnd, selection, &wrapped);
            }
            _ => {}
        },
        _ => {}
    }
}

pub(super) fn panel_items(
    kind: usize,
    selection: &Selection,
    radial: bool,
) -> Vec<(usize, String)> {
    if kind == 1 {
        let enabled = enabled_search_entries();
        if enabled.len() <= 1 {
            return Vec::new();
        }
        return enabled
            .into_iter()
            .enumerate()
            .map(|(idx, entry)| (idx + 1, entry.label().to_owned()))
            .collect();
    }
    if kind == 2 {
        let targets = effective_translate_targets();
        if targets.len() <= 1 {
            return Vec::new();
        }
        return targets
            .into_iter()
            .enumerate()
            .map(|(idx, target)| (idx + 1, target.autonym.to_owned()))
            .collect();
    }
    if kind == 3 {
        let selected = selected_transforms();
        if selected.len() <= 1 {
            return Vec::new();
        }
        return selected
            .into_iter()
            .filter_map(|index| {
                text::TRANSFORMS.get(index)?;
                Some((index + 1, text::transform_label(index)))
            })
            .collect();
    }
    if kind != 4 {
        return Vec::new();
    }
    let text = String::from_utf16_lossy(&selection.text);
    build_more_panel_items(
        &text,
        &selected_more_items(),
        selected_transform_count(),
        enabled_search_count(),
        effective_translate_count(),
        radial,
    )
}

fn build_more_panel_items(
    text: &str,
    configured: &[MoreItem],
    transform_count: usize,
    search_count: usize,
    translate_count: usize,
    radial: bool,
) -> Vec<(usize, String)> {
    let words = text.split_whitespace().count();
    let chars = text.chars().count();
    let lines = text.lines().count();
    let stat_args = [
        ("words", FluentValue::from(words)),
        ("chars", FluentValue::from(chars)),
        ("lines", FluentValue::from(lines)),
    ];
    let mut items = Vec::with_capacity(configured.len());
    for &entry in configured {
        match entry {
            MoreItem::PlainCopy => items.push((
                2,
                i18n::t(if radial {
                    "panel-copy-plain-radial"
                } else {
                    "panel-copy-plain"
                }),
            )),
            MoreItem::AppendClipboard => items.push((
                8,
                i18n::t(if radial {
                    "panel-append-clipboard-radial"
                } else {
                    "panel-append-clipboard"
                }),
            )),
            MoreItem::QuickCalc => {
                if let Some(result) = text::eval_quick_calc(text) {
                    items.push((9, format!("= {result}")));
                }
            }
            MoreItem::OpenLink => {
                if safe_link(text).is_some() {
                    items.push((
                        1,
                        i18n::t(if radial {
                            "panel-open-link-radial"
                        } else {
                            "panel-open-link"
                        }),
                    ));
                }
            }
            MoreItem::SendEmail => {
                if text::safe_email(text).is_some() {
                    items.push((
                        10,
                        i18n::t(if radial {
                            "panel-send-email-radial"
                        } else {
                            "panel-send-email"
                        }),
                    ));
                }
            }
            MoreItem::WrapQuotes => items.push((
                11,
                i18n::t(if radial {
                    "panel-wrap-quotes-radial"
                } else {
                    "panel-wrap-quotes"
                }),
            )),
            MoreItem::WrapCode => items.push((
                12,
                i18n::t(if radial {
                    "panel-wrap-code-radial"
                } else {
                    "panel-wrap-code"
                }),
            )),
            MoreItem::Transform => {
                if transform_count > 1 {
                    items.push((5, i18n::t("panel-transform-more")));
                } else if transform_count == 1 {
                    items.push((5, i18n::t("action-transform")));
                }
            }
            MoreItem::Translate => {
                if translate_count > 1 {
                    items.push((3, format!("{} ›", i18n::t("action-translate"))));
                } else if translate_count == 1 {
                    items.push((3, i18n::t("action-translate")));
                }
            }
            MoreItem::Search => {
                if search_count > 1 {
                    items.push((6, format!("{} ›", i18n::t("action-search"))));
                } else if search_count == 1 {
                    items.push((6, i18n::t("action-search")));
                }
            }
            MoreItem::Stats => items.push((
                0,
                i18n::t_args(
                    if radial {
                        "panel-stats-radial"
                    } else {
                        "panel-stats"
                    },
                    &stat_args,
                ),
            )),
            MoreItem::Settings => items.push((7, i18n::t("panel-settings"))),
        }
    }
    items
}

fn safe_link(text: &str) -> Option<&str> {
    let value = text.trim();
    let bytes = value.as_bytes();
    let rest = if bytes
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"https://"))
    {
        &value[8..]
    } else if bytes
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"http://"))
    {
        &value[7..]
    } else {
        return None;
    };
    let authority = rest.split(['/', '?', '#']).next()?;
    (text::is_valid_http_authority(authority)
        && value.len() <= 2000
        && !value.contains(['\\', '"', '\'', '<', '>'])
        && !value.chars().any(|c| c.is_whitespace() || c.is_control()))
    .then_some(value)
}

pub(super) fn open_external(hwnd: HWND, url: &str) {
    if !url.starts_with("https://") && !url.starts_with("mailto:") {
        return;
    }
    if url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return;
    }
    open_browser(hwnd, url);
}

fn open_browser(hwnd: HWND, url: &str) {
    let url = wide(url);
    // SAFETY: Only fixed HTTPS endpoints or a validated HTTP(S) URL reach the shell. No command or parameters are passed.
    let _ = unsafe {
        ShellExecuteW(
            Some(hwnd),
            w!("open"),
            PCWSTR(url.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_loads_all_embedded_multi_dpi_icons() {
        assert!(tray_icon().is_some());
        assert!(titlebar_icon().is_some());
        let icon_96_a = titlebar_icon_for_dpi(96);
        let icon_192_a = titlebar_icon_for_dpi(192);
        let icon_96_b = titlebar_icon_for_dpi(96);
        let icon_192_b = titlebar_icon_for_dpi(192);
        assert!(icon_96_a.is_some() && icon_96_a == icon_96_b);
        assert!(icon_192_a.is_some() && icon_192_a == icon_192_b);
        assert!(app_icon_small().is_some());
        assert!(app_icon_large().is_some());
        for size in [16, 20, 24, 32, 48, 64] {
            for ico in [TRAY_WHITE_ICO, TRAY_DARK_ICO, APP_ICO] {
                let icon = load_ico_frame(ico, size, size);
                assert!(icon.is_some(), "failed to load icon frame for size {size}");
                // SAFETY: Owned HICON returned by CreateIconFromResourceEx.
                let _ = unsafe { DestroyIcon(icon.unwrap()) };
            }
        }
        release_icon();
    }

    #[test]
    fn theme_migration_preserves_legacy_preferences_and_defaults_to_glass() {
        let layout = 1 << 12;
        assert_eq!(migrate_preferences(DEFAULTS), DEFAULTS);
        assert_eq!(
            migrate_preferences(DEFAULTS | layout | (2 << 8)),
            DEFAULTS | layout | (2 << 26)
        );
        assert_eq!(
            migrate_preferences(DEFAULTS | (4 << 26)),
            DEFAULTS | (4 << 26)
        );
        assert_eq!(
            migrate_preferences(DEFAULTS | (5 << 26)),
            DEFAULTS | (5 << 26)
        );
        assert_eq!(migrate_preferences(DEFAULTS | (7 << 26)), DEFAULTS);
    }

    #[test]
    fn layout_preference_packs_four_layouts_without_disturbing_neighbors() {
        let base = DEFAULTS | (5 << 26) | (2 << 13) | (1 << 29) | DISABLED_BIT;
        for (raw, expected) in [
            (0_u32, ToolbarLayout::Horizontal),
            (1_u32, ToolbarLayout::Radial),
            (2_u32, ToolbarLayout::VerticalList),
            (3_u32, ToolbarLayout::VerticalStack),
        ] {
            let cleared = base & !((1 << 12) | (1 << 31));
            let packed = cleared | ((raw & 1) << 12) | (((raw >> 1) & 1) << 31);
            let decoded = (((packed >> 31) & 1) << 1) | ((packed >> 12) & 1);
            assert_eq!(decoded, raw);
            assert_eq!(ToolbarLayout::from_pref(decoded as usize), expected);
            assert_eq!((packed >> 26) & 7, 5);
            assert_eq!((packed >> 13) & 3, 2);
            assert_eq!((packed >> 29) & 1, 1);
            assert_ne!(packed & DISABLED_BIT, 0);
            assert_eq!(migrate_preferences(packed), packed);
        }
    }

    #[test]
    fn size_preference_packs_five_presets_without_disturbing_neighbors() {
        let base = DEFAULTS | (4 << 26) | (1 << 12) | (2 << 13) | (3 << 17);
        for size in 0..=4_u32 {
            let cleared = base & !((3 << 15) | (1 << 29));
            let packed = cleared | ((size & 3) << 15) | (((size >> 2) & 1) << 29);
            let decoded = (((packed >> 29) & 1) << 2) | ((packed >> 15) & 3);
            assert_eq!(decoded, size);
            assert_eq!((packed >> 26) & 7, 4);
            assert_eq!((packed >> 12) & 1, 1);
            assert_eq!((packed >> 13) & 3, 2);
            assert_eq!((packed >> 17) & 3, 3);
            assert_eq!(migrate_preferences(packed), packed);
        }
    }

    #[test]
    fn transform_order_validation_rejects_duplicates_and_out_of_range() {
        let default = default_transform_order();
        assert_eq!(validate_order::<TRANSFORM_COUNT>(&default), Some(default));
        let mut swapped = default;
        swapped.swap(0, 2);
        assert_eq!(validate_order::<TRANSFORM_COUNT>(&swapped), Some(swapped));
        let mut dup = default;
        dup[1] = 0;
        assert_eq!(validate_order::<TRANSFORM_COUNT>(&dup), None);
        assert_eq!(validate_order::<TRANSFORM_COUNT>(&default[..5]), None);
    }

    #[test]
    fn disabled_bit_and_visibility_guard_preserve_neighbors() {
        let with_disabled = DEFAULTS | (4 << 26) | (1 << 29) | DISABLED_BIT;
        assert_eq!(migrate_preferences(with_disabled), with_disabled);
        assert_ne!(with_disabled & DISABLED_BIT, 0);
        assert_eq!((with_disabled >> 26) & 7, 4);
        assert_eq!((with_disabled >> 29) & 1, 1);

        let only_copy = 1_u32 << 1;
        assert_eq!((only_copy ^ (1 << 1)) & 0xFF, 0);
    }

    #[test]
    fn migrate_preferences_clamps_corrupted_fields_and_empty_visibility() {
        // Out-of-range language (3), content (3), size (5..=7), theme (6), and zero visibility.
        let corrupt = (3 << 10) | (3 << 13) | (1 << 15) | (1 << 29) | (6 << 26);
        let cleaned = migrate_preferences(corrupt);
        assert_eq!(cleaned & 0xFF, DEFAULTS);
        assert_eq!((cleaned >> 10) & 3, 0);
        assert_eq!((cleaned >> 13) & 3, 0);
        assert_eq!((((cleaned >> 29) & 1) << 2) | ((cleaned >> 15) & 3), 0);
        assert_eq!((cleaned >> 26) & 7, 0);
        assert!(!toggle_visibility(HWND::default(), 8));
        assert!(!toggle_visibility(HWND::default(), 26));
    }

    #[test]
    fn links_accept_only_http_with_no_credentials_or_control_characters() {
        assert!(safe_link("https://example.org/path?q=test").is_some());
        assert!(safe_link("HTTPS://example.org:443/path").is_some());
        assert!(safe_link("Http://example.com:8080/test").is_some());
        assert!(safe_link("file:///C:/example.txt").is_none());
        assert!(safe_link("https://user@example.org/").is_none());
        assert!(safe_link("https://example.org/\r\ntest").is_none());
        assert!(safe_link("https://.").is_none());
        assert!(safe_link("https://foo..bar/").is_none());
        assert!(safe_link("https://example.org:0/").is_none());
        assert!(safe_link("https://example.org/<tag>").is_none());
        // Multi-byte UTF-8 characters spanning byte index 7 or 8 must never panic.
        for sample in [
            "izmir ılık güneş",
            "merhaba ş",
            "مرحبا بكم",
            "こんにちは世界",
            "hello 😀 world",
            "über ß café",
            "aaaaaaağ",
            "aaaaaaı",
        ] {
            assert!(
                safe_link(sample).is_none(),
                "non-URL UTF-8 text must return None cleanly: {sample}"
            );
        }
    }

    #[test]
    fn msix_startup_idle_barrier_returns_immediately_when_idle_and_wakes_on_completion() {
        wait_msix_startup_idle(Duration::from_millis(20));
        {
            let mut q = MSIX_STARTUP_QUEUE.lock().expect("lock startup queue");
            q.running = true;
        }
        let releaser = std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(25));
            let mut q = MSIX_STARTUP_QUEUE.lock().expect("lock startup queue");
            q.running = false;
            MSIX_STARTUP_IDLE.notify_all();
        });
        let started = Instant::now();
        wait_msix_startup_idle(Duration::from_secs(2));
        releaser.join().expect("join releaser");
        assert!(started.elapsed() < Duration::from_secs(1));
        assert!(
            !MSIX_STARTUP_QUEUE
                .lock()
                .expect("lock startup queue")
                .running
        );
    }

    #[test]
    fn tray_menu_layout_avoids_double_mirroring_on_layout_rtl_dc() {
        let ltr = tray_item_layout(0, 160, 28, 14, false, false);
        assert_eq!(ltr.check_x, 14);
        assert!(!ltr.check_flip_x);
        assert_eq!((ltr.text_left, ltr.text_right), (28, 146));
        assert!(!ltr.align_right);

        // TPM_LAYOUTRTL supplies a LAYOUT_RTL mirrored DC: leading edge is rc.left (0).
        let rtl_mirrored = tray_item_layout(0, 160, 28, 14, true, true);
        assert_eq!(rtl_mirrored.check_x, 14);
        assert!(rtl_mirrored.check_flip_x);
        assert_eq!((rtl_mirrored.text_left, rtl_mirrored.text_right), (28, 146));
        assert!(!rtl_mirrored.align_right);

        // Fallback unmirrored DC flips manually.
        let rtl_unmirrored = tray_item_layout(0, 160, 28, 14, true, false);
        assert_eq!(rtl_unmirrored.check_x, 146);
        assert!(!rtl_unmirrored.check_flip_x);
        assert_eq!(
            (rtl_unmirrored.text_left, rtl_unmirrored.text_right),
            (14, 132)
        );
        assert!(rtl_unmirrored.align_right);
    }

    #[test]
    fn default_startup_enables_only_once_on_first_run() {
        assert!(should_apply_default_startup(None, false));
        assert!(!should_apply_default_startup(None, true));
        assert!(!should_apply_default_startup(Some(1), false));
        assert!(!should_apply_default_startup(Some(1), true));
    }

    #[test]
    fn hex_color_parser_and_wcag_accent_text_contrast() {
        assert_eq!(parse_hex_color("#0078D4"), Some((0x00, 0x78, 0xD4)));
        assert_eq!(parse_hex_color("  #ff8800 "), Some((0xFF, 0x88, 0x00)));
        assert_eq!(parse_hex_color("f0a"), Some((0xFF, 0x00, 0xAA)));
        assert_eq!(parse_hex_color("#000000"), Some((0, 0, 0)));
        assert_eq!(parse_hex_color("#GGGGGG"), None);
        assert_eq!(parse_hex_color("#12345"), None);
        assert_eq!(format_hex_color((0x0A, 0xB4, 0xFF)), "#0AB4FF");

        assert_eq!(decode_accent(encode_accent(None)), None);
        assert_eq!(
            decode_accent(encode_accent(Some((0, 0, 0)))),
            Some((0, 0, 0))
        );
        assert_eq!(decode_accent(0x0200_1122), None);

        for rgb in [
            (0x00, 0x78, 0xD4),
            (0x00, 0x99, 0xBC),
            (0x00, 0xB2, 0x94),
            (0x10, 0x89, 0x3E),
            (0x87, 0x64, 0xB8),
            (0xE3, 0x00, 0x8C),
            (0xE8, 0x11, 0x23),
            (0xF7, 0x63, 0x0C),
            (0xFF, 0xB9, 0x00),
            (0xE5, 0xE7, 0xEB),
            (0, 0, 0),
            (255, 255, 255),
            (255, 255, 0),
            (0, 255, 0),
            (128, 128, 128),
        ] {
            let ink = accent_text_rgb(rgb);
            assert!(
                contrast_ratio_rgb(rgb, ink) >= 4.5,
                "accent_text_rgb failed WCAG AA for {rgb:?}: {:.2}",
                contrast_ratio_rgb(rgb, ink)
            );
            let readable = amoled_readable_accent_rgb(rgb);
            assert!(
                contrast_ratio_rgb(readable, (11, 11, 15)) >= 5.0,
                "amoled_readable_accent_rgb failed for {rgb:?}: {:.2}",
                contrast_ratio_rgb(readable, (11, 11, 15))
            );
        }
    }

    #[test]
    fn more_order_validation_and_conditional_items_behave_accurately() {
        let default = default_more_order();
        assert_eq!(validate_order::<MORE_COUNT>(&default), Some(default));
        let mut dup = default;
        dup[2] = 0;
        assert_eq!(validate_order::<MORE_COUNT>(&dup), None);
        assert_eq!(validate_order::<MORE_COUNT>(&default[..4]), None);

        // Conditional items only appear when selected text matches.
        let custom = [
            MoreItem::Search,
            MoreItem::Translate,
            MoreItem::Transform,
            MoreItem::QuickCalc,
            MoreItem::OpenLink,
            MoreItem::SendEmail,
            MoreItem::WrapQuotes,
        ];
        // Single-target items omit the submenu chevron; multi-target items show `›`.
        let single = build_more_panel_items("izmir ılık güneş", &custom, 1, 1, 1, false);
        assert_eq!(
            single.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![6, 3, 5, 11]
        );
        assert!(!single[0].1.contains('›'));
        assert!(!single[1].1.contains('›'));
        assert!(!single[2].1.contains('›'));

        let multi = build_more_panel_items("hello world", &custom, 3, 2, 2, false);
        assert_eq!(
            multi.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![6, 3, 5, 11]
        );
        assert!(multi[0].1.ends_with('›'));
        assert!(multi[1].1.ends_with('›'));
        assert!(multi[2].1.ends_with('›'));

        // Zero enabled searches/translates/transforms must omit them from More (no dead clicks).
        let no_ext = build_more_panel_items("hello world", &custom, 0, 0, 0, false);
        assert_eq!(
            no_ext.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![11]
        );

        let math = build_more_panel_items("100 * 1.18", &custom, 1, 1, 0, false);
        assert_eq!(
            math.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![6, 5, 9, 11]
        );
        assert_eq!(math[2].1, "= 118");

        let mail = build_more_panel_items("support@vellium.dev", &custom, 1, 1, 0, true);
        assert_eq!(
            mail.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![6, 5, 10, 11]
        );

        let url = build_more_panel_items("https://vellium.dev", &custom, 1, 1, 0, false);
        assert_eq!(
            url.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![6, 5, 1, 11]
        );
    }

    #[test]
    fn curated_first_run_defaults_stay_focused_and_non_redundant() {
        // Toolbar defaults: 6 clean actions (Cut, Copy, Paste, Search, Translate, More).
        assert_eq!((DEFAULTS & 0xFF).count_ones(), 6);
        assert_eq!(DEFAULTS & (1 << 3), 0); // Delete opt-in
        assert_eq!(DEFAULTS & (1 << 6), 0); // Transform inside More by default

        // Transform defaults: 6 everyday transforms fitting cleanly on 1 page without pagination.
        assert_eq!(DEFAULT_TRANSFORMS_MASK.count_ones(), 6);
        assert_eq!(
            DEFAULT_TRANSFORMS_MASK & ALL_TRANSFORMS_MASK,
            DEFAULT_TRANSFORMS_MASK
        );

        // More defaults: 8 items (5 always-visible + 3 smart contextual; Search/Translate not duplicated).
        assert_eq!(DEFAULT_MORE_MASK.count_ones(), 8);
        assert_eq!(DEFAULT_MORE_MASK & ALL_MORE_MASK, DEFAULT_MORE_MASK);
        let default_more: Vec<MoreItem> = (0..MORE_COUNT)
            .filter(|&i| (DEFAULT_MORE_MASK & (1 << i)) != 0)
            .map(|i| MORE_ITEMS[i])
            .collect();
        let plain_more = build_more_panel_items("Hello world", &default_more, 6, 1, 1, false);
        assert_eq!(plain_more.len(), 5);
    }

    #[test]
    fn search_entries_round_trip_and_migrate_legacy_preferences_safely() {
        let mut entries = default_search_entries();
        assert_eq!(entries.len(), text::BUILTIN_SEARCHES.len());
        assert_eq!(entries.iter().filter(|e| e.enabled).count(), 1);
        assert_eq!(entries[0].label(), "Google");

        entries.push(SearchEntry {
            kind: SearchKind::Custom {
                name: "TDK".into(),
                template: "https://sozluk.gov.tr/?q={query}".into(),
            },
            enabled: true,
        });
        entries.swap(0, 2);
        let serialized = serialize_search_entries(&entries);
        let parsed = parse_search_entries(&serialized);
        assert_eq!(parsed, entries);

        // Corrupt/unsafe lines (http, javascript, missing placeholder) are dropped on parse.
        let poisoned = "1\tC\tBad\thttp://evil.example/?q={query}\n1\tB\tgoogle\n1\tC\tJS\tjavascript:alert({query})";
        let sanitized = parse_search_entries(poisoned);
        assert_eq!(sanitized.len(), text::BUILTIN_SEARCHES.len());
        assert!(sanitized.iter().all(|e| !e.is_custom()));
        assert!(sanitized[0].enabled);

        // Legacy Preference::Search = 3 ("Ask every time") migrates to Google + Bing + DuckDuckGo.
        let migrated = legacy_search_entries(3);
        let enabled_labels: Vec<&str> = migrated
            .iter()
            .filter(|e| e.enabled)
            .map(SearchEntry::label)
            .collect();
        assert_eq!(enabled_labels, vec!["Google", "Bing", "DuckDuckGo"]);

        // Reset state stays true even when unchecked custom engines are preserved at the tail.
        let mut reset_with_custom = default_search_entries();
        assert!(search_entries_are_reset_state(&reset_with_custom));
        reset_with_custom.push(SearchEntry {
            kind: SearchKind::Custom {
                name: "TDK".into(),
                template: "https://sozluk.gov.tr/?q={query}".into(),
            },
            enabled: false,
        });
        assert!(search_entries_are_reset_state(&reset_with_custom));
        reset_with_custom.last_mut().unwrap().enabled = true;
        assert!(!search_entries_are_reset_state(&reset_with_custom));
    }

    #[test]
    fn translate_config_round_trips_and_migrates_legacy_preferences() {
        let targets = parse_translate_targets("auto,en,de,invalid_tag,en,ja");
        assert_eq!(targets, vec!["auto", "en", "de", "ja"]);
        assert_eq!(serialize_translate_targets(&targets), "auto,en,de,ja");

        assert_eq!(
            legacy_translate_config(0),
            (text::TranslateProvider::Google, vec!["auto"])
        );
        assert_eq!(
            legacy_translate_config(1),
            (text::TranslateProvider::Google, vec!["en"])
        );
        assert_eq!(
            legacy_translate_config(2),
            (text::TranslateProvider::DeepL, vec!["tr"])
        );
        assert_eq!(
            legacy_translate_config(3),
            (text::TranslateProvider::DeepL, vec!["en"])
        );

        // Cross-locale switch (`auto,tr` persisted under English, then UI switched to Turkish)
        // collapses the redundant active alias so header count and effective count always match.
        assert_eq!(
            dedup_translate_targets_for_active(&["auto", "tr", "de"], "tr"),
            vec!["auto", "de"]
        );
        assert_eq!(
            dedup_translate_targets_for_active(&["tr", "auto", "de"], "tr"),
            vec!["tr", "de"]
        );
        assert_eq!(
            dedup_translate_targets_for_active(&["auto", "tr"], "en"),
            vec!["auto", "tr"]
        );

        // Custom translators & service IDs serialize/parse safely with strict validation.
        let custom_list = vec![
            text::CustomTranslator {
                name: "Kagi".into(),
                template: "https://translate.kagi.com/?from={from}&to={to}&text={text}".into(),
            },
            text::CustomTranslator {
                name: "Tureng".into(),
                template: "https://tureng.com/tr/turkce-ingilizce/{text}".into(),
            },
        ];
        let raw_custom = serialize_custom_translators(&custom_list);
        assert_eq!(parse_custom_translators(&raw_custom), custom_list);
        assert_eq!(
            parse_translate_service("custom:1", 2),
            Some(TranslateService::Custom(1))
        );
        assert_eq!(parse_translate_service("custom:5", 2), None);
        assert_eq!(
            parse_translate_service("deepl", 0),
            Some(TranslateService::Builtin(text::TranslateProvider::DeepL))
        );
        // Fixed-target custom translator (no {to}) always yields 1 effective direct target.
        let fixed_active = ActiveTranslator::Custom {
            index: 1,
            custom: text::CustomTranslator {
                name: "Tureng".into(),
                template: "https://tureng.com/tr/turkce-ingilizce/{text}".into(),
            },
        };
        assert!(!fixed_active.uses_target());
        assert_eq!(
            effective_translate_targets_from(&fixed_active, &[]).len(),
            1
        );
    }

    #[test]
    fn tray_hwnd_prefers_registered_owner_over_dialog_fallback() {
        let popup = HWND(0x1234 as _);
        let settings = HWND(0x5678 as _);
        assert_eq!(select_tray_hwnd(popup.0 as isize, settings), popup);
        assert_eq!(select_tray_hwnd(popup.0 as isize, HWND::default()), popup);
        assert_eq!(select_tray_hwnd(0, settings), settings);
    }

    #[test]
    fn msix_startup_queue_never_strands_concurrent_enqueue() {
        let mut q = MsixStartupQueue {
            running: false,
            pending: None,
        };
        assert!(q.enqueue(MsixStartupOp::Set {
            notify_hwnd: 1,
            notify_msg: 2,
            enable: true,
        }));
        // Passive refresh must never overwrite a queued explicit Set.
        assert!(!q.enqueue(MsixStartupOp::Refresh {
            notify_hwnd: 1,
            notify_msg: 2,
        }));
        assert!(matches!(
            q.pending,
            Some(MsixStartupOp::Set { enable: true, .. })
        ));

        // Worker drains the pending op, then a new op arrives before final exit check.
        assert!(q.pending.take().is_some());
        assert!(!q.enqueue(MsixStartupOp::Set {
            notify_hwnd: 1,
            notify_msg: 2,
            enable: false,
        }));
        // Atomic try_finish must keep running=true while pending is present.
        assert!(!q.try_finish());
        assert!(q.running);
        assert!(matches!(
            q.pending.take(),
            Some(MsixStartupOp::Set { enable: false, .. })
        ));

        // Once drained, try_finish clears running=false so the next enqueue spawns a fresh worker.
        assert!(q.try_finish());
        assert!(!q.running);
        assert!(q.enqueue(MsixStartupOp::Refresh {
            notify_hwnd: 1,
            notify_msg: 2,
        }));
        assert!(q.running);
    }
}
