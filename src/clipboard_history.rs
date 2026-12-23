//! Hardened, opt-in, RAM-only clipboard history engine.
//!
//! Security & privacy invariants:
//! - Disabled by default (opt-in). Zero OS clipboard listeners are attached while disabled.
//! - Entries live strictly in process RAM and are NEVER persisted to disk, Registry, or logs.
//! - Every stored UTF-16 buffer is scrubbed with volatile zero writes + compiler fence on drop.
//! - Password manager exclusion formats (`ExcludeClipboardContentFromMonitorProcessing`,
//!   `Clipboard Viewer Ignore`, `CanIncludeInClipboardHistory == 0`, etc.) and known password
//!   manager owner processes are checked BEFORE `GetClipboardData(CF_UNICODETEXT)` so sensitive
//!   delayed-render items are never forced to materialize.
//! - Optional heuristic secret detection (enabled by default) filters private keys, API tokens,
//!   JWTs, Luhn-valid payment cards, and high-entropy single-token passwords.
//! - Automatic RAM wipe on Windows session lock/logoff (`WM_WTSSESSION_CHANGE`) and sleep
//!   (`PBT_APMSUSPEND`) when enabled (default ON).
//! - Entries are referenced by monotonic IDs so concurrent copies can never shift a clicked item.

use crate::{i18n, text};
use fluent_bundle::FluentValue;
use std::{
    collections::VecDeque,
    path::Path,
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicU64, Ordering, compiler_fence},
    },
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{
            DataExchange::*,
            Memory::{GlobalLock, GlobalSize, GlobalUnlock},
            ProcessStatus::{
                K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
                PROCESS_MEMORY_COUNTERS_EX2,
            },
            Registry::*,
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::{
                GetCurrentProcess, OpenProcess, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
            },
        },
        UI::WindowsAndMessaging::{GetWindowThreadProcessId, IsWindow},
    },
    core::{PCWSTR, PWSTR, w},
};

const SETTINGS_KEY: PCWSTR = w!(r"Software\Vellium\Vellium Text Actions");
const CONFIG_VALUE: PCWSTR = w!("ClipboardHistoryConfig");
const CUSTOM_TTL_VALUE: PCWSTR = w!("ClipboardCustomTtlSecs");
const CUSTOM_LIMIT_VALUE: PCWSTR = w!("ClipboardCustomLimit");

pub(super) const MAX_ITEM_UTF16_UNITS: usize = 4096;
pub(super) const MAX_ITEM_BYTES: usize = MAX_ITEM_UTF16_UNITS * size_of::<u16>();
pub(super) const LIMIT_OPTIONS: [usize; 5] = [3, 5, 10, 15, 25];
pub(super) const TTL_OPTIONS_SECS: [Option<u64>; 7] = [
    Some(30),
    Some(120),
    Some(300),
    Some(900),
    Some(3600),
    Some(10800),
    None,
];
pub(super) const CUSTOM_TTL_INDEX: u8 = 7;
pub(super) const CUSTOM_LIMIT_INDEX: u8 = 7;
pub(super) const MIN_CUSTOM_TTL_SECS: u64 = 10;
pub(super) const MAX_CUSTOM_TTL_SECS: u64 = 86_400;
pub(super) const DEFAULT_CUSTOM_TTL_SECS: u64 = 600;
pub(super) const MIN_CUSTOM_LIMIT: usize = 1;
pub(super) const MAX_CUSTOM_LIMIT: usize = 100;
pub(super) const DEFAULT_CUSTOM_LIMIT: usize = 20;
pub(super) const CLEAR_PANEL_ID: usize = 0x7FFF_FFFF;

pub(super) const TYPE_PLAIN_TEXT: u8 = 1 << 0;
pub(super) const TYPE_URL: u8 = 1 << 1;
pub(super) const TYPE_PATH: u8 = 1 << 2;
pub(super) const TYPE_EMAIL: u8 = 1 << 3;
pub(super) const TYPE_CODE_SLUG: u8 = 1 << 4;
pub(super) const ALL_CONTENT_TYPES: u8 =
    TYPE_PLAIN_TEXT | TYPE_URL | TYPE_PATH | TYPE_EMAIL | TYPE_CODE_SLUG;

const DEFAULT_TTL_INDEX: usize = 3; // 15 min
const DEFAULT_LIMIT_INDEX: usize = 1; // 5 items

const PASSWORD_MANAGER_EXES: &[&str] = &[
    "keepass.exe",
    "keepassxc.exe",
    "bitwarden.exe",
    "1password.exe",
    "dashlane.exe",
    "enpass.exe",
    "nordpass.exe",
    "protonpass.exe",
    "lastpass.exe",
    "roboform.exe",
    "keeperpasswordmanager.exe",
    "pass.exe",
    "authy.exe",
    "yubioath.exe",
    "kleopatra.exe",
    "buttercup.exe",
    "padloc.exe",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ContentKind {
    PlainText,
    Url,
    Path,
    Email,
    CodeSlug,
}

impl ContentKind {
    pub(super) const fn bit(self) -> u8 {
        match self {
            Self::PlainText => TYPE_PLAIN_TEXT,
            Self::Url => TYPE_URL,
            Self::Path => TYPE_PATH,
            Self::Email => TYPE_EMAIL,
            Self::CodeSlug => TYPE_CODE_SLUG,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TtlUnit {
    Seconds = 0,
    Minutes = 1,
    Hours = 2,
}

impl TtlUnit {
    pub(super) const ALL: [Self; 3] = [Self::Seconds, Self::Minutes, Self::Hours];

    pub(super) const fn from_bits(bits: u32) -> Self {
        match bits & 0x3 {
            0 => Self::Seconds,
            2 => Self::Hours,
            _ => Self::Minutes,
        }
    }

    pub(super) const fn multiplier_secs(self) -> u64 {
        match self {
            Self::Seconds => 1,
            Self::Minutes => 60,
            Self::Hours => 3600,
        }
    }

    pub(super) const fn min_value(self) -> u64 {
        match self {
            Self::Seconds => MIN_CUSTOM_TTL_SECS,
            Self::Minutes | Self::Hours => 1,
        }
    }

    pub(super) const fn max_value(self) -> u64 {
        MAX_CUSTOM_TTL_SECS / self.multiplier_secs()
    }

    pub(super) fn display_value(self, secs: u64) -> u64 {
        let clamped = secs.clamp(MIN_CUSTOM_TTL_SECS, MAX_CUSTOM_TTL_SECS);
        let mul = self.multiplier_secs();
        ((clamped + mul / 2) / mul).clamp(self.min_value(), self.max_value())
    }

    pub(super) fn to_clamped_secs(self, value: u64) -> u64 {
        value
            .saturating_mul(self.multiplier_secs())
            .clamp(MIN_CUSTOM_TTL_SECS, MAX_CUSTOM_TTL_SECS)
    }

    pub(super) fn label(self) -> String {
        match self {
            Self::Seconds => i18n::t("clipboard-unit-sec"),
            Self::Minutes => i18n::t("clipboard-unit-min"),
            Self::Hours => i18n::t("clipboard-unit-hour"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OccupancyLevel {
    Off,
    Empty,
    Low,
    Moderate,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OccupancyMeter {
    pub live_count: usize,
    pub max_items: usize,
    pub live_bytes: usize,
    pub ceiling_bytes: usize,
    pub percent: u8,
    pub level: OccupancyLevel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ClipboardHistoryConfig {
    pub enabled: bool,
    pub ttl_index: u8,
    pub limit_index: u8,
    pub type_mask: u8,
    pub skip_sensitive: bool,
    pub clear_on_lock: bool,
    pub custom_ttl_secs: u64,
    pub custom_ttl_unit: TtlUnit,
    pub custom_limit: usize,
}

impl Default for ClipboardHistoryConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            ttl_index: DEFAULT_TTL_INDEX as u8,
            limit_index: DEFAULT_LIMIT_INDEX as u8,
            type_mask: ALL_CONTENT_TYPES,
            skip_sensitive: true,
            clear_on_lock: true,
            custom_ttl_secs: DEFAULT_CUSTOM_TTL_SECS,
            custom_ttl_unit: TtlUnit::Minutes,
            custom_limit: DEFAULT_CUSTOM_LIMIT,
        }
    }
}

impl ClipboardHistoryConfig {
    pub(super) fn is_custom_ttl(self) -> bool {
        self.ttl_index == CUSTOM_TTL_INDEX
    }

    pub(super) fn is_custom_limit(self) -> bool {
        self.limit_index == CUSTOM_LIMIT_INDEX
    }

    pub(super) fn pack_flags(self) -> u32 {
        let ttl = if self.is_custom_ttl() {
            u32::from(CUSTOM_TTL_INDEX)
        } else {
            (usize::from(self.ttl_index).min(TTL_OPTIONS_SECS.len() - 1) as u32) & 0x7
        };
        let lim = if self.is_custom_limit() {
            u32::from(CUSTOM_LIMIT_INDEX)
        } else {
            (usize::from(self.limit_index).min(LIMIT_OPTIONS.len() - 1) as u32) & 0x7
        };
        let types = u32::from(self.type_mask & ALL_CONTENT_TYPES);
        let unit = (self.custom_ttl_unit as u32) & 0x3;
        u32::from(self.enabled)
            | (ttl << 1)
            | (lim << 4)
            | (types << 7)
            | (u32::from(self.skip_sensitive) << 12)
            | (u32::from(self.clear_on_lock) << 13)
            | (unit << 14)
            | (1_u32 << 16) // unit-field-valid marker for legacy configs
            | (1_u32 << 31) // version marker distinguishing saved config from legacy/zero
    }

    pub(super) fn unpack_parts(
        flags: u32,
        custom_ttl_secs: Option<u32>,
        custom_limit: Option<u32>,
    ) -> Self {
        if (flags & (1_u32 << 31)) == 0 {
            return Self::default();
        }
        let raw_ttl = ((flags >> 1) & 0x7) as u8;
        let ttl_index = if raw_ttl == CUSTOM_TTL_INDEX {
            CUSTOM_TTL_INDEX
        } else {
            raw_ttl.min((TTL_OPTIONS_SECS.len() - 1) as u8)
        };
        let raw_lim = ((flags >> 4) & 0x7) as u8;
        let limit_index = if raw_lim == CUSTOM_LIMIT_INDEX {
            CUSTOM_LIMIT_INDEX
        } else {
            raw_lim.min((LIMIT_OPTIONS.len() - 1) as u8)
        };
        let types = ((flags >> 7) & 0x1F) as u8;
        let custom_ttl_unit = if (flags & (1_u32 << 16)) != 0 {
            TtlUnit::from_bits(flags >> 14)
        } else {
            TtlUnit::Minutes
        };
        let ttl_secs = custom_ttl_secs
            .map(u64::from)
            .unwrap_or(DEFAULT_CUSTOM_TTL_SECS)
            .clamp(MIN_CUSTOM_TTL_SECS, MAX_CUSTOM_TTL_SECS);
        let limit = custom_limit
            .map(|v| v as usize)
            .unwrap_or(DEFAULT_CUSTOM_LIMIT)
            .clamp(MIN_CUSTOM_LIMIT, MAX_CUSTOM_LIMIT);
        Self {
            enabled: (flags & 1) != 0,
            ttl_index,
            limit_index,
            type_mask: types & ALL_CONTENT_TYPES,
            skip_sensitive: ((flags >> 12) & 1) != 0,
            clear_on_lock: ((flags >> 13) & 1) != 0,
            custom_ttl_secs: ttl_secs,
            custom_ttl_unit,
            custom_limit: limit,
        }
    }

    fn pack_atomic(self) -> u64 {
        let flags = u64::from(self.pack_flags());
        let ttl_secs = self
            .custom_ttl_secs
            .clamp(MIN_CUSTOM_TTL_SECS, MAX_CUSTOM_TTL_SECS)
            & 0x1_FFFF;
        let limit = (self.custom_limit.clamp(MIN_CUSTOM_LIMIT, MAX_CUSTOM_LIMIT) as u64) & 0x7F;
        flags | (ttl_secs << 32) | (limit << 49)
    }

    fn unpack_atomic(raw: u64) -> Self {
        let flags = raw as u32;
        let ttl_secs = ((raw >> 32) & 0x1_FFFF) as u32;
        let limit = ((raw >> 49) & 0x7F) as u32;
        Self::unpack_parts(flags, Some(ttl_secs), Some(limit))
    }

    pub(super) fn max_items(self) -> usize {
        if self.is_custom_limit() {
            self.custom_limit.clamp(MIN_CUSTOM_LIMIT, MAX_CUSTOM_LIMIT)
        } else {
            LIMIT_OPTIONS[usize::from(self.limit_index).min(LIMIT_OPTIONS.len() - 1)]
        }
    }

    pub(super) fn ttl_duration(self) -> Option<Duration> {
        if self.is_custom_ttl() {
            Some(Duration::from_secs(
                self.custom_ttl_secs
                    .clamp(MIN_CUSTOM_TTL_SECS, MAX_CUSTOM_TTL_SECS),
            ))
        } else {
            TTL_OPTIONS_SECS[usize::from(self.ttl_index).min(TTL_OPTIONS_SECS.len() - 1)]
                .map(Duration::from_secs)
        }
    }

    pub(super) fn allows_kind(self, kind: ContentKind) -> bool {
        (self.type_mask & kind.bit()) != 0
    }

    pub(super) fn is_default_settings(self) -> bool {
        let def = Self::default();
        self.ttl_index == def.ttl_index
            && self.limit_index == def.limit_index
            && self.type_mask == def.type_mask
            && self.skip_sensitive == def.skip_sensitive
            && self.clear_on_lock == def.clear_on_lock
    }

    pub(super) fn occupancy(self, live_count: usize, live_bytes: usize) -> OccupancyMeter {
        let max_items = self.max_items();
        if !self.enabled {
            return OccupancyMeter {
                live_count: 0,
                max_items,
                live_bytes: 0,
                ceiling_bytes: 0,
                percent: 0,
                level: OccupancyLevel::Off,
            };
        }
        let ceiling_bytes = max_items * MAX_ITEM_BYTES;
        let clamped = live_count.min(max_items);
        let percent = if clamped == 0 {
            0
        } else {
            ((clamped * 100 + max_items / 2) / max_items).clamp(1, 100) as u8
        };
        let level = match percent {
            0 => OccupancyLevel::Empty,
            1..=59 => OccupancyLevel::Low,
            60..=84 => OccupancyLevel::Moderate,
            _ => OccupancyLevel::High,
        };
        OccupancyMeter {
            live_count,
            max_items,
            live_bytes: live_bytes.min(ceiling_bytes),
            ceiling_bytes,
            percent,
            level,
        }
    }
}

/// Owned UTF-16 text buffer scrubbed via volatile writes on Drop so secrets never linger in RAM.
pub(super) struct ZeroizingUtf16(Vec<u16>);

impl ZeroizingUtf16 {
    pub(super) fn new(data: Vec<u16>) -> Self {
        Self(data)
    }

    pub(super) fn as_slice(&self) -> &[u16] {
        &self.0
    }

    pub(super) fn byte_len(&self) -> usize {
        self.0.len() * size_of::<u16>()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn len(&self) -> usize {
        self.0.len()
    }

    fn trim_trailing_high_surrogate(&mut self) {
        if let Some(last) = self.0.last_mut()
            && (0xD800..=0xDBFF).contains(last)
        {
            // SAFETY: Volatile zero before popping avoids leaving a stray surrogate unit.
            unsafe {
                std::ptr::write_volatile(last, 0);
            }
            compiler_fence(Ordering::SeqCst);
            self.0.pop();
        }
    }
}

impl Drop for ZeroizingUtf16 {
    fn drop(&mut self) {
        for slot in &mut self.0 {
            // SAFETY: Volatile zeroing prevents LLVM from eliding dead-store wipes before dealloc.
            unsafe {
                std::ptr::write_volatile(slot, 0);
            }
        }
        compiler_fence(Ordering::SeqCst);
    }
}

struct HistoryEntry {
    id: u32,
    kind: ContentKind,
    text: ZeroizingUtf16,
    preview_single: String,
    preview_radial: String,
    copied_at: Instant,
}

impl HistoryEntry {
    fn ram_bytes(&self) -> usize {
        size_of::<Self>()
            + self.text.byte_len()
            + self.preview_single.len()
            + self.preview_radial.len()
    }
}

impl Drop for HistoryEntry {
    fn drop(&mut self) {
        // SAFETY: Overwrite UTF-8 preview buffer bytes with volatile zeros before drop.
        unsafe {
            for b in self.preview_single.as_bytes_mut() {
                std::ptr::write_volatile(b, 0);
            }
            for b in self.preview_radial.as_bytes_mut() {
                std::ptr::write_volatile(b, 0);
            }
        }
        compiler_fence(Ordering::SeqCst);
    }
}

struct Store {
    entries: VecDeque<HistoryEntry>,
    next_id: u32,
    last_captured_seq: Option<u32>,
}

impl Store {
    const fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            next_id: 1,
            last_captured_seq: None,
        }
    }

    fn alloc_id(&mut self) -> u32 {
        let mut id = self.next_id;
        if id == 0 || id as usize == CLEAR_PANEL_ID {
            id = 1;
        }
        self.next_id = id.wrapping_add(1);
        if self.next_id == 0 || self.next_id as usize == CLEAR_PANEL_ID {
            self.next_id = 1;
        }
        id
    }

    fn sweep_expired(&mut self, ttl: Option<Duration>, now: Instant) -> bool {
        let Some(limit) = ttl else {
            return false;
        };
        let before = self.entries.len();
        self.entries
            .retain(|entry| now.saturating_duration_since(entry.copied_at) < limit);
        self.entries.len() != before
    }

    fn enforce_limit(&mut self, max_items: usize) {
        while self.entries.len() > max_items {
            self.entries.pop_back();
        }
    }

    fn enforce_type_mask(&mut self, config: ClipboardHistoryConfig) {
        self.entries.retain(|entry| config.allows_kind(entry.kind));
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.last_captured_seq = None;
    }

    fn clear_keeping_seq(&mut self, seq: u32) {
        self.entries.clear();
        self.last_captured_seq = Some(seq);
    }

    fn push_text(
        &mut self,
        utf16: ZeroizingUtf16,
        config: ClipboardHistoryConfig,
        now: Instant,
    ) -> bool {
        if !config.enabled || utf16.is_empty() || utf16.len() > MAX_ITEM_UTF16_UNITS {
            return false;
        }
        if utf16.as_slice().contains(&0) {
            return false;
        }
        let Ok(utf8) = String::from_utf16(utf16.as_slice()) else {
            return false;
        };
        let accepted_kind = classify_accepted_kind(&utf8, config);
        let dedup_pos = if accepted_kind.is_some() {
            self.sweep_expired(config.ttl_duration(), now);
            self.entries
                .iter()
                .position(|entry| entry.text.as_slice() == utf16.as_slice())
        } else {
            None
        };
        // Only allocate preview strings for newly inserted entries (never on rejection or dedup).
        let (preview_single, preview_radial) = if accepted_kind.is_some() && dedup_pos.is_none() {
            (build_preview(&utf8, 34), build_radial_preview(&utf8))
        } else {
            (String::new(), String::new())
        };
        // Scrub temporary UTF-8 string immediately after classification/preview extraction.
        let mut utf8 = utf8;
        // SAFETY: Volatile zeroing on local owned String buffer before drop.
        unsafe {
            for b in utf8.as_bytes_mut() {
                std::ptr::write_volatile(b, 0);
            }
        }
        compiler_fence(Ordering::SeqCst);
        drop(utf8);

        let Some(kind) = accepted_kind else {
            return false;
        };
        if let Some(pos) = dedup_pos {
            if let Some(mut existing) = self.entries.remove(pos) {
                existing.copied_at = now;
                existing.kind = kind;
                self.entries.push_front(existing);
            }
            self.enforce_limit(config.max_items());
            return true;
        }
        let id = self.alloc_id();
        self.entries.push_front(HistoryEntry {
            id,
            kind,
            text: utf16,
            preview_single,
            preview_radial,
            copied_at: now,
        });
        self.enforce_limit(config.max_items());
        true
    }
}

static CONFIG_PACKED: AtomicU64 = AtomicU64::new(0);
static STORE: Mutex<Store> = Mutex::new(Store::new());
static IGNORED_INTERNAL_SEQ: AtomicU64 = AtomicU64::new(0);
const IGNORED_SEQ_VALID: u64 = 1_u64 << 32;

static FMT_EXCLUDE: OnceLock<u32> = OnceLock::new();
static FMT_HIST: OnceLock<u32> = OnceLock::new();
static FMT_CLOUD: OnceLock<u32> = OnceLock::new();
static FMT_VIEWER_IGNORE: OnceLock<u32> = OnceLock::new();
static FMT_CF_VIEWER_IGNORE: OnceLock<u32> = OnceLock::new();
static FMT_MONITOR_IGNORE: OnceLock<u32> = OnceLock::new();

fn cached_fmt(slot: &OnceLock<u32>, name: PCWSTR) -> u32 {
    if let Some(&id) = slot.get() {
        return id;
    }
    // SAFETY: RegisterClipboardFormatW returns a deterministic session-wide format ID.
    let id = unsafe { RegisterClipboardFormatW(name) };
    if id != 0 {
        let _ = slot.set(id);
    }
    id
}

fn read_reg_dword(value_name: PCWSTR) -> Option<u32> {
    let mut value = 0_u32;
    let mut bytes = size_of::<u32>() as u32;
    // SAFETY: Read-only HKCU DWORD query for this application's clipboard history preferences.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            value_name,
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut bytes),
        )
    };
    (status == ERROR_SUCCESS && bytes == size_of::<u32>() as u32).then_some(value)
}

fn write_reg_dword(value_name: PCWSTR, value: u32) -> bool {
    // SAFETY: Writes only this application's preference DWORD under HKCU (never clipboard text).
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            SETTINGS_KEY,
            value_name,
            REG_DWORD.0,
            Some((&value as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    };
    status == ERROR_SUCCESS
}

pub(super) fn load_config() {
    let cfg = match read_reg_dword(CONFIG_VALUE) {
        Some(flags) => ClipboardHistoryConfig::unpack_parts(
            flags,
            read_reg_dword(CUSTOM_TTL_VALUE),
            read_reg_dword(CUSTOM_LIMIT_VALUE),
        ),
        None => ClipboardHistoryConfig::default(),
    };
    CONFIG_PACKED.store(cfg.pack_atomic(), Ordering::Relaxed);
}

pub(super) fn config() -> ClipboardHistoryConfig {
    let raw = CONFIG_PACKED.load(Ordering::Relaxed);
    if raw == 0 {
        ClipboardHistoryConfig::default()
    } else {
        ClipboardHistoryConfig::unpack_atomic(raw)
    }
}

pub(super) fn is_enabled() -> bool {
    config().enabled
}

pub(super) fn save_config(next: ClipboardHistoryConfig) -> bool {
    let normalized = ClipboardHistoryConfig {
        custom_ttl_secs: next
            .custom_ttl_secs
            .clamp(MIN_CUSTOM_TTL_SECS, MAX_CUSTOM_TTL_SECS),
        custom_limit: next.custom_limit.clamp(MIN_CUSTOM_LIMIT, MAX_CUSTOM_LIMIT),
        ..next
    };
    let flags = normalized.pack_flags();
    // Write companion custom DWORDs BEFORE the main flags commit DWORD so a partial Registry
    // failure can never leave flags pointing at stale custom values.
    if !write_reg_dword(CUSTOM_TTL_VALUE, normalized.custom_ttl_secs as u32)
        || !write_reg_dword(CUSTOM_LIMIT_VALUE, normalized.custom_limit as u32)
        || !write_reg_dword(CONFIG_VALUE, flags)
    {
        return false;
    }
    CONFIG_PACKED.store(normalized.pack_atomic(), Ordering::Relaxed);
    if let Ok(mut store) = STORE.lock() {
        if !normalized.enabled {
            store.clear();
        } else {
            store.sweep_expired(normalized.ttl_duration(), Instant::now());
            store.enforce_type_mask(normalized);
            store.enforce_limit(normalized.max_items());
        }
    }
    true
}

pub(super) fn reset_to_defaults(keep_enabled: bool) -> bool {
    save_config(ClipboardHistoryConfig {
        enabled: keep_enabled,
        ..ClipboardHistoryConfig::default()
    })
}

pub(super) fn clear_all() {
    if let Ok(mut store) = STORE.lock() {
        store.clear();
    }
}

pub(super) fn handle_session_lock_or_sleep() -> bool {
    if !config().clear_on_lock {
        return false;
    }
    // SAFETY: Read-only Win32 sequence query so pre-lock clipboard contents are not re-captured.
    let seq = unsafe { GetClipboardSequenceNumber() };
    if let Ok(mut store) = STORE.lock() {
        store.clear_keeping_seq(seq);
    }
    true
}

pub(super) fn sweep_expired_now() -> bool {
    let cfg = config();
    let Ok(mut store) = STORE.lock() else {
        return false;
    };
    if !cfg.enabled {
        let had = !store.entries.is_empty();
        store.clear();
        return had;
    }
    store.sweep_expired(cfg.ttl_duration(), Instant::now())
}

pub(super) fn next_expiry_delay_ms() -> Option<u32> {
    let cfg = config();
    if !cfg.enabled {
        return None;
    }
    let ttl = cfg.ttl_duration()?;
    let now = Instant::now();
    let mut store = STORE.lock().ok()?;
    store.sweep_expired(Some(ttl), now);
    let oldest = store.entries.back()?.copied_at;
    let remaining = ttl.saturating_sub(now.saturating_duration_since(oldest));
    let ms = remaining.as_millis().clamp(1_000, 3_600_000) as u32;
    Some(ms)
}

pub(super) fn live_stats() -> (usize, usize) {
    let cfg = config();
    let Ok(mut store) = STORE.lock() else {
        return (0, 0);
    };
    if !cfg.enabled {
        store.clear();
        return (0, 0);
    }
    store.sweep_expired(cfg.ttl_duration(), Instant::now());
    let count = store.entries.len();
    let bytes: usize = store.entries.iter().map(HistoryEntry::ram_bytes).sum();
    (count, bytes)
}

pub(super) fn live_occupancy() -> OccupancyMeter {
    let cfg = config();
    let (live_count, live_bytes) = live_stats();
    cfg.occupancy(live_count, live_bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SystemMemoryTelemetry {
    pub(super) process_private_bytes: u64,
    pub(super) phys_avail_bytes: u64,
    pub(super) phys_total_bytes: u64,
}

/// Queries live Windows hardware physical RAM (`GlobalMemoryStatusEx`) and this process's
/// Task Manager-aligned Private Working Set (`PROCESS_MEMORY_COUNTERS_EX2.PrivateWorkingSetSize`,
/// falling back to `PROCESS_MEMORY_COUNTERS_EX.PrivateUsage` on older Windows builds).
/// Returns `None` if the OS call fails instead of fabricating synthetic values.
pub(super) fn query_system_memory() -> Option<SystemMemoryTelemetry> {
    // SAFETY: Standard read-only Win32 memory telemetry queries for the current process and host.
    unsafe {
        let mut status = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut status).is_err() || status.ullTotalPhys == 0 {
            return None;
        }
        let proc_handle = GetCurrentProcess();
        let mut pmc2 = PROCESS_MEMORY_COUNTERS_EX2 {
            cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
            ..Default::default()
        };
        let proc_bytes = if K32GetProcessMemoryInfo(
            proc_handle,
            (&mut pmc2 as *mut PROCESS_MEMORY_COUNTERS_EX2).cast::<PROCESS_MEMORY_COUNTERS>(),
            size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32,
        )
        .as_bool()
        {
            if pmc2.PrivateWorkingSetSize > 0 {
                pmc2.PrivateWorkingSetSize as u64
            } else if pmc2.PrivateUsage > 0 {
                pmc2.PrivateUsage as u64
            } else {
                pmc2.WorkingSetSize as u64
            }
        } else {
            let mut pmc_ex = PROCESS_MEMORY_COUNTERS_EX {
                cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
                ..Default::default()
            };
            if K32GetProcessMemoryInfo(
                proc_handle,
                (&mut pmc_ex as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
                size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            )
            .as_bool()
            {
                if pmc_ex.PrivateUsage > 0 {
                    pmc_ex.PrivateUsage as u64
                } else {
                    pmc_ex.WorkingSetSize as u64
                }
            } else {
                0
            }
        };
        Some(SystemMemoryTelemetry {
            process_private_bytes: proc_bytes,
            phys_avail_bytes: status.ullAvailPhys.min(status.ullTotalPhys),
            phys_total_bytes: status.ullTotalPhys,
        })
    }
}

pub(super) fn available_for_toolbar(has_clipboard_text: bool) -> bool {
    let cfg = config();
    if !cfg.enabled {
        return false;
    }
    let Ok(mut store) = STORE.lock() else {
        return false;
    };
    store.sweep_expired(cfg.ttl_duration(), Instant::now());
    if store.entries.is_empty() {
        return false;
    }
    // Show the History button next to Paste once 2+ items exist, or whenever at least 1 saved
    // text item exists while the live OS clipboard has no plain text available.
    store.entries.len() >= 2 || !has_clipboard_text
}

pub(super) fn panel_items(radial: bool) -> Vec<(usize, String)> {
    let cfg = config();
    if !cfg.enabled {
        return Vec::new();
    }
    let now = Instant::now();
    let Ok(mut store) = STORE.lock() else {
        return Vec::new();
    };
    store.sweep_expired(cfg.ttl_duration(), now);
    if store.entries.is_empty() {
        return Vec::new();
    }
    let mut items = Vec::with_capacity(store.entries.len() + 1);
    for entry in &store.entries {
        let age = format_age(now.saturating_duration_since(entry.copied_at));
        let label = if radial {
            format!("{}\n{}", entry.preview_radial, age)
        } else {
            format!("{} · {}", entry.preview_single, age)
        };
        items.push((entry.id as usize, label));
    }
    // Keep "Clear history" reachable on page 1: list panels fit 7 rows/page (slot index 6),
    // while paged radial sub-wheels (>8 total items) fit 5 items/page (slot index 4).
    let max_page1_idx = if radial && items.len() >= 8 { 4 } else { 6 };
    let clear_pos = items.len().min(max_page1_idx);
    items.insert(clear_pos, (CLEAR_PANEL_ID, i18n::t("clipboard-clear-now")));
    items
}

pub(super) fn get_entry_text_by_id(id: usize) -> Option<ZeroizingUtf16> {
    let cfg = config();
    if !cfg.enabled || id == 0 || id == CLEAR_PANEL_ID {
        return None;
    }
    let Ok(mut store) = STORE.lock() else {
        return None;
    };
    store.sweep_expired(cfg.ttl_duration(), Instant::now());
    store
        .entries
        .iter()
        .find(|entry| entry.id as usize == id)
        .map(|entry| ZeroizingUtf16::new(entry.text.as_slice().to_vec()))
}

pub(super) fn mark_internal_sequence(seq: u32) {
    IGNORED_INTERNAL_SEQ.store(u64::from(seq) | IGNORED_SEQ_VALID, Ordering::Release);
}

fn is_ignored_internal_seq(seq: u32) -> bool {
    IGNORED_INTERNAL_SEQ.load(Ordering::Acquire) == (u64::from(seq) | IGNORED_SEQ_VALID)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CaptureOutcome {
    Captured,
    Skipped,
    RetryBusy,
}

fn is_blocked_exe_name(path_str: &str) -> bool {
    let Some(file_name) = Path::new(path_str).file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let lower = file_name.to_ascii_lowercase();
    PASSWORD_MANAGER_EXES
        .iter()
        .any(|&blocked| blocked == lower)
}

pub(super) fn clipboard_owner_is_blocked() -> bool {
    // SAFETY: Read-only Win32 owner window + limited-info process image name query.
    unsafe {
        let Ok(owner_hwnd) = GetClipboardOwner() else {
            return false;
        };
        if owner_hwnd.is_invalid() {
            return false;
        }
        let mut pid = 0_u32;
        GetWindowThreadProcessId(owner_hwnd, Some(&mut pid));
        if pid == 0 {
            return false;
        }
        let proc_handle = match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(handle) if !handle.is_invalid() => handle,
            // Fail closed when the clipboard owner is an elevated or protected process whose
            // image name cannot be inspected (e.g. elevated password manager vault).
            Err(err) => return err.code() == ERROR_ACCESS_DENIED.to_hresult(),
            Ok(_) => return false,
        };
        // Grow buffer cleanly up to Win32 long-path limit (32,768 UTF-16 units) so deep paths
        // enabled by `<longPathAware>true</longPathAware>` never fail open on ERROR_INSUFFICIENT_BUFFER.
        let mut cap = 1024_usize;
        let mut path_opt = None;
        while cap <= 32_768 {
            let mut buf = vec![0_u16; cap];
            let mut len = buf.len() as u32;
            match QueryFullProcessImageNameW(
                proc_handle,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut len,
            ) {
                Ok(()) if len > 0 => {
                    path_opt = Some(String::from_utf16_lossy(&buf[..len as usize]));
                    break;
                }
                Err(err) if err.code() == ERROR_INSUFFICIENT_BUFFER.to_hresult() => {
                    cap *= 2;
                }
                Err(err) if err.code() == ERROR_ACCESS_DENIED.to_hresult() => {
                    let _ = CloseHandle(proc_handle);
                    return true;
                }
                _ => break,
            }
        }
        let _ = CloseHandle(proc_handle);
        path_opt.is_some_and(|path| is_blocked_exe_name(&path))
    }
}

unsafe fn read_clipboard_dword_flag(fmt: u32) -> Option<u32> {
    // SAFETY: Caller holds OpenClipboard; reads only 4-byte DWORD privacy flags.
    unsafe {
        let handle = GetClipboardData(fmt).ok()?;
        let mem = HGLOBAL(handle.0);
        if GlobalSize(mem) < size_of::<u32>() {
            return None;
        }
        let ptr = GlobalLock(mem).cast::<u32>();
        if ptr.is_null() {
            return None;
        }
        let value = *ptr;
        let _ = GlobalUnlock(mem);
        Some(value)
    }
}

/// Extracts bounded NUL-terminated UTF-16 clipboard text while respecting Win32 `GlobalSize`
/// heap rounding and over-allocated `HGLOBAL` buffers (scans at most `max_units + 1` code units).
fn extract_bounded_utf16_text(
    scanned: &[u16],
    total_units: usize,
    max_units: usize,
) -> Option<ZeroizingUtf16> {
    if total_units == 0 || scanned.is_empty() {
        return None;
    }
    let len = match scanned.iter().position(|&c| c == 0) {
        Some(pos) => {
            if pos == 0 || pos > max_units {
                return None;
            }
            pos
        }
        None => {
            if total_units > max_units || scanned.len() > max_units {
                return None;
            }
            scanned.len()
        }
    };
    let mut owned = ZeroizingUtf16::new(scanned[..len].to_vec());
    owned.trim_trailing_high_surrogate();
    (!owned.is_empty()).then_some(owned)
}

/// Captures the current clipboard plain-text entry into RAM if enabled and permitted by all
/// security/privacy layers. Returns `RetryBusy` when `OpenClipboard` is transiently locked.
pub(super) unsafe fn capture_current_clipboard(hwnd: HWND) -> CaptureOutcome {
    let cfg = config();
    if !cfg.enabled || cfg.type_mask == 0 {
        return CaptureOutcome::Skipped;
    }
    // SAFETY: Performs brief read-only Win32 clipboard inspection; always closes clipboard immediately.
    unsafe {
        let pre_seq = GetClipboardSequenceNumber();
        if is_ignored_internal_seq(pre_seq) {
            return CaptureOutcome::Skipped;
        }
        if let Ok(store) = STORE.lock()
            && store.last_captured_seq == Some(pre_seq)
        {
            return CaptureOutcome::Skipped;
        }
        // Quick pre-checks BEFORE OpenClipboard: avoid touching non-text or password-manager clipboards.
        if IsClipboardFormatAvailable(13).is_err() || clipboard_owner_is_blocked() {
            return CaptureOutcome::Skipped;
        }
        let owner = IsWindow(Some(hwnd)).as_bool().then_some(hwnd);
        if OpenClipboard(owner).is_err() {
            return CaptureOutcome::RetryBusy;
        }

        // Re-verify sequence number and owner denylist INSIDE the clipboard lock (eliminates TOCTOU).
        let seq = GetClipboardSequenceNumber();
        if is_ignored_internal_seq(seq) || clipboard_owner_is_blocked() {
            let _ = CloseClipboard();
            return CaptureOutcome::Skipped;
        }
        if let Ok(store) = STORE.lock()
            && store.last_captured_seq == Some(seq)
        {
            let _ = CloseClipboard();
            return CaptureOutcome::Skipped;
        }

        let excl_fmt = cached_fmt(
            &FMT_EXCLUDE,
            w!("ExcludeClipboardContentFromMonitorProcessing"),
        );
        let hist_fmt = cached_fmt(&FMT_HIST, w!("CanIncludeInClipboardHistory"));
        let cloud_fmt = cached_fmt(&FMT_CLOUD, w!("CanUploadToCloudClipboard"));
        let viewer_ign = cached_fmt(&FMT_VIEWER_IGNORE, w!("Clipboard Viewer Ignore"));
        let cf_viewer_ign = cached_fmt(&FMT_CF_VIEWER_IGNORE, w!("CF_CLIPBOARD_VIEWER_IGNORE"));
        let mon_ign = cached_fmt(&FMT_MONITOR_IGNORE, w!("ClipboardMonitorIgnore"));

        let mut has_exclude = false;
        let mut has_hist_flag = false;
        let mut has_cloud_flag = false;
        let mut has_unicode = false;
        let mut fmt = 0_u32;
        let mut enum_count = 0_u32;
        let mut enum_err = false;
        loop {
            SetLastError(ERROR_SUCCESS);
            fmt = EnumClipboardFormats(fmt);
            if fmt == 0 {
                if GetLastError() != ERROR_SUCCESS {
                    enum_err = true;
                }
                break;
            }
            enum_count += 1;
            if enum_count > 128 {
                enum_err = true;
                break;
            }
            if fmt == 13 {
                has_unicode = true;
            } else if (excl_fmt != 0 && fmt == excl_fmt)
                || (viewer_ign != 0 && fmt == viewer_ign)
                || (cf_viewer_ign != 0 && fmt == cf_viewer_ign)
                || (mon_ign != 0 && fmt == mon_ign)
            {
                has_exclude = true;
            } else if hist_fmt != 0 && fmt == hist_fmt {
                has_hist_flag = true;
            } else if cloud_fmt != 0 && fmt == cloud_fmt {
                has_cloud_flag = true;
            }
        }

        // Evaluate all OS privacy flags BEFORE calling GetClipboardData(CF_UNICODETEXT)
        // so sensitive delayed-render items are never materialized.
        let hist_val = if has_hist_flag && !has_exclude && !enum_err {
            read_clipboard_dword_flag(hist_fmt)
        } else {
            None
        };
        let cloud_val = if has_cloud_flag && !has_exclude && !enum_err {
            read_clipboard_dword_flag(cloud_fmt)
        } else {
            None
        };

        let privacy_allowed = !enum_err
            && has_unicode
            && privacy_flags_allow_capture(
                has_exclude,
                has_hist_flag,
                hist_val,
                has_cloud_flag,
                cloud_val,
            );

        let copied_utf16 = if privacy_allowed {
            GetClipboardData(13).ok().and_then(|handle| {
                let mem = HGLOBAL(handle.0);
                let total_units = GlobalSize(mem) / size_of::<u16>();
                if total_units == 0 {
                    return None;
                }
                let ptr = GlobalLock(mem).cast::<u16>();
                if ptr.is_null() {
                    return None;
                }
                let scan_units = total_units.min(MAX_ITEM_UTF16_UNITS + 1);
                let slice = std::slice::from_raw_parts(ptr, scan_units);
                let owned = extract_bounded_utf16_text(slice, total_units, MAX_ITEM_UTF16_UNITS);
                let _ = GlobalUnlock(mem);
                owned
            })
        } else {
            None
        };

        let _ = CloseClipboard();

        let Some(utf16) = copied_utf16 else {
            if let Ok(mut store) = STORE.lock() {
                store.last_captured_seq = Some(seq);
            }
            return CaptureOutcome::Skipped;
        };
        let stored = if let Ok(mut store) = STORE.lock() {
            store.last_captured_seq = Some(seq);
            store.push_text(utf16, cfg, Instant::now())
        } else {
            false
        };
        if stored {
            CaptureOutcome::Captured
        } else {
            CaptureOutcome::Skipped
        }
    }
}

pub(super) fn privacy_flags_allow_capture(
    has_exclude_or_viewer_ignore: bool,
    has_can_include_history: bool,
    can_include_history_dword: Option<u32>,
    has_can_upload_cloud: bool,
    can_upload_cloud_dword: Option<u32>,
) -> bool {
    if has_exclude_or_viewer_ignore {
        return false;
    }
    if has_can_include_history {
        // Only explicit DWORD == 1 allows capture; 0 or malformed fails closed.
        return can_include_history_dword == Some(1);
    }
    if has_can_upload_cloud && can_upload_cloud_dword != Some(1) {
        // Fail closed when an app restricts cloud roaming without explicitly opting into local history.
        return false;
    }
    true
}

fn classify_accepted_kind(text_str: &str, config: ClipboardHistoryConfig) -> Option<ContentKind> {
    let trimmed = text_str.trim();
    if trimmed.is_empty() {
        return None;
    }
    if config.skip_sensitive && looks_like_sensitive_secret(trimmed) {
        return None;
    }
    let kind = classify_content_kind(trimmed);
    config.allows_kind(kind).then_some(kind)
}

pub(super) fn classify_content_kind(trimmed: &str) -> ContentKind {
    if is_url_text(trimmed) {
        return ContentKind::Url;
    }
    if text::safe_email(trimmed).is_some() {
        return ContentKind::Email;
    }
    if is_path_text(trimmed) {
        return ContentKind::Path;
    }
    if is_code_or_slug_text(trimmed) {
        return ContentKind::CodeSlug;
    }
    ContentKind::PlainText
}

fn url_has_userinfo(s: &str) -> bool {
    if s.contains(char::is_whitespace) || s.len() < 4 || s.len() > 2048 {
        return false;
    }
    let lower = s.to_ascii_lowercase();
    if let Some(rest) = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .or_else(|| lower.strip_prefix("ftp://"))
    {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
        return authority.contains('@');
    }
    false
}

fn is_url_text(s: &str) -> bool {
    if s.contains(char::is_whitespace) || s.len() < 4 || s.len() > 2048 {
        return false;
    }
    let lower = s.to_ascii_lowercase();
    if let Some(rest) = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .or_else(|| lower.strip_prefix("ftp://"))
    {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        return !host.is_empty()
            && !host.contains('@')
            && (host.contains('.') || host.starts_with("localhost"));
    }
    if let Some(rest) = lower.strip_prefix("www.") {
        let host = rest.split(['/', '?', '#']).next().unwrap_or("");
        return !host.contains('@') && host.contains('.') && host.len() >= 4;
    }
    false
}

fn is_apostrophe_word(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let Some(last) = s.chars().next_back() else {
        return false;
    };
    first.is_alphabetic()
        && last.is_alphabetic()
        && s.chars()
            .all(|c| c.is_alphabetic() || matches!(c, '\'' | '\u{2019}' | '-'))
}

fn is_braced_guid(s: &str) -> bool {
    let inner = s
        .strip_prefix('{')
        .and_then(|v| v.strip_suffix('}'))
        .unwrap_or(s);
    let b = inner.as_bytes();
    b.len() == 36
        && b[8] == b'-'
        && b[13] == b'-'
        && b[18] == b'-'
        && b[23] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, &ch)| matches!(i, 8 | 13 | 18 | 23) || ch.is_ascii_hexdigit())
}

fn is_iso8601_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 19
        && b.len() <= 35
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit)
        && matches!(b[10], b'T' | b't')
        && b[11..13].iter().all(u8::is_ascii_digit)
        && b[13] == b':'
        && b[14..16].iter().all(u8::is_ascii_digit)
        && b[16] == b':'
        && b[17..19].iter().all(u8::is_ascii_digit)
        && b[19..]
            .iter()
            .all(|&c| c.is_ascii_digit() || matches!(c, b'.' | b'Z' | b'z' | b'+' | b'-' | b':'))
}

fn is_relative_path_or_schemeless_url(s: &str) -> bool {
    if !(s.contains('/') || s.contains('\\')) || s.contains('@') || s.contains('?') {
        return false;
    }
    let parts: Vec<&str> = s.split(['/', '\\']).collect();
    parts.len() >= 2
        && parts.iter().any(|p| !p.is_empty())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '\\' | '.' | '-' | '_'))
}

fn has_password_symbol(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '!' | '@' | '#' | '$' | '%' | '^' | '&' | '*' | '+' | '=' | '?' | '~' | '|' | ';'
        )
    })
}

fn is_path_text(raw: &str) -> bool {
    let s = raw
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(raw)
        .trim();
    if s.len() < 3 || s.len() > 1024 || s.contains('\n') || s.contains('\r') {
        return false;
    }
    let bytes = s.as_bytes();
    // Windows drive path: C:\... or C:/...
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        return true;
    }
    // Windows UNC share: \\server\share
    if let Some(rest) = s.strip_prefix(r"\\")
        && let Some((host, share)) = rest.split_once('\\')
    {
        return !host.is_empty() && !share.is_empty() && !host.contains(char::is_whitespace);
    }
    // Windows env var path: %APPDATA%\...
    if let Some(rest) = s.strip_prefix('%')
        && let Some((var, tail)) = rest.split_once('%')
        && !var.is_empty()
        && var.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && (tail.starts_with('\\') || tail.starts_with('/'))
    {
        return true;
    }
    // Unix / WSL absolute path: /usr/local/bin or ~/projects/app
    if (s.starts_with('/') || s.starts_with("~/")) && !s.starts_with("//") {
        let body = s.trim_start_matches("~/").trim_start_matches('/');
        if !body.is_empty()
            && !body.contains(char::is_whitespace)
            && body.contains('/')
            && body.chars().all(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_' | '+' | '@')
            })
        {
            return true;
        }
    }
    false
}

fn is_code_or_slug_text(s: &str) -> bool {
    if s.len() < 3 {
        return false;
    }
    // Single-token hex color, slug, snake_case, camelCase, dotted/scoped identifier.
    if !s.contains(char::is_whitespace) {
        if let Some(hex) = s.strip_prefix('#')
            && (hex.len() == 3 || hex.len() == 6 || hex.len() == 8)
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return true;
        }
        if s.contains("::") {
            return true;
        }
        let has_sep = s.contains('-') || s.contains('_');
        let valid_ident = s
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if valid_ident && has_sep && s.chars().any(|c| c.is_ascii_alphabetic()) {
            let leading_ok = s.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
            let trailing_ok = s.chars().last().is_some_and(|c| c.is_ascii_alphanumeric());
            if leading_ok && trailing_ok {
                return true;
            }
        }
        // camelCase or PascalCase identifier (e.g., getElementById, ClipboardHistory)
        if s.len() >= 5
            && s.chars().all(|c| c.is_ascii_alphanumeric())
            && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        {
            let has_lower = s.chars().any(|c| c.is_ascii_lowercase());
            let has_internal_upper = s.chars().skip(1).any(|c| c.is_ascii_uppercase());
            if has_lower && has_internal_upper {
                return true;
            }
        }
    }
    // JSON object / array or clear source-code / CLI syntax.
    if (s.starts_with('{') && s.ends_with('}') && s.contains(':'))
        || (s.starts_with('[') && s.ends_with(']') && s.contains(','))
    {
        return true;
    }
    const CODE_MARKERS: &[&str] = &[
        "fn ",
        "const ",
        "let ",
        "pub ",
        "import ",
        "export ",
        "function ",
        "SELECT ",
        "INSERT ",
        "UPDATE ",
        "DELETE ",
        "git ",
        "cargo ",
        "npm ",
        "pnpm ",
        "docker ",
        "=>",
        "();",
        "==",
        "!=",
        "</",
        "->",
    ];
    CODE_MARKERS.iter().any(|&m| s.contains(m))
}

fn shannon_entropy_bits(s: &str) -> f64 {
    let total = s.chars().count();
    if total == 0 {
        return 0.0;
    }
    let mut ascii_counts = [0_u32; 128];
    let mut unicode_counts: Vec<(char, u32)> = Vec::new();
    for ch in s.chars() {
        if (ch as u32) < 128 {
            ascii_counts[ch as usize] += 1;
        } else if let Some((_, count)) = unicode_counts.iter_mut().find(|(c, _)| *c == ch) {
            *count += 1;
        } else {
            unicode_counts.push((ch, 1));
        }
    }
    let len_f = total as f64;
    let mut entropy = 0.0_f64;
    for &c in &ascii_counts {
        if c > 0 {
            let p = f64::from(c) / len_f;
            entropy -= p * p.log2();
        }
    }
    for &(_, c) in &unicode_counts {
        let p = f64::from(c) / len_f;
        entropy -= p * p.log2();
    }
    entropy
}

fn is_luhn_payment_card(s: &str) -> bool {
    if !s
        .chars()
        .all(|c| c.is_ascii_digit() || c == ' ' || c == '-')
    {
        return false;
    }
    let digits: Vec<u32> = s.chars().filter_map(|c| c.to_digit(10)).collect();
    if !(13..=19).contains(&digits.len()) {
        return false;
    }
    // Reject obvious non-card all-identical digit strings (e.g. 0000000000000000).
    if digits.iter().all(|&d| d == digits[0]) {
        return false;
    }
    let mut sum = 0_u32;
    let mut double = false;
    for &d in digits.iter().rev() {
        let mut val = d;
        if double {
            val *= 2;
            if val > 9 {
                val -= 9;
            }
        }
        sum += val;
        double = !double;
    }
    sum.is_multiple_of(10)
}

fn looks_like_jwt(s: &str) -> bool {
    if s.len() < 36 || !s.starts_with("eyJ") || s.contains(char::is_whitespace) {
        return false;
    }
    let mut parts = s.split('.');
    let (Some(a), Some(b), Some(c), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let is_b64url = |p: &str| {
        p.len() >= 8
            && p.bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || ch == b'-' || ch == b'_' || ch == b'=')
    };
    is_b64url(a) && is_b64url(b) && is_b64url(c)
}

fn looks_like_generated_password(trimmed: &str) -> bool {
    let char_len = trimmed.chars().count();
    if !(12..=128).contains(&char_len) {
        return false;
    }
    let has_lower = trimmed.chars().any(char::is_lowercase);
    let has_upper = trimmed.chars().any(char::is_uppercase);
    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    if !has_digit || !(has_lower || has_upper) {
        return false;
    }
    // Pattern 1: Hyphenated generated passwords (Safari / Chrome / 1Password / Bitwarden style:
    // `xK7m-pQ2n-rT9v`, `wub4-kix-mep-9zot`, `fR8k2M-pQ3n7L-vT9w4X`).
    if trimmed.contains('-')
        && !trimmed.contains('_')
        && !trimmed.contains('.')
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        let parts: Vec<&str> = trimmed.split('-').collect();
        if parts.len() >= 3 && parts.iter().all(|p| (3..=7).contains(&p.len())) {
            let mixed_segments = parts
                .iter()
                .filter(|p| {
                    p.bytes().any(|b| b.is_ascii_alphabetic())
                        && p.bytes().any(|b| b.is_ascii_digit())
                })
                .count();
            let entropy = shannon_entropy_bits(trimmed);
            if entropy >= 3.5 && (mixed_segments >= 2 || (has_lower && has_upper)) {
                return true;
            }
        }
    }
    // Pattern 2: High-entropy random alphanumeric passwords (`aB3x9Kq2mP7zR4`) that look like
    // mixed-case words only because they lack punctuation. Distinguish from CamelCase/PascalCase
    // identifiers (`Direct2D1Factory`, `Windows11Pro24H2`) by short lowercase runs and frequent
    // character-class transitions.
    if has_lower && has_upper && trimmed.bytes().all(|b| b.is_ascii_alphanumeric()) {
        let mut max_lower_run = 0_usize;
        let mut cur_lower_run = 0_usize;
        let mut transitions = 0_usize;
        let mut prev_class = None::<u8>;
        for b in trimmed.bytes() {
            let cls = if b.is_ascii_lowercase() {
                cur_lower_run += 1;
                max_lower_run = max_lower_run.max(cur_lower_run);
                0
            } else {
                cur_lower_run = 0;
                if b.is_ascii_uppercase() { 1 } else { 2 }
            };
            if let Some(prev) = prev_class
                && prev != cls
            {
                transitions += 1;
            }
            prev_class = Some(cls);
        }
        if max_lower_run <= 2 && transitions >= 5 && shannon_entropy_bits(trimmed) >= 3.5 {
            return true;
        }
    }
    false
}

/// Heuristic filter blocking obvious credentials, tokens, payment cards, and generated passwords.
pub(super) fn looks_like_sensitive_secret(trimmed: &str) -> bool {
    if trimmed.contains("-----BEGIN ") && trimmed.contains("PRIVATE KEY") {
        return true;
    }
    if url_has_userinfo(trimmed) {
        return true;
    }
    if is_luhn_payment_card(trimmed) || looks_like_jwt(trimmed) {
        return true;
    }
    // Authorization headers (`Bearer <token>` / `Basic <base64>`).
    if let Some((scheme, token)) = trimmed.split_once(' ')
        && (scheme.eq_ignore_ascii_case("bearer") || scheme.eq_ignore_ascii_case("basic"))
    {
        let tok = token.trim();
        if tok.len() >= 16 && !tok.contains(char::is_whitespace) {
            return true;
        }
    }
    // Known API key / personal access token prefixes.
    if !trimmed.contains(char::is_whitespace) {
        const SECRET_PREFIXES: &[&str] = &[
            "ghp_",
            "gho_",
            "ghu_",
            "ghs_",
            "ghr_",
            "github_pat_",
            "sk-",
            "sk_live_",
            "sk_test_",
            "rk_live_",
            "rk_test_",
            "AIza",
            "AKIA",
            "ASIA",
            "xoxb-",
            "xoxp-",
            "xoxa-",
            "xoxr-",
            "glpat-",
            "npm_",
            "pypi-",
            "sq0atp-",
            "sq0csp-",
            "SG.",
            "whsec_",
        ];
        if SECRET_PREFIXES
            .iter()
            .any(|&prefix| trimmed.starts_with(prefix) && trimmed.len() >= prefix.len() + 12)
        {
            return true;
        }
        // Never misclassify clean URLs, file paths, emails, natural apostrophe words (e.g.,
        // Turkish "İstanbul'da", English "Microsoft's"), GUIDs, ISO timestamps, relative paths,
        // #RRGGBB colors, or non-secret code/JSON identifiers as passwords.
        if is_url_text(trimmed)
            || is_path_text(trimmed)
            || text::safe_email(trimmed).is_some()
            || is_apostrophe_word(trimmed)
            || is_braced_guid(trimmed)
            || is_iso8601_timestamp(trimmed)
            || is_relative_path_or_schemeless_url(trimmed)
        {
            return false;
        }
        if let Some(hex) = trimmed.strip_prefix('#')
            && (hex.len() == 6 || hex.len() == 8)
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return false;
        }
        if looks_like_generated_password(trimmed) {
            return true;
        }
        if !has_password_symbol(trimmed) && is_code_or_slug_text(trimmed) {
            return false;
        }
        let char_len = trimmed.chars().count();
        if (8..=128).contains(&char_len) {
            let has_lower = trimmed.chars().any(char::is_lowercase);
            let has_upper = trimmed.chars().any(char::is_uppercase);
            let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
            let has_symbol = has_password_symbol(trimmed);
            let classes = u8::from(has_lower)
                + u8::from(has_upper)
                + u8::from(has_digit)
                + u8::from(has_symbol);
            let entropy = shannon_entropy_bits(trimmed);
            if has_symbol && classes >= 3 && entropy >= 3.0 {
                return true;
            }
            if classes >= 3 && char_len >= 12 && entropy >= 3.7 {
                return true;
            }
        }
    }
    false
}

fn is_bidi_or_control(ch: char) -> bool {
    ch.is_control()
        || matches!(
            ch,
            '\u{200E}'
                | '\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2066}'..='\u{2069}'
                | '\u{061C}'
        )
}

fn build_preview(raw: &str, max_chars: usize) -> String {
    let mut out = String::with_capacity(max_chars.min(raw.len()) + 4);
    let mut count = 0_usize;
    let mut prev_space = true;
    for ch in raw.chars() {
        if ch.is_whitespace() {
            if !prev_space && count < max_chars {
                out.push(' ');
                count += 1;
                prev_space = true;
            }
            continue;
        }
        if is_bidi_or_control(ch) {
            continue;
        }
        if count >= max_chars {
            let trimmed = out.trim_end().to_owned();
            return format!("{trimmed}…");
        }
        out.push(ch);
        count += 1;
        prev_space = false;
    }
    out.trim().to_owned()
}

fn build_radial_preview(raw: &str) -> String {
    build_preview(raw, 13)
}

pub(super) fn format_bytes(bytes: usize) -> String {
    format_bytes_u64(bytes as u64)
}

pub(super) fn format_bytes_u64(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = 1024 * 1024;
    const GB: u64 = 1024 * 1024 * 1024;
    if bytes < KB {
        format!("{bytes} B")
    } else if bytes < MB {
        let kb = bytes as f64 / KB as f64;
        if kb >= 10.0 || (kb - kb.round()).abs() < 0.05 {
            format!("{:.0} KB", kb.round())
        } else {
            format!("{kb:.1} KB")
        }
    } else if bytes < GB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    }
}

pub(super) fn format_ttl_label(ttl_index: usize) -> String {
    match TTL_OPTIONS_SECS.get(ttl_index).copied().flatten() {
        None => i18n::t("clipboard-ttl-session"),
        Some(secs) if secs < 60 => {
            i18n::t_args("clipboard-age-sec", &[("n", FluentValue::from(secs))])
        }
        Some(secs) if secs < 3600 => {
            i18n::t_args("clipboard-age-min", &[("n", FluentValue::from(secs / 60))])
        }
        Some(secs) => i18n::t_args(
            "clipboard-age-hour",
            &[("n", FluentValue::from(secs / 3600))],
        ),
    }
}

pub(super) fn format_age(elapsed: Duration) -> String {
    let secs = elapsed.as_secs();
    if secs < 10 {
        i18n::t("clipboard-age-now")
    } else if secs < 60 {
        i18n::t_args("clipboard-age-sec", &[("n", FluentValue::from(secs))])
    } else if secs < 3600 {
        i18n::t_args("clipboard-age-min", &[("n", FluentValue::from(secs / 60))])
    } else {
        i18n::t_args(
            "clipboard-age-hour",
            &[("n", FluentValue::from(secs / 3600))],
        )
    }
}

pub(super) fn settings_button_summary() -> String {
    let cfg = config();
    if !cfg.enabled {
        i18n::t("settings-clipboard-off")
    } else {
        i18n::t_args(
            "settings-clipboard-on",
            &[("count", FluentValue::from(cfg.max_items()))],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_bit_packing_round_trips_and_defaults_to_disabled_with_best_presets() {
        let def = ClipboardHistoryConfig::default();
        assert!(!def.enabled);
        assert_eq!(def.max_items(), 5);
        assert_eq!(def.ttl_duration(), Some(Duration::from_secs(900)));
        assert_eq!(def.type_mask, ALL_CONTENT_TYPES);
        assert!(def.skip_sensitive);
        assert!(def.clear_on_lock);
        assert_eq!(ClipboardHistoryConfig::unpack_parts(0, None, None), def);
        assert_eq!(
            ClipboardHistoryConfig::unpack_atomic(def.pack_atomic()),
            def
        );

        let custom = ClipboardHistoryConfig {
            enabled: true,
            ttl_index: CUSTOM_TTL_INDEX,
            limit_index: CUSTOM_LIMIT_INDEX,
            type_mask: TYPE_URL | TYPE_CODE_SLUG,
            skip_sensitive: false,
            clear_on_lock: false,
            custom_ttl_secs: 420,
            custom_ttl_unit: TtlUnit::Minutes,
            custom_limit: 40,
        };
        assert_eq!(
            ClipboardHistoryConfig::unpack_atomic(custom.pack_atomic()),
            custom
        );
        assert_eq!(
            ClipboardHistoryConfig::unpack_parts(custom.pack_flags(), Some(420), Some(40)),
            custom
        );
        assert_eq!(custom.max_items(), 40);
        assert_eq!(custom.ttl_duration(), Some(Duration::from_secs(420)));
        assert!(!custom.is_default_settings());
        assert_eq!(TtlUnit::Seconds.to_clamped_secs(2), MIN_CUSTOM_TTL_SECS);
        assert_eq!(TtlUnit::Hours.to_clamped_secs(99), MAX_CUSTOM_TTL_SECS);
    }

    #[test]
    fn occupancy_meter_reports_real_slot_usage_without_fake_empty_alarms() {
        let mut cfg = ClipboardHistoryConfig::default();
        assert_eq!(cfg.occupancy(0, 0).level, OccupancyLevel::Off);
        assert_eq!(cfg.occupancy(0, 0).percent, 0);

        cfg.enabled = true;
        cfg.limit_index = 2; // 10 items = 80 KB cap
        let empty = cfg.occupancy(0, 0);
        assert_eq!(empty.ceiling_bytes, 10 * MAX_ITEM_BYTES);
        assert_eq!(empty.percent, 0);
        assert_eq!(empty.level, OccupancyLevel::Empty);

        let low = cfg.occupancy(3, 1200);
        assert_eq!(low.percent, 30);
        assert_eq!(low.level, OccupancyLevel::Low);

        let mid = cfg.occupancy(7, 4800);
        assert_eq!(mid.percent, 70);
        assert_eq!(mid.level, OccupancyLevel::Moderate);

        let full = cfg.occupancy(10, 9600);
        assert_eq!(full.percent, 100);
        assert_eq!(full.level, OccupancyLevel::High);

        // Custom limit 40 items -> 320 KB ceiling
        cfg.limit_index = CUSTOM_LIMIT_INDEX;
        cfg.custom_limit = 40;
        let custom = cfg.occupancy(20, 12_000);
        assert_eq!(custom.ceiling_bytes, 40 * MAX_ITEM_BYTES);
        assert_eq!(custom.percent, 50);
        assert_eq!(custom.level, OccupancyLevel::Low);
    }

    #[test]
    fn privacy_flags_and_owner_denylist_fail_closed_for_password_managers() {
        assert!(privacy_flags_allow_capture(false, false, None, false, None));
        assert!(privacy_flags_allow_capture(
            false,
            true,
            Some(1),
            true,
            Some(0)
        ));
        assert!(!privacy_flags_allow_capture(
            true,
            true,
            Some(1),
            false,
            None
        ));
        assert!(!privacy_flags_allow_capture(
            false,
            true,
            Some(0),
            false,
            None
        ));
        assert!(!privacy_flags_allow_capture(false, true, None, false, None));
        assert!(!privacy_flags_allow_capture(
            false,
            false,
            None,
            true,
            Some(0)
        ));

        assert!(is_blocked_exe_name(
            r"C:\Program Files\KeePassXC\KeePassXC.exe"
        ));
        assert!(is_blocked_exe_name(
            r"C:\Users\u\AppData\Local\Programs\Bitwarden\Bitwarden.exe"
        ));
        assert!(!is_blocked_exe_name(r"C:\Windows\System32\notepad.exe"));
    }

    #[test]
    fn sensitive_secret_filter_catches_real_secrets_without_blocking_normal_content() {
        // Construct synthetic test vectors dynamically so static secret scanners never flag fixtures.
        let fake_pat = ["ghp", "_0123456789abcdef0123456789abcdef1234"].concat();
        let fake_aws = ["AKIA", "0000000000000000TEST"].concat();
        let fake_jwt = [
            "Bearer ",
            "eyJ",
            "hbGciOiJIUzI1NiJ9.",
            "eyJzdWIiOiIxMjM0NTY3ODkwIn0.",
            "abcdefghijklmno1234567890",
        ]
        .concat();
        let fake_pem = [
            "-----BEGIN RSA ",
            "PRIVATE KEY-----\nabc\n-----END RSA ",
            "PRIVATE KEY-----",
        ]
        .concat();
        assert!(looks_like_sensitive_secret(&fake_pat));
        assert!(looks_like_sensitive_secret(&fake_aws));
        assert!(looks_like_sensitive_secret(&fake_jwt));
        assert!(looks_like_sensitive_secret(&fake_pem));
        assert!(looks_like_sensitive_secret("4532-0151-1283-0366")); // Luhn-valid synthetic test card
        assert!(looks_like_sensitive_secret("Tr0ub4dor&3!xK")); // High-entropy mixed password

        // Everyday content must NOT be false-positived
        assert!(!looks_like_sensitive_secret(
            "Merhaba dünya, bugün hava güzel."
        ));
        assert!(!looks_like_sensitive_secret(
            "https://vellium.dev/docs?ref=home&lang=tr"
        ));
        assert!(!looks_like_sensitive_secret(
            r"C:\Users\Alex\Projects\vellium-text-actions"
        ));
        assert!(!looks_like_sensitive_secret("support@vellium.dev"));

        // Turkish proper nouns, English possessives, code identifiers, relative paths, GUIDs,
        // ISO-8601 timestamps, schemeless URLs, and product names must NOT be false-positived.
        for safe in [
            "İstanbul'da",
            "Türkiye'nin",
            "Vellium'un",
            "Windows'ta",
            "Microsoft's",
            "Shouldn't",
            "std::collections::HashMap",
            "Option::Some",
            "HWND::default()",
            "ArrayList<String>",
            r#"{"name":"Ali"}"#,
            "docs/VERIFICATION.md",
            "locales/zh-Hans.ftl",
            r"Assets\StoreLogo.png",
            "github.com/VelliumHQ/vellium-text-actions",
            "{550e8400-e29b-41d4-a716-446655440000}",
            "2026-12-21T11:21:03Z",
            "Direct2D1Factory",
            "Windows11Pro24H2",
            "iPhone16ProMax",
            "VisualStudio2022",
        ] {
            assert!(
                !looks_like_sensitive_secret(safe),
                "unexpected secret false positive for: {safe}"
            );
        }

        // Credential-bearing URLs and PGP private key blocks MUST be blocked.
        let cred_url = ["https://admin:", "MyS3cr3t!Pass", "@example.com/api"].concat();
        let pat_url = ["https://", &fake_pat, "@github.com/org/repo.git"].concat();
        let pgp_key = [
            "-----BEGIN PGP ",
            "PRIVATE KEY BLOCK-----\nabc\n-----END PGP ",
            "PRIVATE KEY BLOCK-----",
        ]
        .concat();
        assert!(looks_like_sensitive_secret(&cred_url));
        assert!(looks_like_sensitive_secret(&pat_url));
        assert!(looks_like_sensitive_secret(&pgp_key));
        assert!(!is_url_text(&cred_url));

        // Occupancy meter never displays Used > Cap even when struct overhead pushes RAM slightly over payload ceiling.
        let full_cfg = ClipboardHistoryConfig {
            enabled: true,
            limit_index: 1, // 5 items = 40 KB ceiling
            ..ClipboardHistoryConfig::default()
        };
        let occ = full_cfg.occupancy(5, 5 * MAX_ITEM_BYTES + 1024);
        assert_eq!(occ.ceiling_bytes, 5 * MAX_ITEM_BYTES);
        assert!(occ.live_bytes <= occ.ceiling_bytes);
        assert!(!looks_like_sensitive_secret("vellium-text-actions"));
        assert!(!looks_like_sensitive_secret("#0078D4"));
        assert!(!looks_like_sensitive_secret("getElementById"));
    }

    #[test]
    fn content_classifier_categorizes_all_five_supported_types() {
        assert_eq!(
            classify_content_kind("https://vellium.dev"),
            ContentKind::Url
        );
        assert_eq!(
            classify_content_kind("www.example.com/test"),
            ContentKind::Url
        );
        assert_eq!(
            classify_content_kind("contact@vellium.dev"),
            ContentKind::Email
        );
        assert_eq!(
            classify_content_kind(r"C:\Users\Alex\Documents\notes.txt"),
            ContentKind::Path
        );
        assert_eq!(
            classify_content_kind("/usr/local/bin/cargo"),
            ContentKind::Path
        );
        assert_eq!(
            classify_content_kind("vellium-text-actions"),
            ContentKind::CodeSlug
        );
        assert_eq!(
            classify_content_kind("cargo test --release"),
            ContentKind::CodeSlug
        );
        assert_eq!(
            classify_content_kind("Bugün toplantı saat 14:00'te başlayacak."),
            ContentKind::PlainText
        );
    }

    #[test]
    fn store_deduplicates_enforces_limit_expires_ttl_and_strips_bidi_spoofing() {
        let mut store = Store::new();
        let cfg = ClipboardHistoryConfig {
            enabled: true,
            ttl_index: 0,   // 30s
            limit_index: 0, // 3 items
            ..ClipboardHistoryConfig::default()
        };
        let t0 = Instant::now();
        let u = |s: &str| -> ZeroizingUtf16 { ZeroizingUtf16::new(s.encode_utf16().collect()) };
        assert!(store.push_text(u("first item"), cfg, t0));
        assert!(store.push_text(u("second item"), cfg, t0 + Duration::from_secs(5)));
        assert!(store.push_text(u("third item"), cfg, t0 + Duration::from_secs(10)));
        assert!(store.push_text(u("fourth item"), cfg, t0 + Duration::from_secs(12)));
        // Max 3 items -> "first item" evicted
        assert_eq!(store.entries.len(), 3);
        assert_eq!(store.entries[0].preview_single, "fourth item");

        // Deduplication bumps "second item" to top without increasing count
        assert!(store.push_text(u("second item"), cfg, t0 + Duration::from_secs(20)));
        assert_eq!(store.entries.len(), 3);
        assert_eq!(store.entries[0].preview_single, "second item");

        // Sweeping at t0 + 45s removes items older than 30s (third & fourth), keeping "second item"
        assert!(store.sweep_expired(cfg.ttl_duration(), t0 + Duration::from_secs(45)));
        assert_eq!(store.entries.len(), 1);
        assert_eq!(store.entries[0].preview_single, "second item");

        // Bidi override characters are stripped from previews to prevent UI spoofing
        let preview = build_preview("hello \u{202E}dlrow\u{202C}\nnext line", 40);
        assert!(!preview.contains('\u{202E}'));
        assert_eq!(preview, "hello dlrow next line");
    }

    #[test]
    fn bounded_utf16_extractor_handles_heap_rounded_and_overallocated_hglobals() {
        // Exact 4096-unit string inside a heap-rounded 4104-unit HGLOBAL must succeed.
        let mut padded = vec![b'a' as u16; MAX_ITEM_UTF16_UNITS];
        padded.push(0);
        let extracted =
            extract_bounded_utf16_text(&padded, MAX_ITEM_UTF16_UNITS + 8, MAX_ITEM_UTF16_UNITS)
                .expect("heap-rounded max-length clipboard text must be captured");
        assert_eq!(extracted.len(), MAX_ITEM_UTF16_UNITS);

        // Short string inside a large 64 KiB reusable HGLOBAL must succeed.
        let mut short_padded = "Merhaba".encode_utf16().collect::<Vec<u16>>();
        short_padded.push(0);
        let short = extract_bounded_utf16_text(&short_padded, 32_768, MAX_ITEM_UTF16_UNITS)
            .expect("over-allocated short string must be captured");
        assert_eq!(String::from_utf16(short.as_slice()).unwrap(), "Merhaba");

        // Payload genuinely exceeding max_units (no NUL within max_units + 1) must be rejected.
        let oversized = vec![b'x' as u16; MAX_ITEM_UTF16_UNITS + 1];
        assert!(
            extract_bounded_utf16_text(&oversized, MAX_ITEM_UTF16_UNITS + 50, MAX_ITEM_UTF16_UNITS)
                .is_none()
        );
    }

    #[test]
    fn unicode_entropy_distinguishes_non_ascii_characters_and_catches_unicode_passwords() {
        let distinct = shannon_entropy_bits("ğüşıöçĞÜŞİÖÇ");
        let repeated = shannon_entropy_bits("ğğğğğğğğğğğğ");
        assert!(distinct > 3.5, "expected ~3.58 bits, got {distinct}");
        assert_eq!(repeated, 0.0);
        assert!(looks_like_sensitive_secret("Şifre!9ğÜ2xK"));
    }

    #[test]
    fn enforce_type_mask_immediately_purges_unchecked_kinds_and_accounts_full_ram_bytes() {
        let mut store = Store::new();
        let mut cfg = ClipboardHistoryConfig {
            enabled: true,
            ttl_index: 6,   // session
            limit_index: 2, // 10 items
            ..ClipboardHistoryConfig::default()
        };
        let t0 = Instant::now();
        let u = |s: &str| -> ZeroizingUtf16 { ZeroizingUtf16::new(s.encode_utf16().collect()) };
        assert!(store.push_text(u("https://vellium.dev"), cfg, t0));
        assert!(store.push_text(u("Merhaba dünya"), cfg, t0));
        assert!(store.push_text(u("support@vellium.dev"), cfg, t0));
        assert_eq!(store.entries.len(), 3);
        // Full RAM accounting includes struct + UTF-16 payload + previews
        for entry in &store.entries {
            assert!(entry.ram_bytes() > entry.text.byte_len());
        }

        // Unchecking URL & Email must purge those entries immediately without waiting for TTL
        cfg.type_mask = TYPE_PLAIN_TEXT | TYPE_PATH | TYPE_CODE_SLUG;
        store.enforce_type_mask(cfg);
        assert_eq!(store.entries.len(), 1);
        assert_eq!(store.entries[0].kind, ContentKind::PlainText);
    }

    #[test]
    fn system_memory_telemetry_reads_real_windows_hardware_and_process_ram() {
        let mem = query_system_memory().expect("Windows GlobalMemoryStatusEx must succeed");
        assert!(mem.phys_total_bytes >= 256 * 1024 * 1024);
        assert!(mem.phys_avail_bytes <= mem.phys_total_bytes);
        assert!(mem.process_private_bytes > 0);
        assert!(format_bytes_u64(16 * 1024 * 1024 * 1024).ends_with(" GB"));
    }

    #[test]
    fn generated_hyphenated_and_random_passwords_are_flagged_sensitive() {
        assert!(looks_like_sensitive_secret("xK7m-pQ2n-rT9v"));
        assert!(looks_like_sensitive_secret("wub4-kix-mep-9zot"));
        assert!(!looks_like_sensitive_secret("vellium-text-actions"));
    }
}
