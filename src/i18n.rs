//! Centralized lazy-loading Project Fluent (`fluent-bundle`) i18n engine.
//!
//! Architecture guarantees (V-04 / V-09 / LANG-01..LANG-04):
//! - Global locale registry spanning Europe, Americas, Asia, Africa, and Oceania (73 locales).
//! - At startup, ONLY the single resolved active locale `.ftl` file is read from disk and parsed
//!   into a single `FluentBundle`. Zero other locale bundles are opened, read, or parsed into RAM.
//! - Emergency compiled-in `en.ftl` fallback is parsed lazily ONLY if disk resources are missing
//!   or an unexpected runtime lookup fails.
//! - Changing language preflights ONLY the target `.ftl` file in a temporary bundle (immediately
//!   dropped after validation) before persisting the preference atomically and restarting cleanly.
use fluent_bundle::{FluentArgs, FluentResource, FluentValue, concurrent::FluentBundle};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        OnceLock, RwLock,
        atomic::{AtomicUsize, Ordering},
    },
};
use unic_langid::LanguageIdentifier;
use windows::Win32::Globalization::{GetUserDefaultLocaleName, GetUserDefaultUILanguage};

/// Emergency English dictionary used ONLY if the on-disk `locales/` directory is deleted or a
/// message lookup unexpectedly fails. Never parsed during normal startup.
const EMERGENCY_EN_FTL: &str = include_str!("../locales/en.ftl");

pub(crate) const SYSTEM_PREF: &str = "system";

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

struct ActiveCatalog {
    locale: &'static LocaleInfo,
    bundle: ConcurrentBundle,
    #[cfg(test)]
    from_disk: bool,
}

static ACTIVE: RwLock<Option<ActiveCatalog>> = RwLock::new(None);
static EMERGENCY_EN: OnceLock<ConcurrentBundle> = OnceLock::new();
static DISK_LOAD_COUNT: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
static EMERGENCY_HIT_COUNT: AtomicUsize = AtomicUsize::new(0);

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

/// Resolves any BCP-47 locale tag (e.g. `tr-TR`, `zh-TW`, `es-MX`, `pt-PT`, `en-NZ`, `tl-PH`)
/// into the closest supported locale, falling back strictly to `en` when unsupported.
pub(crate) fn resolve_bcp47(raw: &str) -> &'static LocaleInfo {
    let trimmed = raw.trim().replace('_', "-");
    if trimmed.is_empty() {
        return english_locale();
    }
    if let Some(exact) = find_exact(&trimmed) {
        return exact;
    }
    let Ok(parsed) = trimmed.parse::<LanguageIdentifier>() else {
        return english_locale();
    };
    let lang = parsed.language.as_str();
    let script = parsed.script.as_ref().map(|s| s.as_str());
    let region = parsed.region.as_ref().map(|r| r.as_str());

    // Script- and region-aware disambiguation for pluricentric global languages.
    match lang {
        "zh" => {
            if matches!(script, Some("Hant")) || matches!(region, Some("TW" | "HK" | "MO")) {
                return find_exact("zh-Hant").unwrap_or_else(english_locale);
            }
            return find_exact("zh-Hans").unwrap_or_else(english_locale);
        }
        "es" => {
            if matches!(region, Some("MX")) {
                return find_exact("es-MX").unwrap_or_else(english_locale);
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
                        | "UY"
                        | "VE"
                )
            ) {
                return find_exact("es-419").unwrap_or_else(english_locale);
            }
            return find_exact("es").unwrap_or_else(english_locale);
        }
        "pt" => {
            if matches!(region, Some("BR")) {
                return find_exact("pt-BR").unwrap_or_else(english_locale);
            }
            return find_exact("pt").unwrap_or_else(english_locale);
        }
        "fr" => {
            if matches!(region, Some("CA")) {
                return find_exact("fr-CA").unwrap_or_else(english_locale);
            }
            return find_exact("fr").unwrap_or_else(english_locale);
        }
        "en" => {
            if matches!(region, Some("CA")) {
                return find_exact("en-CA").unwrap_or_else(english_locale);
            }
            if matches!(region, Some("AU" | "NZ")) {
                return find_exact("en-AU").unwrap_or_else(english_locale);
            }
            return english_locale();
        }
        "no" | "nb" | "nn" => return find_exact("nb").unwrap_or_else(english_locale),
        "mo" | "ro" => return find_exact("ro").unwrap_or_else(english_locale),
        "tl" | "fil" => return find_exact("fil").unwrap_or_else(english_locale),
        "he" | "iw" => return find_exact("he").unwrap_or_else(english_locale),
        "id" | "in" => return find_exact("id").unwrap_or_else(english_locale),
        _ => {}
    }

    SUPPORTED_LOCALES
        .iter()
        .find(|info| info.tag.eq_ignore_ascii_case(lang))
        .unwrap_or_else(english_locale)
}

/// Detects the current Windows user's display locale via BCP-47 `GetUserDefaultLocaleName`
/// with a `GetUserDefaultUILanguage` primary-ID fallback.
pub(crate) fn detect_system_locale() -> &'static LocaleInfo {
    let mut buf = [0_u16; 85]; // LOCALE_NAME_MAX_LENGTH
    // SAFETY: Read-only query into a fixed-size stack buffer for the user's BCP-47 locale name.
    let len = unsafe { GetUserDefaultLocaleName(&mut buf) };
    if len > 1 {
        let slice = &buf[..(len as usize - 1)];
        let name = String::from_utf16_lossy(slice);
        if !name.trim().is_empty() {
            return resolve_bcp47(&name);
        }
    }
    // SAFETY: Read-only fallback to the user's Windows UI LANGID.
    let primary = unsafe { GetUserDefaultUILanguage() } & 0x03ff;
    from_primary_lang_id(primary)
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

/// Resolves the `locales/` directory containing individual `<tag>.ftl` bundles.
pub(crate) fn locales_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let beside_exe = dir.join("locales");
        if beside_exe.is_dir() {
            return Some(beside_exe);
        }
        // Development convenience for `target/{debug,release}/context-actions.exe` and test runners.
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

fn verify_critical_keys(bundle: &ConcurrentBundle) -> Result<(), PreflightError> {
    for key in CRITICAL_PREFLIGHT_KEYS {
        if !bundle.has_message(key) {
            return Err(PreflightError::MissingRequiredKeys);
        }
    }
    Ok(())
}

fn load_single_locale_from_dir(
    dir: &Path,
    locale: &'static LocaleInfo,
) -> Result<ConcurrentBundle, PreflightError> {
    // Allowlisted static tag guarantees zero path traversal.
    let path = dir.join(format!("{}.ftl", locale.tag));
    let content = fs::read_to_string(&path).map_err(|_| PreflightError::MissingPack)?;
    let bundle = build_bundle(locale.tag, content)?;
    verify_critical_keys(&bundle)?;
    Ok(bundle)
}

fn emergency_en_bundle() -> &'static ConcurrentBundle {
    #[cfg(test)]
    EMERGENCY_HIT_COUNT.fetch_add(1, Ordering::Relaxed);
    EMERGENCY_EN.get_or_init(|| {
        build_bundle("en", EMERGENCY_EN_FTL.to_owned())
            .expect("compiled-in emergency en.ftl must parse cleanly")
    })
}

/// Initializes (or replaces, for the pre-install Setup wizard) the single active locale bundle.
/// Reads and parses STRICTLY ONE `.ftl` file matching `pref`. Zero other languages are loaded.
pub(crate) fn init_for_preference(pref: &str) -> &'static LocaleInfo {
    let target = resolve_preference(pref);
    load_active_locale(target)
}

/// Loads STRICTLY ONE explicit `LocaleInfo` into the active engine, dropping any previous bundle.
pub(crate) fn load_active_locale(locale: &'static LocaleInfo) -> &'static LocaleInfo {
    let catalog = if let Some(dir) = locales_dir() {
        match load_single_locale_from_dir(&dir, locale) {
            Ok(bundle) => {
                DISK_LOAD_COUNT.fetch_add(1, Ordering::Relaxed);
                ActiveCatalog {
                    locale,
                    bundle,
                    #[cfg(test)]
                    from_disk: true,
                }
            }
            Err(_) if locale.tag != "en" => {
                // Disk pack missing/corrupted for target: try disk en.ftl first, then emergency EN.
                if let Ok(en_bundle) = load_single_locale_from_dir(&dir, english_locale()) {
                    DISK_LOAD_COUNT.fetch_add(1, Ordering::Relaxed);
                    ActiveCatalog {
                        locale: english_locale(),
                        bundle: en_bundle,
                        #[cfg(test)]
                        from_disk: true,
                    }
                } else {
                    ActiveCatalog {
                        locale: english_locale(),
                        bundle: build_bundle("en", EMERGENCY_EN_FTL.to_owned())
                            .expect("emergency en.ftl"),
                        #[cfg(test)]
                        from_disk: false,
                    }
                }
            }
            Err(_) => ActiveCatalog {
                locale: english_locale(),
                bundle: build_bundle("en", EMERGENCY_EN_FTL.to_owned()).expect("emergency en.ftl"),
                #[cfg(test)]
                from_disk: false,
            },
        }
    } else {
        // Standalone executable launched without `locales/` folder: safe English fallback.
        ActiveCatalog {
            locale: english_locale(),
            bundle: build_bundle("en", EMERGENCY_EN_FTL.to_owned()).expect("emergency en.ftl"),
            #[cfg(test)]
            from_disk: false,
        }
    };

    let resolved = catalog.locale;
    if let Ok(mut guard) = ACTIVE.write() {
        *guard = Some(catalog);
    }
    resolved
}

/// Preflights a candidate language preference BEFORE saving or restarting.
/// Validates ONLY the target `.ftl` file in a temporary bundle and drops it immediately so
/// multiple languages never remain resident in memory.
pub(crate) fn preflight_preference(pref: &str) -> Result<&'static LocaleInfo, PreflightError> {
    let trimmed = pref.trim();
    let target = if trimmed.eq_ignore_ascii_case(SYSTEM_PREF) {
        detect_system_locale()
    } else {
        find_exact(trimmed).ok_or(PreflightError::UnsupportedLocale)?
    };
    preflight_locale_in_dir(locales_dir().as_deref(), target)?;
    Ok(target)
}

fn preflight_locale_in_dir(
    dir: Option<&Path>,
    target: &'static LocaleInfo,
) -> Result<(), PreflightError> {
    match dir {
        Some(locales) => {
            let temp_bundle = load_single_locale_from_dir(locales, target)?;
            drop(temp_bundle);
            Ok(())
        }
        None if target.tag == "en" => Ok(()),
        None => Err(PreflightError::MissingPack),
    }
}

pub(crate) fn is_loaded(tag: &str) -> bool {
    ACTIVE
        .read()
        .ok()
        .and_then(|g| g.as_ref().map(|c| c.locale.tag == tag))
        .unwrap_or(false)
}

pub(crate) fn active() -> &'static LocaleInfo {
    if let Ok(guard) = ACTIVE.read()
        && let Some(cat) = guard.as_ref()
    {
        return cat.locale;
    }
    english_locale()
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
    active().tag.encode_utf16().chain([0]).collect()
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

/// Formats a message ID without arguments from the single active Fluent bundle.
pub(crate) fn t(id: &str) -> String {
    if let Ok(guard) = ACTIVE.read()
        && let Some(cat) = guard.as_ref()
        && let Some(rendered) = format_from_bundle(&cat.bundle, id, None)
    {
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
    if let Ok(guard) = ACTIVE.read()
        && let Some(cat) = guard.as_ref()
        && let Some(rendered) = format_from_bundle(&cat.bundle, id, Some(&args))
    {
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
    ACTIVE
        .read()
        .ok()
        .and_then(|g| g.as_ref().map(|c| c.from_disk))
        .unwrap_or(false)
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
            preflight_locale_in_dir(Some(&temp), de),
            Err(PreflightError::InvalidSyntax)
        );
        let _ = fs::remove_file(&corrupt);
        assert_eq!(
            preflight_locale_in_dir(Some(&temp), de),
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
}
