//! Thin installer adapter over the central lazy-loading `crate::i18n` Fluent engine.
//!
//! Guarantees that the 640x420 Setup & Uninstall wizard shares the exact same 73 global locales
//! across all 5 continents, never pre-loads other languages, and loads ONLY the active locale.
use crate::i18n::{self, LocaleInfo, SUPPORTED_LOCALES};
use fluent_bundle::FluentValue;

pub(super) const LOCALES: &[LocaleInfo] = &SUPPORTED_LOCALES;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Locale(pub(super) &'static LocaleInfo);

impl Locale {
    pub(super) fn detect_system() -> Self {
        let info = i18n::detect_system_locale();
        let resolved = i18n::load_active_locale(info);
        Self(resolved)
    }

    pub(super) fn by_tag(tag: &str) -> Self {
        let info = i18n::find_exact(tag).unwrap_or_else(i18n::english_locale);
        Self(info)
    }

    #[cfg(test)]
    pub(super) fn from_primary_lang_id(primary: u16) -> Self {
        Self(i18n::from_primary_lang_id(primary))
    }

    pub(super) fn activate(self) {
        let _ = i18n::load_active_locale(self.0);
    }

    pub(super) const fn is_rtl(self) -> bool {
        self.0.rtl
    }

    pub(super) const fn tag(self) -> &'static str {
        self.0.tag
    }

    pub(super) const fn display_name(self) -> &'static str {
        self.0.autonym
    }

    pub(super) const fn compact_name(self) -> &'static str {
        self.0.autonym
    }

    pub(super) fn strings(self) -> Strings {
        if !i18n::is_loaded(self.0.tag) {
            self.activate();
        }
        Strings {
            setup_window_title: i18n::t("installer-setup-title"),
            uninstall_window_title: i18n::t("installer-uninstall-title"),
            cta_install: i18n::t("installer-cta-install"),
            cta_update: i18n::t("installer-cta-update"),
            options_btn: i18n::t("installer-options-btn"),
            hide_btn: i18n::t("installer-hide-btn"),
            footer_caption: i18n::t("installer-footer-caption"),
            language_label: i18n::t("installer-language-label"),
            install_dir_label: i18n::t("installer-dir-label"),
            browse_btn: i18n::t("installer-browse-btn"),
            opt_desktop: i18n::t("installer-opt-desktop"),
            opt_start_menu: i18n::t("installer-opt-start-menu"),
            opt_autostart: i18n::t("installer-opt-autostart"),
            options_hint: i18n::t("installer-options-hint"),
            installing_title: i18n::t("installer-installing-title"),
            updating_title: i18n::t("installer-updating-title"),
            uninstalling_title: i18n::t("installer-uninstalling-title"),
            stage_validate: i18n::t("installer-stage-validate"),
            stage_stop: i18n::t("installer-stage-stop"),
            stage_copy: i18n::t("installer-stage-copy"),
            stage_shortcuts: i18n::t("installer-stage-shortcuts"),
            stage_finalize: i18n::t("installer-stage-finalize"),
            stage_remove_shortcuts: i18n::t("installer-stage-remove-shortcuts"),
            stage_remove_files: i18n::t("installer-stage-remove-files"),
            done_title: i18n::t("installer-done-title"),
            done_desc: i18n::t("installer-done-desc"),
            close_btn: i18n::t("installer-close-btn"),
            launch_btn: i18n::t("installer-launch-btn"),
            uninstall_title: i18n::t("installer-uninstall-heading"),
            uninstall_data_label: i18n::t("installer-uninstall-data-label"),
            uninstall_data_hint: i18n::t("installer-uninstall-data-hint"),
            cancel_btn: i18n::t("installer-cancel-btn"),
            uninstall_btn: i18n::t("installer-uninstall-btn"),
            uninstalled_title: i18n::t("installer-uninstalled-title"),
            uninstalled_kept_desc: i18n::t("installer-uninstalled-kept-desc"),
            uninstalled_deleted_desc: i18n::t("installer-uninstalled-deleted-desc"),
            failed_install_title: i18n::t("installer-failed-install-title"),
            failed_uninstall_title: i18n::t("installer-failed-uninstall-title"),
            copy_details_btn: i18n::t("installer-copy-details-btn"),
            copied_btn: i18n::t("installer-copied-btn"),
            err_dir_access: i18n::t("installer-err-dir-access"),
            err_copy_files: i18n::t("installer-err-copy-files"),
            err_shortcuts: i18n::t("installer-err-shortcuts"),
            err_remove_files: i18n::t("installer-err-remove-files"),
            err_generic_install: i18n::t("installer-err-generic-install"),
            err_details_prefix: i18n::t("installer-err-details-prefix"),
        }
    }

    pub(super) fn welcome_install_desc(self, ver: &str) -> String {
        if !i18n::is_loaded(self.0.tag) {
            self.activate();
        }
        i18n::t_args(
            "installer-welcome-install",
            &[("ver", FluentValue::from(ver))],
        )
    }

    pub(super) fn welcome_upgrade_desc(self, old: &str, ver: &str) -> String {
        if !i18n::is_loaded(self.0.tag) {
            self.activate();
        }
        i18n::t_args(
            "installer-welcome-upgrade",
            &[
                ("old", FluentValue::from(old)),
                ("ver", FluentValue::from(ver)),
            ],
        )
    }

    pub(super) fn disk_space_note(self, mb: u32) -> String {
        if !i18n::is_loaded(self.0.tag) {
            self.activate();
        }
        i18n::t_args("installer-disk-space", &[("mb", FluentValue::from(mb))])
    }

    pub(super) fn uninstall_desc(self, ver: &str) -> String {
        if !i18n::is_loaded(self.0.tag) {
            self.activate();
        }
        i18n::t_args(
            "installer-uninstall-desc",
            &[("ver", FluentValue::from(ver))],
        )
    }

    pub(super) fn val_msg(self, key: &str) -> String {
        if !i18n::is_loaded(self.0.tag) {
            self.activate();
        }
        i18n::t(key)
    }
}

pub(super) struct Strings {
    pub(super) setup_window_title: String,
    pub(super) uninstall_window_title: String,
    pub(super) cta_install: String,
    pub(super) cta_update: String,
    pub(super) options_btn: String,
    pub(super) hide_btn: String,
    pub(super) footer_caption: String,
    pub(super) language_label: String,
    pub(super) install_dir_label: String,
    pub(super) browse_btn: String,
    pub(super) opt_desktop: String,
    pub(super) opt_start_menu: String,
    pub(super) opt_autostart: String,
    pub(super) options_hint: String,
    pub(super) installing_title: String,
    pub(super) updating_title: String,
    pub(super) uninstalling_title: String,
    pub(super) stage_validate: String,
    pub(super) stage_stop: String,
    pub(super) stage_copy: String,
    pub(super) stage_shortcuts: String,
    pub(super) stage_finalize: String,
    pub(super) stage_remove_shortcuts: String,
    pub(super) stage_remove_files: String,
    pub(super) done_title: String,
    pub(super) done_desc: String,
    pub(super) close_btn: String,
    pub(super) launch_btn: String,
    pub(super) uninstall_title: String,
    pub(super) uninstall_data_label: String,
    pub(super) uninstall_data_hint: String,
    pub(super) cancel_btn: String,
    pub(super) uninstall_btn: String,
    pub(super) uninstalled_title: String,
    pub(super) uninstalled_kept_desc: String,
    pub(super) uninstalled_deleted_desc: String,
    pub(super) failed_install_title: String,
    pub(super) failed_uninstall_title: String,
    pub(super) copy_details_btn: String,
    pub(super) copied_btn: String,
    pub(super) err_dir_access: String,
    pub(super) err_copy_files: String,
    pub(super) err_shortcuts: String,
    pub(super) err_remove_files: String,
    pub(super) err_generic_install: String,
    pub(super) err_details_prefix: String,
}
