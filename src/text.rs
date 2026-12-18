//! Local text transformations and explicit browser handoffs.
use base64::{Engine, engine::general_purpose::STANDARD};
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy)]
pub(super) enum Transform {
    Upper,
    Lower,
    Title,
    Sentence,
    Swap,
    Camel,
    Pascal,
    Snake,
    LoudSnake,
    Kebab,
    Train,
    Dot,
    Trim,
    Collapse,
    RemoveBlankLines,
    RemoveBreaks,
    JoinLines,
    UniqueLines,
    SortLines,
    ReverseLines,
    Normalize,
    UrlEncode,
    UrlDecode,
    HtmlEscape,
    HtmlUnescape,
    Base64Encode,
    Base64Decode,
}

pub(super) const TRANSFORMS: &[(Transform, Option<&str>, &str)] = &[
    (Transform::Upper, Some("transform-upper"), "UPPERCASE"),
    (Transform::Lower, Some("transform-lower"), "lowercase"),
    (Transform::Title, Some("transform-title"), "Title Case"),
    (
        Transform::Sentence,
        Some("transform-sentence"),
        "Sentence case",
    ),
    (
        Transform::Swap,
        Some("transform-swap"),
        "Invert letter case",
    ),
    (Transform::Camel, None, "camelCase"),
    (Transform::Pascal, None, "PascalCase"),
    (Transform::Snake, None, "snake_case"),
    (Transform::LoudSnake, None, "SCREAMING_SNAKE_CASE"),
    (Transform::Kebab, None, "kebab-case"),
    (Transform::Train, None, "Train-Case"),
    (Transform::Dot, None, "dot.case"),
    (Transform::Trim, Some("transform-trim"), "Trim whitespace"),
    (
        Transform::Collapse,
        Some("transform-collapse"),
        "Collapse repeated whitespace",
    ),
    (
        Transform::RemoveBlankLines,
        Some("transform-remove-blank-lines"),
        "Remove blank lines",
    ),
    (
        Transform::RemoveBreaks,
        Some("transform-remove-breaks"),
        "Remove line breaks",
    ),
    (
        Transform::JoinLines,
        Some("transform-join-lines"),
        "Join lines",
    ),
    (
        Transform::UniqueLines,
        Some("transform-unique-lines"),
        "Remove duplicate lines",
    ),
    (
        Transform::SortLines,
        Some("transform-sort-lines"),
        "Sort lines",
    ),
    (
        Transform::ReverseLines,
        Some("transform-reverse-lines"),
        "Reverse line order",
    ),
    (
        Transform::Normalize,
        Some("transform-normalize"),
        "Normalize Unicode (NFC)",
    ),
    (
        Transform::UrlEncode,
        Some("transform-url-encode"),
        "URL encode",
    ),
    (
        Transform::UrlDecode,
        Some("transform-url-decode"),
        "URL decode",
    ),
    (
        Transform::HtmlEscape,
        Some("transform-html-escape"),
        "HTML escape",
    ),
    (
        Transform::HtmlUnescape,
        Some("transform-html-unescape"),
        "HTML unescape",
    ),
    (
        Transform::Base64Encode,
        Some("transform-base64-encode"),
        "Base64 encode",
    ),
    (
        Transform::Base64Decode,
        Some("transform-base64-decode"),
        "Base64 decode",
    ),
];

pub(super) fn transform_label_key(index: usize) -> Option<(Option<&'static str>, &'static str)> {
    TRANSFORMS
        .get(index)
        .map(|&(_, key, literal)| (key, literal))
}

pub(super) fn transform_label(index: usize) -> String {
    match transform_label_key(index) {
        Some((Some(key), _)) => crate::i18n::t(key),
        Some((None, literal)) => literal.to_owned(),
        None => String::new(),
    }
}

fn push_case(out: &mut String, character: char, upper: bool, tr: bool) {
    match (tr, upper, character) {
        (true, true, 'i') => out.push('İ'),
        (true, true, 'ı') => out.push('I'),
        (true, false, 'I') => out.push('ı'),
        (true, false, 'İ') => out.push('i'),
        (_, true, _) => out.extend(character.to_uppercase()),
        _ => out.extend(character.to_lowercase()),
    }
}

fn change_case(text: &str, upper: bool, tr: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        push_case(&mut out, c, upper, tr);
    }
    out
}

fn push_capitalized(out: &mut String, text: &str, tr: bool) {
    let mut chars = text.chars();
    if let Some(first) = chars.next() {
        push_case(out, first, true, tr);
        for c in chars {
            push_case(out, c, false, tr);
        }
    }
}

fn capitalize(text: &str, tr: bool) -> String {
    let mut out = String::with_capacity(text.len());
    push_capitalized(&mut out, text, tr);
    out
}

fn words(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut words = Vec::new();
    let mut word = String::new();
    let mut last = None::<char>;
    for (idx, &character) in chars.iter().enumerate() {
        if !character.is_alphanumeric()
            && unicode_normalization::char::canonical_combining_class(character) == 0
        {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            last = None;
            continue;
        }
        let next_is_lower = chars.get(idx + 1).is_some_and(|c| c.is_lowercase());
        if character.is_uppercase()
            && (last.is_some_and(char::is_lowercase)
                || (last.is_some_and(char::is_uppercase) && next_is_lower))
        {
            words.push(std::mem::take(&mut word));
        }
        word.push(character);
        last = Some(character);
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

fn sentence(text: &str, tr: bool) -> String {
    let mut start = true;
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_alphabetic() {
            push_case(&mut result, c, start, tr);
            start = false;
        } else {
            result.push(c);
            if matches!(c, '.' | '!' | '?') {
                start = true;
            }
        }
    }
    result
}

pub(super) fn transform(op: Transform, text: &str, tr: bool) -> Option<String> {
    use Transform::*;
    Some(match op {
        Upper => change_case(text, true, tr),
        Lower => change_case(text, false, tr),
        Title => {
            let mut out = String::with_capacity(text.len());
            for part in text.split_word_bounds() {
                push_capitalized(&mut out, part, tr);
            }
            out
        }
        Sentence => sentence(text, tr),
        Swap => {
            let mut out = String::with_capacity(text.len());
            for c in text.chars() {
                push_case(&mut out, c, c.is_lowercase(), tr);
            }
            out
        }
        Camel | Pascal | Snake | LoudSnake | Kebab | Train | Dot => {
            let separator = match op {
                Snake | LoudSnake => "_",
                Kebab | Train => "-",
                Dot => ".",
                _ => "",
            };
            words(text)
                .iter()
                .enumerate()
                .map(|(index, word)| match op {
                    Pascal | Train => capitalize(word, tr),
                    Camel if index > 0 => capitalize(word, tr),
                    LoudSnake => change_case(word, true, tr),
                    _ => change_case(word, false, tr),
                })
                .collect::<Vec<_>>()
                .join(separator)
        }
        Trim => text.trim().into(),
        Collapse => text
            .lines()
            .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n"),
        RemoveBlankLines => text
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        RemoveBreaks => text.replace(['\r', '\n'], ""),
        JoinLines => text.lines().map(str::trim).collect::<Vec<_>>().join(" "),
        UniqueLines => {
            let mut seen = std::collections::HashSet::new();
            text.lines()
                .filter(|line| seen.insert(*line))
                .collect::<Vec<_>>()
                .join("\n")
        }
        SortLines => {
            let mut lines = text.lines().collect::<Vec<_>>();
            lines.sort_unstable();
            lines.join("\n")
        }
        ReverseLines => text.lines().rev().collect::<Vec<_>>().join("\n"),
        Normalize => text.nfc().collect(),
        UrlEncode => url_encode(text),
        UrlDecode => url_decode(text)?,
        HtmlEscape => html_escape::encode_text(text).into_owned(),
        HtmlUnescape => html_escape::decode_html_entities(text).into_owned(),
        Base64Encode => STANDARD.encode(text),
        Base64Decode => String::from_utf8(STANDARD.decode(text.trim()).ok()?).ok()?,
    })
}

pub(super) fn url_encode(text: &str) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            result.push(char::from(byte));
        } else {
            let _ = write!(result, "%{byte:02X}");
        }
    }
    result
}

fn url_decode(text: &str) -> Option<String> {
    let mut bytes = text.bytes();
    let mut result = Vec::with_capacity(text.len());
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let first = char::from(bytes.next()?).to_digit(16)?;
            let second = char::from(bytes.next()?).to_digit(16)?;
            result.push((first * 16 + second) as u8);
        } else {
            result.push(byte);
        }
    }
    String::from_utf8(result).ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BuiltinSearch {
    Google,
    Bing,
    DuckDuckGo,
    Brave,
    Yandex,
    Ecosia,
    Startpage,
    Wikipedia,
    YouTube,
    GoogleMaps,
    GitHub,
}

pub(crate) const BUILTIN_SEARCHES: [BuiltinSearch; 11] = [
    BuiltinSearch::Google,
    BuiltinSearch::Bing,
    BuiltinSearch::DuckDuckGo,
    BuiltinSearch::Brave,
    BuiltinSearch::Yandex,
    BuiltinSearch::Ecosia,
    BuiltinSearch::Startpage,
    BuiltinSearch::Wikipedia,
    BuiltinSearch::YouTube,
    BuiltinSearch::GoogleMaps,
    BuiltinSearch::GitHub,
];

impl BuiltinSearch {
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Bing => "bing",
            Self::DuckDuckGo => "duckduckgo",
            Self::Brave => "brave",
            Self::Yandex => "yandex",
            Self::Ecosia => "ecosia",
            Self::Startpage => "startpage",
            Self::Wikipedia => "wikipedia",
            Self::YouTube => "youtube",
            Self::GoogleMaps => "maps",
            Self::GitHub => "github",
        }
    }

    pub(crate) fn from_id(id: &str) -> Option<Self> {
        BUILTIN_SEARCHES.into_iter().find(|e| e.id() == id)
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Bing => "Bing",
            Self::DuckDuckGo => "DuckDuckGo",
            Self::Brave => "Brave Search",
            Self::Yandex => "Yandex",
            Self::Ecosia => "Ecosia",
            Self::Startpage => "Startpage",
            Self::Wikipedia => "Wikipedia",
            Self::YouTube => "YouTube",
            Self::GoogleMaps => "Google Maps",
            Self::GitHub => "GitHub",
        }
    }

    pub(crate) fn url(self, text: &str, active_lang: &str) -> Option<String> {
        let text = text.trim();
        if text.is_empty() || text.len() > 2000 {
            return None;
        }
        let encoded = url_encode(text);
        let url = match self {
            Self::Google => format!("https://www.google.com/search?q={encoded}"),
            Self::Bing => format!("https://www.bing.com/search?q={encoded}"),
            Self::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded}"),
            Self::Brave => format!("https://search.brave.com/search?q={encoded}"),
            Self::Yandex => format!("https://yandex.com/search/?text={encoded}"),
            Self::Ecosia => format!("https://www.ecosia.org/search?q={encoded}"),
            Self::Startpage => format!("https://www.startpage.com/do/search?q={encoded}"),
            Self::Wikipedia => {
                let sub = wikipedia_subdomain(active_lang);
                format!("https://{sub}.wikipedia.org/wiki/Special:Search?search={encoded}")
            }
            Self::YouTube => format!("https://www.youtube.com/results?search_query={encoded}"),
            Self::GoogleMaps => {
                format!("https://www.google.com/maps/search/?api=1&query={encoded}")
            }
            Self::GitHub => format!("https://github.com/search?q={encoded}"),
        };
        (url.len() <= 2048).then_some(url)
    }
}

pub(crate) fn wikipedia_subdomain(bcp47: &str) -> &'static str {
    match bcp47 {
        "af" => "af",
        "am" => "am",
        "ar" => "ar",
        "az" => "az",
        "bg" => "bg",
        "bn" => "bn",
        "ca" => "ca",
        "cs" => "cs",
        "da" => "da",
        "de" => "de",
        "el" => "el",
        "en" | "en-AU" | "en-CA" => "en",
        "es" | "es-419" | "es-MX" => "es",
        "et" => "et",
        "fa" => "fa",
        "fi" => "fi",
        "fil" => "tl",
        "fj" => "fj",
        "fr" | "fr-CA" => "fr",
        "ga" => "ga",
        "ha" => "ha",
        "he" => "he",
        "hi" => "hi",
        "hr" => "hr",
        "ht" => "ht",
        "hu" => "hu",
        "hy" => "hy",
        "id" => "id",
        "ig" => "ig",
        "is" => "is",
        "it" => "it",
        "ja" => "ja",
        "ka" => "ka",
        "kk" => "kk",
        "ko" => "ko",
        "lt" => "lt",
        "lv" => "lv",
        "mi" => "mi",
        "mr" => "mr",
        "ms" => "ms",
        "nb" => "no",
        "nl" => "nl",
        "pl" => "pl",
        "pt" | "pt-BR" => "pt",
        "qu" => "qu",
        "ro" => "ro",
        "ru" => "ru",
        "sk" => "sk",
        "sl" => "sl",
        "sm" => "sm",
        "so" => "so",
        "sq" => "sq",
        "sr" => "sr",
        "sv" => "sv",
        "sw" => "sw",
        "ta" => "ta",
        "te" => "te",
        "th" => "th",
        "tr" => "tr",
        "uk" => "uk",
        "ur" => "ur",
        "uz" => "uz",
        "vi" => "vi",
        "yo" => "yo",
        "zh-Hans" | "zh-Hant" => "zh",
        "zu" => "zu",
        _ => "en",
    }
}

pub(crate) const MAX_CUSTOM_SEARCHES: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CustomSearchError {
    EmptyName,
    NameTooLong,
    MustBeHttps,
    MissingPlaceholder,
    InvalidUrl,
    LimitReached,
    SaveFailed,
}

impl CustomSearchError {
    pub(crate) const fn i18n_key(self) -> &'static str {
        match self {
            Self::EmptyName | Self::NameTooLong => "search-picker-err-name",
            Self::MustBeHttps => "search-picker-err-https",
            Self::MissingPlaceholder => "search-picker-err-placeholder",
            Self::InvalidUrl => "search-picker-err-url",
            Self::LimitReached => "search-picker-err-limit",
            Self::SaveFailed => "toast-save-failed",
        }
    }
}

pub(crate) fn is_valid_http_authority(authority: &str) -> bool {
    if authority.is_empty() || authority.contains('@') || authority.contains("{query}") {
        return false;
    }
    let host = match authority.split_once(':') {
        Some((h, port)) => {
            if port.is_empty()
                || port.len() > 5
                || !port.bytes().all(|b| b.is_ascii_digit())
                || port.parse::<u16>().ok().is_none_or(|p| p == 0)
            {
                return false;
            }
            h
        }
        None => authority,
    };
    if host.is_empty()
        || host.len() > 253
        || !host.contains('.')
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return false;
    }
    !host
        .split('.')
        .any(|lbl| lbl.is_empty() || lbl.len() > 63 || lbl.starts_with('-') || lbl.ends_with('-'))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CustomSearch {
    pub(crate) name: String,
    pub(crate) template: String,
}

fn normalize_https_scheme(trimmed: &str) -> Option<String> {
    if trimmed
        .as_bytes()
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"https://"))
    {
        Some(format!("https://{}", &trimmed[8..]))
    } else {
        None
    }
}

pub(crate) fn validate_custom_search(
    name: &str,
    template: &str,
) -> Result<CustomSearch, CustomSearchError> {
    let clean_name = name.trim();
    if clean_name.is_empty() || clean_name.chars().any(|c| c.is_control() || c == '\t') {
        return Err(CustomSearchError::EmptyName);
    }
    if clean_name.chars().count() > 40 {
        return Err(CustomSearchError::NameTooLong);
    }
    let clean_tpl =
        normalize_https_scheme(template.trim()).ok_or(CustomSearchError::MustBeHttps)?;
    if !clean_tpl.contains("{query}") {
        return Err(CustomSearchError::MissingPlaceholder);
    }
    if clean_tpl.len() > 300
        || clean_tpl.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '\\' | '"' | '\'' | '<' | '>')
        })
    {
        return Err(CustomSearchError::InvalidUrl);
    }
    let after_scheme = &clean_tpl["https://".len()..];
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    if !is_valid_http_authority(authority) {
        return Err(CustomSearchError::InvalidUrl);
    }
    Ok(CustomSearch {
        name: clean_name.to_owned(),
        template: clean_tpl,
    })
}

pub(crate) fn build_custom_search_url(template: &str, text: &str) -> Option<String> {
    let valid = validate_custom_search("ok", template).ok()?;
    let text = text.trim();
    if text.is_empty() || text.len() > 2000 {
        return None;
    }
    let encoded = url_encode(text);
    let url = valid.template.replace("{query}", &encoded);
    (url.len() <= 2048).then_some(url)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TranslateProvider {
    Google,
    DeepL,
    Bing,
    Yandex,
}

pub(crate) const TRANSLATE_PROVIDERS: [TranslateProvider; 4] = [
    TranslateProvider::Google,
    TranslateProvider::DeepL,
    TranslateProvider::Bing,
    TranslateProvider::Yandex,
];

impl TranslateProvider {
    pub(crate) const fn id(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::DeepL => "deepl",
            Self::Bing => "bing",
            Self::Yandex => "yandex",
        }
    }

    pub(crate) fn from_id(id: &str) -> Option<Self> {
        TRANSLATE_PROVIDERS.into_iter().find(|p| p.id() == id)
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Google => "Google Translate",
            Self::DeepL => "DeepL",
            Self::Bing => "Bing Translator",
            Self::Yandex => "Yandex Translate",
        }
    }

    pub(crate) fn target_code(self, bcp47: &str) -> Option<&'static str> {
        match self {
            Self::Google => match bcp47 {
                "af" => Some("af"),
                "am" => Some("am"),
                "ar" => Some("ar"),
                "az" => Some("az"),
                "bg" => Some("bg"),
                "bn" => Some("bn"),
                "ca" => Some("ca"),
                "cs" => Some("cs"),
                "da" => Some("da"),
                "de" => Some("de"),
                "el" => Some("el"),
                "en" | "en-AU" | "en-CA" => Some("en"),
                "es" | "es-419" | "es-MX" => Some("es"),
                "et" => Some("et"),
                "fa" => Some("fa"),
                "fi" => Some("fi"),
                "fil" => Some("tl"),
                "fj" => Some("fj"),
                "fr" | "fr-CA" => Some("fr"),
                "ga" => Some("ga"),
                "ha" => Some("ha"),
                "he" => Some("he"),
                "hi" => Some("hi"),
                "hr" => Some("hr"),
                "ht" => Some("ht"),
                "hu" => Some("hu"),
                "hy" => Some("hy"),
                "id" => Some("id"),
                "ig" => Some("ig"),
                "is" => Some("is"),
                "it" => Some("it"),
                "ja" => Some("ja"),
                "ka" => Some("ka"),
                "kk" => Some("kk"),
                "ko" => Some("ko"),
                "lt" => Some("lt"),
                "lv" => Some("lv"),
                "mi" => Some("mi"),
                "mr" => Some("mr"),
                "ms" => Some("ms"),
                "nb" => Some("no"),
                "nl" => Some("nl"),
                "pl" => Some("pl"),
                "pt" | "pt-BR" => Some("pt"),
                "qu" => Some("qu"),
                "ro" => Some("ro"),
                "ru" => Some("ru"),
                "sk" => Some("sk"),
                "sl" => Some("sl"),
                "sm" => Some("sm"),
                "so" => Some("so"),
                "sq" => Some("sq"),
                "sr" => Some("sr"),
                "sv" => Some("sv"),
                "sw" => Some("sw"),
                "ta" => Some("ta"),
                "te" => Some("te"),
                "th" => Some("th"),
                "tr" => Some("tr"),
                "uk" => Some("uk"),
                "ur" => Some("ur"),
                "uz" => Some("uz"),
                "vi" => Some("vi"),
                "yo" => Some("yo"),
                "zh-Hans" => Some("zh-CN"),
                "zh-Hant" => Some("zh-TW"),
                "zu" => Some("zu"),
                _ => None,
            },
            Self::DeepL => match bcp47 {
                "ar" => Some("ar"),
                "bg" => Some("bg"),
                "cs" => Some("cs"),
                "da" => Some("da"),
                "de" => Some("de"),
                "el" => Some("el"),
                "en" | "en-AU" | "en-CA" => Some("en-us"),
                "es" => Some("es"),
                "es-419" | "es-MX" => Some("es-419"),
                "et" => Some("et"),
                "fi" => Some("fi"),
                "fr" | "fr-CA" => Some("fr"),
                "he" => Some("he"),
                "hu" => Some("hu"),
                "id" => Some("id"),
                "it" => Some("it"),
                "ja" => Some("ja"),
                "ko" => Some("ko"),
                "lt" => Some("lt"),
                "lv" => Some("lv"),
                "nb" => Some("nb"),
                "nl" => Some("nl"),
                "pl" => Some("pl"),
                "pt" => Some("pt-pt"),
                "pt-BR" => Some("pt-br"),
                "ro" => Some("ro"),
                "ru" => Some("ru"),
                "sk" => Some("sk"),
                "sl" => Some("sl"),
                "sv" => Some("sv"),
                "th" => Some("th"),
                "tr" => Some("tr"),
                "uk" => Some("uk"),
                "vi" => Some("vi"),
                "zh-Hans" => Some("zh-hans"),
                "zh-Hant" => Some("zh-hant"),
                _ => None,
            },
            Self::Bing => match bcp47 {
                "af" => Some("af"),
                "am" => Some("am"),
                "ar" => Some("ar"),
                "az" => Some("az"),
                "bg" => Some("bg"),
                "bn" => Some("bn"),
                "ca" => Some("ca"),
                "cs" => Some("cs"),
                "da" => Some("da"),
                "de" => Some("de"),
                "el" => Some("el"),
                "en" | "en-AU" | "en-CA" => Some("en"),
                "es" | "es-419" | "es-MX" => Some("es"),
                "et" => Some("et"),
                "fa" => Some("fa"),
                "fi" => Some("fi"),
                "fil" => Some("fil"),
                "fj" => Some("fj"),
                "fr" => Some("fr"),
                "fr-CA" => Some("fr-ca"),
                "ga" => Some("ga"),
                "ha" => Some("ha"),
                "he" => Some("he"),
                "hi" => Some("hi"),
                "hr" => Some("hr"),
                "ht" => Some("ht"),
                "hu" => Some("hu"),
                "hy" => Some("hy"),
                "id" => Some("id"),
                "ig" => Some("ig"),
                "is" => Some("is"),
                "it" => Some("it"),
                "ja" => Some("ja"),
                "ka" => Some("ka"),
                "kk" => Some("kk"),
                "ko" => Some("ko"),
                "lt" => Some("lt"),
                "lv" => Some("lv"),
                "mi" => Some("mi"),
                "mr" => Some("mr"),
                "ms" => Some("ms"),
                "nb" => Some("nb"),
                "nl" => Some("nl"),
                "pl" => Some("pl"),
                "pt" => Some("pt-pt"),
                "pt-BR" => Some("pt"),
                "ro" => Some("ro"),
                "ru" => Some("ru"),
                "sk" => Some("sk"),
                "sl" => Some("sl"),
                "sm" => Some("sm"),
                "so" => Some("so"),
                "sq" => Some("sq"),
                "sr" => Some("sr-Cyrl"),
                "sv" => Some("sv"),
                "sw" => Some("sw"),
                "ta" => Some("ta"),
                "te" => Some("te"),
                "th" => Some("th"),
                "tr" => Some("tr"),
                "uk" => Some("uk"),
                "ur" => Some("ur"),
                "uz" => Some("uz"),
                "vi" => Some("vi"),
                "yo" => Some("yo"),
                "zh-Hans" => Some("zh-Hans"),
                "zh-Hant" => Some("zh-Hant"),
                "zu" => Some("zu"),
                _ => None,
            },
            Self::Yandex => match bcp47 {
                "af" => Some("af"),
                "am" => Some("am"),
                "ar" => Some("ar"),
                "az" => Some("az"),
                "bg" => Some("bg"),
                "bn" => Some("bn"),
                "ca" => Some("ca"),
                "cs" => Some("cs"),
                "da" => Some("da"),
                "de" => Some("de"),
                "el" => Some("el"),
                "en" | "en-AU" | "en-CA" => Some("en"),
                "es" | "es-419" | "es-MX" => Some("es"),
                "et" => Some("et"),
                "fa" => Some("fa"),
                "fi" => Some("fi"),
                "fil" => Some("tl"),
                "fr" | "fr-CA" => Some("fr"),
                "ga" => Some("ga"),
                "he" => Some("he"),
                "hi" => Some("hi"),
                "hr" => Some("hr"),
                "ht" => Some("ht"),
                "hu" => Some("hu"),
                "hy" => Some("hy"),
                "id" => Some("id"),
                "is" => Some("is"),
                "it" => Some("it"),
                "ja" => Some("ja"),
                "ka" => Some("ka"),
                "kk" => Some("kk"),
                "ko" => Some("ko"),
                "lt" => Some("lt"),
                "lv" => Some("lv"),
                "mi" => Some("mi"),
                "mr" => Some("mr"),
                "ms" => Some("ms"),
                "nb" => Some("no"),
                "nl" => Some("nl"),
                "pl" => Some("pl"),
                "pt" | "pt-BR" => Some("pt"),
                "ro" => Some("ro"),
                "ru" => Some("ru"),
                "sk" => Some("sk"),
                "sl" => Some("sl"),
                "sq" => Some("sq"),
                "sr" => Some("sr"),
                "sv" => Some("sv"),
                "sw" => Some("sw"),
                "ta" => Some("ta"),
                "te" => Some("te"),
                "th" => Some("th"),
                "tr" => Some("tr"),
                "uk" => Some("uk"),
                "ur" => Some("ur"),
                "uz" => Some("uz"),
                "vi" => Some("vi"),
                "zh-Hans" | "zh-Hant" => Some("zh"),
                _ => None,
            },
        }
    }

    pub(crate) fn source_code(self, bcp47: &str) -> Option<&'static str> {
        if bcp47.eq_ignore_ascii_case("auto") {
            return Some("auto");
        }
        match self {
            Self::DeepL => match bcp47 {
                "en" | "en-AU" | "en-CA" => Some("en"),
                "es" | "es-419" | "es-MX" => Some("es"),
                "pt" | "pt-BR" => Some("pt"),
                "zh-Hans" | "zh-Hant" => Some("zh"),
                other => self.target_code(other),
            },
            Self::Google | Self::Bing | Self::Yandex => self.target_code(bcp47),
        }
    }

    pub(crate) fn supports(self, bcp47: &str) -> bool {
        self.target_code(bcp47).is_some()
    }

    pub(crate) fn supports_source(self, bcp47: &str) -> bool {
        self.source_code(bcp47).is_some()
    }

    #[cfg(test)]
    pub(crate) fn url(self, target_bcp47: &str, text: &str) -> Option<String> {
        self.url_with_source("auto", target_bcp47, text)
    }

    pub(crate) fn url_with_source(
        self,
        source_bcp47: &str,
        target_bcp47: &str,
        text: &str,
    ) -> Option<String> {
        let to_code = self.target_code(target_bcp47)?;
        let from_code = self.source_code(source_bcp47).unwrap_or("auto");
        let text = text.trim();
        if text.is_empty() || text.len() > 2000 {
            return None;
        }
        let url = match self {
            Self::Google => {
                let encoded = url_encode(text);
                format!(
                    "https://translate.google.com/?sl={from_code}&tl={to_code}&text={encoded}&op=translate"
                )
            }
            Self::DeepL => {
                let encoded = deepl_hash_encode(text);
                format!("https://www.deepl.com/translator#{from_code}/{to_code}/{encoded}")
            }
            Self::Bing => {
                let encoded = url_encode(text);
                if from_code == "auto" {
                    format!("https://www.bing.com/translator?to={to_code}&text={encoded}")
                } else {
                    format!(
                        "https://www.bing.com/translator?from={from_code}&to={to_code}&text={encoded}"
                    )
                }
            }
            Self::Yandex => {
                let encoded = url_encode(text);
                format!("https://translate.yandex.com/?lang={from_code}-{to_code}&text={encoded}")
            }
        };
        (url.len() <= 2048).then_some(url)
    }
}

pub(crate) const MAX_CUSTOM_TRANSLATORS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CustomTranslateError {
    EmptyName,
    NameTooLong,
    MustBeHttps,
    MissingText,
    PlaceholderInHost,
    InvalidUrl,
    LimitReached,
    SaveFailed,
}

impl CustomTranslateError {
    pub(crate) const fn i18n_key(self) -> &'static str {
        match self {
            Self::EmptyName | Self::NameTooLong => "search-picker-err-name",
            Self::MustBeHttps => "search-picker-err-https",
            Self::MissingText => "translate-err-missing-text",
            Self::PlaceholderInHost => "translate-err-host-placeholder",
            Self::InvalidUrl => "search-picker-err-url",
            Self::LimitReached => "translate-err-limit",
            Self::SaveFailed => "toast-save-failed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CustomTranslator {
    pub(crate) name: String,
    pub(crate) template: String,
}

impl CustomTranslator {
    pub(crate) fn uses_target(&self) -> bool {
        self.template.contains("{to}")
    }

    pub(crate) fn uses_source(&self) -> bool {
        self.template.contains("{from}")
    }

    pub(crate) fn url(&self, source_bcp47: &str, target_bcp47: &str, text: &str) -> Option<String> {
        build_custom_translate_url(&self.template, source_bcp47, target_bcp47, text)
    }
}

pub(crate) fn validate_custom_translate(
    name: &str,
    template: &str,
) -> Result<CustomTranslator, CustomTranslateError> {
    let clean_name = name.trim();
    if clean_name.is_empty() || clean_name.chars().any(|c| c.is_control() || c == '\t') {
        return Err(CustomTranslateError::EmptyName);
    }
    if clean_name.chars().count() > 40 {
        return Err(CustomTranslateError::NameTooLong);
    }
    let clean_tpl =
        normalize_https_scheme(template.trim()).ok_or(CustomTranslateError::MustBeHttps)?;
    if !clean_tpl.contains("{text}") {
        return Err(CustomTranslateError::MissingText);
    }
    if clean_tpl.len() > 300
        || clean_tpl.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '\\' | '"' | '\'' | '<' | '>')
        })
    {
        return Err(CustomTranslateError::InvalidUrl);
    }
    let after_scheme = &clean_tpl["https://".len()..];
    let authority = after_scheme.split(['/', '?', '#']).next().unwrap_or("");
    if authority.contains("{text}") || authority.contains("{from}") || authority.contains("{to}") {
        return Err(CustomTranslateError::PlaceholderInHost);
    }
    if !is_valid_http_authority(authority) {
        return Err(CustomTranslateError::InvalidUrl);
    }
    Ok(CustomTranslator {
        name: clean_name.to_owned(),
        template: clean_tpl,
    })
}

pub(crate) fn build_custom_translate_url(
    template: &str,
    source_bcp47: &str,
    target_bcp47: &str,
    text: &str,
) -> Option<String> {
    let valid = validate_custom_translate("ok", template).ok()?;
    let text = text.trim();
    if text.is_empty() || text.len() > 2000 {
        return None;
    }
    let from_val = if source_bcp47.eq_ignore_ascii_case("auto") {
        "auto"
    } else {
        source_bcp47
    };
    let encoded = url_encode(text);
    let url = valid
        .template
        .replace("{from}", from_val)
        .replace("{to}", target_bcp47)
        .replace("{text}", &encoded);
    (url.len() <= 2048).then_some(url)
}

fn deepl_hash_encode(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for ch in text.chars() {
        if matches!(ch, '\\' | '/' | '|') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    url_encode(&escaped)
}

#[cfg(test)]
pub(super) fn browser_url(engine: usize, text: &str) -> Option<String> {
    match engine {
        1 => BuiltinSearch::Google.url(text, "en"),
        2 => BuiltinSearch::Bing.url(text, "en"),
        3 => BuiltinSearch::DuckDuckGo.url(text, "en"),
        11 => TranslateProvider::Google.url("tr", text),
        12 => TranslateProvider::Google.url("en", text),
        13 => TranslateProvider::DeepL.url("tr", text),
        14 => TranslateProvider::DeepL.url("en", text),
        _ => None,
    }
}

/// Evaluates a simple bounded arithmetic expression (e.g. `1250 * 1.18`, `(40 + 2) / 3`).
/// Requires at least one binary operator and rejects ISO/slash date patterns so plain numbers
/// and dates do not falsely trigger Quick Calculator.
pub(super) fn eval_quick_calc(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return None;
    }
    if looks_like_date_literal(trimmed) {
        return None;
    }
    let tokens = tokenize_calc(trimmed)?;
    let has_binary_op = tokens.iter().enumerate().any(|(i, tok)| {
        matches!(
            tok,
            CalcTok::Mul | CalcTok::Div | CalcTok::Mod | CalcTok::Pow
        ) || (matches!(tok, CalcTok::Plus | CalcTok::Minus)
            && i > 0
            && matches!(tokens[i - 1], CalcTok::Num(_) | CalcTok::RParen))
    });
    if !has_binary_op {
        return None;
    }
    let mut parser = CalcParser {
        tokens: &tokens,
        pos: 0,
        depth: 0,
    };
    let value = parser.parse_expr()?;
    if parser.pos != tokens.len() || !value.is_finite() {
        return None;
    }
    Some(format_calc_number(value))
}

fn looks_like_date_literal(s: &str) -> bool {
    if s.chars().any(char::is_whitespace) {
        return false;
    }
    for sep in ['-', '/'] {
        let parts: Vec<&str> = s.split(sep).collect();
        if parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        {
            let lens = (parts[0].len(), parts[1].len(), parts[2].len());
            if matches!(lens, (4, 1..=2, 1..=2) | (1..=2, 1..=2, 2 | 4)) {
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Copy, Debug)]
enum CalcTok {
    Num(f64),
    Plus,
    Minus,
    Mul,
    Div,
    Mod,
    Pow,
    LParen,
    RParen,
}

fn tokenize_calc(s: &str) -> Option<Vec<CalcTok>> {
    let mut out = Vec::with_capacity(16);
    let mut chars = s.chars().peekable();
    while let Some(&ch) = chars.peek() {
        if ch.is_whitespace() {
            chars.next();
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' || ch == ',' {
            let mut raw = String::new();
            let mut sep_count = 0_usize;
            let mut comma_pos = None;
            while let Some(&c) = chars.peek() {
                if c.is_ascii_digit() {
                    raw.push(c);
                    chars.next();
                } else if c == '.' || c == ',' {
                    sep_count += 1;
                    if sep_count > 1 {
                        return None;
                    }
                    if c == ',' {
                        comma_pos = Some(raw.len());
                    }
                    raw.push('.');
                    chars.next();
                } else {
                    break;
                }
            }
            // Reject ambiguous thousands-grouped commas like "1,250" (exactly 3 digits after comma).
            if let Some(pos) = comma_pos {
                let frac_digits = raw.len().saturating_sub(pos + 1);
                if frac_digits == 3 && pos > 0 {
                    return None;
                }
            }
            if raw == "." {
                return None;
            }
            let num = raw.parse::<f64>().ok()?;
            if !num.is_finite() {
                return None;
            }
            out.push(CalcTok::Num(num));
            continue;
        }
        chars.next();
        match ch {
            '+' => out.push(CalcTok::Plus),
            '-' | '\u{2212}' => out.push(CalcTok::Minus),
            '*' | '\u{00D7}' => out.push(CalcTok::Mul),
            '/' | '\u{00F7}' => out.push(CalcTok::Div),
            '%' => out.push(CalcTok::Mod),
            '^' => out.push(CalcTok::Pow),
            '(' => out.push(CalcTok::LParen),
            ')' => out.push(CalcTok::RParen),
            _ => return None,
        }
        if out.len() > 64 {
            return None;
        }
    }
    Some(out)
}

struct CalcParser<'a> {
    tokens: &'a [CalcTok],
    pos: usize,
    depth: usize,
}

impl CalcParser<'_> {
    fn peek(&self) -> Option<CalcTok> {
        self.tokens.get(self.pos).copied()
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut lhs = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                CalcTok::Plus => {
                    self.pos += 1;
                    lhs += self.parse_term()?;
                }
                CalcTok::Minus => {
                    self.pos += 1;
                    lhs -= self.parse_term()?;
                }
                _ => break,
            }
            if !lhs.is_finite() {
                return None;
            }
        }
        Some(lhs)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut lhs = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                CalcTok::Mul => {
                    self.pos += 1;
                    lhs *= self.parse_power()?;
                }
                CalcTok::Div => {
                    self.pos += 1;
                    let rhs = self.parse_power()?;
                    if rhs.abs() <= 1e-15 {
                        return None;
                    }
                    lhs /= rhs;
                }
                CalcTok::Mod => {
                    self.pos += 1;
                    let rhs = self.parse_power()?;
                    if rhs.abs() <= 1e-15 {
                        return None;
                    }
                    lhs %= rhs;
                }
                _ => break,
            }
            if !lhs.is_finite() {
                return None;
            }
        }
        Some(lhs)
    }

    fn parse_power(&mut self) -> Option<f64> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(CalcTok::Pow)) {
            self.pos += 1;
            self.depth += 1;
            if self.depth > 16 {
                return None;
            }
            let exp = self.parse_power()?;
            self.depth -= 1;
            if exp.abs() > 1000.0 {
                return None;
            }
            let res = base.powf(exp);
            if !res.is_finite() {
                return None;
            }
            return Some(res);
        }
        Some(base)
    }

    fn parse_unary(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 16 {
            return None;
        }
        let result = match self.peek()? {
            CalcTok::Plus => {
                self.pos += 1;
                self.parse_unary()
            }
            CalcTok::Minus => {
                self.pos += 1;
                self.parse_unary().map(|v| -v)
            }
            CalcTok::LParen => {
                self.pos += 1;
                let inner = self.parse_expr()?;
                if !matches!(self.peek(), Some(CalcTok::RParen)) {
                    return None;
                }
                self.pos += 1;
                Some(inner)
            }
            CalcTok::Num(n) => {
                self.pos += 1;
                Some(n)
            }
            _ => None,
        };
        self.depth -= 1;
        result
    }
}

fn format_calc_number(value: f64) -> String {
    let clean = if value.abs() < 1e-12 { 0.0 } else { value };
    if clean.abs() >= 1e15 || (clean != 0.0 && clean.abs() < 1e-6) {
        let raw = format!("{clean:.6e}");
        if let Some((mantissa, exp)) = raw.split_once('e') {
            let trimmed = mantissa.trim_end_matches('0').trim_end_matches('.');
            return format!("{trimmed}e{exp}");
        }
        return raw;
    }
    let rounded = clean.round();
    if (clean - rounded).abs() < 1e-9 {
        let out = format!("{rounded:.0}");
        return if out == "-0" { "0".to_owned() } else { out };
    }
    let s = format!("{clean:.6}");
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Validates a conservative plain email address safe to launch with `mailto:`.
pub(super) fn safe_email(input: &str) -> Option<&str> {
    let value = input.trim();
    if value.len() < 5 || value.len() > 254 || !value.is_ascii() {
        return None;
    }
    let (local, domain) = value.split_once('@')?;
    if local.is_empty()
        || local.len() > 64
        || domain.len() < 3
        || domain.len() > 253
        || domain.contains('@')
    {
        return None;
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return None;
    }
    if !local
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'+' | b'-'))
    {
        return None;
    }
    let mut label_count = 0_usize;
    let mut last_label = "";
    for label in domain.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return None;
        }
        label_count += 1;
        last_label = label;
    }
    if label_count < 2
        || last_label.len() < 2
        || !last_label.bytes().all(|b| b.is_ascii_alphabetic())
    {
        return None;
    }
    Some(value)
}

pub(super) fn wrap_in_quotes(text: &str) -> String {
    format!("\"{text}\"")
}

pub(super) fn wrap_in_code(text: &str) -> String {
    if text.contains('\n') || text.contains('\r') || text.contains('`') {
        let mut max_run = 0_usize;
        let mut cur_run = 0_usize;
        for b in text.bytes() {
            if b == b'`' {
                cur_run += 1;
                max_run = max_run.max(cur_run);
            } else {
                cur_run = 0;
            }
        }
        let fence = "`".repeat(max_run.max(2) + 1);
        format!("{fence}\n{text}\n{fence}")
    } else {
        format!("`{text}`")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_unicode_and_honors_turkish_case() {
        assert_eq!(
            transform(Transform::Upper, "izmir ılık", true).as_deref(),
            Some("İZMİR ILIK")
        );
        assert_eq!(
            transform(Transform::Normalize, "e\u{301} 🦀", false).as_deref(),
            Some("é 🦀")
        );
    }

    #[test]
    fn transforms_match_the_toolbar_examples() {
        assert_eq!(
            transform(Transform::Camel, "merhaba dünya", true).as_deref(),
            Some("merhabaDünya")
        );
        assert_eq!(
            transform(Transform::Kebab, "Merhaba Dünya", true).as_deref(),
            Some("merhaba-dünya")
        );
        assert_eq!(
            transform(Transform::Title, "merhaba dünya", true).as_deref(),
            Some("Merhaba Dünya")
        );
    }

    #[test]
    fn query_values_cannot_change_browser_parameters() {
        assert_eq!(
            browser_url(1, "İ & x=#").as_deref(),
            Some("https://www.google.com/search?q=%C4%B0%20%26%20x%3D%23")
        );
        assert_eq!(url_decode("%C4%B0%20%26").as_deref(), Some("İ &"));
        assert!(url_decode("%FF").is_none());
        assert!(url_decode("%0").is_none());

        // 400 Turkish multi-byte chars = 800 raw UTF-8 bytes (< 2000), but expands to 2400 encoded chars (> 2048).
        let expanded_unicode = "ğ".repeat(400);
        assert!(expanded_unicode.len() < 2000);
        assert!(browser_url(1, &expanded_unicode).is_none());
        assert!(browser_url(11, &"ğ".repeat(200)).is_some());
    }

    #[test]
    fn quick_calc_evaluates_math_and_rejects_dates_and_plain_numbers() {
        assert_eq!(eval_quick_calc("1250 * 1.18").as_deref(), Some("1475"));
        assert_eq!(eval_quick_calc("(10 + 5) / 4").as_deref(), Some("3.75"));
        assert_eq!(eval_quick_calc("2 ^ 10").as_deref(), Some("1024"));
        assert_eq!(eval_quick_calc("12,5 + 2,5").as_deref(), Some("15"));
        assert_eq!(eval_quick_calc("10 × 4 ÷ 2 − 5").as_deref(), Some("15"));
        assert_eq!(eval_quick_calc("-3 + 8").as_deref(), Some("5"));
        assert_eq!(eval_quick_calc("-1 / 10000000").as_deref(), Some("-1e-7"));
        assert_eq!(eval_quick_calc("10 ^ 23").as_deref(), Some("1e23"));
        assert_eq!(
            transform(Transform::Snake, "HTTPServer", false).as_deref(),
            Some("http_server")
        );
        assert!(eval_quick_calc("2026").is_none());
        assert!(eval_quick_calc("2026-12-17").is_none());
        assert!(eval_quick_calc("17/12/2026").is_none());
        assert!(eval_quick_calc("10 / 0").is_none());
        assert!(eval_quick_calc("hello + world").is_none());
        assert!(eval_quick_calc("1,250 * 2").is_none());
    }

    #[test]
    fn safe_email_and_wrappers_validate_and_format_cleanly() {
        assert_eq!(
            safe_email("  support@vellium.dev  "),
            Some("support@vellium.dev")
        );
        assert_eq!(
            safe_email("user.name+tag@sub.example.co.uk"),
            Some("user.name+tag@sub.example.co.uk")
        );
        assert!(safe_email("bad@host").is_none());
        assert!(safe_email("a@b.c?subject=evil").is_none());
        assert!(safe_email("mailto:a@b.com").is_none());
        assert!(safe_email("..dot@example.com").is_none());

        assert_eq!(wrap_in_quotes("hello"), "\"hello\"");
        assert_eq!(wrap_in_code("let x = 1;"), "`let x = 1;`");
        assert_eq!(wrap_in_code("a\nb"), "```\na\nb\n```");
        assert_eq!(wrap_in_code("```rust```"), "````\n```rust```\n````");
        assert_eq!(wrap_in_code("````md````"), "`````\n````md````\n`````");
    }

    #[test]
    fn custom_search_validation_enforces_strict_https_and_query_safety() {
        let ok = validate_custom_search("TDK", "https://sozluk.gov.tr/?q={query}").unwrap();
        assert_eq!(ok.name, "TDK");
        assert_eq!(
            build_custom_search_url(&ok.template, "merhaba & dünya").as_deref(),
            Some("https://sozluk.gov.tr/?q=merhaba%20%26%20d%C3%BCnya")
        );
        assert_eq!(
            validate_custom_search("", "https://example.com/?q={query}"),
            Err(CustomSearchError::EmptyName)
        );
        assert_eq!(
            validate_custom_search("HTTP", "http://example.com/?q={query}"),
            Err(CustomSearchError::MustBeHttps)
        );
        assert_eq!(
            validate_custom_search("JS", "javascript:alert({query})"),
            Err(CustomSearchError::MustBeHttps)
        );
        assert_eq!(
            validate_custom_search("NoQ", "https://example.com/search"),
            Err(CustomSearchError::MissingPlaceholder)
        );
        assert_eq!(
            validate_custom_search("HostInject", "https://{query}.example.com/"),
            Err(CustomSearchError::InvalidUrl)
        );
        assert_eq!(
            validate_custom_search("Creds", "https://user:pass@example.com/?q={query}"),
            Err(CustomSearchError::InvalidUrl)
        );
        assert_eq!(
            validate_custom_search("Local", "https://localhost/?q={query}"),
            Err(CustomSearchError::InvalidUrl)
        );
        assert_eq!(
            validate_custom_search("ZeroPort", "https://example.com:0/?q={query}"),
            Err(CustomSearchError::InvalidUrl)
        );
        assert_eq!(
            validate_custom_search("HugePort", "https://example.com:99999/?q={query}"),
            Err(CustomSearchError::InvalidUrl)
        );
        let long_label = format!("https://{}.com/?q={{query}}", "a".repeat(64));
        assert_eq!(
            validate_custom_search("LongLabel", &long_label),
            Err(CustomSearchError::InvalidUrl)
        );
        assert!(validate_custom_search("PortOK", "https://example.com:8443/?q={query}").is_ok());
    }

    #[test]
    fn translation_providers_cover_all_73_locales_on_google_and_guard_unsupported() {
        for loc in crate::i18n::SUPPORTED_LOCALES {
            assert!(
                TranslateProvider::Google.supports(loc.tag),
                "Google Translate must cover every supported locale: {}",
                loc.tag
            );
            assert!(
                TranslateProvider::Google.url(loc.tag, "hello").is_some(),
                "Google URL build failed for {}",
                loc.tag
            );
            assert!(
                BuiltinSearch::Wikipedia.url("rust", loc.tag).is_some(),
                "Wikipedia URL failed for {}",
                loc.tag
            );
        }
        assert!(TranslateProvider::DeepL.supports("tr"));
        assert!(TranslateProvider::DeepL.supports("ja"));
        assert!(TranslateProvider::DeepL.supports("de"));
        assert!(!TranslateProvider::DeepL.supports("am"));
        assert!(TranslateProvider::DeepL.url("am", "hello").is_none());
        assert_eq!(
            TranslateProvider::Bing.url("tr", "hello").as_deref(),
            Some("https://www.bing.com/translator?to=tr&text=hello")
        );
        assert_eq!(
            TranslateProvider::Yandex.url("de", "hello").as_deref(),
            Some("https://translate.yandex.com/?lang=auto-de&text=hello")
        );
        assert_eq!(
            TranslateProvider::DeepL.url("en", "a/b|c\\d").as_deref(),
            Some("https://www.deepl.com/translator#auto/en-us/a%5C%2Fb%5C%7Cc%5C%5Cd")
        );
        assert_eq!(
            TranslateProvider::DeepL.url("zh-Hans", "hello").as_deref(),
            Some("https://www.deepl.com/translator#auto/zh-hans/hello")
        );
        assert_eq!(
            TranslateProvider::DeepL.url("pt-BR", "hello").as_deref(),
            Some("https://www.deepl.com/translator#auto/pt-br/hello")
        );
        // Explicit source language across all 4 built-in providers (including DeepL base source codes).
        assert_eq!(
            TranslateProvider::Google
                .url_with_source("en", "tr", "hello")
                .as_deref(),
            Some("https://translate.google.com/?sl=en&tl=tr&text=hello&op=translate")
        );
        assert_eq!(
            TranslateProvider::DeepL
                .url_with_source("en-AU", "tr", "hello")
                .as_deref(),
            Some("https://www.deepl.com/translator#en/tr/hello")
        );
        assert_eq!(
            TranslateProvider::DeepL
                .url_with_source("zh-Hans", "pt-BR", "hello")
                .as_deref(),
            Some("https://www.deepl.com/translator#zh/pt-br/hello")
        );
        assert_eq!(
            TranslateProvider::Bing
                .url_with_source("en", "tr", "hello")
                .as_deref(),
            Some("https://www.bing.com/translator?from=en&to=tr&text=hello")
        );
        assert_eq!(
            TranslateProvider::Yandex
                .url_with_source("tr", "de", "merhaba")
                .as_deref(),
            Some("https://translate.yandex.com/?lang=tr-de&text=merhaba")
        );
        // Unsupported source falls back cleanly to auto-detect without failing the translation.
        assert_eq!(
            TranslateProvider::DeepL
                .url_with_source("am", "tr", "hello")
                .as_deref(),
            Some("https://www.deepl.com/translator#auto/tr/hello")
        );
    }

    #[test]
    fn custom_translate_validation_and_urls_enforce_https_and_placeholders() {
        let valid = validate_custom_translate(
            "Kagi",
            "https://translate.kagi.com/?from={from}&to={to}&text={text}",
        )
        .expect("valid custom translator");
        assert!(valid.uses_source());
        assert!(valid.uses_target());
        assert_eq!(
            valid.url("en", "tr", "hello world").as_deref(),
            Some("https://translate.kagi.com/?from=en&to=tr&text=hello%20world")
        );
        assert_eq!(
            valid.url("auto", "de", "a&b").as_deref(),
            Some("https://translate.kagi.com/?from=auto&to=de&text=a%26b")
        );
        let fixed =
            validate_custom_translate("Tureng", "https://tureng.com/tr/turkce-ingilizce/{text}")
                .expect("fixed-target translator");
        assert!(!fixed.uses_source());
        assert!(!fixed.uses_target());
        assert_eq!(
            fixed.url("auto", "tr", "kitap").as_deref(),
            Some("https://tureng.com/tr/turkce-ingilizce/kitap")
        );
        assert_eq!(
            validate_custom_translate(" ", "https://example.com/?t={text}"),
            Err(CustomTranslateError::EmptyName)
        );
        assert_eq!(
            validate_custom_translate("Http", "http://example.com/?t={text}"),
            Err(CustomTranslateError::MustBeHttps)
        );
        assert_eq!(
            validate_custom_translate("NoText", "https://example.com/?from={from}&to={to}"),
            Err(CustomTranslateError::MissingText)
        );
        assert_eq!(
            validate_custom_translate("HostInj", "https://{to}.example.com/?t={text}"),
            Err(CustomTranslateError::PlaceholderInHost)
        );
        assert_eq!(
            validate_custom_translate("UserInfo", "https://user@example.com/?t={text}"),
            Err(CustomTranslateError::InvalidUrl)
        );
        assert_eq!(
            CustomTranslateError::LimitReached.i18n_key(),
            "translate-err-limit"
        );
        assert_eq!(
            CustomSearchError::LimitReached.i18n_key(),
            "search-picker-err-limit"
        );

        // Case-insensitive HTTPS scheme must pass and normalize to lowercase "https://".
        let upper_search = validate_custom_search("Docs", "HTTPS://Example.COM/search?q={query}")
            .expect("uppercase HTTPS search URL");
        assert_eq!(
            upper_search.template,
            "https://Example.COM/search?q={query}"
        );
        assert_eq!(
            build_custom_search_url("Https://example.com/?q={query}", "rust").as_deref(),
            Some("https://example.com/?q=rust")
        );
        let upper_trans =
            validate_custom_translate("Kagi", "HTTPS://translate.kagi.com/?text={text}")
                .expect("uppercase HTTPS translate URL");
        assert_eq!(
            upper_trans.template,
            "https://translate.kagi.com/?text={text}"
        );
        assert_eq!(
            upper_trans.url("auto", "tr", "hello").as_deref(),
            Some("https://translate.kagi.com/?text=hello")
        );
    }
}
