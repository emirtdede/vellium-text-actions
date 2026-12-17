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
    let mut words = Vec::new();
    let mut word = String::new();
    let mut last = None::<char>;
    for character in text.chars() {
        if !character.is_alphanumeric()
            && unicode_normalization::char::canonical_combining_class(character) == 0
        {
            if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
            last = None;
            continue;
        }
        if character.is_uppercase() && last.is_some_and(char::is_lowercase) {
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

pub(super) fn browser_url(engine: usize, text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.len() > 2000 {
        return None;
    }
    let encoded = url_encode(text);
    let url = match engine {
        1 => format!("https://www.google.com/search?q={encoded}"),
        2 => format!("https://www.bing.com/search?q={encoded}"),
        3 => format!("https://duckduckgo.com/?q={encoded}"),
        11 => format!("https://translate.google.com/?sl=auto&tl=tr&text={encoded}&op=translate"),
        12 => format!("https://translate.google.com/?sl=auto&tl=en&text={encoded}&op=translate"),
        13 => format!("https://www.deepl.com/translator#auto/tr/{encoded}"),
        14 => format!("https://www.deepl.com/translator#auto/en/{encoded}"),
        _ => return None,
    };
    if url.len() > 2048 {
        return None;
    }
    Some(url)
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
}
