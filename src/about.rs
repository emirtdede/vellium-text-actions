//! AMOLED black "About & Legal" dialog implementing the Vellium Teknoloji A.S. corporate
//! identity, official contact addresses, bilingual live legal links, social links,
//! Microsoft platform references, and real Rust dependency license notices.
use super::{
    i18n, menu,
    ui_common::{
        AMOLED_BORDER_DARK, DIALOG_SCROLLBAR_THUMB_R, DIALOG_SCROLLBAR_THUMB_W, DibBuffer,
        apply_amoled_chrome, blit_dialog_buffer, client_mouse_xy, colorref_to_d2d,
        create_bgra_dc_target, create_round_stroke_style, dialog_ex_style, draw_app_emblem,
        format_dialog_title, high_contrast_enabled, release_capture_if_owned, rgba_u8 as rgba,
    },
};
use std::{
    cell::{Cell, RefCell},
    sync::OnceLock,
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Controls::WM_MOUSELEAVE,
            HiDpi::*,
            Input::KeyboardAndMouse::{
                GetKeyState, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VIRTUAL_KEY,
                VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_NEXT, VK_PRIOR, VK_RETURN, VK_SHIFT,
                VK_SPACE, VK_TAB, VK_UP,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, Result, w},
};
use windows_numerics::{Matrix3x2, Vector2};

const LOGICAL_W: f32 = 880.0;
const LOGICAL_H: f32 = 680.0;
const PAD_X: f32 = 24.0;
const CONTENT_RIGHT: f32 = 850.0;
const SCROLLBAR_X: f32 = 860.0;
const SCROLLBAR_W: f32 = 12.0;
const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;
const COPIED_TIMER: usize = 1;

const COMPANY_NAME: &str = "Vellium Teknoloji Anonim Şirketi";
const SUB_VER_TEXT: &str = concat!(
    "v",
    env!("CARGO_PKG_VERSION"),
    " · Vellium Teknoloji Anonim Şirketi"
);
const VER_YEAR_TEXT: &str = concat!(env!("CARGO_PKG_VERSION"), " · © 2026");
const SIG_COPYRIGHT_TEXT: &str = "© 2026 Vellium Teknoloji Anonim Şirketi";
const SITE_URL: &str = "https://vellium.dev";
const GITHUB_REPO_URL: &str = "https://github.com/emirtdede/vellium-text-actions";
const GITHUB_REPO_LABEL: &str = "emirtdede/vellium-text-actions";
const SPONSORS_URL: &str = "https://github.com/sponsors/emirtdede";
const MSIX_DISPLAY_NAME: &str = "Vellium";
const MSIX_PUBLISHER_CN: &str = "CN=1DDB196A-421B-4090-8DC2-62C1AD43C8F0";
const SIGNATURE_COPY_TEXT: &str = "© 2026 Vellium Teknoloji Anonim Şirketi · https://vellium.dev";

// Canonical Vellium SVG path geometry (viewBox="0 145 1024 818", translate(0,1024) scale(0.1,-0.1)).
const VELLIUM_SVG_PATH: &str = "M53 8745 c-34 -24 -29 -64 12 -112 52 -61 101 -80 235 -93 410 -38 \
673 -149 923 -389 161 -155 293 -332 442 -591 106 -186 1284 -2552 2777 -5580 \
621 -1260 655 -1327 674 -1334 22 -8 47 38 236 422 773 1576 1151 2344 1548 \
3147 117 237 259 525 315 640 350 715 1261 2549 1313 2643 256 465 528 758 \
836 903 161 75 298 110 530 135 175 19 214 32 266 91 46 53 53 93 18 117 -27 \
19 -189 21 -718 6 -626 -18 -768 -30 -1008 -86 -260 -61 -467 -156 -682 -313 \
-97 -71 -300 -274 -374 -374 -147 -198 -178 -257 -674 -1272 -115 -236 -373 \
-761 -572 -1165 -200 -404 -504 -1023 -676 -1375 -369 -754 -336 -690 -354 \
-690 -8 0 -67 106 -141 255 -185 368 -886 1784 -1431 2890 -469 952 -541 1092 \
-626 1225 -287 449 -705 733 -1233 839 -228 46 -487 61 -1203 72 -373 5 -413 \
5 -433 -11z m1717 -370 c184 -30 402 -121 560 -234 171 -121 350 -325 463 \
-527 55 -99 606 -1204 1367 -2744 608 -1230 930 -1873 946 -1890 12 -13 16 \
-13 28 0 13 13 278 547 751 1515 62 127 240 487 395 800 155 314 331 669 390 \
790 355 726 736 1487 780 1560 166 275 368 471 615 597 207 105 451 166 553 \
139 76 -21 66 -62 -72 -288 -85 -140 -211 -382 -396 -758 -92 -187 -353 -713 \
-580 -1170 -792 -1595 -1317 -2664 -1742 -3550 -399 -830 -687 -1410 -702 \
-1413 -20 -4 -297 544 -701 1388 -430 899 -2542 5154 -2657 5355 -26 44 -80 \
137 -121 208 -86 146 -94 169 -73 202 24 37 64 41 196 20z";

struct ContactEntry {
    email: &'static str,
    mailto: &'static str,
    desc_key: &'static str,
}

const CONTACTS: [ContactEntry; 6] = [
    ContactEntry {
        email: "contact@vellium.dev",
        mailto: "mailto:contact@vellium.dev",
        desc_key: "about-contact-0",
    },
    ContactEntry {
        email: "support@vellium.dev",
        mailto: "mailto:support@vellium.dev",
        desc_key: "about-contact-1",
    },
    ContactEntry {
        email: "privacy@vellium.dev",
        mailto: "mailto:privacy@vellium.dev",
        desc_key: "about-contact-2",
    },
    ContactEntry {
        email: "legal@vellium.dev",
        mailto: "mailto:legal@vellium.dev",
        desc_key: "about-contact-3",
    },
    ContactEntry {
        email: "security@vellium.dev",
        mailto: "mailto:security@vellium.dev",
        desc_key: "about-contact-4",
    },
    ContactEntry {
        email: "billing@vellium.dev",
        mailto: "mailto:billing@vellium.dev",
        desc_key: "about-contact-5",
    },
];

struct LegalEntry {
    label_key: &'static str,
    tr_url: &'static str,
    en_url: &'static str,
}

const LEGAL_LINKS: [LegalEntry; 15] = [
    LegalEntry {
        label_key: "about-legal-0",
        tr_url: "https://vellium.dev/tr/yasal",
        en_url: "https://vellium.dev/en/legal",
    },
    LegalEntry {
        label_key: "about-legal-1",
        tr_url: "https://vellium.dev/tr/yasal/sirket-bilgileri",
        en_url: "https://vellium.dev/en/legal/company-information",
    },
    LegalEntry {
        label_key: "about-legal-2",
        tr_url: "https://vellium.dev/tr/yasal/gizlilik-politikasi",
        en_url: "https://vellium.dev/en/legal/privacy",
    },
    LegalEntry {
        label_key: "about-legal-3",
        tr_url: "https://vellium.dev/tr/yasal/hizmet-kosullari",
        en_url: "https://vellium.dev/en/legal/terms",
    },
    LegalEntry {
        label_key: "about-legal-4",
        tr_url: "https://vellium.dev/tr/yasal/destek-politikasi",
        en_url: "https://vellium.dev/en/legal/support",
    },
    LegalEntry {
        label_key: "about-legal-5",
        tr_url: "https://vellium.dev/tr/yasal/guvenlik-yaklasimi",
        en_url: "https://vellium.dev/en/legal/security",
    },
    LegalEntry {
        label_key: "about-legal-6",
        tr_url: "https://vellium.dev/tr/yasal/guvenlik-acigi-bildirimi",
        en_url: "https://vellium.dev/en/legal/security-disclosure",
    },
    LegalEntry {
        label_key: "about-legal-7",
        tr_url: "https://vellium.dev/tr/yasal/kvkk-aydinlatma-metni",
        en_url: "https://vellium.dev/en/legal/kvkk-notice",
    },
    LegalEntry {
        label_key: "about-legal-8",
        tr_url: "https://vellium.dev/tr/yasal/cerez-politikasi",
        en_url: "https://vellium.dev/en/legal/cookies",
    },
    LegalEntry {
        label_key: "about-legal-9",
        tr_url: "https://vellium.dev/tr/yasal/kabul-edilebilir-kullanim",
        en_url: "https://vellium.dev/en/legal/acceptable-use",
    },
    LegalEntry {
        label_key: "about-legal-10",
        tr_url: "https://vellium.dev/tr/yasal/yapay-zeka-kullanim-bildirimi",
        en_url: "https://vellium.dev/en/legal/ai-usage",
    },
    LegalEntry {
        label_key: "about-legal-11",
        tr_url: "https://vellium.dev/tr/yasal/ticari-marka-politikasi",
        en_url: "https://vellium.dev/en/legal/trademark",
    },
    LegalEntry {
        label_key: "about-legal-12",
        tr_url: "https://vellium.dev/tr/yasal/kisisel-veri-basvurulari",
        en_url: "https://vellium.dev/en/legal/data-requests",
    },
    LegalEntry {
        label_key: "about-legal-13",
        tr_url: "https://vellium.dev/tr/yasal/urunler",
        en_url: "https://vellium.dev/en/legal/products",
    },
    LegalEntry {
        label_key: "about-legal-14",
        tr_url: "https://vellium.dev/tr/iletisim",
        en_url: "https://vellium.dev/en/contact",
    },
];

struct SocialEntry {
    label: &'static str,
    url: &'static str,
}

const SOCIAL_LINKS: [SocialEntry; 8] = [
    SocialEntry {
        label: "GitHub",
        url: "https://github.com/VelliumHQ",
    },
    SocialEntry {
        label: "LinkedIn",
        url: "https://www.linkedin.com/company/vellium/",
    },
    SocialEntry {
        label: "X (Twitter)",
        url: "https://x.com/VelliumDev",
    },
    SocialEntry {
        label: "Product Hunt",
        url: "https://www.producthunt.com/@vellium",
    },
    SocialEntry {
        label: "Instagram",
        url: "https://www.instagram.com/velliumdev/",
    },
    SocialEntry {
        label: "Threads",
        url: "https://www.threads.com/@velliumdev",
    },
    SocialEntry {
        label: "Reddit",
        url: "https://www.reddit.com/user/VelliumDev/",
    },
    SocialEntry {
        label: "Discord",
        url: "https://discord.gg/ur9KBZBEdj",
    },
];

struct RefEntry {
    label_key: &'static str,
    url: &'static str,
}

const MICROSOFT_REFS: [RefEntry; 5] = [
    RefEntry {
        label_key: "about-msref-0",
        url: "https://learn.microsoft.com/windows/win32/winauto/entry-uiauto-win32",
    },
    RefEntry {
        label_key: "about-msref-1",
        url: "https://learn.microsoft.com/windows/apps/desktop/modernize/ui/visual-layer-in-desktop-apps",
    },
    RefEntry {
        label_key: "about-msref-2",
        url: "https://learn.microsoft.com/windows/win32/direct2d/direct2d-portal",
    },
    RefEntry {
        label_key: "about-msref-3",
        url: "https://learn.microsoft.com/windows/win32/dwm/dwm-overview",
    },
    RefEntry {
        label_key: "about-msref-4",
        url: "https://learn.microsoft.com/windows/dev-environment/rust/overview",
    },
];

struct LicenseEntry {
    name: &'static str,
    name_key: Option<&'static str>,
    version: &'static str,
    license: &'static str,
    author: &'static str,
    url: Option<&'static str>,
}

const LICENSES: [LicenseEntry; 11] = [
    LicenseEntry {
        name: "windows",
        name_key: None,
        version: "v0.62.2",
        license: "MIT / Apache-2.0",
        author: "© Microsoft Corporation",
        url: Some("https://crates.io/crates/windows"),
    },
    LicenseEntry {
        name: "windows-core",
        name_key: None,
        version: "v0.62.2",
        license: "MIT / Apache-2.0",
        author: "© Microsoft Corporation",
        url: Some("https://crates.io/crates/windows-core"),
    },
    LicenseEntry {
        name: "windows-numerics",
        name_key: None,
        version: "v0.3.1",
        license: "MIT / Apache-2.0",
        author: "© Microsoft Corporation",
        url: Some("https://crates.io/crates/windows-numerics"),
    },
    LicenseEntry {
        name: "fluent-bundle",
        name_key: None,
        version: "v0.16.0",
        license: "MIT / Apache-2.0",
        author: "© Project Fluent Contributors",
        url: Some("https://crates.io/crates/fluent-bundle"),
    },
    LicenseEntry {
        name: "unic-langid",
        name_key: None,
        version: "v0.9.6",
        license: "MIT / Apache-2.0",
        author: "© UNIC Contributors",
        url: Some("https://crates.io/crates/unic-langid"),
    },
    LicenseEntry {
        name: "miniz_oxide",
        name_key: None,
        version: "v0.9.1",
        license: "MIT / Zlib / Apache-2.0",
        author: "© miniz_oxide Contributors",
        url: Some("https://crates.io/crates/miniz_oxide"),
    },
    LicenseEntry {
        name: "base64",
        name_key: None,
        version: "v0.22.1",
        license: "MIT / Apache-2.0",
        author: "© Marshall Pierce",
        url: Some("https://crates.io/crates/base64"),
    },
    LicenseEntry {
        name: "html-escape",
        name_key: None,
        version: "v0.2.13",
        license: "MIT",
        author: "© Magic Len",
        url: Some("https://crates.io/crates/html-escape"),
    },
    LicenseEntry {
        name: "unicode-normalization",
        name_key: None,
        version: "v0.1.26",
        license: "(MIT OR Apache-2.0) AND Unicode-3.0",
        author: "© Rust Unicode Contributors",
        url: Some("https://crates.io/crates/unicode-normalization"),
    },
    LicenseEntry {
        name: "unicode-segmentation",
        name_key: None,
        version: "v1.13.3",
        license: "MIT / Apache-2.0",
        author: "© Rust Unicode Contributors",
        url: Some("https://crates.io/crates/unicode-segmentation"),
    },
    LicenseEntry {
        name: "Third-Party Notice",
        name_key: Some("about-third-party-notice"),
        version: "v1.0.0",
        license: "MIT",
        author: "© 2026 Rover1218",
        url: None,
    },
];

#[derive(Clone, Copy)]
struct LogicalRect {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

impl LogicalRect {
    const fn new(left: f32, top: f32, width: f32, height: f32) -> Self {
        Self {
            left,
            top,
            right: left + width,
            bottom: top + height,
        }
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }

    fn to_d2d(self, scroll: f32) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.left,
            top: self.top - scroll,
            right: self.right,
            bottom: self.bottom - scroll,
        }
    }

    const fn mirror(self, rtl: bool) -> Self {
        if rtl {
            Self {
                left: LOGICAL_W - self.right,
                top: self.top,
                right: LOGICAL_W - self.left,
                bottom: self.bottom,
            }
        } else {
            self
        }
    }
}

fn scrollbar_x(rtl: bool) -> f32 {
    if rtl {
        LOGICAL_W - SCROLLBAR_X - SCROLLBAR_W
    } else {
        SCROLLBAR_X
    }
}

fn content_span_x(rtl: bool) -> (f32, f32) {
    if rtl {
        (LOGICAL_W - CONTENT_RIGHT, LOGICAL_W - PAD_X)
    } else {
        (PAD_X, CONTENT_RIGHT)
    }
}

fn inline_rect(
    box_rc: D2D_RECT_F,
    start_pad: f32,
    end_pad: f32,
    top: f32,
    bottom: f32,
    rtl: bool,
) -> D2D_RECT_F {
    if rtl {
        d2d_rect(box_rc.left + end_pad, top, box_rc.right - start_pad, bottom)
    } else {
        d2d_rect(box_rc.left + start_pad, top, box_rc.right - end_pad, bottom)
    }
}

fn inline_box(
    box_rc: D2D_RECT_F,
    start_off: f32,
    width: f32,
    top: f32,
    bottom: f32,
    rtl: bool,
) -> D2D_RECT_F {
    if rtl {
        d2d_rect(
            box_rc.right - start_off - width,
            top,
            box_rc.right - start_off,
            bottom,
        )
    } else {
        d2d_rect(
            box_rc.left + start_off,
            top,
            box_rc.left + start_off + width,
            bottom,
        )
    }
}

fn inline_start_x(box_rc: D2D_RECT_F, start_off: f32, elem_w: f32, rtl: bool) -> f32 {
    if rtl {
        box_rc.right - start_off - elem_w
    } else {
        box_rc.left + start_off
    }
}

fn inline_end_center_x(box_rc: D2D_RECT_F, end_off: f32, rtl: bool) -> f32 {
    if rtl {
        box_rc.left + end_off
    } else {
        box_rc.right - end_off
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    SiteLink,
    GitHubLink,
    SponsorLink,
    CopySignature,
    CompanySourceLink,
    ContactEmail(usize),
    ContactCopy(usize),
    Legal(usize),
    Social(usize),
    MicrosoftRef(usize),
    License(usize),
    ScrollThumb,
    ScrollTrack,
}

struct Layout {
    hero_left: LogicalRect,
    hero_right: LogicalRect,
    site_link: LogicalRect,
    github_link: LogicalRect,
    sponsor_link: LogicalRect,
    copy_sig: LogicalRect,
    company_box: LogicalRect,
    contact_cards: [LogicalRect; 6],
    contact_emails: [LogicalRect; 6],
    contact_copies: [LogicalRect; 6],
    legal_cards: [LogicalRect; 15],
    social_cards: [LogicalRect; 8],
    ms_panel: LogicalRect,
    ms_rows: [LogicalRect; 5],
    license_cards: [LogicalRect; 11],
    contacts_title_y: f32,
    legal_title_y: f32,
    social_title_y: f32,
    licenses_title_y: f32,
    content_height: f32,
}

fn compute_layout(rtl: bool) -> Layout {
    let total_w = CONTENT_RIGHT - PAD_X; // 826
    let hero_y = 44.0;
    let hero_h = 264.0;
    let hero_gap = 14.0;
    let hero_left_w = 516.0;
    let hero_right_w = total_w - hero_left_w - hero_gap; // 296
    let hero_left = LogicalRect::new(PAD_X, hero_y, hero_left_w, hero_h);
    let hero_right = LogicalRect::new(PAD_X + hero_left_w + hero_gap, hero_y, hero_right_w, hero_h);

    let site_link = LogicalRect::new(hero_left.left + 272.0, hero_y + 90.0, 90.0, 22.0);
    let github_link = LogicalRect::new(hero_left.left + 18.0, hero_y + 136.0, 210.0, 22.0);
    let sponsor_link = LogicalRect::new(hero_left.left + 272.0, hero_y + 136.0, 195.0, 22.0);
    let copy_sig = LogicalRect::new(hero_left.right - 108.0, hero_y + hero_h - 37.0, 92.0, 24.0);
    let company_box = LogicalRect::new(
        hero_right.left + 14.0,
        hero_y + hero_h - 76.0,
        hero_right_w - 28.0,
        62.0,
    );

    let contacts_title_y = hero_y + hero_h + 20.0;
    let contacts_top = contacts_title_y + 26.0;
    let col3_gap = 12.0;
    let col3_w = (total_w - col3_gap * 2.0) / 3.0; // 267.33
    let contact_h = 62.0;
    let contact_row_gap = 10.0;
    let mut contact_cards = [LogicalRect::new(0.0, 0.0, 0.0, 0.0); 6];
    let mut contact_emails = [LogicalRect::new(0.0, 0.0, 0.0, 0.0); 6];
    let mut contact_copies = [LogicalRect::new(0.0, 0.0, 0.0, 0.0); 6];
    for i in 0..6 {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        let x = PAD_X + col * (col3_w + col3_gap);
        let y = contacts_top + row * (contact_h + contact_row_gap);
        contact_cards[i] = LogicalRect::new(x, y, col3_w, contact_h).mirror(rtl);
        contact_emails[i] = LogicalRect::new(x + 12.0, y + 8.0, col3_w - 102.0, 22.0).mirror(rtl);
        contact_copies[i] = LogicalRect::new(x + col3_w - 84.0, y + 8.0, 76.0, 22.0).mirror(rtl);
    }

    let legal_title_y = contacts_top + 2.0 * contact_h + contact_row_gap + 22.0;
    let legal_top = legal_title_y + 26.0;
    let legal_h = 38.0;
    let legal_row_gap = 8.0;
    let mut legal_cards = [LogicalRect::new(0.0, 0.0, 0.0, 0.0); 15];
    for (i, slot) in legal_cards.iter_mut().enumerate() {
        let col = (i % 3) as f32;
        let row = (i / 3) as f32;
        let x = PAD_X + col * (col3_w + col3_gap);
        let y = legal_top + row * (legal_h + legal_row_gap);
        *slot = LogicalRect::new(x, y, col3_w, legal_h).mirror(rtl);
    }

    let social_title_y = legal_top + 5.0 * legal_h + 4.0 * legal_row_gap + 22.0;
    let social_top = social_title_y + 26.0;
    let social_section_w = 468.0;
    let social_col_gap = 8.0;
    let social_col_w = (social_section_w - social_col_gap * 3.0) / 4.0;
    let social_row_h = 74.0;
    let social_row_gap = 10.0;
    let mut social_cards = [LogicalRect::new(0.0, 0.0, 0.0, 0.0); 8];
    for (i, slot) in social_cards.iter_mut().enumerate() {
        let col = (i % 4) as f32;
        let row = (i / 4) as f32;
        let x = PAD_X + col * (social_col_w + social_col_gap);
        let y = social_top + row * (social_row_h + social_row_gap);
        *slot = LogicalRect::new(x, y, social_col_w, social_row_h).mirror(rtl);
    }

    let ms_x = PAD_X + social_section_w + 14.0;
    let ms_w = CONTENT_RIGHT - ms_x; // 344
    let ms_h = 2.0 * social_row_h + social_row_gap; // 158
    let ms_panel = LogicalRect::new(ms_x, social_top, ms_w, ms_h).mirror(rtl);
    let ms_row_h = (ms_h - 8.0) / 5.0; // 30
    let mut ms_rows = [LogicalRect::new(0.0, 0.0, 0.0, 0.0); 5];
    for (i, slot) in ms_rows.iter_mut().enumerate() {
        *slot = LogicalRect::new(
            ms_x + 4.0,
            social_top + 4.0 + i as f32 * ms_row_h,
            ms_w - 8.0,
            ms_row_h,
        )
        .mirror(rtl);
    }

    let licenses_title_y = social_top + ms_h + 22.0;
    let licenses_top = licenses_title_y + 44.0;
    let col4_gap = 10.0;
    let col4_w = (total_w - col4_gap * 3.0) / 4.0;
    let lic_h = 72.0;
    let lic_row_gap = 10.0;
    let mut license_cards = [LogicalRect::new(0.0, 0.0, 0.0, 0.0); 11];
    for (i, slot) in license_cards.iter_mut().enumerate() {
        let col = (i % 4) as f32;
        let row = (i / 4) as f32;
        let x = PAD_X + col * (col4_w + col4_gap);
        let y = licenses_top + row * (lic_h + lic_row_gap);
        *slot = LogicalRect::new(x, y, col4_w, lic_h).mirror(rtl);
    }

    let lic_rows = LICENSES.len().div_ceil(4) as f32;
    let content_height = licenses_top + lic_rows * lic_h + (lic_rows - 1.0) * lic_row_gap + 24.0;
    Layout {
        hero_left: hero_left.mirror(rtl),
        hero_right: hero_right.mirror(rtl),
        site_link: site_link.mirror(rtl),
        github_link: github_link.mirror(rtl),
        sponsor_link: sponsor_link.mirror(rtl),
        copy_sig: copy_sig.mirror(rtl),
        company_box: company_box.mirror(rtl),
        contact_cards,
        contact_emails,
        contact_copies,
        legal_cards,
        social_cards,
        ms_panel,
        ms_rows,
        license_cards,
        contacts_title_y,
        legal_title_y,
        social_title_y,
        licenses_title_y,
        content_height,
    }
}

fn layout_for(rtl: bool) -> &'static Layout {
    static LTR_LAYOUT: OnceLock<Layout> = OnceLock::new();
    static RTL_LAYOUT: OnceLock<Layout> = OnceLock::new();
    if rtl {
        RTL_LAYOUT.get_or_init(|| compute_layout(true))
    } else {
        LTR_LAYOUT.get_or_init(|| compute_layout(false))
    }
}

fn layout() -> &'static Layout {
    layout_for(i18n::is_rtl())
}

#[derive(Default)]
struct State {
    scale: f32,
    viewport_h: f32,
    scroll: f32,
    hover: Option<Hit>,
    focus: Option<Hit>,
    pressed: Option<Hit>,
    dragging: bool,
    drag_offset_y: f32,
    copied_key: Option<u8>,
    tracking_mouse: bool,
}

thread_local! {
    static DIALOG: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static STATE: RefCell<State> = RefCell::new(State::default());
    static PAINTER: RefCell<Option<AboutPainter>> = const { RefCell::new(None) };
    static HERO_LINK_RECTS: Cell<[Option<LogicalRect>; 3]> = const { Cell::new([None, None, None]) };
}

fn hero_link_rect(idx: usize, fallback: LogicalRect) -> LogicalRect {
    HERO_LINK_RECTS.with(|c| c.get()[idx].unwrap_or(fallback))
}

pub(super) fn open(owner: HWND) {
    // SAFETY: All Win32 window calls stay on the owning UI thread.
    unsafe {
        let existing = DIALOG.with(Cell::get);
        if !existing.is_invalid() {
            let _ = ShowWindow(existing, SW_RESTORE);
            let _ = SetForegroundWindow(existing);
            let _ = InvalidateRect(Some(existing), None, false);
            return;
        }
        let Ok(module_handle) = GetModuleHandleW(None) else {
            return;
        };
        let module = HINSTANCE(module_handle.0);
        let class = w!("VelliumTextActionsAbout");
        let big_icon = menu::app_icon_large().unwrap_or_default();
        let small_icon = menu::titlebar_icon().unwrap_or_default();
        let definition = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(dialog_proc),
            hInstance: module,
            lpszClassName: class,
            hbrBackground: HBRUSH::default(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: big_icon,
            hIconSm: small_icon,
            ..Default::default()
        };
        RegisterClassExW(&definition);

        let visible_owner = !owner.is_invalid() && IsWindowVisible(owner).as_bool();
        let monitor = if visible_owner {
            MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST)
        } else {
            let mut cursor = POINT::default();
            let _ = GetCursorPos(&mut cursor);
            MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST)
        };
        let mut dpi = 96_u32;
        let mut dpi_y = 96_u32;
        if visible_owner {
            dpi = GetDpiForWindow(owner).max(96);
        } else {
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
            dpi = dpi.max(96);
        }
        let mut mon_info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(monitor, &mut mon_info).as_bool() {
            mon_info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let ex_style = dialog_ex_style();
        let mut chrome = RECT::default();
        let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, ex_style, dpi);
        let chrome_w = (chrome.right - chrome.left).max(0);
        let chrome_h = (chrome.bottom - chrome.top).max(0);
        let avail_client_w = (work.right - work.left - chrome_w - 16).max(360) as f32;
        let avail_client_h = (work.bottom - work.top - chrome_h - 16).max(320) as f32;
        let scale = (dpi as f32 / 96.0).min(avail_client_w / LOGICAL_W).max(0.5);
        let max_client_h = (avail_client_h / scale).clamp(360.0, LOGICAL_H);
        let mut frame = RECT {
            left: 0,
            top: 0,
            right: (LOGICAL_W * scale).round() as i32,
            bottom: (max_client_h * scale).round() as i32,
        };
        let _ = AdjustWindowRectExForDpi(&mut frame, style, false, ex_style, dpi);
        let win_w = frame.right - frame.left;
        let win_h = frame.bottom - frame.top;
        let (x, y) = if visible_owner {
            let mut owner_rc = RECT::default();
            let _ = GetWindowRect(owner, &mut owner_rc);
            (
                (owner_rc.left + ((owner_rc.right - owner_rc.left - win_w) / 2))
                    .clamp(work.left, (work.right - win_w).max(work.left)),
                (owner_rc.top + ((owner_rc.bottom - owner_rc.top - win_h) / 2))
                    .clamp(work.top, (work.bottom - win_h).max(work.top)),
            )
        } else {
            (
                work.left + ((work.right - work.left - win_w) / 2).max(0),
                work.top + ((work.bottom - work.top - win_h) / 2).max(0),
            )
        };
        let title = menu::wide(&format_dialog_title(&i18n::t("about-window-title")));

        STATE.with(|cell| {
            let mut st = cell.borrow_mut();
            st.scale = scale;
            st.viewport_h = max_client_h;
            st.scroll = 0.0;
            st.hover = None;
            st.focus = None;
            st.pressed = None;
            st.dragging = false;
            st.copied_key = None;
            st.tracking_mouse = false;
        });
        HERO_LINK_RECTS.with(|c| c.set([None, None, None]));

        let Ok(hwnd) = CreateWindowExW(
            ex_style,
            class,
            PCWSTR(title.as_ptr()),
            style,
            x,
            y,
            win_w,
            win_h,
            visible_owner.then_some(owner),
            None,
            Some(module),
            None,
        ) else {
            return;
        };
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_BIG as usize)),
            Some(LPARAM(big_icon.0 as isize)),
        );
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(ICON_SMALL as usize)),
            Some(LPARAM(small_icon.0 as isize)),
        );
        apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
        DIALOG.with(|slot| slot.set(hwnd));
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let _ = SetForegroundWindow(hwnd);
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
}

pub(super) fn close_if_owned_by(owner: HWND) {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Destroys About only when it was opened as an owned child of `owner`.
        unsafe {
            let current_owner = GetWindow(hwnd, GW_OWNER).unwrap_or_default();
            if current_owner == owner {
                let _ = DestroyWindow(hwnd);
            }
        }
    }
}

pub(super) fn close() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Destroys only our owned About HWND on the UI thread.
        let _ = unsafe { DestroyWindow(hwnd) };
    }
}

pub(super) fn invalidate() {
    let hwnd = DIALOG.with(Cell::get);
    if !hwnd.is_invalid() {
        // SAFETY: Requests repaint of our own About dialog HWND on the UI thread.
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn max_scroll(viewport_h: f32) -> f32 {
    (layout().content_height - viewport_h).max(0.0)
}

fn clamp_scroll(scroll: f32, viewport_h: f32) -> f32 {
    scroll.clamp(0.0, max_scroll(viewport_h))
}

fn scrollbar_thumb_rect_dir(scroll: f32, viewport_h: f32, rtl: bool) -> Option<LogicalRect> {
    let layout = layout_for(rtl);
    let max = (layout.content_height - viewport_h).max(0.0);
    if max <= 0.5 {
        return None;
    }
    let track_top = 12.0;
    let track_h = (viewport_h - 24.0).max(40.0);
    let thumb_h = (track_h * (viewport_h / layout.content_height)).clamp(34.0, track_h);
    let ratio = (scroll / max).clamp(0.0, 1.0);
    let thumb_y = track_top + ratio * (track_h - thumb_h);
    Some(LogicalRect::new(
        scrollbar_x(rtl),
        thumb_y,
        SCROLLBAR_W,
        thumb_h,
    ))
}

fn scrollbar_thumb_rect(scroll: f32, viewport_h: f32) -> Option<LogicalRect> {
    scrollbar_thumb_rect_dir(scroll, viewport_h, i18n::is_rtl())
}

fn hit_test_with_hero(
    x: f32,
    y: f32,
    scroll: f32,
    viewport_h: f32,
    rtl: bool,
    hero_overrides: [Option<LogicalRect>; 3],
) -> Option<Hit> {
    if let Some(thumb) = scrollbar_thumb_rect_dir(scroll, viewport_h, rtl) {
        if thumb.contains(x, y) {
            return Some(Hit::ScrollThumb);
        }
        let sb_x = scrollbar_x(rtl);
        let in_track_x = if rtl {
            (0.0..=sb_x + SCROLLBAR_W + 4.0).contains(&x)
        } else {
            (sb_x - 4.0..=LOGICAL_W).contains(&x)
        };
        if in_track_x && (8.0..=viewport_h - 8.0).contains(&y) {
            return Some(Hit::ScrollTrack);
        }
    }
    let cy = y + scroll;
    let l = layout_for(rtl);
    if hero_overrides[0].unwrap_or(l.site_link).contains(x, cy) {
        return Some(Hit::SiteLink);
    }
    if hero_overrides[1].unwrap_or(l.github_link).contains(x, cy) {
        return Some(Hit::GitHubLink);
    }
    if !menu::is_msix_packaged() && hero_overrides[2].unwrap_or(l.sponsor_link).contains(x, cy) {
        return Some(Hit::SponsorLink);
    }
    if l.copy_sig.contains(x, cy) {
        return Some(Hit::CopySignature);
    }
    if l.company_box.contains(x, cy) {
        return Some(Hit::CompanySourceLink);
    }
    for i in 0..6 {
        if l.contact_copies[i].contains(x, cy) {
            return Some(Hit::ContactCopy(i));
        }
        if l.contact_emails[i].contains(x, cy) {
            return Some(Hit::ContactEmail(i));
        }
    }
    for (i, card) in l.legal_cards.iter().enumerate() {
        if card.contains(x, cy) {
            return Some(Hit::Legal(i));
        }
    }
    for (i, card) in l.social_cards.iter().enumerate() {
        if card.contains(x, cy) {
            return Some(Hit::Social(i));
        }
    }
    for (i, row) in l.ms_rows.iter().enumerate() {
        if row.contains(x, cy) {
            return Some(Hit::MicrosoftRef(i));
        }
    }
    for (i, card) in l.license_cards.iter().enumerate() {
        if LICENSES[i].url.is_some() && card.contains(x, cy) {
            return Some(Hit::License(i));
        }
    }
    None
}

#[cfg(test)]
fn hit_test_dir(x: f32, y: f32, scroll: f32, viewport_h: f32, rtl: bool) -> Option<Hit> {
    hit_test_with_hero(x, y, scroll, viewport_h, rtl, [None, None, None])
}

fn hit_test(x: f32, y: f32, scroll: f32, viewport_h: f32) -> Option<Hit> {
    let overrides = HERO_LINK_RECTS.with(Cell::get);
    hit_test_with_hero(x, y, scroll, viewport_h, i18n::is_rtl(), overrides)
}

fn is_pointer_hit(hit: Option<Hit>) -> bool {
    matches!(
        hit,
        Some(
            Hit::SiteLink
                | Hit::GitHubLink
                | Hit::SponsorLink
                | Hit::CopySignature
                | Hit::CompanySourceLink
                | Hit::ContactEmail(_)
                | Hit::ContactCopy(_)
                | Hit::Legal(_)
                | Hit::Social(_)
                | Hit::MicrosoftRef(_)
                | Hit::License(_)
        )
    )
}

fn focusable_hits() -> Vec<Hit> {
    let mut list = vec![Hit::SiteLink, Hit::GitHubLink];
    if !menu::is_msix_packaged() {
        list.push(Hit::SponsorLink);
    }
    list.push(Hit::CopySignature);
    list.push(Hit::CompanySourceLink);
    for i in 0..6 {
        list.push(Hit::ContactEmail(i));
        list.push(Hit::ContactCopy(i));
    }
    for i in 0..15 {
        list.push(Hit::Legal(i));
    }
    for i in 0..8 {
        list.push(Hit::Social(i));
    }
    for i in 0..5 {
        list.push(Hit::MicrosoftRef(i));
    }
    for (i, lic) in LICENSES.iter().enumerate() {
        if lic.url.is_some() {
            list.push(Hit::License(i));
        }
    }
    list
}

fn hit_rect(l: &Layout, hit: Hit) -> Option<LogicalRect> {
    Some(match hit {
        Hit::SiteLink => l.site_link,
        Hit::GitHubLink => l.github_link,
        Hit::SponsorLink => l.sponsor_link,
        Hit::CopySignature => l.copy_sig,
        Hit::CompanySourceLink => l.company_box,
        Hit::ContactEmail(i) => *l.contact_emails.get(i)?,
        Hit::ContactCopy(i) => *l.contact_copies.get(i)?,
        Hit::Legal(i) => *l.legal_cards.get(i)?,
        Hit::Social(i) => *l.social_cards.get(i)?,
        Hit::MicrosoftRef(i) => *l.ms_rows.get(i)?,
        Hit::License(i) => *l.license_cards.get(i)?,
        Hit::ScrollThumb | Hit::ScrollTrack => return None,
    })
}

fn scroll_hit_into_view(scroll: f32, viewport_h: f32, hit: Hit) -> f32 {
    let layout = layout();
    let Some(r) = hit_rect(layout, hit) else {
        return scroll;
    };
    let margin = 24.0;
    if r.top - margin < scroll {
        clamp_scroll(r.top - margin, viewport_h)
    } else if r.bottom + margin > scroll + viewport_h {
        clamp_scroll(r.bottom + margin - viewport_h, viewport_h)
    } else {
        scroll
    }
}

fn trigger_hit(hwnd: HWND, hit: Hit) {
    let tr = i18n::uses_turkish_legal_urls();
    match hit {
        Hit::SiteLink => menu::open_external(hwnd, SITE_URL),
        Hit::GitHubLink => menu::open_external(hwnd, GITHUB_REPO_URL),
        Hit::SponsorLink => menu::open_external(hwnd, SPONSORS_URL),
        Hit::CopySignature => copy_with_feedback(hwnd, 0, SIGNATURE_COPY_TEXT),
        Hit::CompanySourceLink => {
            let url = if tr {
                LEGAL_LINKS[1].tr_url
            } else {
                LEGAL_LINKS[1].en_url
            };
            menu::open_external(hwnd, url);
        }
        Hit::ContactEmail(i) => menu::open_external(hwnd, CONTACTS[i].mailto),
        Hit::ContactCopy(i) => copy_with_feedback(hwnd, (i + 1) as u8, CONTACTS[i].email),
        Hit::Legal(i) => {
            let url = if tr {
                LEGAL_LINKS[i].tr_url
            } else {
                LEGAL_LINKS[i].en_url
            };
            menu::open_external(hwnd, url);
        }
        Hit::Social(i) => menu::open_external(hwnd, SOCIAL_LINKS[i].url),
        Hit::MicrosoftRef(i) => menu::open_external(hwnd, MICROSOFT_REFS[i].url),
        Hit::License(i) => {
            if let Some(url) = LICENSES[i].url {
                menu::open_external(hwnd, url);
            }
        }
        Hit::ScrollThumb | Hit::ScrollTrack => {}
    }
}

fn copy_with_feedback(hwnd: HWND, key: u8, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    // SAFETY: hwnd is our live UI-thread window and wide is a valid UTF-16 slice.
    let ok = unsafe { super::copy(hwnd, &wide) };
    if ok {
        STATE.with(|cell| cell.borrow_mut().copied_key = Some(key));
        // SAFETY: Sets a short UI confirmation timer on our owned dialog HWND.
        unsafe {
            let _ = SetTimer(Some(hwnd), COPIED_TIMER, 1600, None);
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn clear_leave_state(st: &mut State) -> (bool, bool) {
    if st.dragging {
        return (false, false);
    }
    let had_hover = st.hover.take().is_some();
    let had_pressed = st.pressed.take().is_some();
    (had_hover || had_pressed, had_pressed)
}

extern "system" fn dialog_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: Handles messages strictly for our owned About HWND on the UI thread.
    unsafe {
        match message {
            WM_ERASEBKGND => LRESULT(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(hwnd, &mut ps);
                let mut client = RECT::default();
                let mut recreated = false;
                if GetClientRect(hwnd, &mut client).is_ok() {
                    recreated = paint(dc, client);
                }
                let _ = EndPaint(hwnd, &ps);
                if recreated {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_SETCURSOR if (lp.0 & 0xffff) as u32 == HTCLIENT => {
                let pointer = STATE.with(|s| is_pointer_hit(s.borrow().hover));
                let cursor_id = if pointer { IDC_HAND } else { IDC_ARROW };
                if let Ok(cursor) = LoadCursorW(None, cursor_id) {
                    SetCursor(Some(cursor));
                }
                LRESULT(1)
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) as u16) as i16 as f32;
                let step = -(delta / 120.0) * 68.0;
                let moved = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let next = clamp_scroll(st.scroll + step, st.viewport_h);
                    let changed = (next - st.scroll).abs() > 0.1;
                    st.scroll = next;
                    changed
                });
                if moved {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let mut redraw = false;
                let mut need_track = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let scale = st.scale.max(0.5);
                    let lx = px / scale;
                    let ly = py / scale;
                    if !st.tracking_mouse {
                        st.tracking_mouse = true;
                        need_track = true;
                    }
                    if st.dragging {
                        let layout = layout();
                        let max = (layout.content_height - st.viewport_h).max(0.0);
                        let track_top = 12.0;
                        let track_h = (st.viewport_h - 24.0).max(40.0);
                        let thumb_h = (track_h * (st.viewport_h / layout.content_height))
                            .clamp(34.0, track_h);
                        let travel = (track_h - thumb_h).max(1.0);
                        let ratio = ((ly - st.drag_offset_y - track_top) / travel).clamp(0.0, 1.0);
                        st.scroll = ratio * max;
                        redraw = true;
                    } else {
                        let next = hit_test(lx, ly, st.scroll, st.viewport_h);
                        if st.hover != next {
                            st.hover = next;
                            redraw = true;
                        }
                    }
                });
                if need_track {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut track);
                }
                if redraw {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_MOUSELEAVE => {
                let (changed, release_cap) = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.tracking_mouse = false;
                    clear_leave_state(&mut st)
                });
                if release_cap {
                    release_capture_if_owned(hwnd);
                }
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONDOWN => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let mut capture = false;
                let mut redraw = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let scale = st.scale.max(0.5);
                    let lx = px / scale;
                    let ly = py / scale;
                    let hit = hit_test(lx, ly, st.scroll, st.viewport_h);
                    match hit {
                        Some(Hit::ScrollThumb) => {
                            if let Some(thumb) = scrollbar_thumb_rect(st.scroll, st.viewport_h) {
                                st.dragging = true;
                                st.drag_offset_y = ly - thumb.top;
                                capture = true;
                                redraw = true;
                            }
                        }
                        Some(Hit::ScrollTrack) => {
                            let layout = layout();
                            let max = (layout.content_height - st.viewport_h).max(0.0);
                            let track_top = 12.0;
                            let track_h = (st.viewport_h - 24.0).max(40.0);
                            let thumb_h = (track_h * (st.viewport_h / layout.content_height))
                                .clamp(34.0, track_h);
                            let travel = (track_h - thumb_h).max(1.0);
                            let ratio = ((ly - track_top - thumb_h * 0.5) / travel).clamp(0.0, 1.0);
                            st.scroll = ratio * max;
                            st.dragging = true;
                            st.drag_offset_y = thumb_h * 0.5;
                            capture = true;
                            redraw = true;
                        }
                        other => {
                            let had_focus = st.focus.take().is_some();
                            if is_pointer_hit(other) {
                                st.pressed = other;
                                capture = true;
                                redraw = true;
                            } else {
                                st.pressed = None;
                                redraw = had_focus;
                            }
                        }
                    }
                });
                if capture {
                    SetCapture(hwnd);
                }
                if redraw {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_LBUTTONUP => {
                let (px, py) = client_mouse_xy(hwnd, lp);
                let mut action = None;
                let mut redraw = false;
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let scale = st.scale.max(0.5);
                    let hit = hit_test(px / scale, py / scale, st.scroll, st.viewport_h);
                    let hover_changed = st.hover != hit;
                    if st.dragging {
                        st.dragging = false;
                        st.hover = hit;
                        redraw = true;
                    } else if let Some(pressed) = st.pressed.take() {
                        st.hover = hit;
                        redraw = true;
                        if hit == Some(pressed) {
                            action = Some(pressed);
                        }
                    } else if hover_changed {
                        st.hover = hit;
                        redraw = true;
                    }
                });
                release_capture_if_owned(hwnd);
                if let Some(hit) = action {
                    trigger_hit(hwnd, hit);
                    redraw = true;
                }
                if redraw {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_CAPTURECHANGED => {
                // Keep `st.hover` intact so synchronous WM_CAPTURECHANGED from ReleaseCapture()
                // inside WM_LBUTTONUP never wipes the freshly computed hover highlight/cursor.
                let changed = STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    let was_d = st.dragging;
                    let was_p = st.pressed.take().is_some();
                    st.dragging = false;
                    was_d || was_p
                });
                if changed {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == COPIED_TIMER => {
                let _ = KillTimer(Some(hwnd), COPIED_TIMER);
                STATE.with(|s| s.borrow_mut().copied_key = None);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_KEYDOWN => {
                let key = VIRTUAL_KEY(wp.0 as u16);
                match key {
                    VK_ESCAPE => {
                        let _ = DestroyWindow(hwnd);
                    }
                    VK_TAB => {
                        let backward = (GetKeyState(i32::from(VK_SHIFT.0)) as u16 & 0x8000) != 0;
                        let targets = focusable_hits();
                        if !targets.is_empty() {
                            STATE.with(|s| {
                                let mut st = s.borrow_mut();
                                let next = match st
                                    .focus
                                    .and_then(|h| targets.iter().position(|&item| item == h))
                                {
                                    Some(idx) if backward => {
                                        if idx == 0 {
                                            targets.len() - 1
                                        } else {
                                            idx - 1
                                        }
                                    }
                                    Some(idx) => (idx + 1) % targets.len(),
                                    None if backward => targets.len() - 1,
                                    None => 0,
                                };
                                let hit = targets[next];
                                st.focus = Some(hit);
                                st.scroll = scroll_hit_into_view(st.scroll, st.viewport_h, hit);
                            });
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                    VK_RETURN | VK_SPACE => {
                        let active = STATE.with(|s| s.borrow().focus);
                        if let Some(hit) = active
                            && is_pointer_hit(Some(hit))
                        {
                            trigger_hit(hwnd, hit);
                            let _ = InvalidateRect(Some(hwnd), None, false);
                        }
                    }
                    VK_DOWN => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.scroll = clamp_scroll(st.scroll + 56.0, st.viewport_h);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_UP => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.scroll = clamp_scroll(st.scroll - 56.0, st.viewport_h);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_NEXT => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let page = (st.viewport_h - 60.0).max(120.0);
                            st.scroll = clamp_scroll(st.scroll + page, st.viewport_h);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_PRIOR => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            let page = (st.viewport_h - 60.0).max(120.0);
                            st.scroll = clamp_scroll(st.scroll - page, st.viewport_h);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_HOME => {
                        STATE.with(|s| s.borrow_mut().scroll = 0.0);
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    VK_END => {
                        STATE.with(|s| {
                            let mut st = s.borrow_mut();
                            st.scroll = max_scroll(st.viewport_h);
                        });
                        let _ = InvalidateRect(Some(hwnd), None, false);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            m if m == WM_DWMCOLORIZATIONCOLORCHANGED => {
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_DPICHANGED => {
                if lp.0 == 0 {
                    return LRESULT(0);
                }
                let dpi = ((wp.0 & 0xffff) as u32).max(96);
                let suggested = &*(lp.0 as *const RECT);
                let monitor = MonitorFromRect(suggested, MONITOR_DEFAULTTONEAREST);
                let mut mon_info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
                let ex_style = WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32);
                let mut chrome = RECT::default();
                let _ = AdjustWindowRectExForDpi(&mut chrome, style, false, ex_style, dpi);
                let chrome_w = (chrome.right - chrome.left).max(0);
                let chrome_h = (chrome.bottom - chrome.top).max(0);
                let (avail_w, avail_h, work_l, work_t, work_r, work_b) =
                    if GetMonitorInfoW(monitor, &mut mon_info).as_bool() {
                        let w = mon_info.rcWork;
                        (
                            (w.right - w.left - chrome_w - 16).max(360) as f32,
                            (w.bottom - w.top - chrome_h - 16).max(320) as f32,
                            w.left,
                            w.top,
                            w.right,
                            w.bottom,
                        )
                    } else {
                        (
                            (suggested.right - suggested.left - chrome_w).max(360) as f32,
                            (suggested.bottom - suggested.top - chrome_h).max(320) as f32,
                            suggested.left,
                            suggested.top,
                            suggested.right,
                            suggested.bottom,
                        )
                    };
                let scale = (dpi as f32 / 96.0).min(avail_w / LOGICAL_W).max(0.5);
                let client_h = (avail_h / scale).clamp(360.0, LOGICAL_H);
                let win_w = (LOGICAL_W * scale).round() as i32 + chrome_w;
                let win_h = (client_h * scale).round() as i32 + chrome_h;
                let x = suggested.left.clamp(work_l, (work_r - win_w).max(work_l));
                let y = suggested.top.clamp(work_t, (work_b - win_h).max(work_t));
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    x,
                    y,
                    win_w,
                    win_h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                let mut client = RECT::default();
                let _ = GetClientRect(hwnd, &mut client);
                STATE.with(|s| {
                    let mut st = s.borrow_mut();
                    st.scale = ((client.right - client.left) as f32 / LOGICAL_W).max(0.5);
                    st.viewport_h = ((client.bottom - client.top) as f32 / st.scale).max(320.0);
                    st.scroll = clamp_scroll(st.scroll, st.viewport_h);
                });
                apply_amoled_chrome(hwnd, AMOLED_BORDER_DARK);
                let _ = InvalidateRect(Some(hwnd), None, false);
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), COPIED_TIMER);
                DIALOG.with(|slot| slot.set(HWND(std::ptr::null_mut())));
                PAINTER.with(|slot| *slot.borrow_mut() = None);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wp, lp),
        }
    }
}

struct Palette {
    high_contrast: bool,
    bg: D2D1_COLOR_F,
    card: D2D1_COLOR_F,
    tile: D2D1_COLOR_F,
    tile_hover: D2D1_COLOR_F,
    inset: D2D1_COLOR_F,
    border: D2D1_COLOR_F,
    border_hover: D2D1_COLOR_F,
    divider: D2D1_COLOR_F,
    text: D2D1_COLOR_F,
    muted: D2D1_COLOR_F,
    subtle: D2D1_COLOR_F,
    accent: D2D1_COLOR_F,
    focus_ring: D2D1_COLOR_F,
    hover_text: D2D1_COLOR_F,
    hover_muted: D2D1_COLOR_F,
    hover_icon: D2D1_COLOR_F,
    badge_bg: D2D1_COLOR_F,
    badge_border: D2D1_COLOR_F,
    badge_text: D2D1_COLOR_F,
    badge_hover_bg: D2D1_COLOR_F,
    badge_hover_border: D2D1_COLOR_F,
    badge_hover_text: D2D1_COLOR_F,
    copied_bg: D2D1_COLOR_F,
    copied_border: D2D1_COLOR_F,
    copied_text: D2D1_COLOR_F,
    scroll_thumb: D2D1_COLOR_F,
    scroll_thumb_hover: D2D1_COLOR_F,
    scroll_thumb_active: D2D1_COLOR_F,
}

fn current_palette() -> Palette {
    if high_contrast_enabled() {
        // SAFETY: Standard Windows High Contrast system colors; use COLOR_WINDOWTEXT
        // (never disabled-control COLOR_GRAYTEXT) for active copy buttons and body copy.
        unsafe {
            let win = colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOW)), 1.0);
            let txt = colorref_to_d2d(COLORREF(GetSysColor(COLOR_WINDOWTEXT)), 1.0);
            let hi = colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHT)), 1.0);
            let hitxt = colorref_to_d2d(COLORREF(GetSysColor(COLOR_HIGHLIGHTTEXT)), 1.0);
            return Palette {
                high_contrast: true,
                bg: win,
                card: win,
                tile: win,
                tile_hover: hi,
                inset: win,
                border: txt,
                border_hover: txt,
                divider: txt,
                text: txt,
                muted: txt,
                subtle: txt,
                accent: hi,
                focus_ring: hi,
                hover_text: hitxt,
                hover_muted: hitxt,
                hover_icon: hitxt,
                badge_bg: win,
                badge_border: txt,
                badge_text: txt,
                badge_hover_bg: win,
                badge_hover_border: hitxt,
                badge_hover_text: txt,
                copied_bg: hi,
                copied_border: txt,
                copied_text: hitxt,
                scroll_thumb: txt,
                scroll_thumb_hover: hi,
                scroll_thumb_active: hi,
            };
        }
    }
    let acc = menu::effective_amoled_accent_rgb();
    Palette {
        high_contrast: false,
        bg: rgba(0, 0, 0, 1.0),
        card: rgba(11, 11, 15, 1.0),
        tile: rgba(16, 16, 22, 1.0),
        tile_hover: rgba(22, 27, 37, 1.0),
        inset: rgba(6, 7, 10, 1.0),
        border: rgba(34, 34, 44, 1.0),
        border_hover: rgba(acc.0, acc.1, acc.2, 0.52),
        divider: rgba(30, 30, 40, 1.0),
        text: rgba(245, 245, 247, 1.0),
        muted: rgba(162, 168, 182, 1.0),
        subtle: rgba(122, 128, 144, 1.0),
        accent: rgba(acc.0, acc.1, acc.2, 1.0),
        focus_ring: rgba(acc.0, acc.1, acc.2, 0.95),
        hover_text: rgba(245, 245, 247, 1.0),
        hover_muted: rgba(162, 168, 182, 1.0),
        hover_icon: rgba(acc.0, acc.1, acc.2, 1.0),
        badge_bg: rgba(24, 26, 36, 1.0),
        badge_border: rgba(46, 50, 66, 1.0),
        badge_text: rgba(acc.0, acc.1, acc.2, 1.0),
        badge_hover_bg: rgba(24, 26, 36, 1.0),
        badge_hover_border: rgba(46, 50, 66, 1.0),
        badge_hover_text: rgba(acc.0, acc.1, acc.2, 1.0),
        copied_bg: rgba(20, 74, 48, 0.55),
        copied_border: rgba(72, 212, 142, 0.72),
        copied_text: rgba(122, 245, 180, 1.0),
        scroll_thumb: rgba(255, 255, 255, 0.28),
        scroll_thumb_hover: rgba(255, 255, 255, 0.44),
        scroll_thumb_active: rgba(255, 255, 255, 0.56),
    }
}

struct AboutPainter {
    factory: ID2D1Factory,
    write: IDWriteFactory,
    target: ID2D1DCRenderTarget,
    brush: ID2D1SolidColorBrush,
    stroke_round: ID2D1StrokeStyle,
    vellium_logo: Option<ID2D1PathGeometry>,
    section_fmt: IDWriteTextFormat,
    card_title_fmt: IDWriteTextFormat,
    body_fmt: IDWriteTextFormat,
    body_wrap_fmt: IDWriteTextFormat,
    small_fmt: IDWriteTextFormat,
    small_bold_fmt: IDWriteTextFormat,
    mono_fmt: IDWriteTextFormat,
    center_small_fmt: IDWriteTextFormat,
    badge_fmt: IDWriteTextFormat,
    buffer: DibBuffer,
    wide_buf: RefCell<Vec<u16>>,
    recreate_streak: u8,
}

impl AboutPainter {
    fn new() -> Result<Self> {
        // SAFETY: Direct2D/DirectWrite and scratch DC live strictly on the UI thread.
        unsafe {
            let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let (target, brush) = create_bgra_dc_target(&factory)?;
            let stroke_round = create_round_stroke_style(&factory)?;
            let locale_w = i18n::bcp47_wide();
            let rtl = i18n::is_rtl();
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let make = |family: PCWSTR,
                        size: f32,
                        weight: DWRITE_FONT_WEIGHT,
                        align: DWRITE_TEXT_ALIGNMENT,
                        wrap: bool|
             -> Result<IDWriteTextFormat> {
                let fmt = write.CreateTextFormat(
                    family,
                    None,
                    weight,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale_w.as_ptr()),
                )?;
                fmt.SetTextAlignment(align)?;
                if rtl {
                    let _ = fmt.SetReadingDirection(DWRITE_READING_DIRECTION_RIGHT_TO_LEFT);
                }
                fmt.SetParagraphAlignment(if wrap {
                    DWRITE_PARAGRAPH_ALIGNMENT_NEAR
                } else {
                    DWRITE_PARAGRAPH_ALIGNMENT_CENTER
                })?;
                fmt.SetWordWrapping(if wrap {
                    DWRITE_WORD_WRAPPING_WRAP
                } else {
                    DWRITE_WORD_WRAPPING_NO_WRAP
                })?;
                if !wrap {
                    let sign = write.CreateEllipsisTrimmingSign(&fmt)?;
                    fmt.SetTrimming(
                        &DWRITE_TRIMMING {
                            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                            delimiter: 0,
                            delimiterCount: 0,
                        },
                        &sign,
                    )?;
                }
                Ok(fmt)
            };
            let ui = w!("Segoe UI Variable");
            let mono = w!("Cascadia Mono");
            let section_fmt = make(
                ui,
                13.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let card_title_fmt = make(
                ui,
                15.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let body_fmt = make(
                ui,
                12.0,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let body_wrap_fmt = make(
                ui,
                11.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                true,
            )?;
            let small_fmt = make(
                ui,
                11.0,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let small_bold_fmt = make(
                ui,
                11.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let mono_fmt = make(
                mono,
                9.5,
                DWRITE_FONT_WEIGHT_NORMAL,
                DWRITE_TEXT_ALIGNMENT_LEADING,
                false,
            )?;
            let center_small_fmt = make(
                ui,
                10.5,
                DWRITE_FONT_WEIGHT_MEDIUM,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let badge_fmt = make(
                ui,
                9.5,
                DWRITE_FONT_WEIGHT_SEMI_BOLD,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )?;
            let buffer = DibBuffer::new()?;
            let vellium_logo = build_vellium_logo_geometry(&factory, 0.0, 0.0, 22.0, 17.6).ok();
            Ok(Self {
                factory,
                write,
                target,
                brush,
                stroke_round,
                vellium_logo,
                section_fmt,
                card_title_fmt,
                body_fmt,
                body_wrap_fmt,
                small_fmt,
                small_bold_fmt,
                mono_fmt,
                center_small_fmt,
                badge_fmt,
                buffer,
                wide_buf: RefCell::new(Vec::with_capacity(128)),
                recreate_streak: 0,
            })
        }
    }

    fn draw_wide(
        &self,
        wide: &[u16],
        fmt: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawText(
                wide,
                fmt,
                &bounds,
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    fn measure_wide(&self, wide: &[u16], fmt: &IDWriteTextFormat, max_w: f32) -> f32 {
        if wide.is_empty() {
            return 0.0;
        }
        // SAFETY: Shared DirectWrite factory on the UI thread; reads layout width metrics only.
        unsafe {
            if let Ok(layout) = self.write.CreateTextLayout(wide, fmt, max_w, 24.0) {
                let mut metrics = DWRITE_TEXT_METRICS::default();
                if layout.GetMetrics(&mut metrics).is_ok() {
                    return metrics.widthIncludingTrailingWhitespace;
                }
            }
        }
        0.0
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_inline_link(
        &self,
        label: &str,
        hl: D2D_RECT_F,
        start_off: f32,
        max_col_w: f32,
        row_top: f32,
        row_bottom: f32,
        color: D2D1_COLOR_F,
        rtl: bool,
        scroll: f32,
    ) -> LogicalRect {
        const ICON_GAP: f32 = 5.0;
        const ICON_HALF: f32 = 4.5;
        let max_text_w = (max_col_w - ICON_GAP - ICON_HALF * 2.0 - 2.0).max(40.0);
        let mut wide = self.wide_buf.borrow_mut();
        wide.clear();
        if rtl {
            wide.push(0x2066);
            wide.extend(label.encode_utf16());
            wide.push(0x2069);
        } else {
            wide.extend(label.encode_utf16());
        }
        let measured = self
            .measure_wide(&wide, &self.small_bold_fmt, max_text_w)
            .min(max_text_w);
        let txt_w = (measured.ceil() + 1.0).min(max_text_w);
        let txt_box = inline_box(hl, start_off, txt_w, row_top, row_bottom, rtl);
        self.draw_wide(&wide, &self.small_bold_fmt, txt_box, color);
        let icon_cx = if rtl {
            txt_box.left - ICON_GAP - ICON_HALF
        } else {
            txt_box.right + ICON_GAP + ICON_HALF
        };
        self.draw_external_icon(icon_cx, (row_top + row_bottom) * 0.5, color);
        let left = if rtl {
            icon_cx - ICON_HALF - 2.0
        } else {
            txt_box.left
        };
        let right = if rtl {
            txt_box.right
        } else {
            icon_cx + ICON_HALF + 2.0
        };
        LogicalRect {
            left,
            top: row_top - 1.0 + scroll,
            right,
            bottom: row_bottom + 1.0 + scroll,
        }
    }

    fn ltr_text(
        &self,
        text: &str,
        fmt: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
        rtl: bool,
    ) {
        let mut wide = self.wide_buf.borrow_mut();
        wide.clear();
        if rtl {
            wide.push(0x2066); // LRI: isolates Latin/punctuation/parentheses inside RTL text format
            wide.extend(text.encode_utf16());
            wide.push(0x2069); // PDI
        } else {
            wide.extend(text.encode_utf16());
        }
        self.draw_wide(&wide, fmt, bounds, color);
    }

    fn text_key(
        &self,
        key: &str,
        fmt: &IDWriteTextFormat,
        bounds: D2D_RECT_F,
        color: D2D1_COLOR_F,
    ) {
        i18n::with_wide(key, |wide| self.draw_wide(wide, fmt, bounds, color));
    }

    fn round_box(&self, bounds: D2D_RECT_F, radius: f32, fill: D2D1_COLOR_F, border: D2D1_COLOR_F) {
        let rr = D2D1_ROUNDED_RECT {
            rect: bounds,
            radiusX: radius,
            radiusY: radius,
        };
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            self.brush.SetColor(&fill);
            self.target.FillRoundedRectangle(&rr, &self.brush);
            self.brush.SetColor(&border);
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: bounds.left + 0.5,
                        top: bounds.top + 0.5,
                        right: bounds.right - 0.5,
                        bottom: bounds.bottom - 0.5,
                    },
                    radiusX: (radius - 0.5).max(0.0),
                    radiusY: (radius - 0.5).max(0.0),
                },
                &self.brush,
                1.0,
                None,
            );
        }
    }

    fn draw_external_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        // Minimal 10x10 external-link icon (open box + diagonal arrow).
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            let l = cx - 4.5;
            let t = cy - 4.5;
            let r = cx + 4.5;
            let b = cy + 4.5;
            let lines = [
                (
                    Vector2 {
                        X: l + 3.5,
                        Y: t + 1.0,
                    },
                    Vector2 { X: l, Y: t + 1.0 },
                ),
                (Vector2 { X: l, Y: t + 1.0 }, Vector2 { X: l, Y: b }),
                (Vector2 { X: l, Y: b }, Vector2 { X: r - 1.0, Y: b }),
                (
                    Vector2 { X: r - 1.0, Y: b },
                    Vector2 {
                        X: r - 1.0,
                        Y: b - 3.5,
                    },
                ),
                (
                    Vector2 {
                        X: l + 3.8,
                        Y: b - 3.8,
                    },
                    Vector2 { X: r, Y: t },
                ),
                (Vector2 { X: r - 3.5, Y: t }, Vector2 { X: r, Y: t }),
                (Vector2 { X: r, Y: t }, Vector2 { X: r, Y: t + 3.5 }),
            ];
            for (p0, p1) in lines {
                self.target
                    .DrawLine(p0, p1, &self.brush, 1.25, Some(&self.stroke_round));
            }
        }
    }

    fn draw_mail_icon(&self, x: f32, y: f32, color: D2D1_COLOR_F) {
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: x,
                        top: y,
                        right: x + 12.0,
                        bottom: y + 9.0,
                    },
                    radiusX: 1.8,
                    radiusY: 1.8,
                },
                &self.brush,
                1.2,
                None,
            );
            self.target.DrawLine(
                Vector2 {
                    X: x + 1.2,
                    Y: y + 1.6,
                },
                Vector2 {
                    X: x + 6.0,
                    Y: y + 5.2,
                },
                &self.brush,
                1.2,
                Some(&self.stroke_round),
            );
            self.target.DrawLine(
                Vector2 {
                    X: x + 6.0,
                    Y: y + 5.2,
                },
                Vector2 {
                    X: x + 10.8,
                    Y: y + 1.6,
                },
                &self.brush,
                1.2,
                Some(&self.stroke_round),
            );
        }
    }

    fn draw_shield_icon(&self, x: f32, y: f32, color: D2D1_COLOR_F) {
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            let pts = [
                Vector2 { X: x + 6.0, Y: y },
                Vector2 {
                    X: x + 11.5,
                    Y: y + 2.4,
                },
                Vector2 {
                    X: x + 11.0,
                    Y: y + 8.0,
                },
                Vector2 {
                    X: x + 6.0,
                    Y: y + 12.5,
                },
                Vector2 {
                    X: x + 1.0,
                    Y: y + 8.0,
                },
                Vector2 {
                    X: x + 0.5,
                    Y: y + 2.4,
                },
                Vector2 { X: x + 6.0, Y: y },
            ];
            for seg in pts.windows(2) {
                self.target
                    .DrawLine(seg[0], seg[1], &self.brush, 1.3, Some(&self.stroke_round));
            }
            // Checkmark inside shield.
            self.target.DrawLine(
                Vector2 {
                    X: x + 3.6,
                    Y: y + 6.2,
                },
                Vector2 {
                    X: x + 5.4,
                    Y: y + 8.0,
                },
                &self.brush,
                1.3,
                Some(&self.stroke_round),
            );
            self.target.DrawLine(
                Vector2 {
                    X: x + 5.4,
                    Y: y + 8.0,
                },
                Vector2 {
                    X: x + 8.6,
                    Y: y + 4.4,
                },
                &self.brush,
                1.3,
                Some(&self.stroke_round),
            );
        }
    }

    fn draw_info_icon(&self, cx: f32, cy: f32, color: D2D1_COLOR_F) {
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy },
                    radiusX: 5.5,
                    radiusY: 5.5,
                },
                &self.brush,
                1.2,
                None,
            );
            self.target.FillEllipse(
                &D2D1_ELLIPSE {
                    point: Vector2 { X: cx, Y: cy - 2.3 },
                    radiusX: 0.85,
                    radiusY: 0.85,
                },
                &self.brush,
            );
            self.target.DrawLine(
                Vector2 { X: cx, Y: cy - 0.3 },
                Vector2 { X: cx, Y: cy + 2.8 },
                &self.brush,
                1.25,
                Some(&self.stroke_round),
            );
        }
    }

    fn draw_app_badge(&self, x: f32, y: f32, size: f32, p: &Palette) {
        // Crisp monochrome badge rendering our canonical assets/logo.svg geometry (viewBox 0..24).
        let box_rect = D2D_RECT_F {
            left: x,
            top: y,
            right: x + size,
            bottom: y + size,
        };
        self.round_box(box_rect, 10.0, p.tile, p.border);
        let pad = size * 0.16;
        let k = (size - pad * 2.0) / 24.0;
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            draw_app_emblem(
                &self.target,
                &self.brush,
                &self.stroke_round,
                x + pad,
                y + pad,
                k,
                1.3,
                p.text,
            );
        }
    }

    fn draw_vellium_logo(&self, x: f32, y: f32, color: D2D1_COLOR_F) {
        if let Some(geometry) = &self.vellium_logo {
            // SAFETY: Cached geometry was built on this painter's factory and stays on the UI thread.
            unsafe {
                let mut prev = Matrix3x2::identity();
                self.target.GetTransform(&mut prev);
                self.target.SetTransform(&Matrix3x2 {
                    M11: prev.M11,
                    M12: prev.M12,
                    M21: prev.M21,
                    M22: prev.M22,
                    M31: prev.M31 + x * prev.M11,
                    M32: prev.M32 + y * prev.M22,
                });
                self.brush.SetColor(&color);
                self.target.FillGeometry(geometry, &self.brush, None);
                self.target.SetTransform(&prev);
            }
        }
    }

    fn draw_focus_ring(&self, bounds: D2D_RECT_F, radius: f32, color: D2D1_COLOR_F) {
        // SAFETY: Active BeginDraw..EndDraw context on UI thread.
        unsafe {
            self.brush.SetColor(&color);
            self.target.DrawRoundedRectangle(
                &D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: bounds.left + 1.0,
                        top: bounds.top + 1.0,
                        right: bounds.right - 1.0,
                        bottom: bounds.bottom - 1.0,
                    },
                    radiusX: (radius - 1.0).max(1.0),
                    radiusY: (radius - 1.0).max(1.0),
                },
                &self.brush,
                2.0,
                None,
            );
        }
    }

    fn draw_copy_pill(&self, bounds: D2D_RECT_F, hovered: bool, copied: bool, p: &Palette) {
        let (fill, border, text_color) = if copied {
            (p.copied_bg, p.copied_border, p.copied_text)
        } else if hovered {
            (p.tile_hover, p.border_hover, p.hover_text)
        } else if p.high_contrast {
            (p.inset, p.border, p.muted)
        } else {
            (rgba(0, 0, 0, 0.0), rgba(0, 0, 0, 0.0), p.muted)
        };
        if fill.a > 0.0 || border.a > 0.0 {
            self.round_box(bounds, 6.0, fill, border);
        }
        self.text_key(
            if copied { "about-copied" } else { "about-copy" },
            &self.center_small_fmt,
            bounds,
            text_color,
        );
    }

    fn paint(&mut self, dc: HDC, client: RECT) -> bool {
        let width = client.right - client.left;
        let height = client.bottom - client.top;
        if !self.buffer.ensure_at_least(width, height) {
            return false;
        }
        let local = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        let (scale, scroll, hover, focus, dragging, copied_key, viewport_h) = STATE.with(|s| {
            let mut st = s.borrow_mut();
            let scale = (width as f32 / LOGICAL_W).max(0.5);
            st.scale = scale;
            st.viewport_h = (height as f32 / scale).max(320.0);
            st.scroll = clamp_scroll(st.scroll, st.viewport_h);
            (
                scale,
                st.scroll,
                st.hover,
                st.focus,
                st.dragging,
                st.copied_key,
                st.viewport_h,
            )
        });
        let p = current_palette();
        let rtl = i18n::is_rtl();
        let l = layout_for(rtl);
        let (content_l, content_r) = content_span_x(rtl);

        // SAFETY: buffer.dc() holds a valid 32-bit DIBSection of at least width x height pixels.
        unsafe {
            if self.target.BindDC(self.buffer.dc(), &local).is_err() {
                return false;
            }
            self.target.BeginDraw();
            self.target.SetTransform(&Matrix3x2 {
                M11: scale,
                M22: scale,
                ..Default::default()
            });
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.Clear(Some(&p.bg));

            // Compact subtitle directly under the native window titlebar (allow clean wrap).
            if 42.0 - scroll >= 0.0 && 8.0 - scroll <= viewport_h {
                self.text_key(
                    "about-subtitle",
                    &self.body_wrap_fmt,
                    d2d_rect(content_l, 8.0 - scroll, content_r, 40.0 - scroll),
                    p.muted,
                );
            }

            // Hero Left Card: Product + Corporate Identity + Official Vellium Signature
            let hl = l.hero_left.to_d2d(scroll);
            if hl.bottom >= 0.0 && hl.top <= viewport_h {
                self.round_box(hl, 12.0, p.card, p.border);
                self.draw_app_badge(inline_start_x(hl, 18.0, 42.0, rtl), hl.top + 16.0, 42.0, &p);
                self.ltr_text(
                    "Vellium Text Actions",
                    &self.card_title_fmt,
                    inline_rect(hl, 72.0, 18.0, hl.top + 16.0, hl.top + 38.0, rtl),
                    p.text,
                    rtl,
                );
                self.ltr_text(
                    SUB_VER_TEXT,
                    &self.small_fmt,
                    inline_rect(hl, 72.0, 18.0, hl.top + 39.0, hl.top + 56.0, rtl),
                    p.muted,
                    rtl,
                );

                // Metadata grid (2x3, mirrored columns in RTL)
                let col1_w = 242.0;
                let col2_off = 272.0;
                let col2_w = (hl.right - hl.left - col2_off - 18.0).max(160.0);
                // Row A
                self.text_key(
                    "about-entity",
                    &self.small_fmt,
                    inline_box(hl, 18.0, col1_w, hl.top + 72.0, hl.top + 88.0, rtl),
                    p.subtle,
                );
                self.ltr_text(
                    COMPANY_NAME,
                    &self.small_bold_fmt,
                    inline_box(hl, 18.0, col1_w, hl.top + 90.0, hl.top + 110.0, rtl),
                    p.text,
                    rtl,
                );
                self.text_key(
                    "about-website",
                    &self.small_fmt,
                    inline_box(hl, col2_off, col2_w, hl.top + 72.0, hl.top + 88.0, rtl),
                    p.subtle,
                );
                let site_color = if hover == Some(Hit::SiteLink) {
                    p.text
                } else {
                    p.accent
                };
                let site_rect = self.draw_inline_link(
                    "vellium.dev",
                    hl,
                    col2_off,
                    col2_w,
                    hl.top + 90.0,
                    hl.top + 110.0,
                    site_color,
                    rtl,
                    scroll,
                );

                // Row B
                self.text_key(
                    "about-github",
                    &self.small_fmt,
                    inline_box(hl, 18.0, col1_w, hl.top + 118.0, hl.top + 134.0, rtl),
                    p.subtle,
                );
                let gh_color = if hover == Some(Hit::GitHubLink) {
                    p.text
                } else {
                    p.accent
                };
                let gh_rect = self.draw_inline_link(
                    GITHUB_REPO_LABEL,
                    hl,
                    18.0,
                    col1_w,
                    hl.top + 136.0,
                    hl.top + 156.0,
                    gh_color,
                    rtl,
                    scroll,
                );

                let sp_rect = if menu::is_msix_packaged() {
                    self.text_key(
                        "about-channel",
                        &self.small_fmt,
                        inline_box(hl, col2_off, col2_w, hl.top + 118.0, hl.top + 134.0, rtl),
                        p.subtle,
                    );
                    self.ltr_text(
                        "Microsoft Store (MSIX)",
                        &self.small_bold_fmt,
                        inline_box(hl, col2_off, col2_w, hl.top + 136.0, hl.top + 156.0, rtl),
                        p.text,
                        rtl,
                    );
                    None
                } else {
                    self.text_key(
                        "about-sponsor",
                        &self.small_fmt,
                        inline_box(hl, col2_off, col2_w, hl.top + 118.0, hl.top + 134.0, rtl),
                        p.subtle,
                    );
                    let sp_color = if hover == Some(Hit::SponsorLink) {
                        p.text
                    } else {
                        p.accent
                    };
                    Some(self.draw_inline_link(
                        "GitHub Sponsors (emirtdede)",
                        hl,
                        col2_off,
                        col2_w,
                        hl.top + 136.0,
                        hl.top + 156.0,
                        sp_color,
                        rtl,
                        scroll,
                    ))
                };
                HERO_LINK_RECTS.with(|c| c.set([Some(site_rect), Some(gh_rect), sp_rect]));

                // Row C
                self.text_key(
                    "about-msix-publisher",
                    &self.small_fmt,
                    inline_box(hl, 18.0, col1_w, hl.top + 164.0, hl.top + 180.0, rtl),
                    p.subtle,
                );
                self.ltr_text(
                    MSIX_DISPLAY_NAME,
                    &self.small_bold_fmt,
                    inline_box(hl, 18.0, col1_w, hl.top + 181.0, hl.top + 197.0, rtl),
                    p.text,
                    rtl,
                );
                self.ltr_text(
                    MSIX_PUBLISHER_CN,
                    &self.mono_fmt,
                    inline_box(hl, 18.0, col1_w + 18.0, hl.top + 197.0, hl.top + 212.0, rtl),
                    p.subtle,
                    rtl,
                );

                self.text_key(
                    "about-version",
                    &self.small_fmt,
                    inline_box(hl, col2_off, col2_w, hl.top + 164.0, hl.top + 180.0, rtl),
                    p.subtle,
                );
                self.ltr_text(
                    VER_YEAR_TEXT,
                    &self.small_bold_fmt,
                    inline_box(hl, col2_off, col2_w, hl.top + 181.0, hl.top + 201.0, rtl),
                    p.text,
                    rtl,
                );

                // Signature Divider & Official Vellium SVG Logo + Copyright
                let div_y = hl.bottom - 47.0;
                self.brush.SetColor(&p.divider);
                self.target.DrawLine(
                    Vector2 {
                        X: hl.left + 16.0,
                        Y: div_y,
                    },
                    Vector2 {
                        X: hl.right - 16.0,
                        Y: div_y,
                    },
                    &self.brush,
                    1.0,
                    None,
                );
                self.draw_vellium_logo(
                    inline_start_x(hl, 18.0, 22.0, rtl),
                    hl.bottom - 34.0,
                    p.text,
                );
                self.ltr_text(
                    SIG_COPYRIGHT_TEXT,
                    &self.small_bold_fmt,
                    inline_rect(hl, 48.0, 114.0, hl.bottom - 37.0, hl.bottom - 13.0, rtl),
                    p.text,
                    rtl,
                );
                self.draw_copy_pill(
                    l.copy_sig.to_d2d(scroll),
                    hover == Some(Hit::CopySignature),
                    copied_key == Some(0),
                    &p,
                );
            }

            // Hero Right Card: Privacy & Local Security Architecture
            let hr = l.hero_right.to_d2d(scroll);
            if hr.bottom >= 0.0 && hr.top <= viewport_h {
                self.round_box(hr, 12.0, p.card, p.border);
                self.draw_shield_icon(inline_start_x(hr, 16.0, 12.0, rtl), hr.top + 18.0, p.accent);
                self.text_key(
                    "about-privacy-title",
                    &self.small_bold_fmt,
                    inline_rect(hr, 35.0, 14.0, hr.top + 14.0, hr.top + 35.0, rtl),
                    p.text,
                );
                self.text_key(
                    "about-privacy-body",
                    &self.body_wrap_fmt,
                    inline_rect(hr, 16.0, 16.0, hr.top + 44.0, hr.bottom - 82.0, rtl),
                    p.muted,
                );
                let cb = l.company_box.to_d2d(scroll);
                let cb_hover = hover == Some(Hit::CompanySourceLink);
                self.round_box(
                    cb,
                    9.0,
                    if cb_hover { p.tile_hover } else { p.inset },
                    if cb_hover { p.border_hover } else { p.border },
                );
                self.draw_info_icon(
                    if rtl { cb.right - 18.0 } else { cb.left + 18.0 },
                    cb.top + 19.0,
                    if cb_hover { p.hover_icon } else { p.accent },
                );
                self.text_key(
                    "about-store-source-title",
                    &self.small_bold_fmt,
                    inline_rect(cb, 30.0, 10.0, cb.top + 9.0, cb.top + 28.0, rtl),
                    if cb_hover { p.hover_text } else { p.text },
                );
                self.text_key(
                    "about-store-source-link",
                    &self.small_fmt,
                    inline_rect(cb, 30.0, 10.0, cb.top + 31.0, cb.bottom - 8.0, rtl),
                    if cb_hover { p.hover_text } else { p.accent },
                );
            }

            // Section 2: Official Corporate Contact Addresses (6 @vellium.dev)
            self.text_key(
                "about-contacts-title",
                &self.section_fmt,
                d2d_rect(
                    content_l,
                    l.contacts_title_y - scroll,
                    content_r,
                    l.contacts_title_y + 20.0 - scroll,
                ),
                p.text,
            );
            for (i, item) in CONTACTS.iter().enumerate() {
                let card = l.contact_cards[i].to_d2d(scroll);
                if card.bottom < 0.0 || card.top > viewport_h {
                    continue;
                }
                let email_hovered = hover == Some(Hit::ContactEmail(i));
                let copy_hovered = hover == Some(Hit::ContactCopy(i));
                self.round_box(
                    card,
                    10.0,
                    if email_hovered { p.tile_hover } else { p.tile },
                    if email_hovered || copy_hovered {
                        p.border_hover
                    } else {
                        p.border
                    },
                );
                let email_color = if email_hovered {
                    p.hover_text
                } else {
                    p.accent
                };
                self.draw_mail_icon(
                    inline_start_x(card, 12.0, 12.0, rtl),
                    card.top + 14.0,
                    email_color,
                );
                self.ltr_text(
                    item.email,
                    &self.small_bold_fmt,
                    inline_rect(card, 29.0, 92.0, card.top + 9.0, card.top + 29.0, rtl),
                    email_color,
                    rtl,
                );
                self.draw_copy_pill(
                    l.contact_copies[i].to_d2d(scroll),
                    copy_hovered,
                    copied_key == Some((i + 1) as u8),
                    &p,
                );
                self.text_key(
                    item.desc_key,
                    &self.small_fmt,
                    inline_rect(card, 12.0, 12.0, card.top + 34.0, card.bottom - 8.0, rtl),
                    if email_hovered {
                        p.hover_muted
                    } else {
                        p.muted
                    },
                );
            }

            // Section 3: Live Legal Documents (15 verified vellium.dev URLs)
            self.text_key(
                "about-legal-title",
                &self.section_fmt,
                d2d_rect(
                    content_l,
                    l.legal_title_y - scroll,
                    content_r,
                    l.legal_title_y + 20.0 - scroll,
                ),
                p.text,
            );
            for (i, item) in LEGAL_LINKS.iter().enumerate() {
                let card = l.legal_cards[i].to_d2d(scroll);
                if card.bottom < 0.0 || card.top > viewport_h {
                    continue;
                }
                let hovered = hover == Some(Hit::Legal(i));
                self.round_box(
                    card,
                    9.0,
                    if hovered { p.tile_hover } else { p.tile },
                    if hovered { p.border_hover } else { p.border },
                );
                self.text_key(
                    item.label_key,
                    &self.body_fmt,
                    inline_rect(card, 13.0, 28.0, card.top, card.bottom, rtl),
                    if hovered { p.hover_text } else { p.text },
                );
                self.draw_external_icon(
                    inline_end_center_x(card, 16.0, rtl),
                    (card.top + card.bottom) * 0.5,
                    if hovered { p.hover_icon } else { p.subtle },
                );
            }

            // Section 4: Social & Community + Official Microsoft Reference Resources
            let (social_title_l, social_title_r) = if rtl {
                (content_r - 468.0, content_r)
            } else {
                (content_l, content_l + 468.0)
            };
            self.text_key(
                "about-social-title",
                &self.section_fmt,
                d2d_rect(
                    social_title_l,
                    l.social_title_y - scroll,
                    social_title_r,
                    l.social_title_y + 20.0 - scroll,
                ),
                p.text,
            );
            for (i, item) in SOCIAL_LINKS.iter().enumerate() {
                let card = l.social_cards[i].to_d2d(scroll);
                if card.bottom < 0.0 || card.top > viewport_h {
                    continue;
                }
                let hovered = hover == Some(Hit::Social(i));
                self.round_box(
                    card,
                    9.0,
                    if hovered { p.tile_hover } else { p.tile },
                    if hovered { p.border_hover } else { p.border },
                );
                self.ltr_text(
                    item.label,
                    &self.small_bold_fmt,
                    inline_rect(card, 10.0, 22.0, card.top, card.bottom, rtl),
                    if hovered { p.hover_text } else { p.text },
                    rtl,
                );
                self.draw_external_icon(
                    inline_end_center_x(card, 13.0, rtl),
                    (card.top + card.bottom) * 0.5,
                    if hovered { p.hover_icon } else { p.subtle },
                );
            }

            self.text_key(
                "about-msrefs-title",
                &self.section_fmt,
                d2d_rect(
                    l.ms_panel.left,
                    l.social_title_y - scroll,
                    l.ms_panel.right,
                    l.social_title_y + 20.0 - scroll,
                ),
                p.text,
            );
            let msp = l.ms_panel.to_d2d(scroll);
            if msp.bottom >= 0.0 && msp.top <= viewport_h {
                self.round_box(msp, 10.0, p.card, p.border);
                for (i, item) in MICROSOFT_REFS.iter().enumerate() {
                    let row = l.ms_rows[i].to_d2d(scroll);
                    if row.bottom < 0.0 || row.top > viewport_h {
                        continue;
                    }
                    let hovered = hover == Some(Hit::MicrosoftRef(i));
                    if hovered {
                        self.round_box(row, 7.0, p.tile_hover, p.border_hover);
                    }
                    if i > 0 && !hovered {
                        self.brush.SetColor(&p.divider);
                        self.target.DrawLine(
                            Vector2 {
                                X: row.left + 10.0,
                                Y: row.top,
                            },
                            Vector2 {
                                X: row.right - 10.0,
                                Y: row.top,
                            },
                            &self.brush,
                            1.0,
                            None,
                        );
                    }
                    self.text_key(
                        item.label_key,
                        &self.small_fmt,
                        inline_rect(row, 10.0, 26.0, row.top, row.bottom, rtl),
                        if hovered { p.hover_text } else { p.muted },
                    );
                    self.draw_external_icon(
                        inline_end_center_x(row, 14.0, rtl),
                        (row.top + row.bottom) * 0.5,
                        if hovered { p.hover_icon } else { p.subtle },
                    );
                }
            }

            // Section 5: Third-Party Open Source Licenses (real Rust dependencies + upstream notice)
            self.text_key(
                "about-licenses-title",
                &self.section_fmt,
                d2d_rect(
                    content_l,
                    l.licenses_title_y - scroll,
                    content_r,
                    l.licenses_title_y + 20.0 - scroll,
                ),
                p.text,
            );
            self.text_key(
                "about-licenses-subtitle",
                &self.small_fmt,
                d2d_rect(
                    content_l,
                    l.licenses_title_y + 21.0 - scroll,
                    content_r,
                    l.licenses_title_y + 39.0 - scroll,
                ),
                p.subtle,
            );
            for (i, lic) in LICENSES.iter().enumerate() {
                let card = l.license_cards[i].to_d2d(scroll);
                if card.bottom < 0.0 || card.top > viewport_h {
                    continue;
                }
                let hovered = lic.url.is_some() && hover == Some(Hit::License(i));
                self.round_box(
                    card,
                    10.0,
                    if hovered { p.tile_hover } else { p.tile },
                    if hovered { p.border_hover } else { p.border },
                );
                // Row 1: crate name (leading) + version (trailing) so Row 2 gives the license
                // badge the full card width without truncating compound SPDX expressions.
                let name_color = if hovered { p.hover_text } else { p.text };
                if let Some(key) = lic.name_key {
                    let name_bounds =
                        inline_rect(card, 11.0, 11.0, card.top + 8.0, card.top + 26.0, rtl);
                    self.text_key(key, &self.small_bold_fmt, name_bounds, name_color);
                } else {
                    let ver_w = 56.0;
                    let name_bounds = inline_rect(
                        card,
                        11.0,
                        11.0 + ver_w + 4.0,
                        card.top + 8.0,
                        card.top + 26.0,
                        rtl,
                    );
                    self.ltr_text(lic.name, &self.small_bold_fmt, name_bounds, name_color, rtl);
                    let ver_rect = if rtl {
                        d2d_rect(
                            card.left + 10.0,
                            card.top + 8.0,
                            card.left + 10.0 + ver_w,
                            card.top + 26.0,
                        )
                    } else {
                        d2d_rect(
                            card.right - 10.0 - ver_w,
                            card.top + 8.0,
                            card.right - 10.0,
                            card.top + 26.0,
                        )
                    };
                    self.ltr_text(
                        lic.version,
                        &self.mono_fmt,
                        ver_rect,
                        if hovered { p.hover_muted } else { p.muted },
                        rtl,
                    );
                }
                let badge_rect =
                    inline_rect(card, 10.0, 10.0, card.top + 28.0, card.top + 46.0, rtl);
                self.round_box(
                    badge_rect,
                    5.0,
                    if hovered {
                        p.badge_hover_bg
                    } else {
                        p.badge_bg
                    },
                    if hovered {
                        p.badge_hover_border
                    } else {
                        p.badge_border
                    },
                );
                self.ltr_text(
                    lic.license,
                    &self.badge_fmt,
                    badge_rect,
                    if hovered {
                        p.badge_hover_text
                    } else {
                        p.badge_text
                    },
                    rtl,
                );
                self.ltr_text(
                    lic.author,
                    &self.small_fmt,
                    inline_rect(card, 11.0, 11.0, card.top + 49.0, card.bottom - 6.0, rtl),
                    if hovered { p.hover_muted } else { p.subtle },
                    rtl,
                );
            }

            // Dedicated keyboard focus ring (preserved independently of mouse hover).
            if let Some(focused) = focus
                && let Some(raw_rect) = hit_rect(l, focused)
            {
                let raw_rect = match focused {
                    Hit::SiteLink => hero_link_rect(0, raw_rect),
                    Hit::GitHubLink => hero_link_rect(1, raw_rect),
                    Hit::SponsorLink => hero_link_rect(2, raw_rect),
                    _ => raw_rect,
                };
                let mut fr = raw_rect.to_d2d(scroll);
                let radius = match focused {
                    Hit::SiteLink | Hit::GitHubLink | Hit::SponsorLink | Hit::ContactEmail(_) => {
                        fr.left -= 3.0;
                        fr.top -= 1.0;
                        fr.right += 3.0;
                        fr.bottom += 1.0;
                        6.0
                    }
                    Hit::CopySignature | Hit::ContactCopy(_) => 6.0,
                    Hit::MicrosoftRef(_) => 7.0,
                    Hit::CompanySourceLink | Hit::Legal(_) | Hit::Social(_) => 9.0,
                    Hit::License(_) => 10.0,
                    Hit::ScrollThumb | Hit::ScrollTrack => 0.0,
                };
                let ring_color = if p.high_contrast && hover == Some(focused) {
                    p.hover_text
                } else {
                    p.focus_ring
                };
                self.draw_focus_ring(fr, radius, ring_color);
            }

            // Minimal thin rounded AMOLED vertical scrollbar (shared 4px trackless style)
            if let Some(thumb) = scrollbar_thumb_rect_dir(scroll, viewport_h, rtl) {
                let sb_x = scrollbar_x(rtl) + (SCROLLBAR_W - DIALOG_SCROLLBAR_THUMB_W) * 0.5;
                let thumb_color = if dragging {
                    p.scroll_thumb_active
                } else if hover == Some(Hit::ScrollThumb) {
                    p.scroll_thumb_hover
                } else {
                    p.scroll_thumb
                };
                let thumb_rect = D2D1_ROUNDED_RECT {
                    rect: d2d_rect(
                        sb_x,
                        thumb.top,
                        sb_x + DIALOG_SCROLLBAR_THUMB_W,
                        thumb.bottom,
                    ),
                    radiusX: DIALOG_SCROLLBAR_THUMB_R,
                    radiusY: DIALOG_SCROLLBAR_THUMB_R,
                };
                self.brush.SetColor(&thumb_color);
                self.target.FillRoundedRectangle(&thumb_rect, &self.brush);
            }

            if let Err(err) = self.target.EndDraw(None, None) {
                if err.code() == D2DERR_RECREATE_TARGET && self.recreate_streak < 2 {
                    self.recreate_streak += 1;
                    if let Ok((target, brush)) = create_bgra_dc_target(&self.factory) {
                        self.target = target;
                        self.brush = brush;
                        return true;
                    }
                }
                return false;
            }
            self.recreate_streak = 0;
            blit_dialog_buffer(dc, width, height, self.buffer.dc());
            false
        }
    }
}

fn paint(dc: HDC, client: RECT) -> bool {
    PAINTER.with(|slot| {
        let mut guard = slot.borrow_mut();
        if guard.is_none() {
            *guard = AboutPainter::new().ok();
        }
        if let Some(painter) = guard.as_mut() {
            painter.paint(dc, client)
        } else {
            false
        }
    })
}

#[derive(Clone, Copy)]
enum SvgOp {
    MoveTo(f32, f32),
    CubicTo((f32, f32), (f32, f32), (f32, f32)),
    Close,
}

fn parse_vellium_svg_path(path: &str) -> Vec<SvgOp> {
    let bytes = path.as_bytes();
    let mut i = 0;
    let mut ops = Vec::with_capacity(64);
    let mut cmd = 0u8;
    let mut cx = 0.0_f32;
    let mut cy = 0.0_f32;
    let mut start = (0.0_f32, 0.0_f32);

    let next_num = |idx: &mut usize| -> Option<f32> {
        while *idx < bytes.len() && (bytes[*idx].is_ascii_whitespace() || bytes[*idx] == b',') {
            *idx += 1;
        }
        if *idx >= bytes.len() {
            return None;
        }
        let begin = *idx;
        if bytes[*idx] == b'-' || bytes[*idx] == b'+' {
            *idx += 1;
        }
        while *idx < bytes.len() && (bytes[*idx].is_ascii_digit() || bytes[*idx] == b'.') {
            *idx += 1;
        }
        if *idx == begin {
            return None;
        }
        path[begin..*idx].parse::<f32>().ok()
    };

    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i].is_ascii_alphabetic() {
            cmd = bytes[i];
            i += 1;
        }
        match cmd {
            b'M' | b'm' => {
                let (Some(x), Some(y)) = (next_num(&mut i), next_num(&mut i)) else {
                    break;
                };
                if cmd == b'm' {
                    cx += x;
                    cy += y;
                } else {
                    cx = x;
                    cy = y;
                }
                start = (cx, cy);
                ops.push(SvgOp::MoveTo(cx, cy));
            }
            b'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                    next_num(&mut i),
                ) else {
                    break;
                };
                let p1 = (cx + x1, cy + y1);
                let p2 = (cx + x2, cy + y2);
                cx += x;
                cy += y;
                ops.push(SvgOp::CubicTo(p1, p2, (cx, cy)));
            }
            b'z' | b'Z' => {
                cx = start.0;
                cy = start.1;
                ops.push(SvgOp::Close);
                cmd = 0;
            }
            _ => break,
        }
    }
    ops
}

fn build_vellium_logo_geometry(
    factory: &ID2D1Factory,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
) -> Result<ID2D1PathGeometry> {
    let map = |(x, y): (f32, f32)| Vector2 {
        X: left + (0.1 * x / 1024.0) * width,
        Y: top + ((879.0 - 0.1 * y) / 818.0) * height,
    };
    let ops = parse_vellium_svg_path(VELLIUM_SVG_PATH);
    // SAFETY: PathGeometry and sink stay confined to this Direct2D factory on the UI thread.
    unsafe {
        let geometry = factory.CreatePathGeometry()?;
        let sink = geometry.Open()?;
        sink.SetFillMode(D2D1_FILL_MODE_WINDING);
        let mut figure_open = false;
        for op in ops {
            match op {
                SvgOp::MoveTo(x, y) => {
                    if figure_open {
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    }
                    sink.BeginFigure(map((x, y)), D2D1_FIGURE_BEGIN_FILLED);
                    figure_open = true;
                }
                SvgOp::CubicTo(p1, p2, p3) => {
                    if figure_open {
                        sink.AddBezier(&D2D1_BEZIER_SEGMENT {
                            point1: map(p1),
                            point2: map(p2),
                            point3: map(p3),
                        });
                    }
                }
                SvgOp::Close => {
                    if figure_open {
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        figure_open = false;
                    }
                }
            }
        }
        if figure_open {
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
        }
        sink.Close()?;
        Ok(geometry)
    }
}

const fn d2d_rect(left: f32, top: f32, right: f32, bottom: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left,
        top,
        right,
        bottom,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vellium_brand_metadata_and_urls_match_canonical_standard() {
        assert_eq!(CONTACTS.len(), 6);
        for c in &CONTACTS {
            assert!(c.email.ends_with("@vellium.dev"));
            assert!(c.mailto.starts_with("mailto:"));
        }
        assert_eq!(LEGAL_LINKS.len(), 15);
        for item in &LEGAL_LINKS {
            assert!(item.tr_url.starts_with("https://vellium.dev/tr/"));
            assert!(item.en_url.starts_with("https://vellium.dev/en/"));
        }
        assert_eq!(SOCIAL_LINKS.len(), 8);
        for item in &SOCIAL_LINKS {
            assert!(item.url.starts_with("https://"));
        }
        assert_eq!(MSIX_DISPLAY_NAME, "Vellium");
        assert_eq!(MSIX_PUBLISHER_CN, "CN=1DDB196A-421B-4090-8DC2-62C1AD43C8F0");
        assert_eq!(
            GITHUB_REPO_URL,
            "https://github.com/emirtdede/vellium-text-actions"
        );
        assert_eq!(GITHUB_REPO_LABEL, "emirtdede/vellium-text-actions");
    }

    #[test]
    fn vellium_svg_path_parses_both_closed_subpaths_within_viewbox() {
        let ops = parse_vellium_svg_path(VELLIUM_SVG_PATH);
        let moves = ops
            .iter()
            .filter(|op| matches!(op, SvgOp::MoveTo(_, _)))
            .count();
        let closes = ops.iter().filter(|op| matches!(op, SvgOp::Close)).count();
        let cubics = ops
            .iter()
            .filter(|op| matches!(op, SvgOp::CubicTo(_, _, _)))
            .count();
        assert_eq!(moves, 2);
        assert_eq!(closes, 2);
        assert!(cubics > 40);
    }

    #[test]
    fn about_layout_keeps_all_hit_targets_inside_bounds_and_non_overlapping() {
        let l = compute_layout(false);
        assert!(l.content_height > LOGICAL_H);
        assert!(l.hero_left.right < l.hero_right.left);
        assert!(l.social_cards[3].right < l.ms_panel.left);
        for i in 0..6 {
            assert!(l.contact_emails[i].right < l.contact_copies[i].left);
            assert!(l.contact_copies[i].right <= l.contact_cards[i].right);
            assert!(l.contact_cards[i].right - l.contact_cards[i].left > 200.0);
        }
        for card in &l.legal_cards {
            assert!(card.right <= CONTENT_RIGHT + 0.5);
            assert!(card.bottom - card.top >= 36.0);
        }
        assert!(
            hit_test_dir(
                l.copy_sig.left + 8.0,
                l.copy_sig.top + 8.0,
                0.0,
                LOGICAL_H,
                false
            ) == Some(Hit::CopySignature)
        );
        assert!(
            hit_test_dir(
                l.legal_cards[0].left + 10.0,
                l.legal_cards[0].top + 10.0,
                0.0,
                LOGICAL_H,
                false
            ) == Some(Hit::Legal(0))
        );

        // RTL mirrored layout keeps cards, copy pills, and scrollbar non-overlapping and hit-testable.
        let r = compute_layout(true);
        assert!(r.hero_right.right < r.hero_left.left);
        assert!(r.ms_panel.right < r.social_cards[3].left);
        assert!(scrollbar_x(true) + SCROLLBAR_W < r.hero_right.left);
        for i in 0..6 {
            assert!(r.contact_copies[i].right < r.contact_emails[i].left);
            assert!(r.contact_copies[i].left >= r.contact_cards[i].left - 0.5);
        }
        assert!(
            hit_test_dir(
                r.copy_sig.left + 8.0,
                r.copy_sig.top + 8.0,
                0.0,
                LOGICAL_H,
                true
            ) == Some(Hit::CopySignature)
        );
        assert!(
            hit_test_dir(
                r.legal_cards[0].left + 10.0,
                r.legal_cards[0].top + 10.0,
                0.0,
                LOGICAL_H,
                true
            ) == Some(Hit::Legal(0))
        );
        assert!(
            hit_test_dir(scrollbar_x(true) + 4.0, 24.0, 0.0, LOGICAL_H, true)
                == Some(Hit::ScrollThumb)
        );
    }

    #[test]
    fn third_party_license_versions_stay_in_sync_with_cargo_lock() {
        let lock_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.lock");
        let lock = std::fs::read_to_string(&lock_path).expect("read Cargo.lock");
        let mut locked: Vec<(String, String)> = Vec::new();
        let mut cur_name: Option<String> = None;
        for line in lock.lines() {
            let trimmed = line.trim();
            if trimmed == "[[package]]" {
                cur_name = None;
            } else if let Some(val) = trimmed
                .strip_prefix("name = \"")
                .and_then(|s| s.strip_suffix('"'))
            {
                cur_name = Some(val.to_owned());
            } else if let Some(ver) = trimmed
                .strip_prefix("version = \"")
                .and_then(|s| s.strip_suffix('"'))
                && let Some(ref name) = cur_name
            {
                locked.push((name.clone(), ver.to_owned()));
            }
        }
        for entry in LICENSES.iter().filter(|e| e.url.is_some()) {
            let ver = entry.version.trim_start_matches('v');
            assert!(
                locked.iter().any(|(n, v)| n == entry.name && v == ver),
                "LICENSES entry {} {} does not match Cargo.lock",
                entry.name,
                entry.version
            );
        }
    }

    #[test]
    fn about_mouse_leave_releases_link_capture_without_interrupting_scrollbar_drag() {
        let mut st = State {
            hover: Some(Hit::SiteLink),
            pressed: Some(Hit::SiteLink),
            dragging: false,
            ..Default::default()
        };
        assert_eq!(clear_leave_state(&mut st), (true, true));
        assert!(st.hover.is_none() && st.pressed.is_none());

        let mut dragging = State {
            hover: Some(Hit::ScrollThumb),
            dragging: true,
            ..Default::default()
        };
        assert_eq!(clear_leave_state(&mut dragging), (false, false));
        assert!(dragging.dragging);
    }
}
