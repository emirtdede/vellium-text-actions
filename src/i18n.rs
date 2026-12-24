//! Centralized lazy-loading Project Fluent (`fluent-bundle`) i18n engine.
//!
//! Architecture guarantees (V-04 / V-09 / LANG-01..LANG-04):
//! - Global locale registry spanning Europe, Americas, Asia, Africa, and Oceania (73 locales).
//! - Supports both the single indexed compressed `locales.pak` archive (`VLPK` v1, O(1) seek +
//!   CRC-32 + bounded RFC 1951 inflate) and loose `locales/<tag>.ftl` files in development/tests.
//! - At startup, ONLY the single resolved active locale is read from disk, decompressed (when
//!   packaged), and parsed into a single `FluentBundle`. Zero other locale payloads are read,
//!   inflated, or parsed into RAM.
//! - Parameterless messages of the single active locale are pre-resolved once into UTF-8 + UTF-16
//!   lookup slices behind a generation-tracked thread-local `Arc<ActiveCatalog>`, giving zero-lock,
//!   zero-allocation UI rendering in hot Direct2D paint loops.
//! - Emergency compiled-in `en.ftl` fallback is parsed lazily ONLY if disk resources are missing
//!   or an unexpected runtime lookup fails.
//! - Changing language preflights ONLY the target locale in a temporary bundle (immediately
//!   dropped after validation) before persisting the preference atomically and restarting cleanly.
use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
#[cfg(test)]
use std::sync::atomic::AtomicUsize;
use std::{
    cell::RefCell,
    collections::HashMap,
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock, RwLock,
        atomic::{AtomicU64, Ordering},
    },
};
use unic_langid::LanguageIdentifier;
use windows::{
    Win32::Globalization::{
        GetUserDefaultLocaleName, GetUserDefaultUILanguage, GetUserPreferredUILanguages,
        MUI_LANGUAGE_NAME,
    },
    core::PWSTR,
};

/// Emergency English dictionary used ONLY if the on-disk `locales.pak` and `locales/` directory
/// are deleted or a message lookup unexpectedly fails. Never parsed during normal startup.
const EMERGENCY_EN_FTL: &str = include_str!("../locales/en.ftl");

pub(crate) const SYSTEM_PREF: &str = "system";
pub(crate) const LOCALES_PAK_NAME: &str = "locales.pak";

const PAK_MAGIC: [u8; 4] = *b"VLPK";
const PAK_VERSION: u16 = 1;
const PAK_HEADER_LEN: usize = 12;
const PAK_ENTRY_LEN: usize = 32;
const PAK_MAX_COUNT: usize = 256;
const PAK_MAX_COMP_BYTES: usize = 128 * 1024;
const PAK_MAX_RAW_BYTES: usize = 256 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub(crate) enum Continent {
    Europe,
    Americas,
    Asia,
    Africa,
    Oceania,
}

impl Continent {
    #[cfg(test)]
    pub(crate) const ALL: [Self; 5] = [
        Self::Europe,
        Self::Americas,
        Self::Asia,
        Self::Africa,
        Self::Oceania,
    ];

    pub(crate) const fn label_key(self) -> &'static str {
        match self {
            Self::Europe => "continent-europe",
            Self::Americas => "continent-americas",
            Self::Asia => "continent-asia",
            Self::Africa => "continent-africa",
            Self::Oceania => "continent-oceania",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct LocaleInfo {
    /// Canonical BCP-47 tag matching `locales/<tag>.ftl`.
    pub(crate) tag: &'static str,
    /// Native endonym (e.g. `Türkçe`, `日本語`, `العربية`, `Kiswahili`, `Te Reo Māori`).
    pub(crate) autonym: &'static str,
    /// Primary geographic continent grouping for the Global Language Picker.
    pub(crate) continent: Continent,
    /// Right-to-left script flag (`ar`, `fa`, `he`, `ur`).
    pub(crate) rtl: bool,
}

/// Curated global locale registry covering all 5 inhabited continents (73 locales).
pub(crate) const SUPPORTED_LOCALES: [LocaleInfo; 73] = [
    // Europe (31)
    LocaleInfo {
        tag: "tr",
        autonym: "Türkçe",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "en",
        autonym: "English",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "de",
        autonym: "Deutsch",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "fr",
        autonym: "Français",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "es",
        autonym: "Español",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "pt",
        autonym: "Português",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "it",
        autonym: "Italiano",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "nl",
        autonym: "Nederlands",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "pl",
        autonym: "Polski",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "ru",
        autonym: "Русский",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "uk",
        autonym: "Українська",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "sv",
        autonym: "Svenska",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "el",
        autonym: "Ελληνικά",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "cs",
        autonym: "Čeština",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "ro",
        autonym: "Română",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "hu",
        autonym: "Magyar",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "bg",
        autonym: "Български",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "da",
        autonym: "Dansk",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "fi",
        autonym: "Suomi",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "nb",
        autonym: "Norsk bokmål",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "sk",
        autonym: "Slovenčina",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "hr",
        autonym: "Hrvatski",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "sr",
        autonym: "Српски",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "sl",
        autonym: "Slovenščina",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "lt",
        autonym: "Lietuvių",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "lv",
        autonym: "Latviešu",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "et",
        autonym: "Eesti",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "is",
        autonym: "Íslenska",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "ga",
        autonym: "Gaeilge",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "ca",
        autonym: "Català",
        continent: Continent::Europe,
        rtl: false,
    },
    LocaleInfo {
        tag: "sq",
        autonym: "Shqip",
        continent: Continent::Europe,
        rtl: false,
    },
    // Americas (7)
    LocaleInfo {
        tag: "pt-BR",
        autonym: "Português (Brasil)",
        continent: Continent::Americas,
        rtl: false,
    },
    LocaleInfo {
        tag: "es-419",
        autonym: "Español (Latinoamérica)",
        continent: Continent::Americas,
        rtl: false,
    },
    LocaleInfo {
        tag: "es-MX",
        autonym: "Español (México)",
        continent: Continent::Americas,
        rtl: false,
    },
    LocaleInfo {
        tag: "fr-CA",
        autonym: "Français (Canada)",
        continent: Continent::Americas,
        rtl: false,
    },
    LocaleInfo {
        tag: "en-CA",
        autonym: "English (Canada)",
        continent: Continent::Americas,
        rtl: false,
    },
    LocaleInfo {
        tag: "ht",
        autonym: "Kreyòl ayisyen",
        continent: Continent::Americas,
        rtl: false,
    },
    LocaleInfo {
        tag: "qu",
        autonym: "Runa Simi",
        continent: Continent::Americas,
        rtl: false,
    },
    // Asia (22)
    LocaleInfo {
        tag: "ja",
        autonym: "日本語",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "ko",
        autonym: "한국어",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "zh-Hans",
        autonym: "简体中文",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "zh-Hant",
        autonym: "繁體中文",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "hi",
        autonym: "हिन्दी",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "bn",
        autonym: "বাংলা",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "ta",
        autonym: "தமிழ்",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "te",
        autonym: "తెలుగు",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "mr",
        autonym: "मराठी",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "id",
        autonym: "Bahasa Indonesia",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "ms",
        autonym: "Bahasa Melayu",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "vi",
        autonym: "Tiếng Việt",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "th",
        autonym: "ไทย",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "fil",
        autonym: "Filipino",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "az",
        autonym: "Azərbaycanca",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "kk",
        autonym: "Қазақша",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "uz",
        autonym: "Oʻzbekcha",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "ka",
        autonym: "ქართული",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "hy",
        autonym: "Հայերեն",
        continent: Continent::Asia,
        rtl: false,
    },
    LocaleInfo {
        tag: "fa",
        autonym: "فارسی",
        continent: Continent::Asia,
        rtl: true,
    },
    LocaleInfo {
        tag: "he",
        autonym: "עברית",
        continent: Continent::Asia,
        rtl: true,
    },
    LocaleInfo {
        tag: "ur",
        autonym: "اردو",
        continent: Continent::Asia,
        rtl: true,
    },
    // Africa (9)
    LocaleInfo {
        tag: "ar",
        autonym: "العربية",
        continent: Continent::Africa,
        rtl: true,
    },
    LocaleInfo {
        tag: "sw",
        autonym: "Kiswahili",
        continent: Continent::Africa,
        rtl: false,
    },
    LocaleInfo {
        tag: "af",
        autonym: "Afrikaans",
        continent: Continent::Africa,
        rtl: false,
    },
    LocaleInfo {
        tag: "ha",
        autonym: "Hausa",
        continent: Continent::Africa,
        rtl: false,
    },
    LocaleInfo {
        tag: "am",
        autonym: "አማርኛ",
        continent: Continent::Africa,
        rtl: false,
    },
    LocaleInfo {
        tag: "yo",
        autonym: "Yorùbá",
        continent: Continent::Africa,
        rtl: false,
    },
    LocaleInfo {
        tag: "ig",
        autonym: "Igbo",
        continent: Continent::Africa,
        rtl: false,
    },
    LocaleInfo {
        tag: "zu",
        autonym: "isiZulu",
        continent: Continent::Africa,
        rtl: false,
    },
    LocaleInfo {
        tag: "so",
        autonym: "Soomaali",
        continent: Continent::Africa,
        rtl: false,
    },
    // Oceania (4)
    LocaleInfo {
        tag: "en-AU",
        autonym: "English (Australia & NZ)",
        continent: Continent::Oceania,
        rtl: false,
    },
    LocaleInfo {
        tag: "mi",
        autonym: "Te Reo Māori",
        continent: Continent::Oceania,
        rtl: false,
    },
    LocaleInfo {
        tag: "sm",
        autonym: "Gagana Sāmoa",
        continent: Continent::Oceania,
        rtl: false,
    },
    LocaleInfo {
        tag: "fj",
        autonym: "Na Vosa Vakaviti",
        continent: Continent::Oceania,
        rtl: false,
    },
];

const CRITICAL_PREFLIGHT_KEYS: [&str; 12] = [
    "settings-window-title",
    "action-cut",
    "action-copy",
    "action-paste",
    "action-transform",
    "tray-settings",
    "lang-picker-title",
    "picker-title",
    "about-window-title",
    "installer-setup-title",
    "installer-cta-install",
    "panel-stats",
];

type ConcurrentBundle = FluentBundle<FluentResource>;

struct CachedMessage {
    utf8: Box<str>,
    utf16: Box<[u16]>,
}

struct ActiveCatalog {
    locale: &'static LocaleInfo,
    bundle: ConcurrentBundle,
    /// Pre-resolved static messages (both UTF-8 and non-null-terminated UTF-16 for Direct2D)
    /// for the SINGLE active locale. Eliminates Fluent AST walks and heap allocs in paint loops.
    static_cache: HashMap<Box<str>, CachedMessage>,
    /// Null-terminated BCP-47 tag cached once for DirectWrite `CreateTextFormat`.
    bcp47_wide: Box<[u16]>,
    #[cfg(test)]
    from_disk: bool,
    #[cfg(test)]
    from_pak: bool,
}

static ACTIVE: RwLock<Option<Arc<ActiveCatalog>>> = RwLock::new(None);
static CATALOG_GEN: AtomicU64 = AtomicU64::new(0);
static EMERGENCY_EN: OnceLock<ConcurrentBundle> = OnceLock::new();
#[cfg(test)]
static DISK_LOAD_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
static EMERGENCY_HIT_COUNT: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static TL_CATALOG: RefCell<(u64, Option<Arc<ActiveCatalog>>)> = const { RefCell::new((0, None)) };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PreflightError {
    UnsupportedLocale,
    MissingPack,
    InvalidSyntax,
    MissingRequiredKeys,
}

pub(crate) fn english_locale() -> &'static LocaleInfo {
    find_exact("en").expect("English locale must exist in SUPPORTED_LOCALES")
}

pub(crate) fn find_exact(tag: &str) -> Option<&'static LocaleInfo> {
    SUPPORTED_LOCALES
        .iter()
        .find(|info| info.tag.eq_ignore_ascii_case(tag))
}

/// Validates a persisted preference string (`"system"` or an allowlisted BCP-47 tag).
pub(crate) fn sanitize_preference(raw: &str) -> &'static str {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(SYSTEM_PREF) {
        return SYSTEM_PREF;
    }
    if let Some(info) = find_exact(trimmed) {
        return info.tag;
    }
    SYSTEM_PREF
}

/// Resolves a BCP-47 locale tag into the closest supported locale, returning `None` when the
/// language is not in the 73-locale registry.
fn resolve_bcp47_opt(raw: &str) -> Option<&'static LocaleInfo> {
    let trimmed = raw.trim().replace('_', "-");
    if trimmed.is_empty() {
        return None;
    }
    if let Some(exact) = find_exact(&trimmed) {
        return Some(exact);
    }
    let parsed = trimmed.parse::<LanguageIdentifier>().ok()?;
    let lang = parsed.language.as_str();
    let script = parsed.script.as_ref().map(|s| s.as_str());
    let region = parsed.region.as_ref().map(|r| r.as_str());

    // Script- and region-aware disambiguation for pluricentric global languages.
    match lang {
        "zh" => {
            if matches!(script, Some("Hans")) {
                return find_exact("zh-Hans");
            }
            if matches!(script, Some("Hant")) || matches!(region, Some("TW" | "HK" | "MO")) {
                return find_exact("zh-Hant");
            }
            return find_exact("zh-Hans");
        }
        "es" => {
            if matches!(region, Some("MX")) {
                return find_exact("es-MX");
            }
            if matches!(
                region,
                Some(
                    "419"
                        | "AR"
                        | "BO"
                        | "CL"
                        | "CO"
                        | "CR"
                        | "CU"
                        | "DO"
                        | "EC"
                        | "GT"
                        | "HN"
                        | "NI"
                        | "PA"
                        | "PE"
                        | "PR"
                        | "PY"
                        | "SV"
                        | "US"
                        | "UY"
                        | "VE"
                )
            ) {
                return find_exact("es-419");
            }
            return find_exact("es");
        }
        "pt" => {
            if matches!(region, Some("BR")) {
                return find_exact("pt-BR");
            }
            return find_exact("pt");
        }
        "fr" => {
            if matches!(region, Some("CA")) {
                return find_exact("fr-CA");
            }
            return find_exact("fr");
        }
        "en" => {
            if matches!(region, Some("CA")) {
                return find_exact("en-CA");
            }
            if matches!(region, Some("AU" | "NZ")) {
                return find_exact("en-AU");
            }
            return Some(english_locale());
        }
        "no" | "nb" | "nn" => return find_exact("nb"),
        "mo" | "ro" => return find_exact("ro"),
        "tl" | "fil" => return find_exact("fil"),
        "he" | "iw" => return find_exact("he"),
        "id" | "in" => return find_exact("id"),
        "qu" | "quz" => return find_exact("qu"),
        _ => {}
    }

    SUPPORTED_LOCALES
        .iter()
        .find(|info| info.tag.eq_ignore_ascii_case(lang))
}

/// Resolves any BCP-47 locale tag (e.g. `tr-TR`, `zh-TW`, `es-MX`, `pt-PT`, `en-NZ`, `tl-PH`)
/// into the closest supported locale, falling back strictly to `en` when unsupported.
pub(crate) fn resolve_bcp47(raw: &str) -> &'static LocaleInfo {
    resolve_bcp47_opt(raw).unwrap_or_else(english_locale)
}

/// Walks a Windows double-null-terminated UTF-16 `MUI_LANGUAGE_NAME` list and returns the first
/// preferred Windows Display Language present in our 73-locale registry.
fn resolve_preferred_ui_languages(multi_sz: &[u16]) -> Option<&'static LocaleInfo> {
    for entry in multi_sz.split(|&c| c == 0) {
        if entry.is_empty() {
            break;
        }
        let name = String::from_utf16_lossy(entry);
        if let Some(found) = resolve_bcp47_opt(&name) {
            return Some(found);
        }
    }
    None
}

/// Detects the current Windows user's Display Language via `GetUserPreferredUILanguages`
/// (`MUI_LANGUAGE_NAME`), falling back to `GetUserDefaultLocaleName` and `GetUserDefaultUILanguage`.
pub(crate) fn detect_system_locale() -> &'static LocaleInfo {
    let mut count = 0_u32;
    let mut buf_len = 0_u32;
    // SAFETY: Two-step read-only query for the user's preferred Windows Display Languages.
    unsafe {
        if GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, None, &mut buf_len).is_ok()
            && buf_len > 1
        {
            let mut multi_sz = vec![0_u16; buf_len as usize];
            if GetUserPreferredUILanguages(
                MUI_LANGUAGE_NAME,
                &mut count,
                Some(PWSTR(multi_sz.as_mut_ptr())),
                &mut buf_len,
            )
            .is_ok()
                && let Some(found) = resolve_preferred_ui_languages(&multi_sz)
            {
                return found;
            }
        }
    }
    let mut buf = [0_u16; 85]; // LOCALE_NAME_MAX_LENGTH
    // SAFETY: Read-only fallback query into a fixed-size stack buffer for the user's BCP-47 locale.
    let len = unsafe { GetUserDefaultLocaleName(&mut buf) };
    if len > 1 {
        let slice = &buf[..(len as usize - 1)];
        let name = String::from_utf16_lossy(slice);
        if !name.trim().is_empty() {
            return resolve_bcp47(&name);
        }
    }
    // SAFETY: Read-only fallback to the user's Windows UI LANGID.
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    from_lang_id(lang_id)
}

pub(crate) fn from_lang_id(lang_id: u16) -> &'static LocaleInfo {
    // Disambiguate Windows LANGIDs that share a primary ID across distinct supported locales.
    match lang_id {
        // Serbian (Latin & Cyrillic across RS / BA / ME / CS).
        0x081a | 0x0c1a | 0x181a | 0x1c1a | 0x241a | 0x281a | 0x2c1a | 0x301a | 0x6c1a | 0x701a => {
            return find_exact("sr").unwrap_or_else(english_locale);
        }
        // Traditional Chinese (TW / HK / MO).
        0x0404 | 0x0c04 | 0x1404 | 0x7c04 => {
            return find_exact("zh-Hant").unwrap_or_else(english_locale);
        }
        _ => {}
    }
    from_primary_lang_id(lang_id & 0x03ff)
}

pub(crate) fn from_primary_lang_id(primary: u16) -> &'static LocaleInfo {
    let tag = match primary {
        0x1f => "tr",
        0x09 => "en",
        0x07 => "de",
        0x0c => "fr",
        0x0a => "es",
        0x16 => "pt",
        0x10 => "it",
        0x13 => "nl",
        0x15 => "pl",
        0x19 => "ru",
        0x22 => "uk",
        0x1d => "sv",
        0x08 => "el",
        0x05 => "cs",
        0x18 => "ro",
        0x0e => "hu",
        0x02 => "bg",
        0x06 => "da",
        0x0b => "fi",
        0x14 => "nb",
        0x1b => "sk",
        0x1a => "hr",
        0x24 => "sl",
        0x27 => "lt",
        0x26 => "lv",
        0x25 => "et",
        0x0f => "is",
        0x3c => "ga",
        0x03 => "ca",
        0x1c => "sq",
        0x6b => "qu",
        0x11 => "ja",
        0x12 => "ko",
        0x04 => "zh-Hans",
        0x39 => "hi",
        0x45 => "bn",
        0x49 => "ta",
        0x4a => "te",
        0x4e => "mr",
        0x21 => "id",
        0x3e => "ms",
        0x2a => "vi",
        0x1e => "th",
        0x64 => "fil",
        0x2c => "az",
        0x3f => "kk",
        0x43 => "uz",
        0x37 => "ka",
        0x2b => "hy",
        0x29 => "fa",
        0x0d => "he",
        0x20 => "ur",
        0x01 => "ar",
        0x41 => "sw",
        0x36 => "af",
        0x68 => "ha",
        0x5e => "am",
        0x6a => "yo",
        0x70 => "ig",
        0x35 => "zu",
        0x77 => "so",
        0x81 => "mi",
        _ => "en",
    };
    find_exact(tag).unwrap_or_else(english_locale)
}

/// Resolves a stored preference (`"system"` or explicit tag) to the active `LocaleInfo`.
pub(crate) fn resolve_preference(pref: &str) -> &'static LocaleInfo {
    let clean = sanitize_preference(pref);
    if clean == SYSTEM_PREF {
        detect_system_locale()
    } else {
        find_exact(clean).unwrap_or_else(english_locale)
    }
}

/// Resolves the single indexed compressed `locales.pak` archive beside the executable (if packaged).
pub(crate) fn locales_pak_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let beside_exe = dir.join(LOCALES_PAK_NAME);
    if beside_exe.is_file() {
        return Some(beside_exe);
    }
    None
}

/// Resolves the `locales/` directory containing individual `<tag>.ftl` bundles (dev/test fallback).
pub(crate) fn locales_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let beside_exe = dir.join("locales");
        if beside_exe.is_dir() {
            return Some(beside_exe);
        }
        // Development convenience for `target/{debug,release}/vellium-text-actions.exe` and test runners.
        if !crate::menu::is_msix_packaged() {
            let mut cursor = dir.to_path_buf();
            for _ in 0..4 {
                if cursor.join("Cargo.toml").is_file() && cursor.join("locales").is_dir() {
                    return Some(cursor.join("locales"));
                }
                if !cursor.pop() {
                    break;
                }
            }
        }
    }
    #[cfg(test)]
    {
        let manifest_locales = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("locales");
        if manifest_locales.is_dir() {
            return Some(manifest_locales);
        }
    }
    None
}

/// Standard IEEE 802.3 CRC-32 (polynomial `0xEDB88320`) matching `scripts/build-locales-pak.ps1`.
fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn parse_message_id_line(line: &str) -> Option<&str> {
    let first = line.as_bytes().first().copied()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    let (lhs, _) = line.split_once('=')?;
    let key = lhs.trim();
    if !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        Some(key)
    } else {
        None
    }
}

fn build_static_cache(bundle: &ConcurrentBundle, source: &str) -> HashMap<Box<str>, CachedMessage> {
    let mut cache = HashMap::with_capacity(288);
    let mut errors = Vec::new();
    for line in source.lines() {
        let Some(key) = parse_message_id_line(line) else {
            continue;
        };
        let Some(msg) = bundle.get_message(key) else {
            continue;
        };
        let Some(pattern) = msg.value() else {
            continue;
        };
        errors.clear();
        let formatted = bundle.format_pattern(pattern, None, &mut errors);
        if errors.is_empty() {
            let utf8: Box<str> = formatted.into_owned().into_boxed_str();
            let utf16: Box<[u16]> = utf8.encode_utf16().collect::<Vec<u16>>().into_boxed_slice();
            cache.insert(key.into(), CachedMessage { utf8, utf16 });
        }
    }
    cache
}

fn build_bundle(tag: &str, source: String) -> Result<ConcurrentBundle, PreflightError> {
    let resource = FluentResource::try_new(source).map_err(|_| PreflightError::InvalidSyntax)?;
    let lang_id: LanguageIdentifier = tag
        .parse()
        .unwrap_or_else(|_| "en".parse().expect("static en langid"));
    let mut bundle = FluentBundle::new_concurrent(vec![lang_id]);
    // Disable invisible Unicode FSI/PDI bidi isolation marks so native Win32/DirectWrite
    // controls never render stray control glyphs.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|_| PreflightError::InvalidSyntax)?;
    Ok(bundle)
}

fn build_catalog(
    locale: &'static LocaleInfo,
    source: String,
    #[cfg(test)] from_disk: bool,
    #[cfg(test)] from_pak: bool,
) -> Result<ActiveCatalog, PreflightError> {
    let bundle = build_bundle(locale.tag, source.clone())?;
    verify_critical_keys(&bundle)?;
    let static_cache = build_static_cache(&bundle, &source);
    let bcp47_wide = locale
        .tag
        .encode_utf16()
        .chain([0])
        .collect::<Vec<u16>>()
        .into_boxed_slice();
    Ok(ActiveCatalog {
        locale,
        bundle,
        static_cache,
        bcp47_wide,
        #[cfg(test)]
        from_disk,
        #[cfg(test)]
        from_pak,
    })
}

fn verify_critical_keys(bundle: &ConcurrentBundle) -> Result<(), PreflightError> {
    for key in CRITICAL_PREFLIGHT_KEYS {
        if !bundle.has_message(key) {
            return Err(PreflightError::MissingRequiredKeys);
        }
    }
    Ok(())
}

/// Reads ONLY the header (~12 B), fixed index table (~2.3 KB), and the SINGLE selected locale's
/// compressed slice (~4.5 KB) from `locales.pak`, verifying bounds + CRC-32 before inflating.
fn read_single_locale_source_from_pak(
    pak_path: &Path,
    target_tag: &str,
) -> Result<String, PreflightError> {
    let mut file = File::open(pak_path).map_err(|_| PreflightError::MissingPack)?;
    let file_len = file
        .metadata()
        .map_err(|_| PreflightError::MissingPack)?
        .len();
    if file_len < PAK_HEADER_LEN as u64 {
        return Err(PreflightError::InvalidSyntax);
    }

    let mut header = [0_u8; PAK_HEADER_LEN];
    file.read_exact(&mut header)
        .map_err(|_| PreflightError::InvalidSyntax)?;
    if header[0..4] != PAK_MAGIC {
        return Err(PreflightError::InvalidSyntax);
    }
    let version = u16::from_le_bytes([header[4], header[5]]);
    let count = usize::from(u16::from_le_bytes([header[6], header[7]]));
    if version != PAK_VERSION || count == 0 || count > PAK_MAX_COUNT {
        return Err(PreflightError::InvalidSyntax);
    }

    let index_len = count
        .checked_mul(PAK_ENTRY_LEN)
        .ok_or(PreflightError::InvalidSyntax)?;
    let data_start = PAK_HEADER_LEN
        .checked_add(index_len)
        .ok_or(PreflightError::InvalidSyntax)?;
    if (data_start as u64) > file_len {
        return Err(PreflightError::InvalidSyntax);
    }

    let mut index_buf = vec![0_u8; index_len];
    file.read_exact(&mut index_buf)
        .map_err(|_| PreflightError::InvalidSyntax)?;

    let mut found: Option<(u32, u32, u32, u32)> = None;
    for chunk in index_buf.as_chunks::<PAK_ENTRY_LEN>().0 {
        let tag_len = usize::from(chunk[0]);
        if tag_len == 0 || tag_len > 15 {
            return Err(PreflightError::InvalidSyntax);
        }
        let Ok(entry_tag) = std::str::from_utf8(&chunk[1..1 + tag_len]) else {
            return Err(PreflightError::InvalidSyntax);
        };
        if entry_tag.eq_ignore_ascii_case(target_tag) {
            let offset = u32::from_le_bytes([chunk[16], chunk[17], chunk[18], chunk[19]]);
            let comp_len = u32::from_le_bytes([chunk[20], chunk[21], chunk[22], chunk[23]]);
            let raw_len = u32::from_le_bytes([chunk[24], chunk[25], chunk[26], chunk[27]]);
            let expected_crc = u32::from_le_bytes([chunk[28], chunk[29], chunk[30], chunk[31]]);
            found = Some((offset, comp_len, raw_len, expected_crc));
            break;
        }
    }

    let (offset, comp_len, raw_len, expected_crc) = found.ok_or(PreflightError::MissingPack)?;
    let comp_usize = comp_len as usize;
    let raw_usize = raw_len as usize;
    if (offset as usize) < data_start
        || comp_usize == 0
        || comp_usize > PAK_MAX_COMP_BYTES
        || raw_usize == 0
        || raw_usize > PAK_MAX_RAW_BYTES
    {
        return Err(PreflightError::InvalidSyntax);
    }
    let end_offset = u64::from(offset)
        .checked_add(u64::from(comp_len))
        .ok_or(PreflightError::InvalidSyntax)?;
    if end_offset > file_len {
        return Err(PreflightError::InvalidSyntax);
    }

    file.seek(SeekFrom::Start(u64::from(offset)))
        .map_err(|_| PreflightError::InvalidSyntax)?;
    let mut comp_buf = vec![0_u8; comp_usize];
    file.read_exact(&mut comp_buf)
        .map_err(|_| PreflightError::InvalidSyntax)?;

    let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(&comp_buf, raw_usize)
        .map_err(|_| PreflightError::InvalidSyntax)?;
    if raw.len() != raw_usize || crc32_ieee(&raw) != expected_crc {
        return Err(PreflightError::InvalidSyntax);
    }
    String::from_utf8(raw).map_err(|_| PreflightError::InvalidSyntax)
}

fn read_single_locale_source_from_dir(dir: &Path, tag: &str) -> Result<String, PreflightError> {
    // Allowlisted static tag guarantees zero path traversal.
    let path = dir.join(format!("{tag}.ftl"));
    fs::read_to_string(&path).map_err(|_| PreflightError::MissingPack)
}

fn load_single_locale_from_pak(
    pak_path: &Path,
    locale: &'static LocaleInfo,
) -> Result<ActiveCatalog, PreflightError> {
    let source = read_single_locale_source_from_pak(pak_path, locale.tag)?;
    build_catalog(
        locale,
        source,
        #[cfg(test)]
        true,
        #[cfg(test)]
        true,
    )
}

fn load_single_locale_from_dir(
    dir: &Path,
    locale: &'static LocaleInfo,
) -> Result<ActiveCatalog, PreflightError> {
    let content = read_single_locale_source_from_dir(dir, locale.tag)?;
    build_catalog(
        locale,
        content,
        #[cfg(test)]
        true,
        #[cfg(test)]
        false,
    )
}

fn load_single_locale_from_sources(
    pak: Option<&Path>,
    dir: Option<&Path>,
    locale: &'static LocaleInfo,
) -> Result<ActiveCatalog, PreflightError> {
    if let Some(pak_path) = pak {
        match load_single_locale_from_pak(pak_path, locale) {
            Ok(cat) => return Ok(cat),
            Err(err) => {
                if let Some(locales) = dir {
                    return load_single_locale_from_dir(locales, locale);
                }
                return Err(err);
            }
        }
    }
    if let Some(locales) = dir {
        return load_single_locale_from_dir(locales, locale);
    }
    Err(PreflightError::MissingPack)
}

fn emergency_en_bundle() -> &'static ConcurrentBundle {
    #[cfg(test)]
    EMERGENCY_HIT_COUNT.fetch_add(1, Ordering::Relaxed);
    EMERGENCY_EN.get_or_init(|| {
        build_bundle("en", EMERGENCY_EN_FTL.to_owned())
            .expect("compiled-in emergency en.ftl must parse cleanly")
    })
}

fn build_emergency_en_catalog() -> ActiveCatalog {
    build_catalog(
        english_locale(),
        EMERGENCY_EN_FTL.to_owned(),
        #[cfg(test)]
        false,
        #[cfg(test)]
        false,
    )
    .expect("compiled-in emergency en.ftl must parse cleanly")
}

/// Initializes (or replaces, for the pre-install Setup wizard) the single active locale bundle.
/// Reads and parses STRICTLY ONE locale matching `pref`. Zero other languages are loaded.
pub(crate) fn init_for_preference(pref: &str) -> &'static LocaleInfo {
    let target = resolve_preference(pref);
    load_active_locale(target)
}

/// Loads STRICTLY ONE explicit `LocaleInfo` into the active engine, dropping any previous bundle.
pub(crate) fn load_active_locale(locale: &'static LocaleInfo) -> &'static LocaleInfo {
    let pak = locales_pak_path();
    let dir = locales_dir();
    let catalog = load_active_locale_from_sources(pak.as_deref(), dir.as_deref(), locale);
    install_active_catalog(catalog)
}

fn load_active_locale_from_sources(
    pak: Option<&Path>,
    dir: Option<&Path>,
    locale: &'static LocaleInfo,
) -> ActiveCatalog {
    match load_single_locale_from_sources(pak, dir, locale) {
        Ok(cat) => {
            #[cfg(test)]
            DISK_LOAD_COUNT.fetch_add(1, Ordering::Relaxed);
            cat
        }
        Err(_) if locale.tag != "en" => {
            if let Ok(en_cat) = load_single_locale_from_sources(pak, dir, english_locale()) {
                #[cfg(test)]
                DISK_LOAD_COUNT.fetch_add(1, Ordering::Relaxed);
                en_cat
            } else {
                build_emergency_en_catalog()
            }
        }
        Err(_) => build_emergency_en_catalog(),
    }
}

fn install_active_catalog(catalog: ActiveCatalog) -> &'static LocaleInfo {
    let resolved = catalog.locale;
    let arc = Arc::new(catalog);
    let next_gen = if let Ok(mut guard) = ACTIVE.write() {
        *guard = Some(Arc::clone(&arc));
        Some(CATALOG_GEN.fetch_add(1, Ordering::AcqRel) + 1)
    } else {
        None
    };
    if let Some(generation) = next_gen {
        TL_CATALOG.with(|cell| {
            if let Ok(mut slot) = cell.try_borrow_mut() {
                *slot = (generation, Some(arc));
            }
        });
    }
    resolved
}

fn with_active_catalog<R>(f: impl FnOnce(Option<&ActiveCatalog>) -> R) -> R {
    let generation = CATALOG_GEN.load(Ordering::Acquire);
    TL_CATALOG.with(|cell| {
        let needs_refresh = cell.borrow().0 != generation;
        if needs_refresh {
            let fresh = ACTIVE.read().ok().and_then(|g| g.clone());
            if let Ok(mut slot) = cell.try_borrow_mut() {
                *slot = (generation, fresh);
            }
        }
        let guard = cell.borrow();
        f(guard.1.as_deref())
    })
}

/// Monotonic generation counter incremented ONLY when the active locale catalog is replaced.
/// UI components can key derived view caches on this value for O(1) zero-lock invalidation.
pub(crate) fn catalog_generation() -> u64 {
    CATALOG_GEN.load(Ordering::Acquire)
}

/// Preflights a candidate language preference BEFORE saving or restarting.
/// Validates ONLY the target locale in a temporary bundle and drops it immediately so
/// multiple languages never remain resident in memory.
pub(crate) fn preflight_preference(pref: &str) -> Result<&'static LocaleInfo, PreflightError> {
    let trimmed = pref.trim();
    let target = if trimmed.eq_ignore_ascii_case(SYSTEM_PREF) {
        detect_system_locale()
    } else {
        find_exact(trimmed).ok_or(PreflightError::UnsupportedLocale)?
    };
    preflight_locale_in_sources(
        locales_pak_path().as_deref(),
        locales_dir().as_deref(),
        target,
    )?;
    Ok(target)
}

fn preflight_locale_in_sources(
    pak: Option<&Path>,
    dir: Option<&Path>,
    target: &'static LocaleInfo,
) -> Result<(), PreflightError> {
    let try_verify = |source: String| -> Result<(), PreflightError> {
        let bundle = build_bundle(target.tag, source)?;
        verify_critical_keys(&bundle)
    };
    let mut last_err = PreflightError::MissingPack;
    if let Some(pak_path) = pak {
        match read_single_locale_source_from_pak(pak_path, target.tag).and_then(try_verify) {
            Ok(()) => return Ok(()),
            Err(err) => last_err = err,
        }
    }
    if let Some(locales) = dir {
        match read_single_locale_source_from_dir(locales, target.tag).and_then(try_verify) {
            Ok(()) => return Ok(()),
            Err(err) => last_err = err,
        }
    }
    if target.tag == "en" {
        // Emergency compiled-in English catalog is always available for safe fallback to English.
        return Ok(());
    }
    Err(last_err)
}

pub(crate) fn is_loaded(tag: &str) -> bool {
    with_active_catalog(|cat| cat.is_some_and(|c| c.locale.tag == tag))
}

pub(crate) fn active() -> &'static LocaleInfo {
    with_active_catalog(|cat| cat.map_or_else(english_locale, |c| c.locale))
}

pub(crate) fn is_rtl() -> bool {
    active().rtl
}

pub(crate) fn is_turkish_casing() -> bool {
    matches!(active().tag, "tr" | "az")
}

pub(crate) fn uses_turkish_legal_urls() -> bool {
    active().tag == "tr"
}

pub(crate) fn bcp47_wide() -> Vec<u16> {
    with_active_catalog(|cat| {
        if let Some(c) = cat {
            c.bcp47_wide.to_vec()
        } else {
            english_locale().tag.encode_utf16().chain([0]).collect()
        }
    })
}

#[cfg(test)]
pub(crate) static I18N_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub(crate) fn disk_load_count() -> usize {
    DISK_LOAD_COUNT.load(Ordering::Relaxed)
}

#[cfg(test)]
pub(crate) fn emergency_hit_count() -> usize {
    EMERGENCY_HIT_COUNT.load(Ordering::Relaxed)
}

fn format_from_bundle(
    bundle: &ConcurrentBundle,
    id: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let msg = bundle.get_message(id)?;
    let pattern = msg.value()?;
    let mut errors = Vec::new();
    let value = bundle.format_pattern(pattern, args, &mut errors);
    if errors.is_empty() {
        Some(value.into_owned())
    } else {
        None
    }
}

/// Zero-lock, zero-allocation borrow of a pre-encoded UTF-16 slice (without trailing NUL)
/// ready to pass directly into Direct2D `DrawText` on hot paint frames.
pub(crate) fn with_wide<R>(id: &str, f: impl FnOnce(&[u16]) -> R) -> R {
    let mut cb = Some(f);
    let cached = with_active_catalog(|cat| {
        cat.and_then(|c| {
            c.static_cache
                .get(id)
                .map(|m| cb.take().expect("callback unused")(&m.utf16))
        })
    });
    if let Some(result) = cached {
        return result;
    }
    let fallback =
        with_active_catalog(|cat| cat.and_then(|c| format_from_bundle(&c.bundle, id, None)))
            .or_else(|| format_from_bundle(emergency_en_bundle(), id, None))
            .unwrap_or_else(|| id.to_owned());
    let wide: Vec<u16> = fallback.encode_utf16().collect();
    cb.take().expect("callback unused")(&wide)
}

/// Formats a message ID without arguments from the single active locale's pre-resolved cache.
pub(crate) fn t(id: &str) -> String {
    let cached = with_active_catalog(|cat| {
        cat.and_then(|c| {
            if let Some(m) = c.static_cache.get(id) {
                Some(m.utf8.to_string())
            } else {
                format_from_bundle(&c.bundle, id, None)
            }
        })
    });
    if let Some(rendered) = cached {
        return rendered;
    }
    format_from_bundle(emergency_en_bundle(), id, None).unwrap_or_else(|| id.to_owned())
}

/// Formats a parameterized message ID using Fluent variables & CLDR plural rules.
pub(crate) fn t_args<'a>(id: &str, pairs: &[(&'a str, FluentValue<'a>)]) -> String {
    let mut args = FluentArgs::with_capacity(pairs.len());
    for (k, v) in pairs {
        args.set(*k, v.clone());
    }
    let formatted =
        with_active_catalog(|cat| cat.and_then(|c| format_from_bundle(&c.bundle, id, Some(&args))));
    if let Some(rendered) = formatted {
        return rendered;
    }
    format_from_bundle(emergency_en_bundle(), id, Some(&args)).unwrap_or_else(|| id.to_owned())
}

pub(crate) fn continent_label(continent: Continent) -> String {
    t(continent.label_key())
}

pub(crate) fn current_language_button_label(pref: &str) -> String {
    let clean = sanitize_preference(pref);
    if clean == SYSTEM_PREF {
        let detected = detect_system_locale();
        t_args(
            "lang-picker-system-detected",
            &[("name", FluentValue::from(detected.autonym))],
        )
    } else {
        find_exact(clean)
            .map_or_else(|| english_locale().autonym, |l| l.autonym)
            .to_owned()
    }
}

#[cfg(test)]
pub(crate) fn loaded_from_disk() -> bool {
    with_active_catalog(|cat| cat.is_some_and(|c| c.from_disk))
}

#[cfg(test)]
pub(crate) fn loaded_from_pak() -> bool {
    with_active_catalog(|cat| cat.is_some_and(|c| c.from_pak))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    fn extract_ftl_keys_and_vars(source: &str) -> BTreeMap<String, BTreeSet<String>> {
        // Validate strict Fluent syntax via the real engine parser first.
        let _resource =
            FluentResource::try_new(source.to_owned()).expect("FTL file must parse cleanly");
        let mut map = BTreeMap::new();
        let mut current_key: Option<String> = None;
        let mut current_body = String::new();

        let flush = |key: &mut Option<String>,
                     body: &mut String,
                     out: &mut BTreeMap<String, BTreeSet<String>>| {
            if let Some(k) = key.take() {
                let vars = extract_vars(body);
                assert!(
                    out.insert(k.clone(), vars).is_none(),
                    "duplicate FTL message id: {k}"
                );
                body.clear();
            }
        };

        fn parse_message_header(line: &str) -> Option<(&str, &str)> {
            let first = line.as_bytes().first().copied()?;
            if !first.is_ascii_alphabetic() {
                return None;
            }
            let (lhs, rhs) = line.split_once('=')?;
            let key = lhs.trim();
            if !key.is_empty()
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                Some((key, rhs))
            } else {
                None
            }
        }

        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if let Some((key, rhs)) = parse_message_header(line) {
                flush(&mut current_key, &mut current_body, &mut map);
                current_key = Some(key.to_owned());
                current_body.push_str(rhs);
                current_body.push('\n');
            } else if current_key.is_some() {
                current_body.push_str(line);
                current_body.push('\n');
            }
        }
        flush(&mut current_key, &mut current_body, &mut map);
        map
    }

    fn extract_vars(body: &str) -> BTreeSet<String> {
        let mut vars = BTreeSet::new();
        let bytes = body.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'$' {
                let start = i + 1;
                let mut end = start;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric()
                        || bytes[end] == b'_'
                        || bytes[end] == b'-')
                {
                    end += 1;
                }
                if end > start {
                    vars.insert(body[start..end].to_owned());
                    i = end;
                    continue;
                }
            }
            i += 1;
        }
        vars
    }

    #[test]
    fn resolves_global_bcp47_tags_across_all_continents_and_falls_back_to_en() {
        assert_eq!(resolve_bcp47("tr-TR").tag, "tr");
        assert_eq!(resolve_bcp47("en-US").tag, "en");
        assert_eq!(resolve_bcp47("en-CA").tag, "en-CA");
        assert_eq!(resolve_bcp47("en-AU").tag, "en-AU");
        assert_eq!(resolve_bcp47("en-NZ").tag, "en-AU");
        assert_eq!(resolve_bcp47("es-ES").tag, "es");
        assert_eq!(resolve_bcp47("es-MX").tag, "es-MX");
        assert_eq!(resolve_bcp47("es-AR").tag, "es-419");
        assert_eq!(resolve_bcp47("pt-BR").tag, "pt-BR");
        assert_eq!(resolve_bcp47("pt-PT").tag, "pt");
        assert_eq!(resolve_bcp47("fr-FR").tag, "fr");
        assert_eq!(resolve_bcp47("fr-CA").tag, "fr-CA");
        assert_eq!(resolve_bcp47("no-NO").tag, "nb");
        assert_eq!(resolve_bcp47("cs-CZ").tag, "cs");
        assert_eq!(resolve_bcp47("az-Latn-AZ").tag, "az");
        assert_eq!(resolve_bcp47("zh-CN").tag, "zh-Hans");
        assert_eq!(resolve_bcp47("zh-SG").tag, "zh-Hans");
        assert_eq!(resolve_bcp47("zh-TW").tag, "zh-Hant");
        assert_eq!(resolve_bcp47("zh-HK").tag, "zh-Hant");
        assert_eq!(resolve_bcp47("ja-JP").tag, "ja");
        assert_eq!(resolve_bcp47("ko-KR").tag, "ko");
        assert_eq!(resolve_bcp47("hi-IN").tag, "hi");
        assert_eq!(resolve_bcp47("bn-BD").tag, "bn");
        assert_eq!(resolve_bcp47("ta-IN").tag, "ta");
        assert_eq!(resolve_bcp47("tl-PH").tag, "fil");
        assert_eq!(resolve_bcp47("quz-PE").tag, "qu");
        assert_eq!(resolve_bcp47("quz-BO").tag, "qu");
        assert_eq!(resolve_bcp47("quz").tag, "qu");
        assert_eq!(resolve_bcp47("ar-EG").tag, "ar");
        assert!(resolve_bcp47("ar-SA").rtl);
        assert!(resolve_bcp47("fa-IR").rtl);
        assert!(resolve_bcp47("he-IL").rtl);
        assert!(resolve_bcp47("ur-PK").rtl);
        assert_eq!(resolve_bcp47("sw-KE").tag, "sw");
        assert_eq!(resolve_bcp47("af-ZA").tag, "af");
        assert_eq!(resolve_bcp47("ha-NG").tag, "ha");
        assert_eq!(resolve_bcp47("am-ET").tag, "am");
        assert_eq!(resolve_bcp47("zu-ZA").tag, "zu");
        assert_eq!(resolve_bcp47("mi-NZ").tag, "mi");
        assert_eq!(resolve_bcp47("sm-WS").tag, "sm");
        assert_eq!(resolve_bcp47("fj-FJ").tag, "fj");
        assert_eq!(resolve_bcp47("xx-UNKNOWN").tag, "en");
        assert_eq!(resolve_bcp47("").tag, "en");
    }

    #[test]
    fn registry_covers_all_five_inhabited_continents_without_duplicates() {
        assert_eq!(SUPPORTED_LOCALES.len(), 73);
        let mut seen = BTreeSet::new();
        let mut continents = BTreeSet::new();
        for loc in SUPPORTED_LOCALES {
            assert!(seen.insert(loc.tag), "duplicate locale tag {}", loc.tag);
            assert!(!loc.autonym.trim().is_empty());
            continents.insert(loc.continent);
        }
        for c in Continent::ALL {
            assert!(continents.contains(&c), "missing continent {c:?}");
        }
    }

    #[test]
    fn lazy_init_loads_only_selected_locale_and_preflight_rejects_corrupt_packs() {
        let _guard = I18N_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let before = disk_load_count();
        let loaded = init_for_preference("tr");
        assert_eq!(loaded.tag, "tr");
        assert_eq!(disk_load_count(), before + 1);
        assert!(loaded_from_disk());
        let emergency_before = emergency_hit_count();
        assert_eq!(t("action-cut"), "Kes");
        assert_eq!(emergency_hit_count(), emergency_before);
        assert!(is_turkish_casing());

        // Preflight rejects unsupported tags and missing/corrupted directories without changing active locale.
        assert_eq!(
            preflight_preference("zz-invalid"),
            Err(PreflightError::UnsupportedLocale)
        );
        let temp = std::env::temp_dir().join(format!("vellium-i18n-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let corrupt = temp.join("de.ftl");
        let _ = fs::write(&corrupt, "broken = { $missing\n");
        let de = find_exact("de").expect("de");
        assert_eq!(
            preflight_locale_in_sources(None, Some(&temp), de),
            Err(PreflightError::InvalidSyntax)
        );
        let _ = fs::remove_file(&corrupt);
        assert_eq!(
            preflight_locale_in_sources(None, Some(&temp), de),
            Err(PreflightError::MissingPack)
        );
        let _ = fs::remove_dir(&temp);
        // Active locale stayed untouched.
        assert_eq!(active().tag, "tr");
    }

    #[test]
    fn all_global_locale_ftl_files_have_exact_key_and_placeholder_parity_with_en() {
        let dir = locales_dir().expect("locales directory must exist in repository");
        let disk_ftl_count = fs::read_dir(&dir)
            .expect("locales dir readable")
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("ftl"))
            .count();
        assert_eq!(
            disk_ftl_count,
            SUPPORTED_LOCALES.len(),
            "locales/ must have exact 1:1 parity with SUPPORTED_LOCALES (73)"
        );
        let en_src =
            fs::read_to_string(dir.join("en.ftl")).expect("locales/en.ftl must be readable");
        let en_keys = extract_ftl_keys_and_vars(&en_src);
        assert!(
            en_keys.len() >= 200,
            "expected complete canonical catalog in en.ftl, got {}",
            en_keys.len()
        );

        for loc in SUPPORTED_LOCALES {
            let path = dir.join(format!("{}.ftl", loc.tag));
            assert!(path.is_file(), "missing locale pack: {}", path.display());
            let src = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed reading {}: {e}", path.display()));
            // No U+2013/U+2014 dashes in authored UI copy (V-18/V-23) — skip leading `#` comment lines.
            for (idx, line) in src.lines().enumerate() {
                if !line.trim_start().starts_with('#') {
                    assert!(
                        !line.contains('\u{2013}') && !line.contains('\u{2014}'),
                        "disallowed en/em dash in {}:{}",
                        path.display(),
                        idx + 1
                    );
                }
            }
            let keys = extract_ftl_keys_and_vars(&src);
            let missing: Vec<_> = en_keys.keys().filter(|k| !keys.contains_key(*k)).collect();
            let extra: Vec<_> = keys.keys().filter(|k| !en_keys.contains_key(*k)).collect();
            assert!(
                missing.is_empty(),
                "locale {} missing keys: {missing:?}",
                loc.tag
            );
            assert!(
                extra.is_empty(),
                "locale {} has extra keys: {extra:?}",
                loc.tag
            );
            for (k, expected_vars) in &en_keys {
                let actual_vars = &keys[k];
                assert_eq!(
                    actual_vars, expected_vars,
                    "placeholder mismatch in locale {} for key {k}",
                    loc.tag
                );
            }
            // Runtime formatting smoke check with real Fluent arguments.
            let bundle = build_bundle(loc.tag, src)
                .unwrap_or_else(|e| panic!("bundle build failed for {}: {e:?}", loc.tag));
            verify_critical_keys(&bundle)
                .unwrap_or_else(|e| panic!("critical keys failed for {}: {e:?}", loc.tag));
            let mut stats_args = FluentArgs::new();
            stats_args.set("words", FluentValue::from(3_usize));
            stats_args.set("chars", FluentValue::from(14_usize));
            stats_args.set("lines", FluentValue::from(2_usize));
            let rendered_stats = format_from_bundle(&bundle, "panel-stats", Some(&stats_args))
                .unwrap_or_else(|| panic!("panel-stats failed formatting in {}", loc.tag));
            assert!(rendered_stats.contains('3') && rendered_stats.contains("14"));
        }
    }

    fn parse_raw_ftl_messages(source: &str) -> std::collections::BTreeMap<String, String> {
        let mut msgs = std::collections::BTreeMap::new();
        let mut cur_key: Option<String> = None;
        let mut cur_lines: Vec<&str> = Vec::new();
        for line in source.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                if let Some(k) = cur_key.take() {
                    msgs.insert(k, cur_lines.join("\n").trim().to_owned());
                    cur_lines.clear();
                }
                continue;
            }
            if !line.starts_with(char::is_whitespace)
                && let Some((k, v)) = line.split_once('=')
            {
                if let Some(prev) = cur_key.take() {
                    msgs.insert(prev, cur_lines.join("\n").trim().to_owned());
                    cur_lines.clear();
                }
                cur_key = Some(k.trim().to_owned());
                cur_lines.push(v.trim());
            } else if cur_key.is_some() {
                cur_lines.push(trimmed);
            }
        }
        if let Some(k) = cur_key {
            msgs.insert(k, cur_lines.join("\n").trim().to_owned());
        }
        msgs
    }

    #[test]
    fn non_english_locales_have_no_unintended_english_leaks() {
        let dir = locales_dir().expect("locales directory must exist in repository");
        let en_src = fs::read_to_string(dir.join("en.ftl")).expect("en.ftl readable");
        let en_bundle = build_bundle("en", en_src.clone()).expect("en bundle");
        let en_static = build_static_cache(&en_bundle, &en_src);
        let en_all = parse_raw_ftl_messages(&en_src);

        // Only genuine international cognates, technical proper names, or identical orthographies
        // across specific languages are permitted to match English verbatim.
        let is_allowed_cognate = |tag: &str, key: &str| -> bool {
            matches!(
                key,
                "about-msref-0"
                    | "about-msref-1"
                    | "about-msref-2"
                    | "about-msref-3"
                    | "about-msref-4"
                    | "lang-picker-rtl-badge"
            ) || matches!(
                (tag, key),
                (
                    "az" | "ca"
                        | "da"
                        | "de"
                        | "es"
                        | "es-419"
                        | "es-MX"
                        | "fil"
                        | "id"
                        | "nb"
                        | "pt"
                        | "pt-BR"
                        | "ro"
                        | "sq"
                        | "sv"
                        | "tr",
                    "settings-size-md",
                ) | (
                    "es" | "es-419" | "es-MX" | "id" | "it" | "ms" | "nb" | "ro" | "sm" | "sw",
                    "continent-asia",
                ) | (
                    "ca" | "fil" | "ha" | "it" | "ms" | "pl" | "pt-BR" | "ro" | "sw",
                    "continent-oceania",
                ) | ("fr" | "fr-CA", "continent-europe" | "installer-options-btn",)
                    | ("it" | "ro", "continent-africa")
                    | (
                        "de" | "es" | "es-419" | "es-MX" | "id" | "pt" | "pt-BR",
                        "settings-layout-horizontal",
                    )
                    | ("da" | "de" | "it" | "pt-BR" | "sv", "settings-field-layout")
                    | (
                        "da" | "de" | "nb" | "pl" | "sv",
                        "lang-picker-system-detected"
                    )
                    | ("fr" | "nl" | "ro", "about-legal-14")
                    | ("ro", "settings-layout-radial")
                    | ("de" | "nl", "installer-err-details-prefix")
                    | ("fr" | "fr-CA" | "sv" | "da", "clipboard-ttl-session")
                    | ("de" | "nl" | "da" | "pt-BR", "clipboard-type-url")
                    | (
                        "fr" | "fr-CA" | "fi",
                        "clipboard-age-sec" | "clipboard-unit-sec"
                    )
                    | (
                        "fr" | "fr-CA"
                            | "es"
                            | "es-419"
                            | "es-MX"
                            | "pt"
                            | "pt-BR"
                            | "it"
                            | "nl"
                            | "pl"
                            | "sv"
                            | "cs"
                            | "ro"
                            | "da"
                            | "fi"
                            | "nb"
                            | "sk"
                            | "hr"
                            | "sl"
                            | "lv"
                            | "et"
                            | "ca"
                            | "sq"
                            | "ht"
                            | "qu"
                            | "ms"
                            | "fil"
                            | "af"
                            | "sm"
                            | "fj",
                        "clipboard-age-min" | "clipboard-unit-min",
                    )
                    | ("de" | "fr" | "fr-CA" | "da" | "nb", "settings-theme-rose")
                    | (
                        "fr" | "fr-CA" | "nl" | "ro" | "da" | "af",
                        "settings-theme-violet"
                    )
                    | ("fr" | "fr-CA", "settings-theme-mono")
                    | ("pl" | "ro" | "da" | "hr" | "sl", "settings-theme-ocean")
                    | (_, "settings-theme-nord")
                    | (
                        "de" | "nl"
                            | "da"
                            | "nb"
                            | "sv"
                            | "is"
                            | "af"
                            | "hr"
                            | "sl"
                            | "et"
                            | "pl"
                            | "cs"
                            | "sk",
                        "settings-theme-amber"
                    )
                    | ("nb", "settings-theme-glass")
                    | ("ro" | "ht", "theme-picker-solid-tag")
            )
        };

        let mut unexpected = Vec::new();
        for loc in SUPPORTED_LOCALES {
            if matches!(loc.tag, "en" | "en-CA" | "en-AU") {
                continue;
            }
            let src = fs::read_to_string(dir.join(format!("{}.ftl", loc.tag)))
                .unwrap_or_else(|e| panic!("failed reading {}.ftl: {e}", loc.tag));
            let bundle = build_bundle(loc.tag, src.clone()).expect("locale bundle");
            let cache = build_static_cache(&bundle, &src);
            for (key, en_val) in &en_static {
                if let Some(val) = cache.get(key)
                    && val.utf8 == en_val.utf8
                    && !is_allowed_cognate(loc.tag, key)
                {
                    unexpected.push(format!("{}:{}='{}'", loc.tag, key, val.utf8));
                }
            }
            // Also scan ALL parameterized FTL messages (e.g. `{ $count }`, `{ $ver }`) so
            // parameterized templates can never silently leak untranslated English either.
            let loc_all = parse_raw_ftl_messages(&src);
            for (key, en_raw) in &en_all {
                if !en_static.contains_key(key.as_str())
                    && let Some(loc_raw) = loc_all.get(key)
                    && loc_raw == en_raw
                    && !is_allowed_cognate(loc.tag, key)
                {
                    unexpected.push(format!("{}:{}='{}'", loc.tag, key, loc_raw));
                }
            }
        }
        assert!(
            unexpected.is_empty(),
            "unexpected English leaks detected in non-English locales: {unexpected:?}"
        );
    }

    fn build_test_pak(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let count = entries.len();
        let data_start = PAK_HEADER_LEN + count * PAK_ENTRY_LEN;
        let mut compressed = Vec::with_capacity(count);
        for &(_, raw) in entries {
            compressed.push(miniz_oxide::deflate::compress_to_vec(raw, 8));
        }
        let mut out =
            Vec::with_capacity(data_start + compressed.iter().map(Vec::len).sum::<usize>());
        out.extend_from_slice(&PAK_MAGIC);
        out.extend_from_slice(&PAK_VERSION.to_le_bytes());
        out.extend_from_slice(&(count as u16).to_le_bytes());
        out.extend_from_slice(&0_u32.to_le_bytes());
        let mut cursor = data_start as u32;
        for (&(tag, raw), comp) in entries.iter().zip(compressed.iter()) {
            let tag_bytes = tag.as_bytes();
            assert!(tag_bytes.len() <= 15);
            out.push(tag_bytes.len() as u8);
            let mut padded = [0_u8; 15];
            padded[..tag_bytes.len()].copy_from_slice(tag_bytes);
            out.extend_from_slice(&padded);
            out.extend_from_slice(&cursor.to_le_bytes());
            out.extend_from_slice(&(comp.len() as u32).to_le_bytes());
            out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
            out.extend_from_slice(&crc32_ieee(raw).to_le_bytes());
            cursor += comp.len() as u32;
        }
        for comp in &compressed {
            out.extend_from_slice(comp);
        }
        out
    }

    #[test]
    fn locales_pak_round_trips_all_73_locales_lazily_and_rejects_tampering() {
        let _guard = I18N_TEST_LOCK
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let dir = locales_dir().expect("locales directory must exist");
        let mut raw_files: Vec<(&'static str, Vec<u8>)> =
            Vec::with_capacity(SUPPORTED_LOCALES.len());
        for loc in SUPPORTED_LOCALES {
            let bytes = fs::read(dir.join(format!("{}.ftl", loc.tag))).expect("read ftl");
            raw_files.push((loc.tag, bytes));
        }
        let refs: Vec<(&str, &[u8])> = raw_files.iter().map(|(t, b)| (*t, b.as_slice())).collect();
        let pak_bytes = build_test_pak(&refs);
        let raw_sum: usize = raw_files.iter().map(|(_, b)| b.len()).sum();
        assert!(
            pak_bytes.len() < raw_sum / 2,
            "expected >50% compression ratio for locales.pak (raw={raw_sum}, pak={})",
            pak_bytes.len()
        );

        let pak_path = std::env::temp_dir().join(format!(
            "vellium-locales-pak-test-{}.pak",
            std::process::id()
        ));
        fs::write(&pak_path, &pak_bytes).expect("write test pak");

        // Verify byte-for-byte recovery and CRC-32 for EVERY ONE of the 73 locales.
        for (tag, expected_bytes) in &raw_files {
            let decoded = read_single_locale_source_from_pak(&pak_path, tag)
                .unwrap_or_else(|e| panic!("pak decode failed for {tag}: {e:?}"));
            assert_eq!(decoded.as_bytes(), expected_bytes.as_slice());
        }

        // Verify lazy single-locale load + static UTF-8/UTF-16 cache from locales.pak.
        let before_loads = disk_load_count();
        let gen_before = catalog_generation();
        let ja = find_exact("ja").expect("ja");
        let cat = load_active_locale_from_sources(Some(&pak_path), None, ja);
        let resolved = install_active_catalog(cat);
        assert_eq!(resolved.tag, "ja");
        assert_eq!(disk_load_count(), before_loads + 1);
        assert!(catalog_generation() > gen_before);
        assert!(loaded_from_disk());
        assert!(loaded_from_pak());
        let emergency_before = emergency_hit_count();
        let cut_str = t("action-cut");
        assert!(!cut_str.is_empty());
        with_wide("action-cut", |wide| {
            assert_eq!(String::from_utf16_lossy(wide), cut_str);
        });
        assert_eq!(emergency_hit_count(), emergency_before);

        // Missing locale tag inside valid pak returns MissingPack.
        assert_eq!(
            read_single_locale_source_from_pak(&pak_path, "zz"),
            Err(PreflightError::MissingPack)
        );

        // Tampered payload byte is rejected by CRC-32 / inflate.
        let mut tampered = pak_bytes.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0xFF;
        let tampered_path = std::env::temp_dir().join(format!(
            "vellium-locales-pak-tampered-{}.pak",
            std::process::id()
        ));
        fs::write(&tampered_path, &tampered).expect("write tampered pak");
        let last_tag = raw_files.last().expect("non-empty").0;
        assert_eq!(
            read_single_locale_source_from_pak(&tampered_path, last_tag),
            Err(PreflightError::InvalidSyntax)
        );

        // Zip-bomb oversized raw_len header (> PAK_MAX_RAW_BYTES) is rejected before inflate.
        let mut bomb = pak_bytes;
        let raw_len_pos = PAK_HEADER_LEN + 24;
        bomb[raw_len_pos..raw_len_pos + 4].copy_from_slice(&(10_000_000_u32).to_le_bytes());
        fs::write(&tampered_path, &bomb).expect("write bomb pak");
        let first_tag = raw_files[0].0;
        assert_eq!(
            read_single_locale_source_from_pak(&tampered_path, first_tag),
            Err(PreflightError::InvalidSyntax)
        );

        let _ = fs::remove_file(&pak_path);
        let _ = fs::remove_file(&tampered_path);
    }

    #[test]
    fn preferred_ui_languages_pick_first_supported_display_language() {
        let to_multi_sz = |items: &[&str]| -> Vec<u16> {
            let mut buf = Vec::new();
            for item in items {
                buf.extend(item.encode_utf16());
                buf.push(0);
            }
            buf.push(0);
            buf
        };
        // Unsupported primary display language skips cleanly to supported secondary UI language.
        let list = to_multi_sz(&["zz-ZZ", "tr-TR", "en-US"]);
        assert_eq!(
            resolve_preferred_ui_languages(&list).map(|l| l.tag),
            Some("tr")
        );
        // English Display Language wins over non-English entries later in list.
        let en_first = to_multi_sz(&["en-US", "tr-TR"]);
        assert_eq!(
            resolve_preferred_ui_languages(&en_first).map(|l| l.tag),
            Some("en")
        );
        // Pluricentric script/region preserved verbatim from MUI list.
        let zh_tw = to_multi_sz(&["zh-Hant-TW", "en-US"]);
        assert_eq!(
            resolve_preferred_ui_languages(&zh_tw).map(|l| l.tag),
            Some("zh-Hant")
        );
        // Empty list returns None so caller falls back cleanly.
        assert_eq!(resolve_preferred_ui_languages(&[0]), None);
    }

    #[test]
    fn compact_panel_and_action_labels_stay_bounded_across_all_73_locales() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
        let compact_keys = [
            "panel-prev",
            "panel-next",
            "panel-back",
            "action-cut",
            "action-copy",
            "action-paste",
            "action-history",
            "action-delete",
        ];
        for loc in SUPPORTED_LOCALES {
            let path = dir.join(format!("{}.ftl", loc.tag));
            let src = fs::read_to_string(&path).expect("read locale ftl");
            let bundle = build_bundle(loc.tag, src).expect("parse locale ftl");
            for key in compact_keys {
                let val = format_from_bundle(&bundle, key, None)
                    .unwrap_or_else(|| panic!("missing {key} in {}", loc.tag));
                let trimmed = val.trim();
                assert!(
                    !trimmed.is_empty() && trimmed.chars().count() <= 32,
                    "compact label {key} in {} out of bounds: {:?} ({} chars)",
                    loc.tag,
                    trimmed,
                    trimmed.chars().count()
                );
            }
        }
    }

    #[test]
    fn all_source_i18n_literal_keys_exist_in_en_ftl() {
        fn collect_rs(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    collect_rs(&path, out);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    out.push(path);
                }
            }
        }

        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let en_src = fs::read_to_string(manifest.join("locales/en.ftl")).expect("read en.ftl");
        let en_keys = parse_raw_ftl_messages(&en_src);

        let mut files = Vec::new();
        collect_rs(&manifest.join("src"), &mut files);
        let mut missing = Vec::new();
        for path in files {
            let Ok(src) = fs::read_to_string(&path) else {
                continue;
            };
            // Only scan production code (stop before `#[cfg(test)]`).
            let prod = src.split("#[cfg(test)]").next().unwrap_or(&src);
            for needle in ["i18n::t(\"", "i18n::t_args(\""] {
                let mut rest = prod;
                while let Some(pos) = rest.find(needle) {
                    let after = &rest[pos + needle.len()..];
                    if let Some(end) = after.find('"') {
                        let key = &after[..end];
                        if !en_keys.contains_key(key) {
                            missing.push(format!("{}: {key}", path.display()));
                        }
                        rest = &after[end + 1..];
                    } else {
                        break;
                    }
                }
            }
        }
        assert!(
            missing.is_empty(),
            "missing FTL keys referenced in Rust source: {missing:?}"
        );
    }

    #[test]
    fn bcp47_and_lang_id_preserve_script_region_and_serbian_variants() {
        assert_eq!(
            resolve_bcp47_opt("zh-Hans-HK").map(|l| l.tag),
            Some("zh-Hans")
        );
        assert_eq!(resolve_bcp47_opt("es-US").map(|l| l.tag), Some("es-419"));
        assert_eq!(from_lang_id(0x081a).tag, "sr");
        assert_eq!(from_lang_id(0x0c1a).tag, "sr");
        assert_eq!(from_lang_id(0x0404).tag, "zh-Hant");
        assert_eq!(from_lang_id(0x0c04).tag, "zh-Hant");
    }
}
