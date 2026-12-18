#![windows_subsystem = "windows"]

use std::{
    collections::VecDeque,
    sync::{
        Arc, Condvar, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use windows::{
    ApplicationModel::{Activation::ActivationKind, AppInstance},
    Win32::{
        Foundation::*,
        Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT},
        System::{
            Com::*, DataExchange::*, LibraryLoader::*, Memory::*, Ole::*, RemoteDesktop::*,
            Threading::*,
        },
        UI::{
            Accessibility::*, Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*,
            WindowsAndMessaging::*,
        },
    },
    core::{Interface, PCWSTR, w},
};

static DRAG_BUTTON_DOWN: AtomicBool = AtomicBool::new(false);

fn left_drag_in_progress() -> bool {
    if !DRAG_BUTTON_DOWN.load(Ordering::Relaxed) {
        return false;
    }
    // Self-heal if Windows ever drops an up event (e.g. UAC desktop switch).
    // Respect SM_SWAPBUTTON so left-handed users with swapped primary buttons keep drag suppression.
    // SAFETY: Read-only Win32 system metric and physical key-state queries.
    let primary_vk = unsafe {
        if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            VK_RBUTTON
        } else {
            VK_LBUTTON
        }
    };
    if unsafe { GetAsyncKeyState(i32::from(primary_vk.0)) } >= 0 {
        DRAG_BUTTON_DOWN.store(false, Ordering::Relaxed);
        return false;
    }
    true
}

#[windows::core::implement(IUIAutomationEventHandler)]
struct SelectionEvents;

impl IUIAutomationEventHandler_Impl for SelectionEvents_Impl {
    fn HandleAutomationEvent(
        &self,
        _: windows::core::Ref<IUIAutomationElement>,
        _: UIA_EVENT_ID,
    ) -> windows::core::Result<()> {
        if left_drag_in_progress() {
            return Ok(());
        }
        // SAFETY: GetForegroundWindow reads the current window identity only.
        enqueue(unsafe { GetForegroundWindow() }, false);
        Ok(())
    }
}

fn enqueue(source: HWND, allow_caret: bool) {
    if menu::ENABLED.load(std::sync::atomic::Ordering::Relaxed)
        && !source.is_invalid()
        && let Some(requests) = REQUESTS.get()
    {
        let _ = requests.try_send(Request::Selection {
            source: source.0 as isize,
            at: Instant::now(),
            allow_caret,
        });
    }
}

mod about;
mod accent_picker;
mod clipboard_history;
mod clipboard_picker;
mod i18n;
mod installer;
mod language_picker;
mod menu;
mod more_picker;
mod search_picker;
mod settings;
mod text;
mod theme_picker;
mod toolbar;
mod transform_picker;
mod translate_picker;
mod tray_menu;
mod ui_common;
mod wallpaper;

use toolbar::{Action, Surface};

const HOTKEY_EXIT: i32 = 1;
const HOTKEY_SHOW: i32 = 2;
const REFRESH: u32 = WM_APP + 1;
const ACTIVATE_EXISTING: u32 = WM_APP + 2;
pub(crate) const REQUEST_RESTART: u32 = WM_APP + 15;
pub(crate) const CLIPBOARD_CONFIG_SYNC: u32 = WM_APP + 23;
const WALLPAPER_UPDATED: u32 = WM_APP + 24;
const CLIPBOARD_CAPTURE_TIMER: usize = 9001;
const CLIPBOARD_EXPIRE_TIMER: usize = 9002;
const CLIPBOARD_CAPTURE_DEBOUNCE_MS: u32 = 45;
const CLIPBOARD_CAPTURE_RETRY_MS: u32 = 60;
const CLIPBOARD_CAPTURE_MAX_RETRIES: u8 = 3;
const MAX_AGE: Duration = Duration::from_millis(650);
const INSTANCE_MUTEX_NAME: PCWSTR = w!("Local\\Vellium.TextActions.SingleInstance");
const RESTORED_SEQ_VALID: u64 = 1 << 32;
static LAST_RESTORED_CLIPBOARD_SEQ: AtomicU64 = AtomicU64::new(0);
static CLIPBOARD_WRITE_GEN: AtomicU64 = AtomicU64::new(0);
static DELAYED_PASTE_CONSUMED: AtomicBool = AtomicBool::new(false);
static DELAYED_PASTE: Mutex<Option<DelayedPaste>> = Mutex::new(None);
static RESTART_PLAN: Mutex<Option<RestartPlan>> = Mutex::new(None);
static CLIP_FMT_HIST: OnceLock<u32> = OnceLock::new();
static CLIP_FMT_CLOUD: OnceLock<u32> = OnceLock::new();
static CLIP_FMT_EXCLUDE: OnceLock<u32> = OnceLock::new();
static CLIP_FMT_VIEWER_IGNORE: OnceLock<u32> = OnceLock::new();
static CLIP_FMT_CF_VIEWER_IGNORE: OnceLock<u32> = OnceLock::new();
static CLIP_FMT_MONITOR_IGNORE: OnceLock<u32> = OnceLock::new();
static CLIP_FMT_HTML: OnceLock<u32> = OnceLock::new();
static CLIP_FMT_RTF: OnceLock<u32> = OnceLock::new();

fn cached_clipboard_format(slot: &OnceLock<u32>, name: PCWSTR) -> u32 {
    if let Some(&id) = slot.get() {
        return id;
    }
    // SAFETY: RegisterClipboardFormatW returns a deterministic session-wide format ID for a constant name.
    let id = unsafe { RegisterClipboardFormatW(name) };
    if id != 0 {
        let _ = slot.set(id);
    }
    id
}

fn close_all_dialogs() {
    tray_menu::close();
    clipboard_picker::close();
    language_picker::close();
    search_picker::close();
    translate_picker::close();
    transform_picker::close();
    accent_picker::close();
    theme_picker::close();
    more_picker::close();
    about::close();
    settings::close();
}

unsafe fn alloc_wide_hglobal(text: &[u16]) -> Option<HGLOBAL> {
    let bytes = text.len().checked_add(1)?.checked_mul(size_of::<u16>())?;
    // SAFETY: Allocates one NUL-terminated UTF-16 GMEM_MOVEABLE block for SetClipboardData.
    unsafe {
        let block = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, bytes).ok()?;
        let output = GlobalLock(block).cast::<u16>();
        if output.is_null() {
            let _ = GlobalFree(Some(block));
            return None;
        }
        std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len());
        let _ = GlobalUnlock(block);
        Some(block)
    }
}

unsafe fn alloc_bytes_hglobal(bytes: &[u8]) -> Option<HGLOBAL> {
    if bytes.is_empty() {
        return None;
    }
    // SAFETY: Allocates one GMEM_MOVEABLE block matching the exact raw clipboard format byte length.
    unsafe {
        let block = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).ok()?;
        let output = GlobalLock(block).cast::<u8>();
        if output.is_null() {
            let _ = GlobalFree(Some(block));
            return None;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), output, bytes.len());
        let _ = GlobalUnlock(block);
        Some(block)
    }
}

struct RestartPlan {
    prev_pref: String,
}

pub(crate) fn request_language_restart(owner: HWND, prev_pref: String) {
    if let Ok(mut slot) = RESTART_PLAN.lock() {
        *slot = Some(RestartPlan { prev_pref });
    }
    if !owner.is_invalid() {
        // SAFETY: Posts a controlled language restart request to our owned main toolbar HWND.
        let _ = unsafe { PostMessageW(Some(owner), REQUEST_RESTART, WPARAM(0), LPARAM(0)) };
    }
}

struct DelayedPaste {
    text: Vec<u16>,
    generation: u64,
}

impl Drop for DelayedPaste {
    fn drop(&mut self) {
        self.text.fill(0);
        std::hint::black_box(&mut self.text);
    }
}

fn clear_delayed_paste() {
    if let Ok(mut slot) = DELAYED_PASTE.lock() {
        *slot = None;
    }
}

unsafe fn render_delayed_paste_format(format: u32) -> bool {
    if format != 13 {
        return false;
    }
    let text = match DELAYED_PASTE.lock() {
        Ok(guard) => match guard.as_ref() {
            Some(staged) if staged.generation == CLIPBOARD_WRITE_GEN.load(Ordering::Acquire) => {
                clipboard_history::ZeroizingUtf16::new(staged.text.clone())
            }
            _ => return false,
        },
        Err(_) => return false,
    };
    // SAFETY: Caller is inside WM_RENDERFORMAT or WM_RENDERALLFORMATS with the clipboard open.
    // Ownership of `block` transfers to Windows iff SetClipboardData succeeds.
    let rendered = unsafe {
        let Some(block) = alloc_wide_hglobal(text.as_slice()) else {
            return false;
        };
        if SetClipboardData(13, Some(HANDLE(block.0))).is_ok() {
            true
        } else {
            let _ = GlobalFree(Some(block));
            false
        }
    };
    if rendered {
        DELAYED_PASTE_CONSUMED.store(true, Ordering::Release);
    }
    rendered
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PasteWaitOutcome {
    Consumed,
    OwnershipLost,
    TimedOut,
}

fn wait_for_paste_consumption(
    max_wait: Duration,
    poll_step: Duration,
    mut is_consumed: impl FnMut() -> bool,
    mut ownership_lost: impl FnMut() -> bool,
    mut sleep: impl FnMut(Duration),
) -> PasteWaitOutcome {
    let mut waited = Duration::ZERO;
    while waited < max_wait {
        if is_consumed() {
            return PasteWaitOutcome::Consumed;
        }
        if ownership_lost() {
            return PasteWaitOutcome::OwnershipLost;
        }
        let step = poll_step.min(max_wait - waited);
        if step.is_zero() {
            break;
        }
        sleep(step);
        waited += step;
    }
    if is_consumed() {
        PasteWaitOutcome::Consumed
    } else if ownership_lost() {
        PasteWaitOutcome::OwnershipLost
    } else {
        PasteWaitOutcome::TimedOut
    }
}

struct InstanceGuard(HANDLE);

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: Closes the named session mutex handle created by this process.
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

fn acquire_single_instance(name: PCWSTR) -> Option<InstanceGuard> {
    // SAFETY: Creates or opens a session-scoped named mutex for single-instance enforcement.
    unsafe {
        match CreateMutexW(None, false, name) {
            Ok(handle) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    let _ = CloseHandle(handle);
                    return None;
                }
                Some(InstanceGuard(handle))
            }
            Err(err) => {
                // ERROR_ACCESS_DENIED indicates another (e.g. elevated) instance already owns the mutex.
                if err.code() == ERROR_ACCESS_DENIED.to_hresult() {
                    None
                } else {
                    Some(InstanceGuard(HANDLE::default()))
                }
            }
        }
    }
}

fn parse_restart_args<I, S>(args: I) -> (bool, Option<u32>)
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut restarted = false;
    let mut wait_pid = None;
    let mut iter = args.into_iter();
    while let Some(arg) = iter.next() {
        let s = arg.as_ref();
        if s.eq_ignore_ascii_case("--restarted") {
            restarted = true;
        } else if let Some(val) = s
            .strip_prefix("--wait-pid=")
            .or_else(|| s.strip_prefix("--WAIT-PID="))
        {
            if let Ok(pid) = val.parse::<u32>()
                && pid != 0
            {
                wait_pid = Some(pid);
            }
        } else if s.eq_ignore_ascii_case("--wait-pid")
            && let Some(next) = iter.next()
            && let Ok(pid) = next.as_ref().parse::<u32>()
            && pid != 0
        {
            wait_pid = Some(pid);
        }
    }
    (restarted, wait_pid)
}

fn wait_for_previous_process(pid: u32) {
    if pid == 0 || pid == std::process::id() {
        return;
    }
    // SAFETY: Synchronizes only on the exiting previous instance PID for up to 3 seconds.
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid)
            && !handle.is_invalid()
        {
            let _ = WaitForSingleObject(handle, 3000);
            let _ = CloseHandle(handle);
        }
    }
}

fn acquire_single_instance_for_startup(
    name: PCWSTR,
    restarted: bool,
    wait_pid: Option<u32>,
) -> Option<InstanceGuard> {
    if restarted {
        if let Some(pid) = wait_pid {
            wait_for_previous_process(pid);
        }
        for attempt in 0..30 {
            if let Some(guard) = acquire_single_instance(name) {
                return Some(guard);
            }
            if attempt + 1 < 30 {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        return None;
    }
    acquire_single_instance(name)
}

fn has_background_arg<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|arg| {
        let s = arg.as_ref();
        s.eq_ignore_ascii_case("--background")
            || s.eq_ignore_ascii_case("/background")
            || s.eq_ignore_ascii_case("--silent")
    })
}

fn started_in_background() -> bool {
    if has_background_arg(std::env::args().skip(1)) {
        return true;
    }
    if menu::is_msix_packaged()
        && let Ok(args) = AppInstance::GetActivatedEventArgs()
        && let Ok(kind) = args.Kind()
        && kind == ActivationKind::StartupTask
    {
        return true;
    }
    false
}

fn signal_existing_instance(background: bool) {
    if background {
        return;
    }
    // SAFETY: Finds only our own existing toolbar window and asks it to foreground Settings.
    unsafe {
        if let Ok(existing) = FindWindowW(w!("VelliumTextActionsToolbar"), None)
            && !existing.is_invalid()
        {
            let mut pid = 0_u32;
            GetWindowThreadProcessId(existing, Some(&mut pid));
            if pid != 0 {
                let _ = AllowSetForegroundWindow(pid);
            }
            let _ = PostMessageW(Some(existing), ACTIVATE_EXISTING, WPARAM(0), LPARAM(0));
        }
    }
}

#[derive(Clone)]
struct Selection {
    source: isize,
    at: Instant,
    anchor: POINT,
    bounds: RECT,
    text: Vec<u16>,
    editable: bool,
    protected: bool,
    edit_target: Option<Vec<i32>>,
}

enum Request {
    Selection {
        source: isize,
        at: Instant,
        allow_caret: bool,
    },
    Edit(Action, Selection, Instant),
    Replace(Selection, Vec<u16>, Instant),
    PasteText(Selection, clipboard_history::ZeroizingUtf16, Instant),
}

struct Mailbox {
    latest_selection: Option<(isize, Instant, bool)>,
    commands: VecDeque<Request>,
    closed: bool,
}

struct WorkerQueue {
    inner: Mutex<Mailbox>,
    wake: Condvar,
}

impl WorkerQueue {
    fn new() -> Self {
        Self {
            inner: Mutex::new(Mailbox {
                latest_selection: None,
                commands: VecDeque::with_capacity(8),
                closed: false,
            }),
            wake: Condvar::new(),
        }
    }

    fn try_send(&self, request: Request) -> std::result::Result<(), ()> {
        let Ok(mut state) = self.inner.lock() else {
            return Err(());
        };
        if state.closed {
            return Err(());
        }
        match request {
            Request::Selection {
                source,
                at,
                allow_caret,
            } => {
                // Coalesce noisy selection bursts to the freshest event so the final selection
                // is never dropped, while preserving allow_caret for the same foreground window
                // so a trailing EVENT_OBJECT_TEXTSELECTIONCHANGED never cancels double-click/hotkey.
                let merged_allow = match state.latest_selection {
                    Some((prev_source, _, prev_allow)) if prev_source == source => {
                        prev_allow || allow_caret
                    }
                    _ => allow_caret,
                };
                state.latest_selection = Some((source, at, merged_allow));
            }
            cmd => {
                if state.commands.len() >= 16 {
                    return Err(());
                }
                state.commands.push_back(cmd);
            }
        }
        self.wake.notify_one();
        Ok(())
    }

    fn recv(&self) -> Option<Request> {
        let mut state = self.inner.lock().ok()?;
        loop {
            if let Some(cmd) = state.commands.pop_front() {
                return Some(cmd);
            }
            if let Some((source, at, allow_caret)) = state.latest_selection.take() {
                return Some(Request::Selection {
                    source,
                    at,
                    allow_caret,
                });
            }
            if state.closed {
                return None;
            }
            state = self.wake.wait(state).ok()?;
        }
    }

    fn close(&self) {
        if let Ok(mut state) = self.inner.lock() {
            state.closed = true;
            state.latest_selection = None;
            state.commands.clear();
            self.wake.notify_all();
        }
    }
}

const DEFER_THEME: u32 = 1 << 0;
const DEFER_DISPLAY: u32 = 1 << 1;
const DEFER_REFRESH: u32 = 1 << 2;
const DEFER_DISMISS: u32 = 1 << 3;
const DEFER_TRAY_ICON: u32 = 1 << 4;
const DEFER_SHUTDOWN: u32 = 1 << 5;

#[derive(Default)]
struct DeferredMessages {
    flags: u32,
    tool_menu: Option<usize>,
    panel_choice: Option<(usize, isize)>,
}

static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
static REQUESTS: OnceLock<Arc<WorkerQueue>> = OnceLock::new();
// Outer Option distinguishes "already consumed by an earlier REFRESH" (None)
// from "worker explicitly reported selection cleared" (Some(None)).
static PENDING: Mutex<Option<Option<Selection>>> = Mutex::new(None);
thread_local! {
    static CLICK_START: std::cell::Cell<Option<POINT>> = const { std::cell::Cell::new(None) };
    static LAST_CLICK: std::cell::Cell<Option<Click>> = const { std::cell::Cell::new(None) };
    static ACTIVE: std::cell::RefCell<Surface> = const { std::cell::RefCell::new(Surface::new()) };
    static DEFERRED: std::cell::RefCell<DeferredMessages> =
        std::cell::RefCell::new(DeferredMessages::default());
    static CLIPBOARD_LISTENER_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static WTS_NOTIF_ACTIVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CLIPBOARD_RETRY_COUNT: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

unsafe fn sync_clipboard_listener(hwnd: HWND) {
    let want = clipboard_history::is_enabled();
    let active = CLIPBOARD_LISTENER_ACTIVE.with(std::cell::Cell::get);
    // SAFETY: Attaches or detaches the Win32 clipboard listener strictly on our main UI HWND.
    unsafe {
        if want && !active {
            if AddClipboardFormatListener(hwnd).is_ok() {
                CLIPBOARD_LISTENER_ACTIVE.with(|c| c.set(true));
            }
        } else if !want && active {
            let _ = RemoveClipboardFormatListener(hwnd);
            CLIPBOARD_LISTENER_ACTIVE.with(|c| c.set(false));
            let _ = KillTimer(Some(hwnd), CLIPBOARD_CAPTURE_TIMER);
            let _ = KillTimer(Some(hwnd), CLIPBOARD_EXPIRE_TIMER);
        }
    }
}

unsafe fn unregister_clipboard_and_session(hwnd: HWND) {
    // SAFETY: Detaches clipboard and WTS session listeners registered on our main UI HWND.
    unsafe {
        let _ = KillTimer(Some(hwnd), CLIPBOARD_CAPTURE_TIMER);
        let _ = KillTimer(Some(hwnd), CLIPBOARD_EXPIRE_TIMER);
        if CLIPBOARD_LISTENER_ACTIVE.with(|c| c.replace(false)) {
            let _ = RemoveClipboardFormatListener(hwnd);
        }
        if WTS_NOTIF_ACTIVE.with(|c| c.replace(false)) {
            let _ = WTSUnRegisterSessionNotification(hwnd);
        }
    }
}

unsafe fn reschedule_clipboard_expiry(hwnd: HWND) {
    // SAFETY: Arms at most one single-shot expiry timer on our main UI HWND (zero polling).
    unsafe {
        let _ = KillTimer(Some(hwnd), CLIPBOARD_EXPIRE_TIMER);
        if let Some(delay_ms) = clipboard_history::next_expiry_delay_ms() {
            let _ = SetTimer(Some(hwnd), CLIPBOARD_EXPIRE_TIMER, delay_ms, None);
        }
    }
}

fn defer_flag(flag: u32) {
    DEFERRED.with(|slot| {
        let mut state = slot.borrow_mut();
        if (flag & DEFER_DISMISS) != 0 {
            state.flags &= !DEFER_REFRESH;
        }
        if (flag & DEFER_REFRESH) != 0 {
            state.flags &= !DEFER_DISMISS;
        }
        state.flags |= flag;
    });
}

fn drain_deferred(hwnd: HWND) {
    for _ in 0..8 {
        let pending = DEFERRED.with(|slot| std::mem::take(&mut *slot.borrow_mut()));
        if pending.flags == 0 && pending.tool_menu.is_none() && pending.panel_choice.is_none() {
            return;
        }
        if (pending.flags & DEFER_SHUTDOWN) != 0 {
            ACTIVE.with(|active| {
                if let Ok(mut toolbar) = active.try_borrow_mut() {
                    toolbar.shutdown(hwnd);
                }
            });
            return;
        }
        // SAFETY: Check window liveness before draining deferred UI work.
        if !unsafe { IsWindow(Some(hwnd)).as_bool() } {
            DEFERRED.with(|slot| *slot.borrow_mut() = DeferredMessages::default());
            return;
        }
        if (pending.flags & DEFER_TRAY_ICON) != 0 {
            menu::refresh_tray_icon(hwnd);
        }
        if (pending.flags & DEFER_DISPLAY) != 0 {
            ACTIVE.with(|active| {
                if let Ok(mut toolbar) = active.try_borrow_mut() {
                    toolbar.reset_graphics(hwnd);
                } else {
                    defer_flag(DEFER_DISPLAY);
                }
            });
        } else if (pending.flags & DEFER_THEME) != 0 {
            ACTIVE.with(|active| {
                if let Ok(mut toolbar) = active.try_borrow_mut() {
                    toolbar.update_theme(hwnd);
                } else {
                    defer_flag(DEFER_THEME);
                }
            });
        }
        if (pending.flags & DEFER_REFRESH) != 0 {
            ACTIVE.with(|active| {
                if let Ok(mut toolbar) = active.try_borrow_mut() {
                    if let Some(selected) = PENDING.lock().ok().and_then(|mut slot| slot.take()) {
                        toolbar.refresh(hwnd, selected);
                    }
                } else {
                    defer_flag(DEFER_REFRESH);
                }
            });
        }
        if (pending.flags & DEFER_DISMISS) != 0 {
            ACTIVE.with(|active| {
                if let Ok(mut toolbar) = active.try_borrow_mut() {
                    toolbar.dismiss(hwnd);
                } else {
                    defer_flag(DEFER_DISMISS);
                }
            });
        }
        if let Some(kind) = pending.tool_menu {
            let selected = ACTIVE.with(|active| {
                let Ok(mut toolbar) = active.try_borrow_mut() else {
                    DEFERRED.with(|slot| slot.borrow_mut().tool_menu = Some(kind));
                    return None;
                };
                if toolbar.open_panel(hwnd, kind) {
                    None
                } else {
                    toolbar.take_for_menu(hwnd)
                }
            });
            if let Some(selection) = selected {
                menu::toolbar_menu(hwnd, kind, selection, None);
            }
        }
        if let Some((kind, choice_raw)) = pending.panel_choice {
            let choice = ACTIVE.with(|active| {
                if let Ok(mut toolbar) = active.try_borrow_mut() {
                    Some(toolbar.take_for_menu(hwnd))
                } else {
                    DEFERRED.with(|slot| slot.borrow_mut().panel_choice = Some((kind, choice_raw)));
                    None
                }
            });
            if let Some(Some(selection)) = choice {
                let chosen = (choice_raw != 0).then_some(choice_raw as usize);
                menu::toolbar_menu(hwnd, kind, selection, chosen);
            }
        }
    }
}

// All Win32 calls use handles from the current Windows session. The UI and COM
// worker own their respective resources; only integer window identities cross threads.
fn main() -> windows::core::Result<()> {
    if !menu::is_msix_packaged()
        && let Some((mode, initial_dir)) = installer::parse_cli_mode()
    {
        return installer::run(mode, initial_dir);
    }
    let (restarted, wait_pid) = parse_restart_args(std::env::args().skip(1));
    let background = !restarted && started_in_background();
    let Some(instance_guard) =
        acquire_single_instance_for_startup(INSTANCE_MUTEX_NAME, restarted, wait_pid)
    else {
        signal_existing_instance(background);
        return Ok(());
    };
    menu::load_settings();
    clipboard_history::load_config();
    menu::ensure_default_startup();
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let class = w!("VelliumTextActionsToolbar");
        let definition = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: class,
            hIcon: menu::app_icon_large().unwrap_or_default(),
            hIconSm: menu::app_icon_small().unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        if RegisterClassExW(&definition) == 0 {
            return Err(windows::core::Error::from_thread());
        }
        let popup = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP,
            class,
            w!("Vellium Text Actions"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(instance),
            None,
        )?;
        // Install OS hooks BEFORE spawning the UIA worker thread so any startup error cleans up
        // every owned handle without leaving a detached COM worker running into ExitProcess.
        let hook = SetWinEventHook(
            EVENT_OBJECT_TEXTSELECTIONCHANGED,
            EVENT_OBJECT_TEXTSELECTIONCHANGED,
            None,
            Some(on_selection),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        );
        if hook.is_invalid() {
            let err = windows::core::Error::from_thread();
            let _ = DestroyWindow(popup);
            return Err(err);
        }
        let mouse_hook = match SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), Some(instance), 0) {
            Ok(h) => h,
            Err(err) => {
                let _ = UnhookWinEvent(hook);
                let _ = DestroyWindow(popup);
                return Err(err);
            }
        };
        let queue = Arc::new(WorkerQueue::new());
        let _ = REQUESTS.set(Arc::clone(&queue));
        let target = popup.0 as isize;
        let worker_handle =
            match std::thread::Builder::new()
                .name("selection".into())
                .spawn(move || {
                    // The worker initializes and uses its own MTA; no COM object crosses threads.
                    resolve_events(target, &queue);
                }) {
                Ok(handle) => handle,
                Err(_) => {
                    let _ = UnhookWindowsHookEx(mouse_hook);
                    let _ = UnhookWinEvent(hook);
                    let _ = DestroyWindow(popup);
                    return Err(windows::core::Error::from_hresult(E_FAIL));
                }
            };
        // Include MOD_SHIFT on both global hotkeys so Ctrl+Alt+Shift+Q and Ctrl+Alt+Shift+Space
        // never collide with AltGr+Q ('@') or AltGr+Space on Turkish-Q, German, and other
        // international keyboard layouts.
        let _ = RegisterHotKey(
            Some(popup),
            HOTKEY_EXIT,
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            u32::from(b'Q'),
        );
        let show_hotkey_ok = RegisterHotKey(
            Some(popup),
            HOTKEY_SHOW,
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT,
            u32::from(VK_SPACE.0),
        )
        .is_ok();
        let _ = TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        if WTSRegisterSessionNotification(popup, NOTIFY_FOR_THIS_SESSION).is_ok() {
            WTS_NOTIF_ACTIVE.with(|c| c.set(true));
        }
        sync_clipboard_listener(popup);
        wallpaper::refresh_async(popup, WALLPAPER_UPDATED, 0);
        menu::notify_icon(popup, true);
        if !show_hotkey_ok && !background {
            menu::hotkey_conflict_notice(popup);
        }
        if !background {
            let _ = settings::open(popup);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            if settings::dispatch(&mut msg) {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = UnregisterHotKey(Some(popup), HOTKEY_EXIT);
        let _ = UnregisterHotKey(Some(popup), HOTKEY_SHOW);
        let _ = UnhookWindowsHookEx(mouse_hook);
        let _ = UnhookWinEvent(hook);
        if let Some(queue) = REQUESTS.get() {
            queue.close();
        }
        let _ = worker_handle.join();
        menu::wait_msix_startup_idle(Duration::from_secs(2));
        toolbar::shutdown_graphics_thread();
    }
    // Explicitly release the single-instance session mutex BEFORE spawning the restarted instance
    // so the new process acquires single-instance ownership cleanly without forced termination.
    drop(instance_guard);
    if let Some(plan) = RESTART_PLAN.lock().ok().and_then(|mut s| s.take()) {
        let relaunched = std::env::current_exe().ok().is_some_and(|exe| {
            std::process::Command::new(exe)
                .arg("--restarted")
                .arg(format!("--wait-pid={}", std::process::id()))
                .spawn()
                .is_ok()
        });
        if !relaunched {
            let _ = menu::save_language_preference(&plan.prev_pref);
            let title = menu::wide("Vellium Text Actions");
            let body = menu::wide(&i18n::t("toast-lang-restart-failed"));
            // SAFETY: Displays a standard Win32 notice only if controlled relaunch fails.
            unsafe {
                let _ = MessageBoxW(
                    None,
                    PCWSTR(body.as_ptr()),
                    PCWSTR(title.as_ptr()),
                    MB_OK | MB_ICONWARNING,
                );
            }
        }
    }
    Ok(())
}

extern "system" fn on_selection(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    // SAFETY: These read-only window queries run in the WinEvent callback.
    unsafe {
        if left_drag_in_progress() {
            return;
        }
        let foreground = GetForegroundWindow();
        if !hwnd.is_invalid()
            && !foreground.is_invalid()
            && GetAncestor(hwnd, GA_ROOT) == foreground
        {
            enqueue(foreground, false);
        }
    }
}

#[derive(Clone, Copy)]
struct Click {
    source: isize,
    point: POINT,
    timestamp: u32,
}

impl Click {
    fn follows(self, first: Self, max_ms: u32, width: u32, height: u32) -> bool {
        self.source == first.source
            && self.timestamp.wrapping_sub(first.timestamp) <= max_ms
            && self.point.x.abs_diff(first.point.x) <= width
            && self.point.y.abs_diff(first.point.y) <= height
    }
}

/// Resolves the physical `WH_MOUSE_LL` down/up messages for the user's primary mouse button,
/// honoring Windows' `SM_SWAPBUTTON` left-handed setting.
const fn primary_mouse_messages(swapped: bool) -> (usize, usize) {
    if swapped {
        (WM_RBUTTONDOWN as usize, WM_RBUTTONUP as usize)
    } else {
        (WM_LBUTTONDOWN as usize, WM_LBUTTONUP as usize)
    }
}

extern "system" fn on_mouse(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    // SAFETY: Windows supplies MSLLHOOKSTRUCT for HC_ACTION. The hook only
    // observes real primary-button releases and always forwards the message.
    unsafe {
        if code == HC_ACTION as i32
            && [
                WM_LBUTTONDOWN,
                WM_RBUTTONDOWN,
                WM_MBUTTONDOWN,
                WM_XBUTTONDOWN,
            ]
            .contains(&(message.0 as u32))
        {
            let point = (*(data.0 as *const MSLLHOOKSTRUCT)).pt;
            toolbar::dismiss_panel_outside(point);
        }
        let (primary_down, primary_up) =
            primary_mouse_messages(GetSystemMetrics(SM_SWAPBUTTON) != 0);
        if code == HC_ACTION as i32 && (message.0 == primary_down || message.0 == primary_up) {
            let click = &*(data.0 as *const MSLLHOOKSTRUCT);
            if message.0 == primary_up {
                DRAG_BUTTON_DOWN.store(false, Ordering::Relaxed);
            }
            if !menu::ENABLED.load(Ordering::Relaxed) {
                if message.0 == primary_up {
                    CLICK_START.with(|start| start.set(None));
                    LAST_CLICK.with(|last| last.set(None));
                }
                return CallNextHookEx(None, code, message, data);
            }
            if click.flags & LLMHF_INJECTED == 0 && message.0 == primary_down {
                let hit = WindowFromPoint(click.pt);
                let mut hit_pid = 0_u32;
                if !hit.is_invalid() {
                    GetWindowThreadProcessId(hit, Some(&mut hit_pid));
                }
                // Suppress selection events during drags in ANY external window, including
                // unfocused windows on dual monitors that Windows has not activated yet.
                if hit_pid != 0 && hit_pid != std::process::id() {
                    DRAG_BUTTON_DOWN.store(true, Ordering::Relaxed);
                }
                CLICK_START.with(|start| start.set(Some(click.pt)));
            } else if click.flags & LLMHF_INJECTED == 0
                && let Some(start_pt) = CLICK_START.with(|start| start.take())
            {
                let dragged = start_pt.x.abs_diff(click.pt.x)
                    > GetSystemMetrics(SM_CXDRAG).max(0) as u32
                    || start_pt.y.abs_diff(click.pt.y) > GetSystemMetrics(SM_CYDRAG).max(0) as u32;
                let source = GetForegroundWindow();
                let hit = WindowFromPoint(click.pt);
                if dragged {
                    LAST_CLICK.with(|last| last.set(None));
                    if !source.is_invalid() && GetAncestor(hit, GA_ROOT) == source {
                        enqueue(source, false);
                    }
                } else if !source.is_invalid() && GetAncestor(hit, GA_ROOT) == source {
                    let latest = Click {
                        source: source.0 as isize,
                        point: click.pt,
                        timestamp: click.time,
                    };
                    LAST_CLICK.with(|last| {
                        if last.get().is_some_and(|first| {
                            latest.follows(
                                first,
                                GetDoubleClickTime(),
                                (GetSystemMetrics(SM_CXDOUBLECLK).max(0) / 2) as u32,
                                (GetSystemMetrics(SM_CYDOUBLECLK).max(0) / 2) as u32,
                            )
                        }) {
                            last.set(None);
                            enqueue(source, true);
                        } else {
                            last.set(Some(latest));
                        }
                    });
                } else {
                    LAST_CLICK.with(|last| last.set(None));
                }
            }
        }
        CallNextHookEx(None, code, message, data)
    }
}

unsafe fn resolve_events(target: isize, queue: &WorkerQueue) {
    // SAFETY: COM is initialized and uninitialized on this worker thread.
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(automation) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)
        {
            if let Ok(settings) = automation.cast::<IUIAutomation2>() {
                let _ = settings.SetConnectionTimeout(150);
                let _ = settings.SetTransactionTimeout(200);
            }
            let listener: IUIAutomationEventHandler = SelectionEvents.into();
            let root = automation.GetRootElement().ok();
            let registered = root.as_ref().is_some_and(|root| {
                automation
                    .AddAutomationEventHandler(
                        UIA_Text_TextSelectionChangedEventId,
                        root,
                        TreeScope_Subtree,
                        None,
                        &listener,
                    )
                    .is_ok()
            });
            let mut last_caret_allow: Option<(isize, Instant)> = None;
            while let Some(request) = queue.recv() {
                let (source, at, allow_caret) = match request {
                    Request::Selection {
                        source,
                        at,
                        allow_caret,
                    } => (source, at, allow_caret),
                    Request::Edit(action, previous, clicked) => {
                        last_caret_allow = None;
                        if (!previous.protected || matches!(action, Action::Paste | Action::Delete))
                            && edit_is_current(&automation, &previous, clicked)
                        {
                            toolbar::send_edit(action, previous.source);
                        }
                        continue;
                    }
                    Request::Replace(previous, replacement, clicked) => {
                        last_caret_allow = None;
                        if !previous.protected {
                            replace_selected_text(
                                &automation,
                                &previous,
                                &replacement,
                                clicked,
                                HWND(target as _),
                            );
                        }
                        continue;
                    }
                    Request::PasteText(previous, text, clicked) => {
                        last_caret_allow = None;
                        if !previous.protected {
                            paste_history_text(
                                &automation,
                                &previous,
                                text.as_slice(),
                                clicked,
                                HWND(target as _),
                            );
                        }
                        continue;
                    }
                };
                if at.elapsed() > MAX_AGE || GetForegroundWindow().0 as isize != source {
                    continue;
                }
                let effective_allow_caret = resolve_effective_allow_caret(
                    allow_caret,
                    source,
                    &mut last_caret_allow,
                    Instant::now(),
                );
                let selection = query(&automation, source, at)
                    .ok()
                    .filter(|item| effective_allow_caret || !item.text.is_empty());
                if selection.as_ref().is_some_and(|item| !item.text.is_empty()) {
                    last_caret_allow = None;
                }
                if let Ok(mut slot) = PENDING.lock() {
                    *slot = Some(selection);
                }
                let target_hwnd = HWND(target as _);
                if PostMessageW(Some(target_hwnd), REFRESH, WPARAM(0), LPARAM(0)).is_err()
                    && !IsWindow(Some(target_hwnd)).as_bool()
                {
                    break;
                }
            }
            if registered && let Some(root) = &root {
                let _ = automation.RemoveAutomationEventHandler(
                    UIA_Text_TextSelectionChangedEventId,
                    root,
                    &listener,
                );
            }
        }
        CoUninitialize();
    }
}

enum ClipboardSnapshot {
    Empty,
    Text(Vec<u16>),
    ProtectedOrComplex,
}

impl Drop for ClipboardSnapshot {
    fn drop(&mut self) {
        if let Self::Text(text) = self {
            text.fill(0);
            std::hint::black_box(text);
        }
    }
}

fn should_fallback_copy_after_failed_replace(
    clipboard_checked: bool,
    preserve_existing_clipboard: bool,
    fallback_protected: bool,
) -> bool {
    if clipboard_checked {
        !preserve_existing_clipboard
    } else {
        !fallback_protected
    }
}

struct PreservedClipboardBlob {
    format: u32,
    bytes: Vec<u8>,
}

impl Drop for PreservedClipboardBlob {
    fn drop(&mut self) {
        for slot in &mut self.bytes {
            // SAFETY: Volatile zeroing scrubs preserved rich clipboard bytes before deallocation.
            unsafe {
                std::ptr::write_volatile(slot, 0);
            }
        }
        std::sync::atomic::compiler_fence(Ordering::SeqCst);
    }
}

struct RestorableClipboard {
    text: Vec<u16>,
    rich: Vec<PreservedClipboardBlob>,
}

impl Drop for RestorableClipboard {
    fn drop(&mut self) {
        for slot in &mut self.text {
            // SAFETY: Volatile zeroing scrubs preserved UTF-16 clipboard text before deallocation.
            unsafe {
                std::ptr::write_volatile(slot, 0);
            }
        }
        std::sync::atomic::compiler_fence(Ordering::SeqCst);
    }
}

enum HistoryClipboardSnapshot {
    Empty,
    Restorable(RestorableClipboard),
    ProtectedOrBinary,
}

fn paste_history_text(
    automation: &IUIAutomation,
    previous: &Selection,
    text: &[u16],
    clicked: Instant,
    hwnd: HWND,
) {
    if text.is_empty() || !edit_is_current(automation, previous, clicked) {
        return;
    }
    // SAFETY: Inspects existing clipboard atomically. Preserves password-manager entries,
    // images, files, and Office OLE objects untouched while allowing browser/IDE rich-text
    // clipboards (CF_UNICODETEXT + HTML/RTF) to be snapshotted and restored around Ctrl+V.
    let snapshot = unsafe { snapshot_clipboard_for_history_paste(hwnd) };
    match &snapshot {
        HistoryClipboardSnapshot::ProtectedOrBinary => {
            let single_line = !text.iter().any(|&u| u == 10 || u == 13 || u == 9);
            if single_line && text.len() <= 256 && toolbar::send_replacement(text, previous.source)
            {
                return;
            }
            // SAFETY: Notifies user rather than overwriting a protected or non-text clipboard item.
            unsafe {
                let _ = PostMessageW(Some(hwnd), menu::REPLACE_FEEDBACK, WPARAM(0), LPARAM(0));
            }
        }
        HistoryClipboardSnapshot::Empty | HistoryClipboardSnapshot::Restorable(_) => {
            let prior = match &snapshot {
                HistoryClipboardSnapshot::Restorable(saved) => Some(saved),
                _ => None,
            };
            // SAFETY: Stages privacy-tagged delayed paste, triggers Ctrl+V, and restores prior clipboard.
            let write = unsafe { stage_browser_paste(hwnd, text) };
            if write.copied && toolbar::send_edit(Action::Paste, previous.source) {
                if let Some(paste_gen) = write.delayed_gen {
                    let outcome = wait_for_paste_consumption(
                        Duration::from_millis(450),
                        Duration::from_millis(15),
                        || DELAYED_PASTE_CONSUMED.load(Ordering::Acquire),
                        || !still_owns_paste(hwnd, paste_gen),
                        std::thread::sleep,
                    );
                    if outcome == PasteWaitOutcome::Consumed {
                        std::thread::sleep(Duration::from_millis(45));
                    }
                    clear_delayed_paste();
                    if outcome != PasteWaitOutcome::OwnershipLost {
                        unsafe {
                            restore_rich_clipboard_for_generation(hwnd, paste_gen, prior);
                        }
                    }
                    return;
                } else if let Some(seq_after) = write.restore_seq {
                    std::thread::sleep(Duration::from_millis(160));
                    unsafe {
                        restore_rich_clipboard_if_unchanged(hwnd, seq_after, prior);
                    }
                    return;
                }
            }
            clear_delayed_paste();
            if let Some(paste_gen) = write.delayed_gen {
                unsafe {
                    restore_rich_clipboard_for_generation(hwnd, paste_gen, prior);
                }
            } else if let Some(seq_after) = write.restore_seq {
                unsafe {
                    restore_rich_clipboard_if_unchanged(hwnd, seq_after, prior);
                }
            }
        }
    }
}

fn replace_selected_text(
    automation: &IUIAutomation,
    previous: &Selection,
    replacement: &[u16],
    clicked: Instant,
    hwnd: HWND,
) {
    let mut copied = false;
    let mut preserve_existing_clipboard = false;
    let mut clipboard_checked = false;
    if edit_is_current(automation, previous, clicked) {
        if is_browser_window(previous.source) || replacement.len() > 256 {
            // Inspect clipboard atomically before mutating it: never clobber rich/non-text items
            // (HTML, RTF, Excel, images, files), oversized payloads, transiently locked clipboards,
            // or password-manager entries carrying monitor/history-exclusion formats.
            let snapshot = unsafe { snapshot_clipboard(hwnd) };
            clipboard_checked = true;
            match &snapshot {
                ClipboardSnapshot::ProtectedOrComplex => {
                    if toolbar::send_replacement(replacement, previous.source) {
                        return;
                    }
                    preserve_existing_clipboard = true;
                }
                ClipboardSnapshot::Empty | ClipboardSnapshot::Text(_) => {
                    let prior = match &snapshot {
                        ClipboardSnapshot::Text(prev_text) => Some(prev_text.as_slice()),
                        _ => None,
                    };
                    let write = unsafe { stage_browser_paste(hwnd, replacement) };
                    if write.copied {
                        if toolbar::send_edit(Action::Paste, previous.source) {
                            if let Some(paste_gen) = write.delayed_gen {
                                let outcome = wait_for_paste_consumption(
                                    Duration::from_millis(450),
                                    Duration::from_millis(15),
                                    || DELAYED_PASTE_CONSUMED.load(Ordering::Acquire),
                                    || !still_owns_paste(hwnd, paste_gen),
                                    std::thread::sleep,
                                );
                                if outcome == PasteWaitOutcome::Consumed {
                                    // Brief grace period so the browser finishes GlobalUnlock + CloseClipboard.
                                    std::thread::sleep(Duration::from_millis(45));
                                }
                                clear_delayed_paste();
                                if outcome == PasteWaitOutcome::TimedOut {
                                    // Target did not consume the delayed paste: replace the temporary
                                    // privacy-tagged entry directly with a clean user-visible copy
                                    // (restoring prior only if clean copy fails) without extra churn.
                                    copied = unsafe { copy(hwnd, replacement) };
                                    if !copied {
                                        unsafe {
                                            restore_clipboard_for_generation(
                                                hwnd, paste_gen, prior,
                                            );
                                        }
                                    }
                                    unsafe {
                                        let _ = PostMessageW(
                                            Some(hwnd),
                                            menu::REPLACE_FEEDBACK,
                                            WPARAM(usize::from(copied)),
                                            LPARAM(0),
                                        );
                                    }
                                    return;
                                }
                                if outcome != PasteWaitOutcome::OwnershipLost {
                                    unsafe {
                                        restore_clipboard_for_generation(hwnd, paste_gen, prior);
                                    }
                                }
                            } else if let Some(seq_after) = write.restore_seq {
                                std::thread::sleep(Duration::from_millis(160));
                                unsafe {
                                    restore_clipboard_if_unchanged(hwnd, seq_after, prior);
                                }
                            }
                            return;
                        } else {
                            // Paste dispatch failed: replace the temporary privacy-tagged entry with a
                            // clean user-visible copy (or restore prior clipboard if clean copy fails)
                            // so ExcludeClipboardContentFromMonitorProcessing is never left behind.
                            clear_delayed_paste();
                            copied = unsafe { copy(hwnd, replacement) };
                            if !copied {
                                if let Some(paste_gen) = write.delayed_gen {
                                    unsafe {
                                        restore_clipboard_for_generation(hwnd, paste_gen, prior);
                                    }
                                } else if let Some(seq_after) = write.restore_seq {
                                    unsafe {
                                        restore_clipboard_if_unchanged(hwnd, seq_after, prior);
                                    }
                                }
                            }
                            unsafe {
                                let _ = PostMessageW(
                                    Some(hwnd),
                                    menu::REPLACE_FEEDBACK,
                                    WPARAM(usize::from(copied)),
                                    LPARAM(0),
                                );
                            }
                            return;
                        }
                    }
                }
            }
        } else if toolbar::send_replacement(replacement, previous.source) {
            return;
        }
    }
    // SAFETY: Failed direct insertion falls back to copying the user-requested result unless
    // doing so would destroy non-text or password-manager clipboard content.
    unsafe {
        let fallback_protected = !clipboard_checked && clipboard_is_protected_or_complex(hwnd);
        if should_fallback_copy_after_failed_replace(
            clipboard_checked,
            preserve_existing_clipboard,
            fallback_protected,
        ) {
            copied |= !copied && copy(hwnd, replacement);
        }
        let _ = PostMessageW(
            Some(hwnd),
            menu::REPLACE_FEEDBACK,
            WPARAM(usize::from(copied)),
            LPARAM(0),
        );
    }
}

fn is_browser_window(source: isize) -> bool {
    let mut class = [0_u16; 64];
    // SAFETY: Read only the top-level HWND class into a fixed buffer.
    let len = unsafe { GetClassNameW(HWND(source as _), &mut class) };
    len > 0
        && matches!(
            String::from_utf16_lossy(&class[..len as usize]).as_str(),
            "Chrome_WidgetWin_1" | "MozillaWindowClass"
        )
}

fn edit_is_current(automation: &IUIAutomation, previous: &Selection, clicked: Instant) -> bool {
    // SAFETY: This runs on the initialized UI Automation worker.
    clicked.elapsed() <= MAX_AGE
        && unsafe { GetForegroundWindow().0 as isize } == previous.source
        && unsafe { query(automation, previous.source, Instant::now()) }.is_ok_and(|current| {
            current.editable
                && current.protected == previous.protected
                && current.text == previous.text
                && (current.text.is_empty()
                    || (current.anchor.x.abs_diff(previous.anchor.x) <= 2
                        && current.anchor.y.abs_diff(previous.anchor.y) <= 2))
                && previous.edit_target.is_some()
                && current.edit_target == previous.edit_target
                && clicked.elapsed() <= MAX_AGE
        })
}

unsafe fn query(
    automation: &IUIAutomation,
    source: isize,
    at: Instant,
) -> windows::core::Result<Selection> {
    // SAFETY: All interfaces are obtained and used in the initialized worker apartment.
    unsafe {
        let reject = || windows::core::Error::from_hresult(E_FAIL);
        let element = automation.GetFocusedElement()?;
        let mut foreground_pid = 0;
        GetWindowThreadProcessId(HWND(source as _), Some(&mut foreground_pid));
        if foreground_pid == 0 || element.CurrentProcessId()? as u32 != foreground_pid {
            return Err(reject());
        }
        if element.CurrentIsPassword()?.as_bool() {
            return protected_selection(&element, source, at);
        }
        let pattern = element.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)?;
        let selected = pattern.GetSelection()?;
        if selected.Length()? != 1 {
            return Err(reject());
        }
        let range = selected.GetElement(0)?;
        // Verify the enclosing element too, before reading any text.
        if range.GetEnclosingElement()?.CurrentIsPassword()?.as_bool() {
            return protected_selection(&element, source, at);
        }
        let text = range.GetText(16385)?;
        let editable = element
            .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
            .and_then(|value| value.CurrentIsReadOnly())
            .is_ok_and(|readonly| !readonly.as_bool())
            || range
                .GetAttributeValue(UIA_IsReadOnlyAttributeId)
                .is_ok_and(|value| toolbar::attribute_allows_editing(&value));
        let edit_target = editable.then(|| runtime_id(&element)).flatten();
        let text_kind = classify_selection_text(&text, edit_target.is_some());
        if text_kind == SelectionTextKind::Reject {
            return Err(reject());
        }
        let (anchor, bounds, stored_text) = if text_kind == SelectionTextKind::Caret {
            let (anchor, bounds) = caret_anchor(&element, &range)?;
            (anchor, bounds, Vec::new())
        } else {
            let (anchor, bounds) = range_anchor(&range)?;
            (anchor, bounds, text.to_vec())
        };
        Ok(Selection {
            source,
            at,
            anchor,
            bounds,
            text: stored_text,
            editable: edit_target.is_some(),
            protected: false,
            edit_target,
        })
    }
}

fn protected_selection(
    element: &IUIAutomationElement,
    source: isize,
    at: Instant,
) -> windows::core::Result<Selection> {
    // SAFETY: The password field is inspected only for control metadata and bounds.
    unsafe {
        if !element.CurrentIsEnabled()?.as_bool()
            || !element.CurrentHasKeyboardFocus()?.as_bool()
            || element.CurrentControlType()? != UIA_EditControlTypeId
            || element
                .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                .and_then(|pattern| pattern.CurrentIsReadOnly())
                .is_ok_and(|value| value.as_bool())
        {
            return Err(windows::core::Error::from_hresult(E_FAIL));
        }
        let edit_target =
            runtime_id(element).ok_or_else(|| windows::core::Error::from_hresult(E_FAIL))?;
        let (anchor, bounds) = field_anchor(element)?;
        Ok(Selection {
            source,
            at,
            anchor,
            bounds,
            text: Vec::new(),
            editable: true,
            protected: true,
            edit_target: Some(edit_target),
        })
    }
}

const CARET_ALLOW_GRACE: Duration = Duration::from_millis(250);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SelectionTextKind {
    Reject,
    Caret,
    Text,
}

fn classify_selection_text(raw: &[u16], editable: bool) -> SelectionTextKind {
    if raw.len() > 16384 || raw.contains(&0) {
        return SelectionTextKind::Reject;
    }
    if raw.is_empty() {
        return if editable {
            SelectionTextKind::Caret
        } else {
            SelectionTextKind::Reject
        };
    }
    if String::from_utf16_lossy(raw).trim().is_empty() {
        if editable {
            SelectionTextKind::Caret
        } else {
            SelectionTextKind::Reject
        }
    } else {
        SelectionTextKind::Text
    }
}

fn resolve_effective_allow_caret(
    allow_caret: bool,
    source: isize,
    last_caret_allow: &mut Option<(isize, Instant)>,
    now: Instant,
) -> bool {
    if allow_caret {
        *last_caret_allow = Some((source, now));
        true
    } else {
        last_caret_allow.is_some_and(|(prev_source, prev_at)| {
            prev_source == source && now.saturating_duration_since(prev_at) <= CARET_ALLOW_GRACE
        })
    }
}

fn is_tight_caret_rect(rect: RECT) -> bool {
    let width = i64::from(rect.right) - i64::from(rect.left);
    let height = i64::from(rect.bottom) - i64::from(rect.top);
    (0..=48).contains(&width) && height > 0
}

fn current_cursor_pos() -> Option<POINT> {
    let mut pt = POINT::default();
    // SAFETY: GetCursorPos is a thread-safe read-only screen pointer query.
    unsafe { GetCursorPos(&mut pt).is_ok().then_some(pt) }
}

fn field_anchor_near_cursor(bounds: RECT, cursor: Option<POINT>, rtl: bool) -> (POINT, RECT) {
    let mid_x = ((i64::from(bounds.left) + i64::from(bounds.right)) / 2) as i32;
    let (anchor_x, anchor_y) = if let Some(pt) = cursor
        && pt.x >= bounds.left.saturating_sub(32)
        && pt.x <= bounds.right.saturating_add(32)
        && pt.y >= bounds.top.saturating_sub(32)
        && pt.y <= bounds.bottom.saturating_add(32)
    {
        let x = pt.x.clamp(bounds.left, bounds.right);
        let y =
            pt.y.clamp(bounds.top, bounds.bottom)
                .saturating_sub(14)
                .max(bounds.top);
        (x, y)
    } else {
        let lead_x = if rtl {
            bounds.right.saturating_sub(28).max(mid_x)
        } else {
            bounds.left.saturating_add(28).min(mid_x)
        };
        (lead_x.clamp(bounds.left, bounds.right), bounds.top)
    };
    let caret_left = anchor_x.saturating_sub(2).max(bounds.left);
    let caret_right = anchor_x.saturating_add(2).min(bounds.right).max(caret_left);
    let caret_bottom = anchor_y
        .saturating_add(24)
        .min(bounds.bottom)
        .max(anchor_y.saturating_add(1));
    (
        POINT {
            x: anchor_x,
            y: anchor_y,
        },
        RECT {
            left: caret_left,
            top: anchor_y,
            right: caret_right,
            bottom: caret_bottom,
        },
    )
}

fn field_anchor(element: &IUIAutomationElement) -> windows::core::Result<(POINT, RECT)> {
    // SAFETY: Read only the element's bounds, never its value.
    let bounds = unsafe { element.CurrentBoundingRectangle()? };
    if bounds.right <= bounds.left || bounds.bottom <= bounds.top {
        return Err(windows::core::Error::from_hresult(E_FAIL));
    }
    Ok(field_anchor_near_cursor(
        bounds,
        current_cursor_pos(),
        i18n::is_rtl(),
    ))
}

fn caret_anchor(
    element: &IUIAutomationElement,
    range: &IUIAutomationTextRange,
) -> windows::core::Result<(POINT, RECT)> {
    // SAFETY: UIA objects are confined to the initialized selection worker.
    unsafe {
        let mut wide_line_bounds: Option<RECT> = None;
        if let Ok((pt, rect)) = range_anchor(range) {
            if is_tight_caret_rect(rect) {
                return Ok((pt, rect));
            }
            wide_line_bounds = Some(rect);
        }
        let mut active = windows::core::BOOL(0);
        if let Ok(pattern) =
            element.GetCurrentPatternAs::<IUIAutomationTextPattern2>(UIA_TextPattern2Id)
            && let Ok(caret) = pattern.GetCaretRange(&mut active)
            && active.as_bool()
            && let Ok((pt, rect)) = range_anchor(&caret)
        {
            if is_tight_caret_rect(rect) {
                return Ok((pt, rect));
            }
            wide_line_bounds.get_or_insert(rect);
        }
        if let Some(bounds) = wide_line_bounds
            && bounds.right > bounds.left
            && bounds.bottom > bounds.top
        {
            return Ok(field_anchor_near_cursor(
                bounds,
                current_cursor_pos(),
                i18n::is_rtl(),
            ));
        }
        field_anchor(element)
    }
}

fn runtime_id(element: &IUIAutomationElement) -> Option<Vec<i32>> {
    // SAFETY: UIA returns an owned SAFEARRAY of 32-bit integers. Bound the ID
    // before copying and destroy the array on all successful allocation paths.
    unsafe {
        let array = element.GetRuntimeId().ok()?;
        if array.is_null() {
            return None;
        }
        let read = || {
            if SafeArrayGetDim(array) != 1
                || SafeArrayGetElemsize(array) as usize != size_of::<i32>()
            {
                return None;
            }
            let low = SafeArrayGetLBound(array, 1).ok()?;
            let high = SafeArrayGetUBound(array, 1).ok()?;
            let length = i64::from(high) - i64::from(low) + 1;
            if !(1..=64).contains(&length) {
                return None;
            }
            (low..=high)
                .map(|index| {
                    let mut part = 0_i32;
                    SafeArrayGetElement(array, &index, (&mut part as *mut i32).cast()).ok()?;
                    Some(part)
                })
                .collect()
        };
        let result = read();
        let _ = SafeArrayDestroy(array);
        result
    }
}

fn range_anchor(range: &IUIAutomationTextRange) -> windows::core::Result<(POINT, RECT)> {
    // SAFETY: UIA transfers ownership of a one-dimensional SAFEARRAY of doubles.
    // Each visible segment supplies x, y, width, height in screen pixels.
    unsafe {
        let bounds = range.GetBoundingRectangles()?;
        if bounds.is_null() {
            return Err(windows::core::Error::from_hresult(E_FAIL));
        }
        let result = (|| {
            if SafeArrayGetDim(bounds) != 1
                || SafeArrayGetElemsize(bounds) as usize != size_of::<f64>()
            {
                return Err(windows::core::Error::from_hresult(E_FAIL));
            }
            let low = SafeArrayGetLBound(bounds, 1)?;
            let high = SafeArrayGetUBound(bounds, 1)?;
            if i64::from(high) - i64::from(low) < 3 {
                return Err(windows::core::Error::from_hresult(E_FAIL));
            }
            let mut values = [0.0_f64; 4];
            for (index, value) in (low..=low + 3).zip(&mut values) {
                SafeArrayGetElement(bounds, &index, (value as *mut f64).cast())?;
            }
            let [left, top, width, height] = values;
            if !values.iter().all(|value| value.is_finite()) || width < 0.0 || height <= 0.0 {
                return Err(windows::core::Error::from_hresult(E_FAIL));
            }
            let rect = RECT {
                left: left.floor() as i32,
                top: top.floor() as i32,
                right: (left + width).ceil() as i32,
                bottom: (top + height).ceil() as i32,
            };
            Ok((
                POINT {
                    x: (left + width / 2.0) as i32,
                    y: top as i32,
                },
                rect,
            ))
        })();
        let _ = SafeArrayDestroy(bounds);
        result
    }
}

extern "system" fn window_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: The window procedure handles only messages for the window we created.
    unsafe {
        match message {
            WM_NCHITTEST => {
                if let Some(hit) = ACTIVE.with(|active| {
                    active
                        .try_borrow()
                        .ok()
                        .and_then(|toolbar| toolbar.nchit(hwnd, lp))
                }) {
                    return hit;
                }
                DefWindowProcW(hwnd, message, wp, lp)
            }
            WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
            WM_HOTKEY if wp.0 == HOTKEY_SHOW as usize => {
                enqueue(GetForegroundWindow(), true);
                LRESULT(0)
            }
            WM_HOTKEY if wp.0 == HOTKEY_EXIT as usize => {
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_QUERYENDSESSION => LRESULT(1),
            WM_ENDSESSION if wp.0 != 0 => {
                if let Ok(mut slot) = RESTART_PLAN.lock() {
                    *slot = None;
                }
                DEFERRED.with(|slot| *slot.borrow_mut() = DeferredMessages::default());
                clipboard_history::clear_all();
                unregister_clipboard_and_session(hwnd);
                close_all_dialogs();
                ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.shutdown(hwnd);
                    } else {
                        defer_flag(DEFER_SHUTDOWN);
                    }
                });
                menu::notify_icon(hwnd, false);
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_WTSSESSION_CHANGE => {
                match wp.0 as u32 {
                    WTS_SESSION_LOCK
                    | WTS_SESSION_LOGOFF
                    | WTS_CONSOLE_DISCONNECT
                    | WTS_REMOTE_DISCONNECT => {
                        if clipboard_history::handle_session_lock_or_sleep() {
                            let _ = KillTimer(Some(hwnd), CLIPBOARD_CAPTURE_TIMER);
                            let _ = KillTimer(Some(hwnd), CLIPBOARD_EXPIRE_TIMER);
                            CLIPBOARD_RETRY_COUNT.with(|c| c.set(0));
                            clipboard_picker::invalidate();
                        }
                    }
                    WTS_SESSION_UNLOCK => {
                        let _ = clipboard_history::sweep_expired_now();
                        reschedule_clipboard_expiry(hwnd);
                        clipboard_picker::invalidate();
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_POWERBROADCAST => {
                match wp.0 as u32 {
                    PBT_APMSUSPEND => {
                        if clipboard_history::handle_session_lock_or_sleep() {
                            let _ = KillTimer(Some(hwnd), CLIPBOARD_CAPTURE_TIMER);
                            let _ = KillTimer(Some(hwnd), CLIPBOARD_EXPIRE_TIMER);
                            CLIPBOARD_RETRY_COUNT.with(|c| c.set(0));
                            clipboard_picker::invalidate();
                        }
                    }
                    PBT_APMRESUMEAUTOMATIC => {
                        let _ = clipboard_history::sweep_expired_now();
                        reschedule_clipboard_expiry(hwnd);
                        clipboard_picker::invalidate();
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_CLIPBOARDUPDATE => {
                if clipboard_history::is_enabled() {
                    CLIPBOARD_RETRY_COUNT.with(|c| c.set(0));
                    let _ = SetTimer(
                        Some(hwnd),
                        CLIPBOARD_CAPTURE_TIMER,
                        CLIPBOARD_CAPTURE_DEBOUNCE_MS,
                        None,
                    );
                }
                LRESULT(0)
            }
            CLIPBOARD_CONFIG_SYNC => {
                sync_clipboard_listener(hwnd);
                reschedule_clipboard_expiry(hwnd);
                LRESULT(0)
            }
            WALLPAPER_UPDATED => {
                if menu::active_theme() == menu::ThemePreset::Wallpaper {
                    let ran = ACTIVE.with(|active| {
                        if let Ok(mut toolbar) = active.try_borrow_mut() {
                            toolbar.update_theme(hwnd);
                            true
                        } else {
                            defer_flag(DEFER_THEME);
                            false
                        }
                    });
                    if ran {
                        drain_deferred(hwnd);
                    }
                }
                settings::refresh_wallpaper_visuals();
                theme_picker::invalidate();
                LRESULT(0)
            }
            REQUEST_RESTART => {
                close_all_dialogs();
                let _ = DestroyWindow(hwnd);
                LRESULT(0)
            }
            WM_RENDERFORMAT => {
                let _ = render_delayed_paste_format(wp.0 as u32);
                LRESULT(0)
            }
            WM_RENDERALLFORMATS => {
                if OpenClipboard(Some(hwnd)).is_ok() {
                    let _ = render_delayed_paste_format(13);
                    let _ = CloseClipboard();
                }
                clear_delayed_paste();
                LRESULT(0)
            }
            WM_DESTROYCLIPBOARD => {
                clear_delayed_paste();
                LRESULT(0)
            }
            WM_DESTROY => {
                clear_delayed_paste();
                clipboard_history::clear_all();
                unregister_clipboard_and_session(hwnd);
                DEFERRED.with(|slot| *slot.borrow_mut() = DeferredMessages::default());
                if let Some(queue) = REQUESTS.get() {
                    queue.close();
                }
                close_all_dialogs();
                ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.shutdown(hwnd);
                    } else {
                        defer_flag(DEFER_SHUTDOWN);
                    }
                });
                menu::notify_icon(hwnd, false);
                menu::release_icon();
                PostQuitMessage(0);
                LRESULT(0)
            }
            ACTIVATE_EXISTING => {
                let _ = settings::open(hwnd);
                let ran = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.update_theme(hwnd);
                        true
                    } else {
                        defer_flag(DEFER_THEME);
                        false
                    }
                });
                if ran {
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            registered
                if TASKBAR_CREATED
                    .get()
                    .is_some_and(|id| *id != 0 && *id == registered) =>
            {
                menu::notify_icon(hwnd, true);
                LRESULT(0)
            }
            menu::TRAY_EVENT if matches!(lp.0 as u32, WM_LBUTTONUP | WM_LBUTTONDBLCLK) => {
                tray_menu::close();
                let _ = settings::open(hwnd);
                let ran = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.update_theme(hwnd);
                        true
                    } else {
                        defer_flag(DEFER_THEME);
                        false
                    }
                });
                if ran {
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            menu::TRAY_EVENT if matches!(lp.0 as u32, WM_RBUTTONUP | WM_CONTEXTMENU) => {
                tray_menu::toggle(hwnd);
                LRESULT(0)
            }
            tray_menu::TRAY_CMD => {
                match wp.0 {
                    tray_menu::CMD_SETTINGS => {
                        let _ = settings::open(hwnd);
                        let ran = ACTIVE.with(|active| {
                            if let Ok(mut toolbar) = active.try_borrow_mut() {
                                toolbar.update_theme(hwnd);
                                true
                            } else {
                                defer_flag(DEFER_THEME);
                                false
                            }
                        });
                        if ran {
                            drain_deferred(hwnd);
                        }
                    }
                    tray_menu::CMD_TOGGLE_ENABLED => {
                        menu::set_enabled(hwnd, !menu::is_enabled());
                        if !menu::is_enabled() {
                            let ran = ACTIVE.with(|active| {
                                if let Ok(mut toolbar) = active.try_borrow_mut() {
                                    toolbar.dismiss(hwnd);
                                    true
                                } else {
                                    defer_flag(DEFER_DISMISS);
                                    false
                                }
                            });
                            if ran {
                                drain_deferred(hwnd);
                            }
                        }
                    }
                    tray_menu::CMD_TOGGLE_STARTUP => {
                        menu::toggle_startup_async(
                            hwnd,
                            hwnd,
                            tray_menu::TRAY_STARTUP_SYNC,
                            menu::has_startup_entry(),
                        );
                        settings::sync_startup();
                    }
                    tray_menu::CMD_ABOUT => {
                        about::open(hwnd);
                    }
                    tray_menu::CMD_EXIT => {
                        let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            tray_menu::TRAY_STARTUP_SYNC => {
                settings::sync_startup();
                if wp.0 != 0 {
                    menu::open_windows_startup_settings(hwnd);
                }
                LRESULT(0)
            }
            menu::REPLACE_FEEDBACK => {
                menu::replacement_feedback(hwnd, wp.0 != 0);
                LRESULT(0)
            }
            toolbar::PANEL_DISMISS => {
                let ran = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.dismiss(hwnd);
                        true
                    } else {
                        defer_flag(DEFER_DISMISS);
                        false
                    }
                });
                if ran {
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            toolbar::PANEL_CHOICE => {
                let choice = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        Some(toolbar.take_for_menu(hwnd))
                    } else {
                        DEFERRED.with(|slot| slot.borrow_mut().panel_choice = Some((wp.0, lp.0)));
                        None
                    }
                });
                if let Some(inner) = choice {
                    if let Some(selection) = inner {
                        let chosen = (lp.0 != 0).then_some(lp.0 as usize);
                        menu::toolbar_menu(hwnd, wp.0, selection, chosen);
                    }
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            menu::TOOL_MENU => {
                let (ran, selected) = ACTIVE.with(|active| {
                    let Ok(mut toolbar) = active.try_borrow_mut() else {
                        DEFERRED.with(|slot| slot.borrow_mut().tool_menu = Some(wp.0));
                        return (false, None);
                    };
                    if toolbar.open_panel(hwnd, wp.0) {
                        (true, None)
                    } else {
                        (true, toolbar.take_for_menu(hwnd))
                    }
                });
                if let Some(selection) = selected {
                    menu::toolbar_menu(hwnd, wp.0, selection, None);
                }
                if ran {
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            REFRESH => {
                let ran = ACTIVE.with(|active| {
                    let Ok(mut toolbar) = active.try_borrow_mut() else {
                        defer_flag(DEFER_REFRESH);
                        return false;
                    };
                    if let Some(selected) = PENDING.lock().ok().and_then(|mut slot| slot.take()) {
                        toolbar.refresh(hwnd, selected);
                    }
                    true
                });
                if ran {
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == CLIPBOARD_CAPTURE_TIMER => {
                let _ = KillTimer(Some(hwnd), CLIPBOARD_CAPTURE_TIMER);
                match clipboard_history::capture_current_clipboard(hwnd) {
                    clipboard_history::CaptureOutcome::RetryBusy => {
                        let attempt = CLIPBOARD_RETRY_COUNT.with(|c| {
                            let next = c.get().saturating_add(1);
                            c.set(next);
                            next
                        });
                        if attempt <= CLIPBOARD_CAPTURE_MAX_RETRIES {
                            let _ = SetTimer(
                                Some(hwnd),
                                CLIPBOARD_CAPTURE_TIMER,
                                CLIPBOARD_CAPTURE_RETRY_MS,
                                None,
                            );
                        }
                    }
                    clipboard_history::CaptureOutcome::Captured => {
                        CLIPBOARD_RETRY_COUNT.with(|c| c.set(0));
                        reschedule_clipboard_expiry(hwnd);
                        clipboard_picker::invalidate();
                    }
                    clipboard_history::CaptureOutcome::Skipped => {
                        CLIPBOARD_RETRY_COUNT.with(|c| c.set(0));
                    }
                }
                LRESULT(0)
            }
            WM_TIMER if wp.0 == CLIPBOARD_EXPIRE_TIMER => {
                let _ = KillTimer(Some(hwnd), CLIPBOARD_EXPIRE_TIMER);
                if clipboard_history::sweep_expired_now() {
                    clipboard_picker::invalidate();
                }
                reschedule_clipboard_expiry(hwnd);
                LRESULT(0)
            }
            WM_TIMER => {
                let ran = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.tick(hwnd, wp.0);
                        true
                    } else {
                        false
                    }
                });
                if ran {
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            WM_MOUSEMOVE | WM_MOUSELEAVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
                let ran = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.pointer(hwnd, message, lp);
                        true
                    } else {
                        false
                    }
                });
                if ran {
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            WM_PAINT => {
                let painted = ACTIVE.with(|active| {
                    if let Ok(surface) = active.try_borrow() {
                        surface.paint(hwnd);
                        true
                    } else {
                        false
                    }
                });
                if !painted {
                    // Always validate the update region on re-entrant WM_PAINT so Windows never
                    // spins infinitely re-delivering WM_PAINT.
                    let mut ps = PAINTSTRUCT::default();
                    let _ = BeginPaint(hwnd, &mut ps);
                    let _ = EndPaint(hwnd, &ps);
                }
                LRESULT(0)
            }
            WM_ERASEBKGND => LRESULT(1),
            WM_DISPLAYCHANGE => {
                let ran = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.reset_graphics(hwnd);
                        true
                    } else {
                        defer_flag(DEFER_DISPLAY | DEFER_TRAY_ICON);
                        false
                    }
                });
                if ran {
                    menu::refresh_tray_icon(hwnd);
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE | WM_DWMCOMPOSITIONCHANGED => {
                ui_common::refresh_high_contrast_cache();
                menu::refresh_system_theme_cache();
                toolbar::glass::refresh_transparency_cache();
                if message == WM_SETTINGCHANGE && wp.0 == SPI_SETDESKWALLPAPER.0 as usize {
                    wallpaper::refresh_async(hwnd, WALLPAPER_UPDATED, 1200);
                }
                let ran = ACTIVE.with(|active| {
                    if let Ok(mut toolbar) = active.try_borrow_mut() {
                        toolbar.update_theme(hwnd);
                        true
                    } else {
                        defer_flag(DEFER_TRAY_ICON | DEFER_THEME);
                        false
                    }
                });
                if ran {
                    // Invoke Shell_NotifyIconW outside ACTIVE borrow so sent messages cannot re-enter ACTIVE.
                    menu::refresh_tray_icon(hwnd);
                    drain_deferred(hwnd);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wp, lp),
        }
    }
}

fn clipboard_formats_are_plain_text(
    formats: &[u32],
    is_own_restored: bool,
    hist_fmt: u32,
    cloud_fmt: u32,
) -> bool {
    const CF_TEXT: u32 = 1;
    const CF_OEMTEXT: u32 = 7;
    const CF_UNICODETEXT: u32 = 13;
    const CF_LOCALE: u32 = 16;
    let mut has_unicode = false;
    for &fmt in formats {
        if fmt == CF_UNICODETEXT {
            has_unicode = true;
        } else if matches!(fmt, CF_TEXT | CF_OEMTEXT | CF_LOCALE)
            || (is_own_restored
                && ((hist_fmt != 0 && fmt == hist_fmt) || (cloud_fmt != 0 && fmt == cloud_fmt)))
        {
            continue;
        } else {
            return false;
        }
    }
    has_unicode
}

enum OpenClipboardClass {
    Empty,
    PlainText(HGLOBAL, usize),
    ProtectedOrComplex,
}

unsafe fn classify_open_clipboard() -> OpenClipboardClass {
    // SAFETY: Caller holds OpenClipboard and will release it with CloseClipboard.
    unsafe {
        if CountClipboardFormats() == 0 {
            return OpenClipboardClass::Empty;
        }
        // Defense-in-depth: never read or overwrite a known password manager's clipboard even
        // when it omits ExcludeClipboardContentFromMonitorProcessing / CanIncludeInClipboardHistory.
        if clipboard_history::clipboard_owner_is_blocked() {
            return OpenClipboardClass::ProtectedOrComplex;
        }
        let cur_seq = GetClipboardSequenceNumber();
        let is_own_restored = LAST_RESTORED_CLIPBOARD_SEQ.load(Ordering::Relaxed)
            == (u64::from(cur_seq) | RESTORED_SEQ_VALID);
        let hist_fmt = cached_clipboard_format(&CLIP_FMT_HIST, w!("CanIncludeInClipboardHistory"));
        let cloud_fmt = cached_clipboard_format(&CLIP_FMT_CLOUD, w!("CanUploadToCloudClipboard"));
        let mut formats = Vec::with_capacity(8);
        let mut fmt = 0_u32;
        loop {
            SetLastError(ERROR_SUCCESS);
            fmt = EnumClipboardFormats(fmt);
            if fmt == 0 {
                if GetLastError() != ERROR_SUCCESS {
                    return OpenClipboardClass::ProtectedOrComplex;
                }
                break;
            }
            if formats.len() >= 128 {
                return OpenClipboardClass::ProtectedOrComplex;
            }
            formats.push(fmt);
        }
        if !clipboard_formats_are_plain_text(&formats, is_own_restored, hist_fmt, cloud_fmt) {
            return OpenClipboardClass::ProtectedOrComplex;
        }
        let Ok(handle) = GetClipboardData(13) else {
            return OpenClipboardClass::ProtectedOrComplex;
        };
        let mem = HGLOBAL(handle.0);
        let total_units = GlobalSize(mem) / size_of::<u16>();
        if total_units == 0 || total_units > 2_097_152 {
            return OpenClipboardClass::ProtectedOrComplex;
        }
        OpenClipboardClass::PlainText(mem, total_units)
    }
}

unsafe fn clipboard_is_protected_or_complex(hwnd: HWND) -> bool {
    if clipboard_history::clipboard_owner_is_blocked() {
        return true;
    }
    // SAFETY: Inspects clipboard formats under one OpenClipboard lock without copying payload bytes.
    unsafe {
        let owner = IsWindow(Some(hwnd)).as_bool().then_some(hwnd);
        if OpenClipboard(owner).is_err() {
            return true;
        }
        let protected = matches!(
            classify_open_clipboard(),
            OpenClipboardClass::ProtectedOrComplex
        );
        let _ = CloseClipboard();
        protected
    }
}

unsafe fn read_locked_unicode_text(mem: HGLOBAL, total_units: usize) -> Option<Vec<u16>> {
    // SAFETY: Caller holds OpenClipboard and verified `total_units` fits within GlobalSize(mem).
    unsafe {
        let ptr = GlobalLock(mem).cast::<u16>();
        if ptr.is_null() {
            return None;
        }
        let slice = std::slice::from_raw_parts(ptr, total_units);
        let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
        let mut owned = slice[..len].to_vec();
        let _ = GlobalUnlock(mem);
        // Never split a trailing UTF-16 high surrogate.
        if owned
            .last()
            .is_some_and(|&u| (0xD800..=0xDBFF).contains(&u))
        {
            owned.pop();
        }
        Some(owned)
    }
}

unsafe fn snapshot_clipboard(hwnd: HWND) -> ClipboardSnapshot {
    if clipboard_history::clipboard_owner_is_blocked() {
        return ClipboardSnapshot::ProtectedOrComplex;
    }
    // SAFETY: Acquires the clipboard lock once and enumerates every present format so rich/Office/
    // HTML/RTF/image/file payloads and password-manager entries (ExcludeClipboardContentFromMonitorProcessing,
    // Clipboard Viewer Ignore, CanIncludeInClipboardHistory) are never read or overwritten.
    unsafe {
        let owner = IsWindow(Some(hwnd)).as_bool().then_some(hwnd);
        if OpenClipboard(owner).is_err() {
            return ClipboardSnapshot::ProtectedOrComplex;
        }
        let result = match classify_open_clipboard() {
            OpenClipboardClass::Empty => ClipboardSnapshot::Empty,
            OpenClipboardClass::ProtectedOrComplex => ClipboardSnapshot::ProtectedOrComplex,
            OpenClipboardClass::PlainText(mem, total_units) => {
                match read_locked_unicode_text(mem, total_units) {
                    Some(owned) => ClipboardSnapshot::Text(owned),
                    None => ClipboardSnapshot::ProtectedOrComplex,
                }
            }
        };
        let _ = CloseClipboard();
        result
    }
}

fn is_protected_standard_clipboard_format(fmt: u32) -> bool {
    matches!(
        fmt,
        2 | 3 | 4 | 5 | 6 | 8 | 9 | 10 | 11 | 12 | 14 | 15 | 17 | 0x80..=0x8E | 0x0200..=0x03FF
    )
}

fn is_protected_registered_format_name(lower_name: &str) -> bool {
    matches!(
        lower_name,
        "excludeclipboardcontentfrommonitorprocessing"
            | "clipboard viewer ignore"
            | "cf_clipboard_viewer_ignore"
            | "clipboardmonitorignore"
            | "png"
            | "jfif"
            | "jpeg"
            | "gif"
            | "dib"
            | "image/png"
            | "image/jpeg"
            | "image/webp"
            | "image/bmp"
            | "image/gif"
            | "image/svg+xml"
            | "filedrop"
            | "filename"
            | "filenamew"
            | "filegroupdescriptor"
            | "filegroupdescriptorw"
            | "filecontents"
            | "shell idlist array"
            | "preferred dropeffect"
            | "performed dropeffect"
            | "embed source"
            | "embedded object"
            | "object descriptor"
            | "link source"
            | "link source descriptor"
            | "biff12"
            | "biff8"
            | "biff5"
            | "xml spreadsheet"
            | "art::gvml clipboard format"
    )
}

#[derive(Clone, Copy, Default)]
struct ClipboardPrivacyFlags {
    is_own_restored: bool,
    has_exclude_fmt: bool,
    has_hist_flag: bool,
    hist_dword: Option<u32>,
    has_cloud_flag: bool,
    cloud_dword: Option<u32>,
}

fn history_paste_formats_allow_stage(
    formats: &[u32],
    registered_names_lower: &[&str],
    privacy: ClipboardPrivacyFlags,
) -> bool {
    if privacy.has_exclude_fmt {
        return false;
    }
    if !privacy.is_own_restored
        && !clipboard_history::privacy_flags_allow_capture(
            false,
            privacy.has_hist_flag,
            privacy.hist_dword,
            privacy.has_cloud_flag,
            privacy.cloud_dword,
        )
    {
        return false;
    }
    let mut has_unicode = false;
    for &fmt in formats {
        if fmt == 13 {
            has_unicode = true;
        } else if is_protected_standard_clipboard_format(fmt) {
            return false;
        }
    }
    if !has_unicode {
        return false;
    }
    !registered_names_lower
        .iter()
        .any(|&name| is_protected_registered_format_name(name))
}

unsafe fn read_clipboard_dword_flag_open(fmt: u32) -> Option<u32> {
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

unsafe fn read_clipboard_blob_open(fmt: u32, max_bytes: usize) -> Option<Vec<u8>> {
    // SAFETY: Caller holds OpenClipboard; copies bounded raw format bytes for safe restore.
    unsafe {
        let handle = GetClipboardData(fmt).ok()?;
        let mem = HGLOBAL(handle.0);
        let size = GlobalSize(mem);
        if size == 0 || size > max_bytes {
            return None;
        }
        let ptr = GlobalLock(mem).cast::<u8>();
        if ptr.is_null() {
            return None;
        }
        let owned = std::slice::from_raw_parts(ptr, size).to_vec();
        let _ = GlobalUnlock(mem);
        Some(owned)
    }
}

unsafe fn snapshot_clipboard_for_history_paste(hwnd: HWND) -> HistoryClipboardSnapshot {
    const MAX_PRESERVED_RICH_BYTES: usize = 1_048_576;
    // Never touch a password manager's clipboard before even opening it.
    if clipboard_history::clipboard_owner_is_blocked() {
        return HistoryClipboardSnapshot::ProtectedOrBinary;
    }
    // SAFETY: Single atomic OpenClipboard lock. Evaluates all privacy and binary/OLE exclusions
    // BEFORE reading any CF_UNICODETEXT or HTML/RTF payload.
    unsafe {
        let owner = IsWindow(Some(hwnd)).as_bool().then_some(hwnd);
        if OpenClipboard(owner).is_err() {
            return HistoryClipboardSnapshot::ProtectedOrBinary;
        }
        let result = (|| -> HistoryClipboardSnapshot {
            if CountClipboardFormats() == 0 {
                return HistoryClipboardSnapshot::Empty;
            }
            // Re-verify owner denylist INSIDE OpenClipboard to close pre-lock TOCTOU window.
            if clipboard_history::clipboard_owner_is_blocked() {
                return HistoryClipboardSnapshot::ProtectedOrBinary;
            }
            let cur_seq = GetClipboardSequenceNumber();
            let is_own_restored = LAST_RESTORED_CLIPBOARD_SEQ.load(Ordering::Relaxed)
                == (u64::from(cur_seq) | RESTORED_SEQ_VALID);
            let excl_fmt = cached_clipboard_format(
                &CLIP_FMT_EXCLUDE,
                w!("ExcludeClipboardContentFromMonitorProcessing"),
            );
            let hist_fmt =
                cached_clipboard_format(&CLIP_FMT_HIST, w!("CanIncludeInClipboardHistory"));
            let cloud_fmt =
                cached_clipboard_format(&CLIP_FMT_CLOUD, w!("CanUploadToCloudClipboard"));
            let viewer_ign =
                cached_clipboard_format(&CLIP_FMT_VIEWER_IGNORE, w!("Clipboard Viewer Ignore"));
            let cf_viewer_ign = cached_clipboard_format(
                &CLIP_FMT_CF_VIEWER_IGNORE,
                w!("CF_CLIPBOARD_VIEWER_IGNORE"),
            );
            let mon_ign =
                cached_clipboard_format(&CLIP_FMT_MONITOR_IGNORE, w!("ClipboardMonitorIgnore"));
            let html_fmt = cached_clipboard_format(&CLIP_FMT_HTML, w!("HTML Format"));
            let rtf_fmt = cached_clipboard_format(&CLIP_FMT_RTF, w!("Rich Text Format"));

            let mut formats = Vec::with_capacity(12);
            let mut reg_names: Vec<String> = Vec::new();
            let mut has_exclude = false;
            let mut has_hist_flag = false;
            let mut has_cloud_flag = false;
            let mut has_html = false;
            let mut has_rtf = false;
            let mut fmt = 0_u32;
            loop {
                SetLastError(ERROR_SUCCESS);
                fmt = EnumClipboardFormats(fmt);
                if fmt == 0 {
                    if GetLastError() != ERROR_SUCCESS {
                        return HistoryClipboardSnapshot::ProtectedOrBinary;
                    }
                    break;
                }
                if formats.len() >= 128 {
                    return HistoryClipboardSnapshot::ProtectedOrBinary;
                }
                formats.push(fmt);
                if (excl_fmt != 0 && fmt == excl_fmt)
                    || (viewer_ign != 0 && fmt == viewer_ign)
                    || (cf_viewer_ign != 0 && fmt == cf_viewer_ign)
                    || (mon_ign != 0 && fmt == mon_ign)
                {
                    has_exclude = true;
                } else if hist_fmt != 0 && fmt == hist_fmt {
                    has_hist_flag = true;
                } else if cloud_fmt != 0 && fmt == cloud_fmt {
                    has_cloud_flag = true;
                } else if html_fmt != 0 && fmt == html_fmt {
                    has_html = true;
                } else if rtf_fmt != 0 && fmt == rtf_fmt {
                    has_rtf = true;
                }
                if fmt >= 0xC000 {
                    let mut name_buf = [0_u16; 128];
                    let len = GetClipboardFormatNameW(fmt, &mut name_buf);
                    if len > 0 {
                        let lower = String::from_utf16_lossy(&name_buf[..len as usize])
                            .to_ascii_lowercase();
                        reg_names.push(lower);
                    }
                }
            }
            let hist_dword = if has_hist_flag && !is_own_restored && !has_exclude {
                read_clipboard_dword_flag_open(hist_fmt)
            } else {
                None
            };
            let cloud_dword = if has_cloud_flag && !is_own_restored && !has_exclude {
                read_clipboard_dword_flag_open(cloud_fmt)
            } else {
                None
            };
            let name_refs: Vec<&str> = reg_names.iter().map(String::as_str).collect();
            if !history_paste_formats_allow_stage(
                &formats,
                &name_refs,
                ClipboardPrivacyFlags {
                    is_own_restored,
                    has_exclude_fmt: has_exclude,
                    has_hist_flag,
                    hist_dword,
                    has_cloud_flag,
                    cloud_dword,
                },
            ) {
                return HistoryClipboardSnapshot::ProtectedOrBinary;
            }
            let Ok(handle) = GetClipboardData(13) else {
                return HistoryClipboardSnapshot::ProtectedOrBinary;
            };
            let mem = HGLOBAL(handle.0);
            let total_units = GlobalSize(mem) / size_of::<u16>();
            if total_units == 0 || total_units > 2_097_152 {
                return HistoryClipboardSnapshot::ProtectedOrBinary;
            }
            let Some(text) = read_locked_unicode_text(mem, total_units) else {
                return HistoryClipboardSnapshot::ProtectedOrBinary;
            };
            let mut rich = Vec::new();
            if has_html && html_fmt != 0 {
                let Some(bytes) = read_clipboard_blob_open(html_fmt, MAX_PRESERVED_RICH_BYTES)
                else {
                    return HistoryClipboardSnapshot::ProtectedOrBinary;
                };
                rich.push(PreservedClipboardBlob {
                    format: html_fmt,
                    bytes,
                });
            }
            if has_rtf && rtf_fmt != 0 {
                let Some(bytes) = read_clipboard_blob_open(rtf_fmt, MAX_PRESERVED_RICH_BYTES)
                else {
                    return HistoryClipboardSnapshot::ProtectedOrBinary;
                };
                rich.push(PreservedClipboardBlob {
                    format: rtf_fmt,
                    bytes,
                });
            }
            HistoryClipboardSnapshot::Restorable(RestorableClipboard { text, rich })
        })();
        let _ = CloseClipboard();
        result
    }
}

unsafe fn restore_rich_clipboard_for_generation(
    hwnd: HWND,
    generation: u64,
    prior: Option<&RestorableClipboard>,
) {
    // SAFETY: Allocates all HGLOBAL blocks up front, restores inside one OpenClipboard lock
    // guarded by CLIPBOARD_WRITE_GEN + GetClipboardOwner() == hwnd, and frees any untransferred block.
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return;
        }
        let mut blocks: Vec<(u32, HGLOBAL, bool)> = Vec::new();
        if let Some(saved) = prior {
            let Some(text_mem) = alloc_wide_hglobal(&saved.text) else {
                return;
            };
            blocks.push((13, text_mem, false));
            for blob in &saved.rich {
                if let Some(blob_mem) = alloc_bytes_hglobal(&blob.bytes) {
                    blocks.push((blob.format, blob_mem, false));
                }
            }
        }
        let mut any_moved = false;
        let mut emptied_only = false;
        if open_clipboard_with_retry(hwnd) {
            let still_ours = CLIPBOARD_WRITE_GEN.load(Ordering::Acquire) == generation
                && GetClipboardOwner().is_ok_and(|cur| cur == hwnd);
            if still_ours && EmptyClipboard().is_ok() {
                if blocks.is_empty() {
                    emptied_only = true;
                } else {
                    for (fmt, mem, transferred) in &mut blocks {
                        if SetClipboardData(*fmt, Some(HANDLE(mem.0))).is_ok() {
                            *transferred = true;
                            any_moved = true;
                        }
                    }
                    if any_moved {
                        set_clipboard_privacy_flags(false);
                    }
                }
            }
            let _ = CloseClipboard();
        }
        if any_moved {
            let seq_now = GetClipboardSequenceNumber();
            if GetClipboardOwner().is_ok_and(|cur| cur == hwnd) {
                clipboard_history::mark_internal_sequence(seq_now);
                LAST_RESTORED_CLIPBOARD_SEQ
                    .store(u64::from(seq_now) | RESTORED_SEQ_VALID, Ordering::Relaxed);
            } else {
                LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
            }
        } else if emptied_only {
            if GetClipboardOwner()
                .ok()
                .is_none_or(|cur| cur.is_invalid() || cur == hwnd)
            {
                clipboard_history::mark_internal_sequence(GetClipboardSequenceNumber());
            }
            LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
        }
        for (_, mem, transferred) in blocks {
            if !transferred {
                let _ = GlobalFree(Some(mem));
            }
        }
    }
}

unsafe fn restore_rich_clipboard_if_unchanged(
    hwnd: HWND,
    expected_seq: u32,
    prior: Option<&RestorableClipboard>,
) {
    // SAFETY: Verifies GetClipboardSequenceNumber() under OpenClipboard before restoring prior
    // text + optional HTML/RTF formats, and frees any untransferred HGLOBAL block.
    unsafe {
        let mut blocks: Vec<(u32, HGLOBAL, bool)> = Vec::new();
        if let Some(saved) = prior {
            let Some(text_mem) = alloc_wide_hglobal(&saved.text) else {
                return;
            };
            blocks.push((13, text_mem, false));
            for blob in &saved.rich {
                if let Some(blob_mem) = alloc_bytes_hglobal(&blob.bytes) {
                    blocks.push((blob.format, blob_mem, false));
                }
            }
        }
        let _ = with_clipboard_owner(hwnd, |owner| {
            let mut any_moved = false;
            let mut emptied_only = false;
            if open_clipboard_with_retry(owner) {
                if GetClipboardSequenceNumber() == expected_seq && EmptyClipboard().is_ok() {
                    if blocks.is_empty() {
                        emptied_only = true;
                    } else {
                        for (fmt, mem, transferred) in &mut blocks {
                            if SetClipboardData(*fmt, Some(HANDLE(mem.0))).is_ok() {
                                *transferred = true;
                                any_moved = true;
                            }
                        }
                        if any_moved {
                            set_clipboard_privacy_flags(false);
                        }
                    }
                }
                let _ = CloseClipboard();
            }
            if any_moved {
                let seq_now = GetClipboardSequenceNumber();
                if GetClipboardOwner().is_ok_and(|cur| cur == owner) {
                    clipboard_history::mark_internal_sequence(seq_now);
                    LAST_RESTORED_CLIPBOARD_SEQ
                        .store(u64::from(seq_now) | RESTORED_SEQ_VALID, Ordering::Relaxed);
                } else {
                    LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
                }
            } else if emptied_only {
                if GetClipboardOwner()
                    .ok()
                    .is_none_or(|cur| cur.is_invalid() || cur == owner)
                {
                    clipboard_history::mark_internal_sequence(GetClipboardSequenceNumber());
                }
                LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
            }
        });
        for (_, mem, transferred) in blocks {
            if !transferred {
                let _ = GlobalFree(Some(mem));
            }
        }
    }
}

pub(crate) enum ClipboardReadResult {
    Empty,
    Text(Vec<u16>),
    BusyOrUnsupported,
}

pub(crate) unsafe fn read_clipboard_text_status(hwnd: HWND) -> ClipboardReadResult {
    if clipboard_history::clipboard_owner_is_blocked() {
        return ClipboardReadResult::BusyOrUnsupported;
    }
    // SAFETY: Distinguishes empty clipboard from locked/non-text/oversized clipboards so
    // AppendClipboard never silently overwrites non-text or >4 MB clipboard content.
    unsafe {
        let owner = IsWindow(Some(hwnd)).as_bool().then_some(hwnd);
        if OpenClipboard(owner).is_err() {
            return ClipboardReadResult::BusyOrUnsupported;
        }
        let result = match classify_open_clipboard() {
            OpenClipboardClass::Empty => ClipboardReadResult::Empty,
            OpenClipboardClass::ProtectedOrComplex => ClipboardReadResult::BusyOrUnsupported,
            OpenClipboardClass::PlainText(mem, total_units) => {
                match read_locked_unicode_text(mem, total_units) {
                    Some(owned) => ClipboardReadResult::Text(owned),
                    None => ClipboardReadResult::BusyOrUnsupported,
                }
            }
        };
        let _ = CloseClipboard();
        result
    }
}

pub(crate) unsafe fn read_clipboard_text(hwnd: HWND) -> Option<Vec<u16>> {
    // SAFETY: Reads CF_UNICODETEXT into an owned Vec<u16> while the clipboard lock is held.
    // Returns None if the clipboard payload exceeds 2M UTF-16 units (~4 MB) rather than truncating.
    unsafe {
        let owner = IsWindow(Some(hwnd)).as_bool().then_some(hwnd);
        if IsClipboardFormatAvailable(13).is_err() || OpenClipboard(owner).is_err() {
            return None;
        }
        let result = (|| -> Option<Vec<u16>> {
            let handle = GetClipboardData(13).ok()?;
            let mem = HGLOBAL(handle.0);
            let total_units = GlobalSize(mem) / size_of::<u16>();
            if total_units == 0 || total_units > 2_097_152 {
                return None;
            }
            read_locked_unicode_text(mem, total_units)
        })();
        let _ = CloseClipboard();
        result
    }
}

unsafe fn set_clipboard_dword_fmt(fmt: u32, value: u32) {
    if fmt == 0 {
        return;
    }
    // SAFETY: Transfers an owned DWORD block for a registered Windows clipboard metadata format.
    unsafe {
        let Ok(block) = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, size_of::<u32>()) else {
            return;
        };
        let ptr = GlobalLock(block).cast::<u32>();
        if ptr.is_null() {
            let _ = GlobalFree(Some(block));
            return;
        }
        *ptr = value;
        let _ = GlobalUnlock(block);
        if SetClipboardData(fmt, Some(HANDLE(block.0))).is_err() {
            let _ = GlobalFree(Some(block));
        }
    }
}

unsafe fn set_clipboard_privacy_flags(include_monitor_exclude: bool) {
    // SAFETY: Caller holds OpenClipboard.
    unsafe {
        if include_monitor_exclude {
            let excl = cached_clipboard_format(
                &CLIP_FMT_EXCLUDE,
                w!("ExcludeClipboardContentFromMonitorProcessing"),
            );
            set_clipboard_dword_fmt(excl, 0);
        }
        let hist = cached_clipboard_format(&CLIP_FMT_HIST, w!("CanIncludeInClipboardHistory"));
        let cloud = cached_clipboard_format(&CLIP_FMT_CLOUD, w!("CanUploadToCloudClipboard"));
        set_clipboard_dword_fmt(hist, 0);
        set_clipboard_dword_fmt(cloud, 0);
    }
}

unsafe fn with_clipboard_owner<R>(hwnd: HWND, f: impl FnOnce(HWND) -> R) -> Option<R> {
    // SAFETY: EmptyClipboard + SetClipboardData require a live owner HWND; if the main popup
    // was destroyed during shutdown, create a short-lived message-only STATIC window on this thread.
    unsafe {
        if IsWindow(Some(hwnd)).as_bool() {
            return Some(f(hwnd));
        }
        let temp = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("STATIC"),
            w!(""),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
        .ok()?;
        let out = f(temp);
        let _ = DestroyWindow(temp);
        Some(out)
    }
}

struct ClipboardWrite {
    copied: bool,
    restore_seq: Option<u32>,
    delayed_gen: Option<u64>,
}

fn still_owns_paste(hwnd: HWND, generation: u64) -> bool {
    if CLIPBOARD_WRITE_GEN.load(Ordering::Acquire) != generation {
        return false;
    }
    // SAFETY: Read-only Win32 clipboard owner query.
    unsafe { GetClipboardOwner().is_ok_and(|cur| cur == hwnd) }
}

unsafe fn stage_browser_paste(hwnd: HWND, text: &[u16]) -> ClipboardWrite {
    // SAFETY: Empties the clipboard BEFORE staging DELAYED_PASTE so any synchronous
    // WM_DESTROYCLIPBOARD delivered to `hwnd` for prior ownership finishes cleanly before the
    // new delayed-render buffer is stored under the held OpenClipboard lock.
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return copy_with_privacy(hwnd, text, true);
        }
        let mut staged_gen = None;
        if OpenClipboard(Some(hwnd)).is_ok() {
            if EmptyClipboard().is_ok() {
                let generation = CLIPBOARD_WRITE_GEN.fetch_add(1, Ordering::AcqRel) + 1;
                DELAYED_PASTE_CONSUMED.store(false, Ordering::Release);
                {
                    let mut slot = DELAYED_PASTE.lock().unwrap_or_else(|e| e.into_inner());
                    *slot = Some(DelayedPaste {
                        text: text.to_vec(),
                        generation,
                    });
                }
                // Microsoft Docs: SetClipboardData(fmt, NULL) returns NULL on both success and error;
                // distinguish via SetLastError(ERROR_SUCCESS) + GetLastError().
                SetLastError(ERROR_SUCCESS);
                let delayed_ok = match SetClipboardData(13, None) {
                    Ok(_) => true,
                    Err(_) => GetLastError() == ERROR_SUCCESS,
                };
                if delayed_ok {
                    set_clipboard_privacy_flags(true);
                    staged_gen = Some(generation);
                } else {
                    clear_delayed_paste();
                }
            }
            let _ = CloseClipboard();
            if staged_gen.is_some() && GetClipboardOwner().is_ok_and(|cur| cur == hwnd) {
                clipboard_history::mark_internal_sequence(GetClipboardSequenceNumber());
            }
        }
        ClipboardWrite {
            copied: staged_gen.is_some(),
            restore_seq: None,
            delayed_gen: staged_gen,
        }
    }
}

unsafe fn open_clipboard_with_retry(owner: HWND) -> bool {
    // SAFETY: Caller supplies a live window handle and closes the clipboard whenever true is returned.
    unsafe {
        for attempt in 0..6 {
            if OpenClipboard(Some(owner)).is_ok() {
                return true;
            }
            if attempt < 5 {
                std::thread::sleep(Duration::from_millis(15));
            }
        }
        false
    }
}

unsafe fn restore_clipboard_for_generation(hwnd: HWND, generation: u64, prior: Option<&[u16]>) {
    // SAFETY: Retries briefly if the browser still holds OpenClipboard, then checks both
    // GetClipboardOwner() == hwnd and CLIPBOARD_WRITE_GEN == generation inside OpenClipboard
    // so concurrent copies from external apps or our own UI thread are never overwritten.
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return;
        }
        let block = if let Some(text) = prior {
            let Some(mem) = alloc_wide_hglobal(text) else {
                return;
            };
            Some(mem)
        } else {
            None
        };
        let mut moved = false;
        let mut emptied_only = false;
        if open_clipboard_with_retry(hwnd) {
            let still_ours = CLIPBOARD_WRITE_GEN.load(Ordering::Acquire) == generation
                && GetClipboardOwner().is_ok_and(|cur| cur == hwnd);
            if still_ours && EmptyClipboard().is_ok() {
                match block {
                    Some(mem) => {
                        moved = SetClipboardData(13, Some(HANDLE(mem.0))).is_ok();
                        if moved {
                            set_clipboard_privacy_flags(false);
                        }
                    }
                    None => {
                        emptied_only = true;
                    }
                }
            }
            let _ = CloseClipboard();
        }
        if moved {
            let seq_now = GetClipboardSequenceNumber();
            if GetClipboardOwner().is_ok_and(|cur| cur == hwnd) {
                clipboard_history::mark_internal_sequence(seq_now);
                LAST_RESTORED_CLIPBOARD_SEQ
                    .store(u64::from(seq_now) | RESTORED_SEQ_VALID, Ordering::Relaxed);
            } else {
                LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
            }
        } else if emptied_only {
            if GetClipboardOwner()
                .ok()
                .is_none_or(|cur| cur.is_invalid() || cur == hwnd)
            {
                clipboard_history::mark_internal_sequence(GetClipboardSequenceNumber());
            }
            LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
        }
        if let Some(mem) = block
            && !moved
        {
            let _ = GlobalFree(Some(mem));
        }
    }
}

unsafe fn restore_clipboard_if_unchanged(hwnd: HWND, expected_seq: u32, prior: Option<&[u16]>) {
    // SAFETY: Checks GetClipboardSequenceNumber strictly while holding OpenClipboard so concurrent
    // copies from another process can never be overwritten (eliminates TOCTOU race).
    unsafe {
        let block = if let Some(text) = prior {
            let Some(mem) = alloc_wide_hglobal(text) else {
                return;
            };
            Some(mem)
        } else {
            None
        };
        let transferred = with_clipboard_owner(hwnd, |owner| {
            let mut moved = false;
            let mut emptied_only = false;
            if open_clipboard_with_retry(owner) {
                if GetClipboardSequenceNumber() == expected_seq && EmptyClipboard().is_ok() {
                    match block {
                        Some(mem) => {
                            moved = SetClipboardData(13, Some(HANDLE(mem.0))).is_ok();
                            if moved {
                                // Keep normal clipboard monitors working (never attach
                                // ExcludeClipboardContentFromMonitorProcessing on restore), while
                                // avoiding duplicate Windows Clipboard History/Cloud entries.
                                set_clipboard_privacy_flags(false);
                            }
                        }
                        None => {
                            emptied_only = true;
                        }
                    }
                }
                let _ = CloseClipboard();
            }
            // Capture LAST_RESTORED_CLIPBOARD_SEQ strictly AFTER CloseClipboard() because Windows
            // synthesizes CF_LOCALE / CF_TEXT / CF_OEMTEXT inside NtUserCloseClipboard and
            // increments GetClipboardSequenceNumber() for each synthesized format.
            if moved {
                let seq_now = GetClipboardSequenceNumber();
                if GetClipboardOwner().is_ok_and(|cur| cur == owner) {
                    clipboard_history::mark_internal_sequence(seq_now);
                    LAST_RESTORED_CLIPBOARD_SEQ
                        .store(u64::from(seq_now) | RESTORED_SEQ_VALID, Ordering::Relaxed);
                } else {
                    LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
                }
            } else if emptied_only {
                if GetClipboardOwner()
                    .ok()
                    .is_none_or(|cur| cur.is_invalid() || cur == owner)
                {
                    clipboard_history::mark_internal_sequence(GetClipboardSequenceNumber());
                }
                LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
            }
            moved
        })
        .unwrap_or(false);
        if let Some(mem) = block
            && !transferred
        {
            let _ = GlobalFree(Some(mem));
        }
    }
}

unsafe fn copy_with_privacy(
    hwnd: HWND,
    text: &[u16],
    exclude_from_history: bool,
) -> ClipboardWrite {
    // SAFETY: The allocated block has room for the UTF-16 text and terminator.
    // Successful SetClipboardData transfers ownership to Windows (so `block` is only freed
    // when `!result.copied`). GetClipboardSequenceNumber() is read strictly AFTER CloseClipboard()
    // so Windows's synthesized CF_LOCALE / CF_TEXT / CF_OEMTEXT increments are included, guarded
    // by GetClipboardOwner() == owner while `owner` is still live.
    unsafe {
        let Some(block) = alloc_wide_hglobal(text) else {
            return ClipboardWrite {
                copied: false,
                restore_seq: None,
                delayed_gen: None,
            };
        };
        let result = with_clipboard_owner(hwnd, |owner| {
            let mut copied = false;
            if OpenClipboard(Some(owner)).is_ok() {
                copied =
                    EmptyClipboard().is_ok() && SetClipboardData(13, Some(HANDLE(block.0))).is_ok();
                if copied {
                    // Advance generation strictly after clipboard write succeeds so a failed fallback
                    // copy never breaks restore_clipboard_for_generation() for a prior staged paste.
                    CLIPBOARD_WRITE_GEN.fetch_add(1, Ordering::AcqRel);
                    clear_delayed_paste();
                    if exclude_from_history {
                        set_clipboard_privacy_flags(true);
                    }
                }
                let _ = CloseClipboard();
            }
            if !copied {
                return ClipboardWrite {
                    copied: false,
                    restore_seq: None,
                    delayed_gen: None,
                };
            }
            let still_owner = GetClipboardOwner().is_ok_and(|cur| cur == owner);
            let seq_now = still_owner.then(|| GetClipboardSequenceNumber());
            if exclude_from_history {
                if let Some(seq) = seq_now {
                    clipboard_history::mark_internal_sequence(seq);
                }
            } else {
                LAST_RESTORED_CLIPBOARD_SEQ.store(0, Ordering::Relaxed);
            }
            ClipboardWrite {
                copied: true,
                restore_seq: seq_now,
                delayed_gen: None,
            }
        })
        .unwrap_or(ClipboardWrite {
            copied: false,
            restore_seq: None,
            delayed_gen: None,
        });
        if !result.copied {
            let _ = GlobalFree(Some(block));
        }
        result
    }
}

unsafe fn copy(hwnd: HWND, text: &[u16]) -> bool {
    // SAFETY: Explicit user Copy action writes Unicode text to the clipboard normally.
    unsafe { copy_with_privacy(hwnd, text, false).copied }
}

#[cfg(test)]
mod click_tests {
    use super::*;

    #[test]
    fn a_double_click_requires_the_same_window_time_and_location() {
        let first = Click {
            source: 1,
            point: POINT { x: 100, y: 100 },
            timestamp: 200,
        };
        let second = Click {
            timestamp: 500,
            ..first
        };
        assert!(second.follows(first, 500, 2, 2));
        assert!(
            !Click {
                source: 2,
                ..second
            }
            .follows(first, 500, 2, 2)
        );
        assert!(
            !Click {
                timestamp: 701,
                ..second
            }
            .follows(first, 500, 2, 2)
        );
        assert!(
            !Click {
                point: POINT { x: 103, y: 100 },
                ..second
            }
            .follows(first, 500, 2, 2)
        );
    }

    #[test]
    fn single_instance_mutex_blocks_duplicate_acquisition_until_dropped() {
        let name = w!("Local\\Vellium.TextActions.UnitTest.SingleInstance");
        let first = acquire_single_instance(name);
        assert!(first.is_some());
        assert!(acquire_single_instance(name).is_none());
        drop(first);
        assert!(acquire_single_instance(name).is_some());
    }

    #[test]
    fn background_arg_parser_detects_silent_startup_flags() {
        assert!(has_background_arg(["--background"]));
        assert!(has_background_arg(["/Background"]));
        assert!(has_background_arg(["--silent"]));
        assert!(!has_background_arg(["--setup"]));
        assert!(!has_background_arg(std::iter::empty::<&str>()));
    }

    #[test]
    fn worker_queue_coalesces_selection_bursts_and_prioritizes_commands() {
        let queue = WorkerQueue::new();
        let now = Instant::now();
        for source in 1..=20 {
            assert!(
                queue
                    .try_send(Request::Selection {
                        source,
                        at: now,
                        allow_caret: false,
                    })
                    .is_ok()
            );
        }
        let sel = Selection {
            source: 99,
            at: now,
            anchor: POINT { x: 10, y: 20 },
            bounds: RECT {
                left: 5,
                top: 20,
                right: 15,
                bottom: 36,
            },
            text: vec![b'a' as u16],
            editable: true,
            protected: false,
            edit_target: Some(vec![1]),
        };
        assert!(queue.try_send(Request::Edit(Action::Cut, sel, now)).is_ok());

        // Edit command must dequeue ahead of coalesced selection burst.
        assert!(matches!(
            queue.recv(),
            Some(Request::Edit(Action::Cut, _, _))
        ));
        // Only the freshest selection (source == 20) survives coalescing.
        assert!(matches!(
            queue.recv(),
            Some(Request::Selection { source: 20, .. })
        ));
        queue.close();
        assert!(queue.recv().is_none());
    }

    #[test]
    fn worker_queue_preserves_allow_caret_when_coalescing_same_source() {
        let queue = WorkerQueue::new();
        let now = Instant::now();
        assert!(
            queue
                .try_send(Request::Selection {
                    source: 42,
                    at: now,
                    allow_caret: true,
                })
                .is_ok()
        );
        assert!(
            queue
                .try_send(Request::Selection {
                    source: 42,
                    at: now,
                    allow_caret: false,
                })
                .is_ok()
        );
        assert!(matches!(
            queue.recv(),
            Some(Request::Selection {
                source: 42,
                allow_caret: true,
                ..
            })
        ));
        // Switching foreground window resets allow_caret.
        assert!(
            queue
                .try_send(Request::Selection {
                    source: 42,
                    at: now,
                    allow_caret: true,
                })
                .is_ok()
        );
        assert!(
            queue
                .try_send(Request::Selection {
                    source: 99,
                    at: now,
                    allow_caret: false,
                })
                .is_ok()
        );
        assert!(matches!(
            queue.recv(),
            Some(Request::Selection {
                source: 99,
                allow_caret: false,
                ..
            })
        ));
    }

    #[test]
    fn clipboard_classifier_allows_plain_and_own_restore_but_protects_rich_and_secrets() {
        const HIST: u32 = 0xC101;
        const CLOUD: u32 = 0xC102;
        const EXCLUDE: u32 = 0xC103;
        const KEEPASS_IGNORE: u32 = 0xC104;
        const HTML_FMT: u32 = 0xC105;
        const RTF_FMT: u32 = 0xC106;

        // Standard plain text + synthesized Win32 text formats
        assert!(clipboard_formats_are_plain_text(&[13], false, HIST, CLOUD));
        assert!(clipboard_formats_are_plain_text(
            &[13, 1, 7, 16],
            false,
            HIST,
            CLOUD
        ));
        // Own restored plain text with history/cloud suppression tags stays transformable
        assert!(clipboard_formats_are_plain_text(
            &[13, 1, 7, 16, HIST, CLOUD],
            true,
            HIST,
            CLOUD
        ));
        // External password manager using CanIncludeInClipboardHistory must NOT be clobbered
        assert!(!clipboard_formats_are_plain_text(
            &[13, HIST],
            false,
            HIST,
            CLOUD
        ));
        // Monitor exclusion or KeePass Clipboard Viewer Ignore must be protected even if own flag
        assert!(!clipboard_formats_are_plain_text(
            &[13, EXCLUDE],
            true,
            HIST,
            CLOUD
        ));
        assert!(!clipboard_formats_are_plain_text(
            &[13, KEEPASS_IGNORE],
            false,
            HIST,
            CLOUD
        ));
        // Rich formats (HTML, RTF, Excel/images/files) coexisting with CF_UNICODETEXT are protected
        assert!(!clipboard_formats_are_plain_text(
            &[13, HTML_FMT],
            false,
            HIST,
            CLOUD
        ));
        assert!(!clipboard_formats_are_plain_text(
            &[13, RTF_FMT, 1, 16],
            false,
            HIST,
            CLOUD
        ));
        assert!(!clipboard_formats_are_plain_text(
            &[13, 15],
            false,
            HIST,
            CLOUD
        )); // CF_HDROP
        // Missing CF_UNICODETEXT
        assert!(!clipboard_formats_are_plain_text(&[], false, HIST, CLOUD));
        assert!(!clipboard_formats_are_plain_text(&[2], false, HIST, CLOUD)); // CF_BITMAP
    }

    #[test]
    fn history_paste_classifier_allows_browser_rich_text_but_blocks_secrets_images_files_and_ole() {
        const HTML_FMT: u32 = 0xC105;
        const CHROME_URL: u32 = 0xC106;
        const VSCODE_META: u32 = 0xC107;
        const PNG_FMT: u32 = 0xC108;
        const EXCEL_BIFF: u32 = 0xC109;

        // Browser / IDE copies (CF_UNICODETEXT + HTML Format + companion metadata) are allowed
        assert!(history_paste_formats_allow_stage(
            &[13, 1, 16, HTML_FMT, CHROME_URL],
            &["html format", "chromium internal source url"],
            ClipboardPrivacyFlags::default(),
        ));
        assert!(history_paste_formats_allow_stage(
            &[13, HTML_FMT, VSCODE_META],
            &["html format", "vscode-editor-data"],
            ClipboardPrivacyFlags::default(),
        ));
        // Own restored rich-text clipboard with privacy tags stays re-usable on repeat pastes
        assert!(history_paste_formats_allow_stage(
            &[13, HTML_FMT],
            &["html format"],
            ClipboardPrivacyFlags {
                is_own_restored: true,
                has_hist_flag: true,
                hist_dword: Some(0),
                has_cloud_flag: true,
                cloud_dword: Some(0),
                ..ClipboardPrivacyFlags::default()
            },
        ));
        // External password managers (exclude flag or CanIncludeInClipboardHistory == 0) are blocked
        assert!(!history_paste_formats_allow_stage(
            &[13],
            &[],
            ClipboardPrivacyFlags {
                has_exclude_fmt: true,
                ..ClipboardPrivacyFlags::default()
            },
        ));
        assert!(!history_paste_formats_allow_stage(
            &[13],
            &[],
            ClipboardPrivacyFlags {
                has_hist_flag: true,
                hist_dword: Some(0),
                ..ClipboardPrivacyFlags::default()
            },
        ));
        assert!(!history_paste_formats_allow_stage(
            &[13, 0xC110],
            &["clipboard viewer ignore"],
            ClipboardPrivacyFlags::default(),
        ));
        // Images, Explorer file drops, and Office binary/OLE objects stay strictly protected
        assert!(!history_paste_formats_allow_stage(
            &[13, 8], // CF_DIB
            &[],
            ClipboardPrivacyFlags::default(),
        ));
        assert!(!history_paste_formats_allow_stage(
            &[13, 15], // CF_HDROP
            &[],
            ClipboardPrivacyFlags::default(),
        ));
        assert!(!history_paste_formats_allow_stage(
            &[13, PNG_FMT],
            &["png"],
            ClipboardPrivacyFlags::default(),
        ));
        assert!(!history_paste_formats_allow_stage(
            &[13, EXCEL_BIFF],
            &["biff12"],
            ClipboardPrivacyFlags::default(),
        ));
    }

    #[test]
    fn delayed_paste_wait_detects_fast_slow_hijack_and_timeout_cleanly() {
        // Fast browser consumption exits on the second poll (~15 ms).
        let mut polls = 0_u32;
        let mut slept = Duration::ZERO;
        let fast = wait_for_paste_consumption(
            Duration::from_millis(450),
            Duration::from_millis(15),
            || {
                polls += 1;
                polls >= 2
            },
            || false,
            |d| slept += d,
        );
        assert_eq!(fast, PasteWaitOutcome::Consumed);
        assert_eq!(slept, Duration::from_millis(15));

        // Slow loaded browser (> 160 ms) still completes before 450 ms ceiling.
        let slow_slept = std::cell::Cell::new(Duration::ZERO);
        let slow = wait_for_paste_consumption(
            Duration::from_millis(450),
            Duration::from_millis(15),
            || slow_slept.get() >= Duration::from_millis(240),
            || false,
            |d| slow_slept.set(slow_slept.get() + d),
        );
        assert_eq!(slow, PasteWaitOutcome::Consumed);
        assert_eq!(slow_slept.get(), Duration::from_millis(240));

        // External clipboard takeover aborts immediately without waiting full timeout.
        let hijack_slept = std::cell::Cell::new(Duration::ZERO);
        let hijacked = wait_for_paste_consumption(
            Duration::from_millis(450),
            Duration::from_millis(15),
            || false,
            || hijack_slept.get() >= Duration::from_millis(30),
            |d| hijack_slept.set(hijack_slept.get() + d),
        );
        assert_eq!(hijacked, PasteWaitOutcome::OwnershipLost);
        assert_eq!(hijack_slept.get(), Duration::from_millis(30));

        // Unconsumed paste terminates deterministically at max_wait.
        let mut timeout_slept = Duration::ZERO;
        let timed_out = wait_for_paste_consumption(
            Duration::from_millis(450),
            Duration::from_millis(15),
            || false,
            || false,
            |d| timeout_slept += d,
        );
        assert_eq!(timed_out, PasteWaitOutcome::TimedOut);
        assert_eq!(timeout_slept, Duration::from_millis(450));
    }

    #[test]
    fn fallback_copy_preserves_protected_clipboard_across_browser_and_non_browser_paths() {
        // Browser path already checked clipboard: preserve when protected, copy when plain/empty.
        assert!(!should_fallback_copy_after_failed_replace(
            true, true, false
        ));
        assert!(should_fallback_copy_after_failed_replace(true, false, true));
        // Non-browser or stale-edit path: inspect clipboard symmetrically before fallback copy.
        assert!(!should_fallback_copy_after_failed_replace(
            false, false, true
        ));
        assert!(should_fallback_copy_after_failed_replace(
            false, false, false
        ));
    }

    #[test]
    fn parse_restart_args_extracts_flags_and_wait_pid_safely() {
        assert_eq!(parse_restart_args(["--background"]), (false, None));
        assert_eq!(
            parse_restart_args(["--restarted", "--wait-pid=4242"]),
            (true, Some(4242))
        );
        assert_eq!(
            parse_restart_args(["--restarted", "--wait-pid", "9001"]),
            (true, Some(9001))
        );
        assert_eq!(
            parse_restart_args(["--restarted", "--wait-pid=0"]),
            (true, None)
        );
        assert_eq!(
            parse_restart_args(["--restarted", "--wait-pid=abc"]),
            (true, None)
        );
    }

    #[test]
    fn staged_browser_paste_survives_prior_clipboard_ownership() {
        extern "system" fn test_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
            // SAFETY: Handles delayed-render and clipboard ownership loss for this test window.
            unsafe {
                match msg {
                    WM_RENDERFORMAT => {
                        let _ = render_delayed_paste_format(wp.0 as u32);
                        LRESULT(0)
                    }
                    WM_DESTROYCLIPBOARD => {
                        clear_delayed_paste();
                        LRESULT(0)
                    }
                    _ => DefWindowProcW(hwnd, msg, wp, lp),
                }
            }
        }
        // SAFETY: Creates a temporary message-only window on the test thread, exercises
        // back-to-back clipboard ownership + stage_browser_paste, and cleans up completely.
        unsafe {
            let module = HINSTANCE(GetModuleHandleW(None).unwrap().0);
            let cls = w!("VelliumStagePasteTestWnd");
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(test_wnd_proc),
                hInstance: module,
                lpszClassName: cls,
                ..Default::default()
            };
            RegisterClassExW(&wc);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                cls,
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(module),
                None,
            )
            .expect("create message-only test window");

            // Preserve the caller's live clipboard so running `cargo test` never leaves test text behind.
            let saved_clipboard = snapshot_clipboard(hwnd);
            if !matches!(saved_clipboard, ClipboardSnapshot::ProtectedOrComplex) {
                // Make `hwnd` the current clipboard owner first (simulates prior Copy or prior restore).
                let prior: Vec<u16> = "prior".encode_utf16().collect();
                let first_copy = copy(hwnd, &prior);
                if first_copy {
                    let staged_payload: Vec<u16> = "HELLO_TRANSFORMED".encode_utf16().collect();
                    let write = stage_browser_paste(hwnd, &staged_payload);
                    assert!(write.copied && write.delayed_gen.is_some());
                    // Delayed buffer must STILL be present (not wiped by EmptyClipboard -> WM_DESTROYCLIPBOARD).
                    let still_staged = DELAYED_PASTE
                        .lock()
                        .ok()
                        .and_then(|s| s.as_ref().map(|d| d.text.clone()));
                    assert_eq!(still_staged.as_deref(), Some(staged_payload.as_slice()));
                    // Reading CF_UNICODETEXT triggers WM_RENDERFORMAT and returns the transformed payload.
                    let read = read_clipboard_text(hwnd);
                    assert_eq!(read.as_deref(), Some(staged_payload.as_slice()));
                    assert!(DELAYED_PASTE_CONSUMED.load(Ordering::Acquire));
                    clear_delayed_paste();
                }
                match &saved_clipboard {
                    ClipboardSnapshot::Text(prev) => {
                        let _ = copy(hwnd, prev);
                    }
                    ClipboardSnapshot::Empty => {
                        if OpenClipboard(Some(hwnd)).is_ok() {
                            let _ = EmptyClipboard();
                            let _ = CloseClipboard();
                        }
                    }
                    ClipboardSnapshot::ProtectedOrComplex => {}
                }
            }
            let _ = DestroyWindow(hwnd);
        }
    }

    #[test]
    fn primary_mouse_messages_respect_left_handed_swap_setting() {
        assert_eq!(
            primary_mouse_messages(false),
            (WM_LBUTTONDOWN as usize, WM_LBUTTONUP as usize)
        );
        assert_eq!(
            primary_mouse_messages(true),
            (WM_RBUTTONDOWN as usize, WM_RBUTTONUP as usize)
        );
    }

    #[test]
    fn editable_whitespace_selection_resolves_as_caret_while_readonly_rejects() {
        let space: Vec<u16> = "   ".encode_utf16().collect();
        let word: Vec<u16> = "emir".encode_utf16().collect();
        assert_eq!(
            classify_selection_text(&space, true),
            SelectionTextKind::Caret
        );
        assert_eq!(
            classify_selection_text(&space, false),
            SelectionTextKind::Reject
        );
        assert_eq!(classify_selection_text(&[], true), SelectionTextKind::Caret);
        assert_eq!(
            classify_selection_text(&[], false),
            SelectionTextKind::Reject
        );
        assert_eq!(
            classify_selection_text(&word, false),
            SelectionTextKind::Text
        );
        assert_eq!(
            classify_selection_text(&[b'a' as u16, 0, b'b' as u16], true),
            SelectionTextKind::Reject
        );
    }

    #[test]
    fn field_anchor_near_cursor_tracks_click_and_falls_back_to_leading_edge() {
        let wide_box = RECT {
            left: 100,
            top: 400,
            right: 900,
            bottom: 520,
        };
        // Double-clicking near the placeholder on the left anchors above that click, not at x=500.
        let (pt, rect) = field_anchor_near_cursor(wide_box, Some(POINT { x: 148, y: 426 }), false);
        assert_eq!(pt, POINT { x: 148, y: 412 });
        assert!(is_tight_caret_rect(rect));
        assert!(rect.left >= 146 && rect.right <= 150);

        // Keyboard trigger with pointer far away uses leading edge in LTR and RTL.
        let (ltr_pt, _) = field_anchor_near_cursor(wide_box, Some(POINT { x: 1400, y: 50 }), false);
        assert_eq!(ltr_pt, POINT { x: 128, y: 400 });
        let (rtl_pt, _) = field_anchor_near_cursor(wide_box, None, true);
        assert_eq!(rtl_pt, POINT { x: 872, y: 400 });

        // Wide empty-paragraph rect fails tight caret check so fallback kicks in.
        assert!(!is_tight_caret_rect(wide_box));
        assert!(is_tight_caret_rect(RECT {
            left: 140,
            top: 410,
            right: 146,
            bottom: 432,
        }));
    }

    #[test]
    fn trailing_selection_event_inherits_double_click_caret_grace_for_same_source() {
        let mut last = None;
        let t0 = Instant::now();
        assert!(resolve_effective_allow_caret(true, 10, &mut last, t0));
        // Late UIA notification 80ms later on the same window still allows caret Paste.
        assert!(resolve_effective_allow_caret(
            false,
            10,
            &mut last,
            t0 + Duration::from_millis(80)
        ));
        // Different foreground window or expired grace does not inherit allow_caret.
        assert!(!resolve_effective_allow_caret(
            false,
            20,
            &mut last,
            t0 + Duration::from_millis(80)
        ));
        assert!(!resolve_effective_allow_caret(
            false,
            10,
            &mut last,
            t0 + Duration::from_millis(400)
        ));
    }
}
