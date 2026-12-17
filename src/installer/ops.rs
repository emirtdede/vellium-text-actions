//! Real Windows per-user installation, atomic upgrade/rollback, shortcut creation,
//! native folder picker, Apps & Features registration, and safe uninstall operations.
use super::i18n::Locale;
use crate::menu;
use std::{
    fs,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::MetadataExt,
    },
    path::{Component, Path, PathBuf, Prefix},
    process::Command,
    sync::OnceLock,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Com::*, Registry::*, SystemInformation::GetSystemDirectoryW, Threading::*},
        UI::{Shell::*, WindowsAndMessaging::*},
    },
    core::{Interface, PCWSTR, PWSTR, w},
};

pub(super) const APP_NAME: &str = "Vellium Text Actions";
pub(super) const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub(super) const EXE_NAME: &str = "Vellium Text Actions.exe";
pub(super) const UNINSTALL_REG_KEY: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\VelliumTextActions");
const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("Vellium Text Actions");
const PREFS_KEY: PCWSTR = w!("Software\\Vellium\\Vellium Text Actions");
const COMPANY_NAME: &str = "Vellium Teknoloji Anonim Şirketi";
const SITE_URL: &str = "https://vellium.dev";
const SUPPORT_URL: &str = "https://vellium.dev/en/legal/support";
const SHORTCUT_NAME: &str = "Vellium Text Actions.lnk";
const DOC_FILES: [&str; 5] = [
    "README.md",
    "LICENSE",
    "PRIVACY.md",
    "SECURITY.md",
    "THIRD_PARTY_NOTICES.txt",
];

#[derive(Clone)]
pub(super) struct InstallConfig {
    pub(super) install_dir: PathBuf,
    pub(super) desktop_shortcut: bool,
    pub(super) start_menu_shortcut: bool,
    pub(super) autostart: bool,
    pub(super) locale: Locale,
    pub(super) write_language_pref: bool,
}

#[derive(Clone)]
pub(super) struct UninstallConfig {
    pub(super) install_dir: Option<PathBuf>,
    pub(super) delete_user_data: bool,
    pub(super) locale: Locale,
}

#[derive(Clone, Debug)]
pub(super) struct ExistingInstall {
    pub(super) version: String,
    pub(super) install_dir: PathBuf,
}

#[derive(Clone, Copy)]
pub(super) enum ProgressStage {
    Validate,
    StopRunning,
    CopyFiles,
    Shortcuts,
    Finalize,
    RemoveShortcuts,
    RemoveFiles,
}

pub(super) fn default_install_dir() -> PathBuf {
    known_folder(&FOLDERID_LocalAppData)
        .unwrap_or_else(|| {
            std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public\AppData\Local"))
        })
        .join("Programs")
        .join(APP_NAME)
}

#[derive(Clone, Debug)]
pub(super) struct OpError {
    pub(super) user_message: String,
    pub(super) technical_detail: String,
}

impl OpError {
    pub(super) fn validation(msg: String) -> Self {
        Self {
            technical_detail: msg.clone(),
            user_message: msg,
        }
    }

    pub(super) fn system(
        user_message: &str,
        details_prefix: &str,
        technical: impl Into<String>,
    ) -> Self {
        let tech = technical.into();
        Self {
            user_message: user_message.to_owned(),
            technical_detail: format!("{user_message}\n\n{details_prefix} {tech}"),
        }
    }
}

struct UninstallRegSnapshot {
    display_name: Option<String>,
    display_version: Option<String>,
    publisher: Option<String>,
    display_icon: Option<String>,
    install_location: Option<String>,
    uninstall_string: Option<String>,
    url_info_about: Option<String>,
    help_link: Option<String>,
}

fn snapshot_uninstall_entry() -> Option<UninstallRegSnapshot> {
    let display_version = read_reg_sz(UNINSTALL_REG_KEY, w!("DisplayVersion"))?;
    Some(UninstallRegSnapshot {
        display_name: read_reg_sz(UNINSTALL_REG_KEY, w!("DisplayName")),
        display_version: Some(display_version),
        publisher: read_reg_sz(UNINSTALL_REG_KEY, w!("Publisher")),
        display_icon: read_reg_sz(UNINSTALL_REG_KEY, w!("DisplayIcon")),
        install_location: read_reg_sz(UNINSTALL_REG_KEY, w!("InstallLocation")),
        uninstall_string: read_reg_sz(UNINSTALL_REG_KEY, w!("UninstallString")),
        url_info_about: read_reg_sz(UNINSTALL_REG_KEY, w!("URLInfoAbout")),
        help_link: read_reg_sz(UNINSTALL_REG_KEY, w!("HelpLink")),
    })
}

fn restore_uninstall_entry(snap: &UninstallRegSnapshot) {
    for (name, val) in [
        (w!("DisplayName"), &snap.display_name),
        (w!("DisplayVersion"), &snap.display_version),
        (w!("Publisher"), &snap.publisher),
        (w!("DisplayIcon"), &snap.display_icon),
        (w!("InstallLocation"), &snap.install_location),
        (w!("UninstallString"), &snap.uninstall_string),
        (w!("URLInfoAbout"), &snap.url_info_about),
        (w!("HelpLink"), &snap.help_link),
    ] {
        if let Some(v) = val {
            let _ = set_reg_sz(UNINSTALL_REG_KEY, name, v);
        }
    }
}

pub(super) fn estimated_size_mb() -> u32 {
    static CACHED: OnceLock<u32> = OnceLock::new();
    *CACHED.get_or_init(|| {
        let exe_bytes = std::env::current_exe()
            .ok()
            .and_then(|p| fs::metadata(p).ok())
            .map_or(1_950_000, |m| m.len());
        let locale_bytes = if let Some(pak) = crate::i18n::locales_pak_path() {
            fs::metadata(pak).map_or(0, |m| m.len())
        } else if let Some(dir) = crate::i18n::locales_dir() {
            crate::i18n::SUPPORTED_LOCALES
                .iter()
                .filter_map(|loc| fs::metadata(dir.join(format!("{}.ftl", loc.tag))).ok())
                .map(|m| m.len())
                .sum()
        } else {
            0
        };
        let total_bytes = exe_bytes.saturating_add(locale_bytes);
        ((total_bytes + 512 * 1024) / (1024 * 1024)).max(2) as u32
    })
}

pub(super) fn detect_existing_install() -> Option<ExistingInstall> {
    let version = read_reg_sz(UNINSTALL_REG_KEY, w!("DisplayVersion"))?;
    let dir = read_reg_sz(UNINSTALL_REG_KEY, w!("InstallLocation"))
        .map(PathBuf::from)
        .unwrap_or_else(default_install_dir);
    Some(ExistingInstall {
        version,
        install_dir: dir,
    })
}

fn is_reserved_dos_name(segment: &str) -> bool {
    let stem = segment
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

pub(super) fn validate_install_dir(
    raw: &Path,
    locale: Locale,
) -> std::result::Result<PathBuf, String> {
    let text = raw.to_string_lossy().trim().to_owned();
    if text.is_empty() {
        return Err(locale.val_msg("installer-val-empty"));
    }
    if text.chars().any(char::is_control) {
        return Err(locale.val_msg("installer-val-control"));
    }
    let path = PathBuf::from(&text);
    if !path.is_absolute() {
        return Err(locale.val_msg("installer-val-absolute"));
    }
    // Validate raw segments BEFORE Path::components() normalizes away intermediate `.`
    // or trailing Win32 dots/spaces that silently map to system folders or invalid names.
    let bytes = text.as_bytes();
    if bytes.len() < 3
        || !bytes[0].is_ascii_alphabetic()
        || bytes[1] != b':'
        || !matches!(bytes[2], b'\\' | b'/')
    {
        return Err(locale.val_msg("installer-val-local-drive"));
    }
    for raw_seg in text[3..].split(['\\', '/']) {
        if raw_seg.is_empty() {
            continue;
        }
        if raw_seg == "." || raw_seg == ".." {
            return Err(locale.val_msg("installer-val-relative"));
        }
        if raw_seg.ends_with('.') || raw_seg.ends_with(' ') {
            return Err(locale.val_msg("installer-val-trailing"));
        }
        if raw_seg
            .chars()
            .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        {
            return Err(locale.val_msg("installer-val-illegal-chars"));
        }
        if is_reserved_dos_name(raw_seg) {
            return Err(locale.val_msg("installer-val-reserved-device"));
        }
    }
    let mut normal_count = 0usize;
    let mut has_disk_prefix = false;
    for comp in path.components() {
        match comp {
            Component::Prefix(prefix) => {
                if !matches!(prefix.kind(), Prefix::Disk(_)) {
                    return Err(locale.val_msg("installer-val-local-drive"));
                }
                has_disk_prefix = true;
            }
            Component::RootDir => {}
            Component::Normal(seg) => {
                normal_count += 1;
                let seg_clean = seg
                    .to_string_lossy()
                    .trim_end_matches(['.', ' '])
                    .to_ascii_lowercase();
                if matches!(seg_clean.as_str(), "windows" | "system32" | "syswow64") {
                    return Err(locale.val_msg("installer-val-system-dir"));
                }
            }
            Component::CurDir | Component::ParentDir => {
                return Err(locale.val_msg("installer-val-relative"));
            }
        }
    }
    if !has_disk_prefix || normal_count < 2 {
        return Err(locale.val_msg("installer-val-subfolder"));
    }
    // Walk every ancestor component using symlink_metadata (does NOT follow symlinks/junctions)
    // to block ancestor NTFS junctions, symbolic links, and dangling reparse points, and rebuild
    // a backslash-normalized PathBuf so HKCU Uninstall/Run entries never store mixed separators.
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    let mut normalized = PathBuf::new();
    for comp in path.components() {
        normalized.push(comp);
        if matches!(comp, Component::Prefix(_) | Component::RootDir) {
            continue;
        }
        if let Ok(meta) = fs::symlink_metadata(&normalized)
            && (meta.file_type().is_symlink()
                || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0)
        {
            return Err(locale.val_msg("installer-val-reparse"));
        }
    }
    Ok(normalized)
}

pub(super) fn pick_folder_dialog(owner: HWND, current: &Path) -> Option<PathBuf> {
    // SAFETY: Runs on the STA UI thread with owned HWND and frees COM shell allocations cleanly.
    unsafe {
        let com_init = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| -> Option<PathBuf> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let opts = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
                .ok()?;
            if current.exists() {
                let wide = to_wide_os(current.as_os_str());
                if let Ok(item) =
                    SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(wide.as_ptr()), None)
                {
                    let _ = dialog.SetFolder(&item);
                }
            }
            if dialog.Show(Some(owner)).is_err() {
                return None;
            }
            let item = dialog.GetResult().ok()?;
            let raw: PWSTR = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let selected = pwstr_to_path(raw);
            CoTaskMemFree(Some(raw.0.cast()));
            selected
        })();
        if com_init {
            CoUninitialize();
        }
        result
    }
}

pub(super) fn run_install(
    cfg: &InstallConfig,
    mut report: impl FnMut(u8, ProgressStage),
) -> std::result::Result<PathBuf, OpError> {
    let strings = cfg.locale.strings();
    report(8, ProgressStage::Validate);
    let target_dir =
        validate_install_dir(&cfg.install_dir, cfg.locale).map_err(OpError::validation)?;
    let source_exe = std::env::current_exe().map_err(|e| {
        OpError::system(
            &strings.err_generic_install,
            &strings.err_details_prefix,
            format!("Could not resolve current executable: {e}"),
        )
    })?;
    let dir_existed = target_dir.exists();
    fs::create_dir_all(&target_dir).map_err(|e| {
        OpError::system(
            &strings.err_dir_access,
            &strings.err_details_prefix,
            format!("Could not create destination folder: {e}"),
        )
    })?;

    let cleanup_new_dir = || {
        if !dir_existed {
            let _ = fs::remove_dir(&target_dir);
        }
    };

    // Verify write permission cleanly before modifying existing binaries.
    let probe = target_dir.join(".vellium-write-check.tmp");
    if let Err(e) = fs::write(&probe, b"ok") {
        cleanup_new_dir();
        return Err(OpError::system(
            &strings.err_dir_access,
            &strings.err_details_prefix,
            format!("Destination folder is not writable: {e}"),
        ));
    }
    let _ = fs::remove_file(&probe);

    report(26, ProgressStage::StopRunning);
    stop_running_toolbar();

    report(48, ProgressStage::CopyFiles);
    let target_exe = target_dir.join(EXE_NAME);
    let same_file = same_path(&source_exe, &target_exe);
    let backup_exe = target_dir.join("Vellium Text Actions.exe.bak");
    let mut had_existing = false;
    let mut replaced_binary = false;
    if !same_file {
        let tmp_exe = target_dir.join("Vellium Text Actions.exe.tmp");
        let copied = match fs::copy(&source_exe, &tmp_exe) {
            Ok(bytes) => bytes,
            Err(e) => {
                let _ = fs::remove_file(&tmp_exe);
                cleanup_new_dir();
                return Err(OpError::system(
                    &strings.err_copy_files,
                    &strings.err_details_prefix,
                    format!("Failed to stage executable: {e}"),
                ));
            }
        };
        let expected = match fs::metadata(&source_exe) {
            Ok(meta) => meta.len(),
            Err(e) => {
                let _ = fs::remove_file(&tmp_exe);
                cleanup_new_dir();
                return Err(OpError::system(
                    &strings.err_copy_files,
                    &strings.err_details_prefix,
                    format!("Failed to read source executable metadata: {e}"),
                ));
            }
        };
        if copied != expected {
            let _ = fs::remove_file(&tmp_exe);
            cleanup_new_dir();
            return Err(OpError::system(
                &strings.err_copy_files,
                &strings.err_details_prefix,
                "Staged executable size verification failed.",
            ));
        }
        had_existing = target_exe.exists();
        if had_existing {
            let _ = fs::remove_file(&backup_exe);
            if let Err(e) = fs::rename(&target_exe, &backup_exe) {
                let _ = fs::remove_file(&tmp_exe);
                return Err(OpError::system(
                    &strings.err_copy_files,
                    &strings.err_details_prefix,
                    format!("Existing binary is locked and cannot be replaced: {e}"),
                ));
            }
        }
        if let Err(err) = fs::rename(&tmp_exe, &target_exe) {
            let _ = fs::remove_file(&tmp_exe);
            if had_existing {
                let _ = fs::rename(&backup_exe, &target_exe);
            } else {
                cleanup_new_dir();
            }
            return Err(OpError::system(
                &strings.err_copy_files,
                &strings.err_details_prefix,
                format!("Atomic binary replacement failed: {err}"),
            ));
        }
        replaced_binary = true;
    }

    // Snapshot pre-existing shortcuts and registration state so any failure in post-steps rolls
    // back newly created files, overwritten shortcuts, autostart, and Uninstall registry cleanly.
    let desktop_lnk = known_folder(&FOLDERID_Desktop).map(|d| d.join(SHORTCUT_NAME));
    let start_menu_lnk = known_folder(&FOLDERID_Programs).map(|p| p.join(SHORTCUT_NAME));
    let prev_desktop_lnk_bytes = desktop_lnk.as_ref().and_then(|p| fs::read(p).ok());
    let prev_start_menu_lnk_bytes = start_menu_lnk.as_ref().and_then(|p| fs::read(p).ok());
    let had_desktop_lnk = desktop_lnk.as_ref().is_some_and(|p| p.exists());
    let had_start_menu_lnk = start_menu_lnk.as_ref().is_some_and(|p| p.exists());
    let prev_uninstall = snapshot_uninstall_entry();
    let prev_autostart_cmd = read_reg_sz(RUN_KEY, RUN_VALUE);
    let mut created_files: Vec<PathBuf> = Vec::new();
    let dst_pak = target_dir.join(crate::i18n::LOCALES_PAK_NAME);
    let backup_pak = target_dir.join("locales.pak.bak");
    let mut had_existing_pak = false;
    let mut replaced_pak = false;
    let mut touched_desktop_lnk = false;
    let mut touched_start_menu_lnk = false;
    let mut touched_autostart = false;
    let mut touched_uninstall_reg = false;

    enum PostStepError {
        Copy(String),
        Register(String),
    }

    // Keep backup_exe and backup_pak until shortcuts, autostart, and Apps & Features registration
    // all succeed so any failure rolls back cleanly without version skew or missing locales.
    let post_steps = (|| -> std::result::Result<(), PostStepError> {
        if let Some(src_dir) = source_exe.parent() {
            for doc in DOC_FILES {
                let src_doc = src_dir.join(doc);
                let dst_doc = target_dir.join(doc);
                if src_doc.exists() && !same_path(&src_doc, &dst_doc) {
                    let existed = dst_doc.exists();
                    if fs::copy(&src_doc, &dst_doc).is_ok() && !existed {
                        created_files.push(dst_doc);
                    }
                }
            }
        }
        // Copy single indexed compressed `locales.pak` (1 file, O(1) lazy seek for all 73 locales)
        // when packaged; fall back to loose `locales/*.ftl` only if launched from a raw dev build.
        let mut copied_pak = false;
        if let Some(src_pak) = crate::i18n::locales_pak_path() {
            if !same_path(&src_pak, &dst_pak) {
                let tmp_pak = target_dir.join("locales.pak.tmp");
                let copied_bytes = fs::copy(&src_pak, &tmp_pak).map_err(|e| {
                    let _ = fs::remove_file(&tmp_pak);
                    PostStepError::Copy(format!("Failed to stage locales.pak: {e}"))
                })?;
                let expected_bytes = fs::metadata(&src_pak)
                    .map_err(|e| {
                        let _ = fs::remove_file(&tmp_pak);
                        PostStepError::Copy(format!("Failed to read locales.pak metadata: {e}"))
                    })?
                    .len();
                if copied_bytes != expected_bytes {
                    let _ = fs::remove_file(&tmp_pak);
                    return Err(PostStepError::Copy(
                        "Staged locales.pak size verification failed.".to_owned(),
                    ));
                }
                had_existing_pak = dst_pak.exists();
                if had_existing_pak {
                    let _ = fs::remove_file(&backup_pak);
                    fs::rename(&dst_pak, &backup_pak).map_err(|e| {
                        let _ = fs::remove_file(&tmp_pak);
                        PostStepError::Copy(format!(
                            "Existing locales.pak is locked and cannot be replaced: {e}"
                        ))
                    })?;
                }
                if let Err(err) = fs::rename(&tmp_pak, &dst_pak) {
                    let _ = fs::remove_file(&tmp_pak);
                    if had_existing_pak {
                        let _ = fs::rename(&backup_pak, &dst_pak);
                    }
                    return Err(PostStepError::Copy(format!(
                        "Atomic locales.pak replacement failed: {err}"
                    )));
                }
                replaced_pak = true;
                if !had_existing_pak {
                    created_files.push(dst_pak.clone());
                }
            }
            copied_pak = true;
        } else if let Some(src_locales) = crate::i18n::locales_dir() {
            let dst_locales = target_dir.join("locales");
            if !same_path(&src_locales, &dst_locales) {
                fs::create_dir_all(&dst_locales).map_err(|e| {
                    PostStepError::Copy(format!("Failed to create locales folder: {e}"))
                })?;
                for loc in crate::i18n::SUPPORTED_LOCALES {
                    let file_name = format!("{}.ftl", loc.tag);
                    let src_ftl = src_locales.join(&file_name);
                    let dst_ftl = dst_locales.join(&file_name);
                    if src_ftl.is_file() {
                        let existed = dst_ftl.exists();
                        fs::copy(&src_ftl, &dst_ftl).map_err(|e| {
                            PostStepError::Copy(format!(
                                "Failed to copy locale file {file_name}: {e}"
                            ))
                        })?;
                        if !existed {
                            created_files.push(dst_ftl);
                        }
                    }
                }
            }
        }

        report(74, ProgressStage::Shortcuts);
        if cfg.desktop_shortcut
            && let Some(ref lnk) = desktop_lnk
        {
            touched_desktop_lnk = true;
            create_shortcut(lnk, &target_exe, &target_dir).map_err(PostStepError::Register)?;
            if !had_desktop_lnk {
                created_files.push(lnk.clone());
            }
        }
        if cfg.start_menu_shortcut
            && let Some(ref lnk) = start_menu_lnk
        {
            touched_start_menu_lnk = true;
            create_shortcut(lnk, &target_exe, &target_dir).map_err(PostStepError::Register)?;
            if !had_start_menu_lnk {
                created_files.push(lnk.clone());
            }
        }
        touched_autostart = true;
        set_autostart_entry(&target_exe, cfg.autostart).map_err(PostStepError::Register)?;
        touched_uninstall_reg = true;
        register_uninstall_entry(&target_dir, &target_exe).map_err(PostStepError::Register)?;
        // After upgrading from an older loose-FTL installation to `locales.pak`, prune the
        // redundant loose `locales/` directory once every install step has succeeded.
        if copied_pak {
            let legacy_locales = target_dir.join("locales");
            if legacy_locales.is_dir() {
                let _ = fs::remove_dir_all(&legacy_locales);
            }
        }
        Ok(())
    })();

    if let Err(err) = post_steps {
        let mut restored_shortcuts: Vec<(&Path, &[u8])> = Vec::new();
        if touched_desktop_lnk
            && let (Some(lnk), Some(bytes)) = (&desktop_lnk, &prev_desktop_lnk_bytes)
        {
            restored_shortcuts.push((lnk.as_path(), bytes.as_slice()));
        }
        if touched_start_menu_lnk
            && let (Some(lnk), Some(bytes)) = (&start_menu_lnk, &prev_start_menu_lnk_bytes)
        {
            restored_shortcuts.push((lnk.as_path(), bytes.as_slice()));
        }
        rollback_failed_install_files(
            &target_dir,
            &[
                ReplacedArtifact {
                    target: &target_exe,
                    backup: &backup_exe,
                    replaced: replaced_binary,
                    had_existing,
                },
                ReplacedArtifact {
                    target: &dst_pak,
                    backup: &backup_pak,
                    replaced: replaced_pak,
                    had_existing: had_existing_pak,
                },
            ],
            had_existing || had_existing_pak,
            dir_existed,
            &created_files,
            &restored_shortcuts,
        );
        if touched_autostart {
            if let Some(ref prev_cmd) = prev_autostart_cmd {
                let _ = set_reg_sz(RUN_KEY, RUN_VALUE, prev_cmd);
            } else {
                remove_autostart_entry();
            }
        }
        if touched_uninstall_reg {
            if let Some(ref prev_reg) = prev_uninstall {
                restore_uninstall_entry(prev_reg);
            } else if !had_existing {
                delete_reg_tree(UNINSTALL_REG_KEY);
            }
        }
        let (user_msg, detail) = match err {
            PostStepError::Copy(msg) => (&strings.err_copy_files, msg),
            PostStepError::Register(msg) => (&strings.err_shortcuts, msg),
        };
        return Err(OpError::system(
            user_msg,
            &strings.err_details_prefix,
            detail,
        ));
    }

    if had_existing {
        let _ = fs::remove_file(&backup_exe);
    }
    if had_existing_pak {
        let _ = fs::remove_file(&backup_pak);
    }

    let _ = set_reg_dword(PREFS_KEY, w!("StartupDefaultApplied"), 1);

    if cfg.write_language_pref {
        menu::load_settings();
        let _ = menu::save_language_preference(cfg.locale.tag());
    }

    report(94, ProgressStage::Finalize);
    report(100, ProgressStage::Finalize);
    Ok(target_exe)
}

pub(super) struct ReplacedArtifact<'a> {
    pub(super) target: &'a Path,
    pub(super) backup: &'a Path,
    pub(super) replaced: bool,
    pub(super) had_existing: bool,
}

pub(super) fn rollback_failed_install_files(
    target_dir: &Path,
    artifacts: &[ReplacedArtifact<'_>],
    had_existing_install: bool,
    dir_existed: bool,
    created_files: &[PathBuf],
    restored_shortcuts: &[(&Path, &[u8])],
) {
    for item in artifacts {
        if item.replaced {
            let _ = fs::remove_file(item.target);
            if item.had_existing {
                let _ = fs::rename(item.backup, item.target);
            }
        }
    }
    for path in created_files {
        let _ = fs::remove_file(path);
    }
    for (shortcut_path, previous_bytes) in restored_shortcuts {
        let _ = fs::write(shortcut_path, previous_bytes);
    }
    let _ = fs::remove_dir(target_dir.join("locales"));
    if !had_existing_install && !dir_existed {
        let _ = fs::remove_dir(target_dir);
    }
}

pub(super) fn run_uninstall(
    cfg: &UninstallConfig,
    mut report: impl FnMut(u8, ProgressStage),
) -> std::result::Result<Option<PathBuf>, OpError> {
    let strings = cfg.locale.strings();
    report(12, ProgressStage::StopRunning);
    stop_running_toolbar();

    let reg_dir = read_reg_sz(UNINSTALL_REG_KEY, w!("InstallLocation")).map(PathBuf::from);
    let target_dir = cfg.install_dir.clone().or(reg_dir);
    let mut deferred_self_dir = None;

    // Remove the installed executable BEFORE deleting Apps & Features registration so a locked
    // binary or invalid InstallLocation never silently orphans files while erasing registration.
    report(42, ProgressStage::RemoveFiles);
    if let Some(dir) = target_dir
        && dir.exists()
    {
        let validated_dir = validate_install_dir(&dir, cfg.locale).map_err(OpError::validation)?;
        let installed_exe = validated_dir.join(EXE_NAME);
        let backup_exe = validated_dir.join("Vellium Text Actions.exe.bak");
        let tmp_exe = validated_dir.join("Vellium Text Actions.exe.tmp");
        let self_exe = std::env::current_exe().ok();
        let is_self = self_exe
            .as_ref()
            .is_some_and(|cur| same_path(cur, &installed_exe));
        if is_self {
            let _ = fs::remove_file(&backup_exe);
            let _ = fs::remove_file(&tmp_exe);
            for doc in DOC_FILES {
                let _ = fs::remove_file(validated_dir.join(doc));
            }
            let _ = fs::remove_file(validated_dir.join(crate::i18n::LOCALES_PAK_NAME));
            let _ = fs::remove_file(validated_dir.join("locales.pak.bak"));
            let _ = fs::remove_file(validated_dir.join("locales.pak.tmp"));
            let _ = fs::remove_dir_all(validated_dir.join("locales"));
            deferred_self_dir = Some(validated_dir);
        } else {
            if installed_exe.exists() {
                fs::remove_file(&installed_exe).map_err(|e| {
                    OpError::system(
                        &strings.err_remove_files,
                        &strings.err_details_prefix,
                        format!("Could not remove installed executable: {e}"),
                    )
                })?;
            }
            let _ = fs::remove_file(&backup_exe);
            let _ = fs::remove_file(&tmp_exe);
            for doc in DOC_FILES {
                let _ = fs::remove_file(validated_dir.join(doc));
            }
            let _ = fs::remove_file(validated_dir.join(crate::i18n::LOCALES_PAK_NAME));
            let _ = fs::remove_file(validated_dir.join("locales.pak.bak"));
            let _ = fs::remove_file(validated_dir.join("locales.pak.tmp"));
            let _ = fs::remove_dir_all(validated_dir.join("locales"));
            let _ = fs::remove_dir(&validated_dir);
        }
    }

    report(78, ProgressStage::RemoveShortcuts);
    remove_autostart_entry();
    if let Some(desktop) = known_folder(&FOLDERID_Desktop) {
        let _ = fs::remove_file(desktop.join(SHORTCUT_NAME));
    }
    if let Some(programs) = known_folder(&FOLDERID_Programs) {
        let _ = fs::remove_file(programs.join(SHORTCUT_NAME));
    }
    delete_reg_tree(UNINSTALL_REG_KEY);
    if cfg.delete_user_data {
        delete_reg_tree(PREFS_KEY);
    }

    report(100, ProgressStage::Finalize);
    Ok(deferred_self_dir)
}

fn system32_dir() -> PathBuf {
    let mut buf = [0_u16; 260];
    // SAFETY: Queries the authoritative Windows System32 directory from kernel32.
    let len = unsafe { GetSystemDirectoryW(Some(&mut buf)) } as usize;
    if len > 0 && len < buf.len() {
        PathBuf::from(std::ffi::OsString::from_wide(&buf[..len]))
    } else {
        PathBuf::from(r"C:\Windows\System32")
    }
}

pub(super) fn schedule_self_cleanup(dir: &Path) {
    use std::os::windows::process::CommandExt;
    if validate_install_dir(dir, Locale::by_tag("en")).is_err() {
        return;
    }
    let exe = dir.join(EXE_NAME);
    let sys32 = system32_dir();
    let cmd_exe = sys32.join("cmd.exe");
    let ping_exe = sys32.join("ping.exe");
    // Launch cmd.exe and ping.exe strictly from System32 with System32 as working directory
    // so cmd.exe never holds an open handle on `dir` (which would block rmdir with sharing
    // violation). Pass /D (disable AutoRun) and /V:OFF (disable !var! delayed expansion) and
    // supply paths via environment variables to avoid search-order or metacharacter issues.
    let _ = Command::new(&cmd_exe)
        .current_dir(&sys32)
        .env("VELLIUM_CLEANUP_PING", &ping_exe)
        .env("VELLIUM_CLEANUP_EXE", &exe)
        .env("VELLIUM_CLEANUP_DIR", dir)
        .raw_arg(
            "/D /V:OFF /S /C \"\"%VELLIUM_CLEANUP_PING%\" -n 3 127.0.0.1 >nul & del /f /q \"%VELLIUM_CLEANUP_EXE%\" >nul 2>&1 & rmdir \"%VELLIUM_CLEANUP_DIR%\" >nul 2>&1\"",
        )
        .creation_flags_no_window()
        .spawn();
}

pub(super) fn launch_installed(exe: &Path) {
    if !exe.exists() {
        return;
    }
    let _ = Command::new(exe).spawn();
}

trait NoWindowExt {
    fn creation_flags_no_window(&mut self) -> &mut Self;
}

impl NoWindowExt for Command {
    fn creation_flags_no_window(&mut self) -> &mut Self {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        self.creation_flags(CREATE_NO_WINDOW)
    }
}

fn collect_toolbar_windows() -> Vec<HWND> {
    extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
        let mut cls = [0_u16; 64];
        // SAFETY: Reads top-level class name into fixed buffer and appends matching HWND to Vec.
        unsafe {
            let len = GetClassNameW(hwnd, &mut cls);
            if len > 0
                && String::from_utf16_lossy(&cls[..len as usize]) == "VelliumTextActionsToolbar"
            {
                let out = &mut *(lparam.0 as *mut Vec<HWND>);
                out.push(hwnd);
            }
        }
        true.into()
    }
    let mut windows = Vec::new();
    // SAFETY: Enumerates top-level windows in the current session to locate all running instances.
    unsafe {
        let _ = EnumWindows(
            Some(enum_proc),
            LPARAM((&mut windows as *mut Vec<HWND>) as isize),
        );
    }
    windows
}

fn stop_running_toolbar() {
    let instances = collect_toolbar_windows();
    if instances.is_empty() {
        return;
    }
    let mut proc_handles = Vec::new();
    let mut seen_pids = Vec::new();
    // SAFETY: Opens SYNCHRONIZE-only handles on matching toolbar PIDs before posting WM_CLOSE,
    // then waits for actual process termination so the Windows .exe image lock is fully released.
    unsafe {
        for hwnd in &instances {
            let mut pid = 0_u32;
            GetWindowThreadProcessId(*hwnd, Some(&mut pid));
            if pid != 0 && !seen_pids.contains(&pid) {
                seen_pids.push(pid);
                if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                    proc_handles.push(handle);
                }
            }
            let _ = PostMessageW(Some(*hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        let deadline = Instant::now() + Duration::from_secs(4);
        for handle in proc_handles {
            let remaining = deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                .min(u32::MAX as u128) as u32;
            if remaining > 0 {
                let _ = WaitForSingleObject(handle, remaining);
            }
            let _ = CloseHandle(handle);
        }
        while Instant::now() < deadline && !collect_toolbar_windows().is_empty() {
            std::thread::sleep(Duration::from_millis(60));
        }
    }
}

fn create_shortcut(
    lnk_path: &Path,
    target_exe: &Path,
    work_dir: &Path,
) -> std::result::Result<(), String> {
    // SAFETY: Initializes COM on the worker thread for ShellLink/IPersistFile creation and cleans up.
    unsafe {
        let com_init = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let res = (|| -> std::result::Result<(), String> {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("Failed to create shortcut COM object: {e}"))?;
            let target_w = to_wide_os(target_exe.as_os_str());
            let dir_w = to_wide_os(work_dir.as_os_str());
            let desc_w = to_wide_str("Vellium Text Actions");
            link.SetPath(PCWSTR(target_w.as_ptr()))
                .map_err(|e| format!("Failed to set shortcut target: {e}"))?;
            link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()))
                .map_err(|e| format!("Failed to set shortcut directory: {e}"))?;
            link.SetDescription(PCWSTR(desc_w.as_ptr()))
                .map_err(|e| format!("Failed to set shortcut description: {e}"))?;
            link.SetIconLocation(PCWSTR(target_w.as_ptr()), 0)
                .map_err(|e| format!("Failed to set shortcut icon: {e}"))?;
            let persist: IPersistFile = link
                .cast()
                .map_err(|e| format!("Failed to cast shortcut to IPersistFile: {e}"))?;
            let lnk_w = to_wide_os(lnk_path.as_os_str());
            persist
                .Save(PCWSTR(lnk_w.as_ptr()), true)
                .map_err(|e| format!("Failed to save shortcut file: {e}"))?;
            Ok(())
        })();
        if com_init {
            CoUninitialize();
        }
        res
    }
}

fn register_uninstall_entry(
    install_dir: &Path,
    exe_path: &Path,
) -> std::result::Result<(), String> {
    let exe_str = exe_path.to_string_lossy();
    let dir_str = install_dir.to_string_lossy();
    let uninstall_cmd = format!("\"{exe_str}\" --uninstall");
    let size_kb = (estimated_size_mb() * 1024).max(1024);

    set_reg_sz(UNINSTALL_REG_KEY, w!("DisplayName"), APP_NAME)?;
    set_reg_sz(UNINSTALL_REG_KEY, w!("DisplayVersion"), APP_VERSION)?;
    set_reg_sz(UNINSTALL_REG_KEY, w!("Publisher"), COMPANY_NAME)?;
    let display_icon = format!("{exe_str},0");
    set_reg_sz(UNINSTALL_REG_KEY, w!("DisplayIcon"), &display_icon)?;
    set_reg_sz(UNINSTALL_REG_KEY, w!("InstallLocation"), &dir_str)?;
    set_reg_sz(UNINSTALL_REG_KEY, w!("UninstallString"), &uninstall_cmd)?;
    set_reg_sz(UNINSTALL_REG_KEY, w!("URLInfoAbout"), SITE_URL)?;
    set_reg_sz(UNINSTALL_REG_KEY, w!("HelpLink"), SUPPORT_URL)?;
    set_reg_dword(UNINSTALL_REG_KEY, w!("EstimatedSize"), size_kb)?;
    set_reg_dword(UNINSTALL_REG_KEY, w!("NoModify"), 1)?;
    set_reg_dword(UNINSTALL_REG_KEY, w!("NoRepair"), 1)?;
    Ok(())
}

fn set_autostart_entry(exe_path: &Path, enabled: bool) -> std::result::Result<(), String> {
    if enabled {
        let quoted = format!("\"{}\" --background", exe_path.to_string_lossy());
        set_reg_sz(RUN_KEY, RUN_VALUE, &quoted)?;
    } else {
        remove_autostart_entry();
    }
    Ok(())
}

fn remove_autostart_entry() {
    // SAFETY: Removes only this app's per-user Run entry under HKCU.
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_VALUE);
    }
}

fn set_reg_sz(subkey: PCWSTR, name: PCWSTR, value: &str) -> std::result::Result<(), String> {
    let wide = to_wide_str(value);
    // SAFETY: Writes a null-terminated UTF-16 REG_SZ value strictly under HKCU.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            subkey,
            name,
            REG_SZ.0,
            Some(wide.as_ptr().cast()),
            (wide.len() * size_of::<u16>()) as u32,
        )
    };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!(
            "Registry write failed with Win32 code {}.",
            status.0
        ))
    }
}

fn set_reg_dword(subkey: PCWSTR, name: PCWSTR, value: u32) -> std::result::Result<(), String> {
    // SAFETY: Writes a 4-byte REG_DWORD strictly under HKCU.
    let status = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            subkey,
            name,
            REG_DWORD.0,
            Some((&value as *const u32).cast()),
            size_of::<u32>() as u32,
        )
    };
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(format!(
            "Registry write failed with Win32 code {}.",
            status.0
        ))
    }
}

fn read_reg_sz(subkey: PCWSTR, name: PCWSTR) -> Option<String> {
    let mut bytes = 0u32;
    // SAFETY: Two-step RegGetValueW size query and read into properly sized UTF-16 buffer.
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            subkey,
            name,
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut bytes),
        ) != ERROR_SUCCESS
            || bytes < 2
        {
            return None;
        }
        let mut buf = vec![0u16; (bytes as usize).div_ceil(2)];
        if RegGetValueW(
            HKEY_CURRENT_USER,
            subkey,
            name,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        ) != ERROR_SUCCESS
        {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    }
}

fn delete_reg_tree(subkey: PCWSTR) {
    // SAFETY: Deletes only this application's own HKCU registry subkey.
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, subkey);
    }
}

fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    // SAFETY: SHGetKnownFolderPath allocates a CoTaskMem buffer which we immediately free.
    unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let path = pwstr_to_path(raw);
        CoTaskMemFree(Some(raw.0.cast()));
        path
    }
}

unsafe fn pwstr_to_path(raw: PWSTR) -> Option<PathBuf> {
    if raw.0.is_null() {
        return None;
    }
    // SAFETY: raw points to a null-terminated UTF-16 string allocated by Windows Shell.
    let slice = unsafe {
        let mut len = 0usize;
        while *raw.0.add(len) != 0 {
            len += 1;
        }
        std::slice::from_raw_parts(raw.0, len)
    };
    Some(PathBuf::from(std::ffi::OsString::from_wide(slice)))
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a
            .to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy()),
    }
}

fn to_wide_str(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn to_wide_os(s: &std::ffi::OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}
