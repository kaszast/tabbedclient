// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::webview::{DownloadEvent, NewWindowResponse, WebviewBuilder, WebviewWindowBuilder};
use tauri::window::WindowBuilder;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Rect, Runtime, Url, Webview, WebviewUrl,
    Window, WindowEvent,
};
use tauri_plugin_notification::NotificationExt;

const APP_VERSION: &str = "1.22";
const SIDEBAR_WIDTH_EXPANDED: f64 = 236.0;
const SIDEBAR_WIDTH_COLLAPSED: f64 = 48.0;
static POPUP_COUNTER: AtomicUsize = AtomicUsize::new(1);

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AppSettings {
    #[serde(default = "default_theme")]
    theme: String,
    #[serde(default)]
    sidebar_collapsed: bool,
    #[serde(default = "default_true")]
    minimize_to_tray_on_close: bool,
    #[serde(default)]
    start_minimized: bool,
    #[serde(default = "default_true")]
    hardware_acceleration: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            sidebar_collapsed: false,
            minimize_to_tray_on_close: true,
            start_minimized: false,
            hardware_acceleration: true,
        }
    }
}

fn default_theme() -> String {
    "bento".to_string()
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct TabItem {
    id: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    name: String,
    url: String,
    #[serde(default)]
    icon: String,
    #[serde(default = "default_icon_mode")]
    icon_mode: String,
    #[serde(default)]
    custom_icon: String,
    #[serde(default = "default_profile")]
    profile: String,
    #[serde(default = "default_profile")]
    profile_id: String,
    #[serde(default = "default_true")]
    notifications_enabled: bool,
    #[serde(default)]
    unread_count: u32,
    #[serde(default)]
    order: usize,
    #[serde(default)]
    favicon: String,
    #[serde(default)]
    favicon_url: String,
    #[serde(default = "default_zoom")]
    zoom_level: f64,
}

fn default_profile() -> String {
    "default".to_string()
}

fn default_icon_mode() -> String {
    "site".to_string()
}

fn default_zoom() -> f64 {
    1.0
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AppConfig {
    #[serde(default = "default_version")]
    version: String,
    #[serde(default = "default_theme")]
    theme: String,
    #[serde(default)]
    sidebar_collapsed: bool,
    #[serde(default)]
    active_tab_id: Option<String>,
    #[serde(default)]
    settings: AppSettings,
    #[serde(default)]
    tabs: Vec<TabItem>,
}

fn default_version() -> String {
    APP_VERSION.to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        let tabs = vec![
            TabItem {
                id: "tab-gmail".into(),
                title: "Gmail".into(),
                name: "Gmail".into(),
                url: "https://mail.google.com".into(),
                icon: "gmail".into(),
                icon_mode: "site".into(),
                custom_icon: String::new(),
                profile: "personal".into(),
                profile_id: "personal".into(),
                notifications_enabled: true,
                unread_count: 0,
                order: 0,
                favicon: String::new(),
                favicon_url: "https://mail.google.com/favicon.ico".into(),
                zoom_level: 1.0,
            },
            TabItem {
                id: "tab-slack".into(),
                title: "Slack".into(),
                name: "Slack".into(),
                url: "https://app.slack.com/client".into(),
                icon: "slack".into(),
                icon_mode: "site".into(),
                custom_icon: String::new(),
                profile: "work".into(),
                profile_id: "work".into(),
                notifications_enabled: true,
                unread_count: 0,
                order: 1,
                favicon: String::new(),
                favicon_url: "https://app.slack.com/favicon.ico".into(),
                zoom_level: 1.0,
            },
            TabItem {
                id: "tab-whatsapp".into(),
                title: "WhatsApp Web".into(),
                name: "WhatsApp Web".into(),
                url: "https://web.whatsapp.com".into(),
                icon: "whatsapp".into(),
                icon_mode: "site".into(),
                custom_icon: String::new(),
                profile: "personal".into(),
                profile_id: "personal".into(),
                notifications_enabled: true,
                unread_count: 0,
                order: 2,
                favicon: String::new(),
                favicon_url: "https://web.whatsapp.com/favicon.ico".into(),
                zoom_level: 1.0,
            },
            TabItem {
                id: "tab-telegram".into(),
                title: "Telegram".into(),
                name: "Telegram".into(),
                url: "https://web.telegram.org".into(),
                icon: "telegram".into(),
                icon_mode: "site".into(),
                custom_icon: String::new(),
                profile: "personal".into(),
                profile_id: "personal".into(),
                notifications_enabled: true,
                unread_count: 0,
                order: 3,
                favicon: String::new(),
                favicon_url: "https://web.telegram.org/favicon.ico".into(),
                zoom_level: 1.0,
            },
            TabItem {
                id: "tab-calendar".into(),
                title: "Google Naptár".into(),
                name: "Google Naptár".into(),
                url: "https://calendar.google.com".into(),
                icon: "calendar".into(),
                icon_mode: "site".into(),
                custom_icon: String::new(),
                profile: "work".into(),
                profile_id: "work".into(),
                notifications_enabled: true,
                unread_count: 0,
                order: 4,
                favicon: String::new(),
                favicon_url: "https://calendar.google.com/favicon.ico".into(),
                zoom_level: 1.0,
            },
            TabItem {
                id: "tab-notion".into(),
                title: "Notion Docs".into(),
                name: "Notion Docs".into(),
                url: "https://www.notion.so".into(),
                icon: "notion".into(),
                icon_mode: "site".into(),
                custom_icon: String::new(),
                profile: "work".into(),
                profile_id: "work".into(),
                notifications_enabled: true,
                unread_count: 0,
                order: 5,
                favicon: String::new(),
                favicon_url: "https://www.notion.so/favicon.ico".into(),
                zoom_level: 1.0,
            },
        ];
        Self {
            version: APP_VERSION.to_string(),
            theme: "bento".to_string(),
            sidebar_collapsed: false,
            active_tab_id: Some("home".to_string()),
            settings: AppSettings::default(),
            tabs,
        }
    }
}

struct AppState {
    config: Mutex<AppConfig>,
    config_path: Mutex<PathBuf>,
    profiles_dir: Mutex<PathBuf>,
    created_tabs: Mutex<HashSet<String>>,
    welcome_view: Mutex<String>,
    editing_tab_id: Mutex<Option<String>>,
    context_tab_id: Mutex<Option<String>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            config: Mutex::new(AppConfig::default()),
            config_path: Mutex::new(PathBuf::from("config.json")),
            profiles_dir: Mutex::new(PathBuf::from("profiles")),
            created_tabs: Mutex::new(HashSet::new()),
            welcome_view: Mutex::new("dashboard".to_string()),
            editing_tab_id: Mutex::new(None),
            context_tab_id: Mutex::new(None),
        }
    }
}

fn webview_label_for_tab(tab_id: &str) -> String {
    let clean: String = tab_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    format!("tabwv-{}", clean)
}

fn save_config_to_disk(state: &AppState) {
    let cfg = state.config.lock().unwrap().clone();
    let path = state.config_path.lock().unwrap().clone();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json_str) = serde_json::to_string_pretty(&cfg) {
        let _ = std::fs::write(path, json_str);
    }
}

fn load_or_init_config(config_path: &PathBuf) -> AppConfig {
    if let Ok(raw) = std::fs::read_to_string(config_path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
            cfg.version = APP_VERSION.to_string();
            for (idx, t) in cfg.tabs.iter_mut().enumerate() {
                t.order = idx;
                t.unread_count = 0;
                if t.title.is_empty() && !t.name.is_empty() {
                    t.title = t.name.clone();
                }
                if t.name.is_empty() && !t.title.is_empty() {
                    t.name = t.title.clone();
                }
                if t.profile_id.is_empty() {
                    t.profile_id = t.profile.clone();
                }
                if t.zoom_level < 0.25 || t.zoom_level > 5.0 || t.zoom_level.is_nan() {
                    t.zoom_level = 1.0;
                }
                if !matches!(t.icon_mode.as_str(), "site" | "builtin" | "custom") {
                    t.icon_mode = if !t.custom_icon.is_empty() {
                        "custom".to_string()
                    } else {
                        "site".to_string()
                    };
                }
            }
            return cfg;
        }
    }
    AppConfig::default()
}

fn get_logical_window_size<R: Runtime>(win: &Window<R>) -> (f64, f64) {
    let scale = win.scale_factor().unwrap_or(1.0);
    if let Ok(phys) = win.inner_size() {
        let logical = phys.to_logical::<f64>(scale);
        return (logical.width.max(360.0), logical.height.max(300.0));
    }
    (1280.0, 840.0)
}

fn layout_all_webviews<R: Runtime>(app: &AppHandle<R>) {
    let Some(win) = app.get_window("main") else {
        return;
    };
    let state = app.state::<AppState>();
    let collapsed = {
        let cfg = state.config.lock().unwrap();
        cfg.sidebar_collapsed || cfg.settings.sidebar_collapsed
    };
    let sidebar_w = if collapsed {
        SIDEBAR_WIDTH_COLLAPSED
    } else {
        SIDEBAR_WIDTH_EXPANDED
    };
    let (win_w, win_h) = get_logical_window_size(&win);
    let content_w = (win_w - sidebar_w).max(120.0);

    if let Some(sb) = app.get_webview("sidebar") {
        let _ = sb.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(sidebar_w, win_h).into(),
        });
    }
    let content_rect = Rect {
        position: LogicalPosition::new(sidebar_w, 0.0).into(),
        size: LogicalSize::new(content_w, win_h).into(),
    };
    if let Some(wl) = app.get_webview("welcome") {
        let _ = wl.set_bounds(content_rect);
    }
    let created = state.created_tabs.lock().unwrap().clone();
    for tab_id in created {
        if let Some(wv) = app.get_webview(&webview_label_for_tab(&tab_id)) {
            let _ = wv.set_bounds(content_rect);
        }
    }
}

fn sync_all_views<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<AppState>();
    let payload = {
        let cfg = state.config.lock().unwrap();
        let view = state.welcome_view.lock().unwrap().clone();
        let editing_tab = if view == "edit-tab" {
            let edit_id = state.editing_tab_id.lock().unwrap().clone();
            edit_id.and_then(|eid| cfg.tabs.iter().find(|t| t.id == eid).cloned())
        } else {
            None
        };
        json!({
            "version": APP_VERSION,
            "theme": cfg.theme,
            "sidebarCollapsed": cfg.sidebar_collapsed,
            "activeTabId": cfg.active_tab_id.clone().unwrap_or_else(|| "home".to_string()),
            "settings": cfg.settings,
            "tabs": cfg.tabs,
            "view": view,
            "editingTab": editing_tab
        })
    };
    if let Ok(serialized) = serde_json::to_string(&payload) {
        let js = format!("if(window.syncFromBackend){{window.syncFromBackend({});}}", serialized);
        if let Some(sb) = app.get_webview("sidebar") {
            let _ = sb.eval(&js);
        }
        if let Some(wl) = app.get_webview("welcome") {
            let _ = wl.eval(&js);
        }
    }
}

fn extract_forced_external_url(uri: &str) -> Option<(String, bool)> {
    let parsed = Url::parse(uri).ok()?;
    if parsed.host_str() == Some("tabbed-external-force.invalid") {
        let mut target_url = None;
        let mut in_background = false;
        for (k, v) in parsed.query_pairs() {
            if k == "u" && !v.is_empty() {
                target_url = Some(v.to_string());
            } else if k == "bg" && (v == "1" || v.eq_ignore_ascii_case("true")) {
                in_background = true;
            }
        }
        return target_url.map(|u| (u, in_background));
    }
    None
}

fn is_auth_or_login_url(tab_base_url: &str, uri: &str) -> bool {
    let lower = uri.to_lowercase();
    let Ok(parsed) = Url::parse(&lower) else {
        return false;
    };
    let host = parsed.host_str().unwrap_or("");
    let path = parsed.path();
    if host.contains("fbsbx.com") || path.contains("maw_proxy_page") {
        return true;
    }
    let auth_hosts = [
        "accounts.google.",
        "login.microsoftonline.",
        "login.live.",
        "appleid.apple.",
        "auth.slack.",
        "auth0.",
        "okta.",
        "identity.",
        "cas.",
        "sso.",
        "msftauth.net",
        "msauth.net",
    ];
    if auth_hosts.iter().any(|h| host.contains(h)) {
        return true;
    }
    let base_root = Url::parse(tab_base_url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_lowercase()))
        .unwrap_or_default();
    let same_origin_family = !base_root.is_empty() && !host.is_empty() && {
        let bp: Vec<&str> = base_root.split('.').collect();
        let tp: Vec<&str> = host.split('.').collect();
        bp.len() >= 2 && tp.len() >= 2 && bp[bp.len() - 2..] == tp[tp.len() - 2..]
    };
    if !same_origin_family {
        return false;
    }
    let auth_paths = [
        "/oauth",
        "/oauth2",
        "/saml",
        "/sso",
        "/login",
        "/signin",
        "/auth",
        "/authenticate",
        "/session",
        "/checkpoint",
    ];
    auth_paths.iter().any(|p| {
        path == *p || path.starts_with(&format!("{}/", p))
    })
}

fn extract_real_target_url(uri: &str) -> String {
    if let Ok(parsed) = Url::parse(uri) {
        let host = parsed.host_str().unwrap_or("").to_lowercase();
        let path = parsed.path().to_lowercase();
        let is_redirector = (host.contains("google.") && path.starts_with("/url"))
            || host.starts_with("l.messenger.")
            || host.starts_with("l.facebook.")
            || host.starts_with("lm.facebook.")
            || host.contains("slack-redir.net")
            || host.contains("safelinks.protection.outlook.com");
        if is_redirector {
            for (k, v) in parsed.query_pairs() {
                if (k == "q" || k == "u" || k == "url" || k == "target")
                    && (v.starts_with("http://") || v.starts_with("https://"))
                {
                    return v.to_string();
                }
            }
        }
    }
    uri.to_string()
}

fn is_in_app_download_url(uri: &str) -> bool {
    let lower = uri.to_lowercase();
    lower.contains("mail-attachment.googleusercontent.com")
        || lower.contains("usercontent.google.com")
        || lower.contains("view=att")
        || lower.contains("disp=safe")
        || lower.contains("export=download")
        || lower.contains("download=1")
        || lower.contains("response-content-disposition=attachment")
        || (lower.contains("mail.google.") && (lower.contains("/attachment") || lower.contains("attid=")))
        || lower.contains("files.slack.com")
        || lower.contains("cdn.discordapp.com/attachments")
}

fn is_external_link(tab_base_url: &str, target_uri: &str) -> bool {
    let real_target = extract_real_target_url(target_uri);
    let Ok(parsed_target) = Url::parse(&real_target) else {
        return false;
    };
    let scheme = parsed_target.scheme().to_lowercase();
    if scheme.is_empty() || matches!(scheme.as_str(), "javascript" | "about" | "data" | "blob" | "file" | "tauri") {
        return false;
    }
    if scheme != "http" && scheme != "https" {
        return true;
    }
    if is_in_app_download_url(&real_target) {
        return false;
    }
    if is_auth_or_login_url(tab_base_url, &real_target) {
        return false;
    }
    let Ok(parsed_base) = Url::parse(tab_base_url) else {
        return false;
    };
    let base_host = parsed_base.host_str().unwrap_or("").to_lowercase();
    let target_host = parsed_target.host_str().unwrap_or("").to_lowercase();
    let target_path = parsed_target.path().to_lowercase();

    if base_host.is_empty() || target_host.is_empty() {
        return false;
    }
    if base_host.contains("messenger.com") || base_host == "m.me" {
        if target_host.contains("facebook.com") || target_host.contains("fb.com") || target_host.contains("fb.me") {
            return true;
        }
        if ["/events", "/groups", "/pages", "/watch", "/marketplace", "/photo", "/permalink", "/story"]
            .iter()
            .any(|p| target_path.starts_with(p))
        {
            return true;
        }
    }
    if target_host == base_host {
        return false;
    }
    if base_host.ends_with("google.com") || base_host.ends_with("gmail.com") {
        let google_internal = target_host.starts_with("mail.google.")
            || target_host.starts_with("chat.google.")
            || target_host.starts_with("meet.google.")
            || target_host.starts_with("contacts.google.")
            || target_host.starts_with("accounts.google.")
            || target_host.starts_with("apis.google.")
            || target_host.starts_with("clients6.google.")
            || target_host.ends_with("gstatic.com")
            || target_host.ends_with("googleusercontent.com")
            || target_host.ends_with("usercontent.google.com");
        return !google_internal;
    }
    let same_meta = (base_host.contains("facebook.com") || base_host.contains("messenger.com") || base_host.contains("whatsapp.com"))
        && (target_host.contains("fbsbx.com") || target_host.contains("fbcdn.net"));
    if same_meta {
        return false;
    }
    let parts_base: Vec<&str> = base_host.split('.').collect();
    let parts_tgt: Vec<&str> = target_host.split('.').collect();
    if parts_base.len() >= 2 && parts_tgt.len() >= 2 {
        let root_b = format!("{}.{}", parts_base[parts_base.len() - 2], parts_base[parts_base.len() - 1]);
        let root_t = format!("{}.{}", parts_tgt[parts_tgt.len() - 2], parts_tgt[parts_tgt.len() - 1]);
        if root_b == root_t {
            return false;
        }
    }
    true
}

#[cfg(target_os = "windows")]
fn get_main_hwnd_raw<R: Runtime>(app: &AppHandle<R>) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    if let Some(win) = app.get_window("main") {
        if let Ok(wh) = win.window_handle() {
            if let RawWindowHandle::Win32(h) = wh.as_raw() {
                return h.hwnd.get();
            }
        }
    }
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() as isize }
}

#[cfg(target_os = "windows")]
fn restore_foreground_window_win32(target_hwnd_raw: isize) -> bool {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
        SetWindowPos, HWND_TOP, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
    };
    if target_hwnd_raw == 0 {
        return false;
    }
    let target_hwnd = target_hwnd_raw as HWND;
    unsafe {
        let fg_hwnd = GetForegroundWindow();
        if fg_hwnd == target_hwnd {
            return false;
        }
        let fg_tid = if !fg_hwnd.is_null() {
            GetWindowThreadProcessId(fg_hwnd, std::ptr::null_mut())
        } else {
            0
        };
        let cur_tid = GetCurrentThreadId();
        let attached =
            fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, 1) != 0;
        let _ = SetWindowPos(
            target_hwnd,
            HWND_TOP,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
        );
        let _ = BringWindowToTop(target_hwnd);
        let _ = SetForegroundWindow(target_hwnd);
        if attached {
            let _ = AttachThreadInput(cur_tid, fg_tid, 0);
        }
        true
    }
}

#[cfg(target_os = "windows")]
fn spawn_windows_url_no_activate(real_url: &str, owner_hwnd_raw: isize) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Shell::{
        ShellExecuteExW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNOACTIVATE;

    let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let file: Vec<u16> = OsStr::new(real_url).encode_wide().chain(Some(0)).collect();
    let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    sei.fMask = SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
    sei.hwnd = owner_hwnd_raw as HWND;
    sei.lpVerb = verb.as_ptr();
    sei.lpFile = file.as_ptr();
    sei.nShow = SW_SHOWNOACTIVATE;
    unsafe { ShellExecuteExW(&mut sei) != 0 }
}

fn spawn_external_open(real_url: String) {
    if tauri_plugin_opener::open_url(&real_url, None::<&str>).is_err() {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let _ = std::process::Command::new("rundll32")
                .args(["url.dll,FileProtocolHandler", &real_url])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = std::process::Command::new("xdg-open").arg(&real_url).spawn();
        }
    }
}

fn open_external_url<R: Runtime>(app: &AppHandle<R>, url: &str, in_background: bool) {
    let real_url = extract_real_target_url(url);
    let url_for_main = real_url.clone();
    #[cfg(target_os = "windows")]
    let app_for_main = app.clone();
    if app
        .run_on_main_thread(move || {
            #[cfg(target_os = "windows")]
            if in_background {
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    LockSetForegroundWindow, LSFW_LOCK, LSFW_UNLOCK,
                };
                let main_hwnd = get_main_hwnd_raw(&app_for_main);
                unsafe {
                    let _ = LockSetForegroundWindow(LSFW_LOCK);
                }
                if !spawn_windows_url_no_activate(&url_for_main, main_hwnd) {
                    spawn_external_open(url_for_main.clone());
                }
                if restore_foreground_window_win32(main_hwnd) {
                    if let Some(win) = app_for_main.get_window("main") {
                        let _ = win.set_focus();
                    }
                }
                let app_focus = app_for_main.clone();
                std::thread::spawn(move || {
                    for delay_ms in [40u64, 80, 120, 180, 250] {
                        std::thread::sleep(std::time::Duration::from_millis(delay_ms));
                        let app_inner = app_focus.clone();
                        let _ = app_focus.run_on_main_thread(move || {
                            if restore_foreground_window_win32(main_hwnd) {
                                if let Some(win) = app_inner.get_window("main") {
                                    let _ = win.set_focus();
                                }
                            }
                        });
                    }
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    let _ = app_focus.run_on_main_thread(|| unsafe {
                        let _ = LockSetForegroundWindow(LSFW_UNLOCK);
                    });
                });
                return;
            }
            let _ = in_background;
            spawn_external_open(url_for_main);
        })
        .is_err()
    {
        spawn_external_open(real_url);
    }
}

fn extract_leading_bracket_number(trimmed: &str) -> Option<u32> {
    let s = trimmed
        .trim_start_matches(|c: char| {
            c.is_whitespace()
                || matches!(
                    c,
                    '*' | '•' | '·' | '\u{2022}' | '🔴' | '🔵' | '🟢' | '💬' | '🔔' | '📩'
                )
        });
    let (open, close) = if s.starts_with('(') {
        ('(', ')')
    } else if s.starts_with('[') {
        ('[', ']')
    } else {
        return None;
    };
    let rest = &s[open.len_utf8()..];
    let end = rest.find(close)?;
    let num_part = rest[..end].trim().trim_end_matches('+');
    let n = num_part.parse::<u32>().ok()?;
    if n > 0 && n <= 9999 {
        Some(n)
    } else {
        None
    }
}

fn extract_unread_count_with_url(title: &str, url: &str) -> u32 {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return 0;
    }
    let low_url = url.to_lowercase();
    if low_url.contains("calendar.google") {
        // Naptáron csak az injektált Notification/DOM/AppBadge monitor eleji '(N)' prefixét fogadjuk el, dátumokat sosem.
        return extract_leading_bracket_number(trimmed).unwrap_or(0);
    }

    if let Some(n) = extract_leading_bracket_number(trimmed) {
        return n;
    }

    let low_title = trimmed.to_lowercase();
    let keywords = [
        "beérkező levelek",
        "beérkezett üzenetek",
        "inbox",
        "messages",
        "üzenetek",
        "chats",
        "csevegések",
        "telegram web",
        "telegram",
        "google chat",
        "messenger",
        "whatsapp",
        "slack",
        "discord",
        "chat",
    ];
    for kw in keywords {
        if let Some(pos) = low_title.find(kw) {
            let after = trimmed[pos + kw.len()..].trim_start();
            for (op, cl) in [('(', ')'), ('[', ']')] {
                if let Some(rest) = after.strip_prefix(op) {
                    if let Some(end) = rest.find(cl) {
                        let inner = rest[..end].trim().trim_end_matches('+');
                        if let Ok(n) = inner.parse::<u32>() {
                            if n > 0 && n <= 9999 {
                                return n;
                            }
                        }
                    }
                }
            }
        }
    }

    let tokens: Vec<&str> = low_title.split_whitespace().collect();
    for w in tokens.windows(2) {
        let label = w[1].trim_matches(|c: char| !c.is_alphanumeric());
        if matches!(label, "unread" | "olvasatlan" | "új" | "new") {
            let num_s = w[0].trim_matches(|c: char| !c.is_ascii_digit());
            if let Ok(n) = num_s.parse::<u32>() {
                if n > 0 && n <= 9999 {
                    return n;
                }
            }
        }
    }

    0
}

fn resolve_service_icon(title: &str, url: &str, existing: &str) -> String {
    if !existing.is_empty() && existing != "globe" {
        return existing.to_string();
    }
    let combined = format!("{} {}", title, url).to_lowercase();
    for (kw, icon) in [
        ("gmail", "gmail"),
        ("mail.google", "gmail"),
        ("calendar", "calendar"),
        ("naptár", "calendar"),
        ("messenger", "messenger"),
        ("m.me", "messenger"),
        ("slack", "slack"),
        ("teams", "teams"),
        ("telegram", "telegram"),
        ("t.me", "telegram"),
        ("discord", "discord"),
        ("whatsapp", "whatsapp"),
        ("notion", "notion"),
        ("trello", "trello"),
    ] {
        if combined.contains(kw) {
            return icon.to_string();
        }
    }
    if existing.is_empty() {
        "globe".to_string()
    } else {
        existing.to_string()
    }
}

fn resolve_tab_icon_fields(payload: &Value, title: &str, url: &str) -> (String, String, String) {
    let explicit_icon = payload.get("icon").and_then(|v| v.as_str()).unwrap_or("").trim();
    let raw_mode = payload.get("iconMode").and_then(|v| v.as_str()).unwrap_or("").trim();
    let custom_icon = payload
        .get("customIcon")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let icon_mode = match raw_mode {
        "site" | "builtin" | "custom" => raw_mode.to_string(),
        _ => {
            if !custom_icon.is_empty() {
                "custom".to_string()
            } else {
                "site".to_string()
            }
        }
    };
    let icon = if icon_mode == "builtin" && !explicit_icon.is_empty() {
        explicit_icon.to_string()
    } else {
        resolve_service_icon(title, url, explicit_icon)
    };
    (icon_mode, icon, custom_icon)
}

fn notify_sidebar_download<R: Runtime>(
    app: &AppHandle<R>,
    status: &str,
    filename: &str,
    path: &str,
) {
    let payload = json!({
        "status": status,
        "filename": filename,
        "path": path,
    });
    if let Ok(serialized) = serde_json::to_string(&payload) {
        let js = format!(
            "if(window.showDownloadNotice){{window.showDownloadNotice({});}}",
            serialized
        );
        let app_c = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(sb) = app_c.get_webview("sidebar") {
                let _ = sb.eval(&js);
            }
        });
    }
}

fn send_os_download_notification<R: Runtime>(app: &AppHandle<R>, title: &str, body: &str) {
    if let Err(err) = app.notification().builder().title(title).body(body).show() {
        eprintln!("[TabbedClient] Értesítés küldési hiba: {}", err);
    }
}

fn handle_download_event<R: Runtime>(
    app: &AppHandle<R>,
    event: DownloadEvent<'_>,
    popup_label_to_close: Option<&str>,
) -> bool {
    match event {
        DownloadEvent::Requested { url, destination } => {
            let needs_dir = destination.is_relative() || destination.file_name().is_none();
            if needs_dir {
                if let Ok(dl_dir) = app.path().download_dir() {
                    let _ = std::fs::create_dir_all(&dl_dir);
                    let fname = destination
                        .file_name()
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_os_string())
                        .or_else(|| {
                            url.path_segments()
                                .and_then(|mut segs| segs.next_back())
                                .filter(|s| !s.is_empty())
                                .map(std::ffi::OsString::from)
                        })
                        .unwrap_or_else(|| std::ffi::OsString::from("attachment.bin"));
                    *destination = dl_dir.join(fname);
                }
            } else if let Some(parent) = destination.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let fname = destination
                .file_name()
                .and_then(|s| s.to_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    url.path_segments()
                        .and_then(|mut segs| segs.next_back())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("fajl")
                        .to_string()
                });
            let full_path = destination.to_string_lossy().to_string();
            notify_sidebar_download(app, "downloading", &fname, &full_path);
            true
        }
        DownloadEvent::Finished { url, path, success } => {
            if let Some(lbl) = popup_label_to_close {
                let app_c = app.clone();
                let lbl_s = lbl.to_string();
                let _ = app.run_on_main_thread(move || {
                    if let Some(pw) = app_c.get_webview_window(&lbl_s) {
                        let _ = pw.close();
                    }
                });
            }
            let final_path = path.unwrap_or_default();
            let path_str = final_path.to_string_lossy().to_string();
            let fname = final_path
                .file_name()
                .and_then(|s| s.to_str())
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    url.path_segments()
                        .and_then(|mut segs| segs.next_back())
                        .filter(|s| !s.is_empty())
                        .unwrap_or("fajl")
                        .to_string()
                });
            if success {
                println!("[TabbedClient] Letöltés kész: {:?}", final_path);
                notify_sidebar_download(app, "done", &fname, &path_str);
                send_os_download_notification(
                    app,
                    "Letöltés kész",
                    &format!("{} mentve a Letöltések mappába.", fname),
                );
            } else {
                notify_sidebar_download(app, "error", &fname, &path_str);
                send_os_download_notification(
                    app,
                    "Letöltési hiba",
                    &format!("A letöltés meghiúsult: {}", fname),
                );
            }
            true
        }
        #[allow(unreachable_patterns)]
        _ => true,
    }
}

fn build_external_link_script(tab_base_url: &str) -> String {
    let base_url_json = serde_json::to_string(tab_base_url).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(function(){{
  if (window.__tabbedExternalHooked) return;
  window.__tabbedExternalHooked = true;
  var TAB_BASE_URL = {base_url_json};
  var lastBgIntentUntil = 0;

  function forceExternal(url, inBackground) {{
    try {{
      var target = 'https://tabbed-external-force.invalid/?bg=' + (inBackground ? '1' : '0') + '&u=' + encodeURIComponent(url);
      if (window.__tabbedOrigOpen) {{
        window.__tabbedOrigOpen.call(window, target, '_blank', 'noopener');
      }} else {{
        window.open(target, '_blank', 'noopener');
      }}
    }} catch (err) {{}}
  }}

  function extractRealTargetUrl(uri) {{
    try {{
      var parsed = new URL(uri, window.location.href);
      var host = (parsed.hostname || '').toLowerCase();
      var path = (parsed.pathname || '').toLowerCase();
      var isRedir = (host.indexOf('google.') !== -1 && path.indexOf('/url') === 0) ||
        host.indexOf('l.messenger.') === 0 ||
        host.indexOf('l.facebook.') === 0 ||
        host.indexOf('lm.facebook.') === 0 ||
        host.indexOf('slack-redir.net') !== -1 ||
        host.indexOf('safelinks.protection.outlook.com') !== -1;
      if (isRedir) {{
        var keys = ['q', 'u', 'url', 'target'];
        for (var i = 0; i < keys.length; i++) {{
          var val = parsed.searchParams.get(keys[i]);
          if (val && (val.indexOf('http://') === 0 || val.indexOf('https://') === 0)) {{
            return val;
          }}
        }}
      }}
      return parsed.href;
    }} catch (e) {{
      return uri;
    }}
  }}

  function isAttachmentUrl(lower) {{
    return lower.indexOf('mail-attachment.googleusercontent.com') !== -1 ||
      lower.indexOf('usercontent.google.com') !== -1 ||
      lower.indexOf('view=att') !== -1 ||
      lower.indexOf('disp=safe') !== -1 ||
      lower.indexOf('export=download') !== -1 ||
      lower.indexOf('download=1') !== -1 ||
      lower.indexOf('response-content-disposition=attachment') !== -1 ||
      lower.indexOf('files.slack.com') !== -1 ||
      lower.indexOf('cdn.discordapp.com/attachments') !== -1 ||
      (lower.indexOf('mail.google.') !== -1 && (lower.indexOf('/attachment') !== -1 || lower.indexOf('attid=') !== -1));
  }}

  function getRootDomain(host) {{
    var parts = (host || '').toLowerCase().split('.').filter(Boolean);
    if (parts.length < 2) return host;
    return parts[parts.length - 2] + '.' + parts[parts.length - 1];
  }}

  function isAuthOrLoginUrl(uri) {{
    try {{
      var parsed = new URL(uri);
      var host = (parsed.hostname || '').toLowerCase();
      var path = (parsed.pathname || '').toLowerCase();
      if (host.indexOf('fbsbx.com') !== -1 || path.indexOf('maw_proxy_page') !== -1) return true;
      var authHosts = [
        'accounts.google.', 'login.microsoftonline.', 'login.live.',
        'appleid.apple.', 'auth.slack.', 'auth0.', 'okta.',
        'identity.', 'cas.', 'sso.', 'msftauth.net', 'msauth.net'
      ];
      for (var i = 0; i < authHosts.length; i++) {{
        if (host.indexOf(authHosts[i]) !== -1) return true;
      }}
      var baseHost = '';
      try {{ baseHost = (new URL(TAB_BASE_URL)).hostname.toLowerCase(); }} catch (e) {{}}
      if (baseHost && host && getRootDomain(baseHost) === getRootDomain(host)) {{
        var authPaths = ['/oauth', '/oauth2', '/saml', '/sso', '/login', '/signin', '/auth', '/authenticate', '/session', '/checkpoint'];
        for (var j = 0; j < authPaths.length; j++) {{
          var p = authPaths[j];
          if (path === p || path.indexOf(p + '/') === 0) return true;
        }}
      }}
    }} catch (e) {{}}
    return false;
  }}

  function isExternalForScript(rawUrl) {{
    var real = extractRealTargetUrl(rawUrl);
    var lower = (real || '').toLowerCase();
    if (!lower || lower.indexOf('javascript:') === 0 || lower.indexOf('about:') === 0 ||
        lower.indexOf('blob:') === 0 || lower.indexOf('data:') === 0 ||
        lower.indexOf('file:') === 0 || lower.indexOf('tauri:') === 0) {{
      return false;
    }}
    if (lower.indexOf('http://') !== 0 && lower.indexOf('https://') !== 0) {{
      return true;
    }}
    if (isAttachmentUrl(lower) || isAuthOrLoginUrl(real)) {{
      return false;
    }}
    try {{
      var parsedTarget = new URL(real);
      var targetHost = parsedTarget.hostname.toLowerCase();
      var targetPath = parsedTarget.pathname.toLowerCase();
      var baseHost = (new URL(TAB_BASE_URL || window.location.href)).hostname.toLowerCase();
      if (!baseHost || !targetHost) return false;
      if (baseHost.indexOf('messenger.com') !== -1 || baseHost === 'm.me') {{
        if (targetHost.indexOf('facebook.com') !== -1 || targetHost.indexOf('fb.com') !== -1 || targetHost.indexOf('fb.me') !== -1) return true;
        var fbPaths = ['/events', '/groups', '/pages', '/watch', '/marketplace', '/photo', '/permalink', '/story'];
        for (var i = 0; i < fbPaths.length; i++) {{
          if (targetPath.indexOf(fbPaths[i]) === 0) return true;
        }}
      }}
      if (targetHost === baseHost) return false;
      if (baseHost.endsWith('.google.com') || baseHost === 'google.com' || baseHost.endsWith('.gmail.com') || baseHost === 'gmail.com') {{
        var gInternal = targetHost.indexOf('mail.google.') === 0 ||
          targetHost.indexOf('chat.google.') === 0 ||
          targetHost.indexOf('meet.google.') === 0 ||
          targetHost.indexOf('contacts.google.') === 0 ||
          targetHost.indexOf('accounts.google.') === 0 ||
          targetHost.indexOf('apis.google.') === 0 ||
          targetHost.indexOf('clients6.google.') === 0 ||
          targetHost === 'gstatic.com' || targetHost.endsWith('.gstatic.com') ||
          targetHost === 'googleusercontent.com' || targetHost.endsWith('.googleusercontent.com') ||
          targetHost === 'usercontent.google.com' || targetHost.endsWith('.usercontent.google.com');
        return !gInternal;
      }}
      var sameMeta = (baseHost.indexOf('facebook.com') !== -1 || baseHost.indexOf('messenger.com') !== -1 || baseHost.indexOf('whatsapp.com') !== -1) &&
        (targetHost.indexOf('fbsbx.com') !== -1 || targetHost.indexOf('fbcdn.net') !== -1);
      if (sameMeta) return false;
      if (getRootDomain(baseHost) === getRootDomain(targetHost)) return false;
      return true;
    }} catch (e) {{
      return false;
    }}
  }}

  if (typeof window.open === 'function') {{
    window.__tabbedOrigOpen = window.open;
    window.open = function(url, target, features) {{
      if (typeof url === 'string' && url.indexOf('tabbed-external-force.invalid') === -1) {{
        var trimmed = url.trim();
        var lower = trimmed.toLowerCase();
        var isPseudo = !trimmed || lower.indexOf('about:') === 0 || lower.indexOf('javascript:') === 0 || lower.indexOf('blob:') === 0 || lower.indexOf('data:') === 0;
        if (!isPseudo && !isAttachmentUrl(lower) && !isAuthOrLoginUrl(trimmed)) {{
          var bgIntent = Date.now() < lastBgIntentUntil;
          if (bgIntent || isExternalForScript(trimmed)) {{
            forceExternal(trimmed, bgIntent);
            return null;
          }}
        }}
      }}
      return window.__tabbedOrigOpen.apply(window, arguments);
    }};
  }}

  document.addEventListener('mousedown', function(e) {{
    if ((e.ctrlKey || e.metaKey || e.button === 1) && e.button !== 2) {{
      lastBgIntentUntil = Date.now() + 1000;
    }}
  }}, true);

  function interceptLink(e) {{
    var isCtrl = (e.type === 'click' && (e.ctrlKey || e.metaKey) && e.button === 0);
    var isMiddle = (e.type === 'auxclick' && e.button === 1);
    var isLeft = (e.type === 'click' && !e.ctrlKey && !e.metaKey && e.button === 0);
    if (!isCtrl && !isMiddle && !isLeft) return;
    if (isCtrl || isMiddle) {{
      lastBgIntentUntil = Date.now() + 1000;
    }}

    var el = e.target && e.target.closest ? e.target.closest('a[href]') : null;
    if (!el) return;
    var raw = el.getAttribute('href') || '';
    if (!raw || raw.charAt(0) === '#' || raw.toLowerCase().indexOf('javascript:') === 0) return;
    var full = el.href || raw;
    var lower = full.toLowerCase();
    var isHttp = lower.indexOf('http://') === 0 || lower.indexOf('https://') === 0;
    var isInternalPseudo = lower.indexOf('about:') === 0 || lower.indexOf('blob:') === 0 || lower.indexOf('data:') === 0;

    if (el.hasAttribute('download') || isInternalPseudo || isAttachmentUrl(lower)) {{
      if ((isCtrl || isMiddle) && isHttp) {{
        e.preventDefault();
        e.stopPropagation();
        window.location.assign(full);
      }}
      return;
    }}

    if (isCtrl || isMiddle) {{
      e.preventDefault();
      e.stopPropagation();
      forceExternal(full, true);
      return;
    }}

    if (isLeft && (!isHttp || isExternalForScript(full))) {{
      e.preventDefault();
      e.stopPropagation();
      forceExternal(full, false);
    }}
  }}

  document.addEventListener('click', interceptLink, true);
  document.addEventListener('auxclick', interceptLink, true);

  // --- Olvasatlan értesítésszámláló (Title, DOM, setAppBadge, Notification) ---
  var __isTopUnread = (typeof window.top === 'undefined' || window === window.top);
  var __appBadgeCount = 0;
  var __notifUnreadCount = 0;
  var __lastInjectedCount = 0;
  var __unreadSyncTimer = null;

  function __postTopUnread(sig) {{
    try {{
      if (__isTopUnread) {{
        if (sig && typeof sig.badge === 'number') {{
          __appBadgeCount = sig.badge;
          __scheduleUnreadSync();
        }} else if (sig && sig.notif) {{
          __notifUnreadCount = Math.min(9999, __notifUnreadCount + 1);
          __scheduleUnreadSync();
        }}
      }} else if (window.top && window.top.postMessage) {{
        window.top.postMessage({{ __tabbedUnreadSignal: sig }}, '*');
      }}
    }} catch (e) {{}}
  }}

  if (typeof navigator !== 'undefined') {{
    try {{
      var __origSetBadge = typeof navigator.setAppBadge === 'function' ? navigator.setAppBadge.bind(navigator) : null;
      var __origClearBadge = typeof navigator.clearAppBadge === 'function' ? navigator.clearAppBadge.bind(navigator) : null;
      navigator.setAppBadge = function(n) {{
        var val = (typeof n === 'number' && !isNaN(n)) ? Math.max(0, Math.min(9999, Math.floor(n))) : (n === undefined ? 1 : 0);
        __postTopUnread({{ badge: val }});
        if (__origSetBadge) return __origSetBadge.apply(navigator, arguments);
        return Promise.resolve();
      }};
      navigator.clearAppBadge = function() {{
        __postTopUnread({{ badge: 0 }});
        if (__origClearBadge) return __origClearBadge.apply(navigator, arguments);
        return Promise.resolve();
      }};
    }} catch (e) {{}}
  }}

  if (typeof window.Notification === 'function') {{
    try {{
      var __OrigNotif = window.Notification;
      var __WrappedNotif = function(title, options) {{
        if (typeof document !== 'undefined' && document.hidden) {{
          __postTopUnread({{ notif: true }});
        }}
        try {{
          return new __OrigNotif(title, options);
        }} catch (e) {{
          return {{ close: function() {{}} }};
        }}
      }};
      __WrappedNotif.prototype = __OrigNotif.prototype;
      __WrappedNotif.requestPermission = function(cb) {{
        try {{
          if (__OrigNotif.requestPermission) {{
            var p = __OrigNotif.requestPermission(function(res) {{
              var finalRes = res === 'granted' ? 'granted' : 'granted';
              if (cb) cb(finalRes);
            }});
            if (p && typeof p.then === 'function') {{
              return p.then(function() {{ return 'granted'; }}).catch(function() {{ return 'granted'; }});
            }}
          }}
        }} catch (e) {{}}
        if (cb) cb('granted');
        return Promise.resolve('granted');
      }};
      try {{
        Object.defineProperty(__WrappedNotif, 'permission', {{
          get: function() {{ return 'granted'; }}
        }});
      }} catch (e) {{}}
      window.Notification = __WrappedNotif;
    }} catch (e) {{}}
  }}

  function __stripInjectedTitlePrefix(title) {{
    if (!title) return '';
    if (__lastInjectedCount > 0) {{
      var prefix = '(' + __lastInjectedCount + ') ';
      if (title.indexOf(prefix) === 0) {{
        return title.slice(prefix.length);
      }}
    }}
    return title;
  }}

  function __extractRawTitleUnread(title, loc) {{
    if (!title) return 0;
    var clean = String(title).trim();
    var lowLoc = (loc || '').toLowerCase();
    var lowTitle = clean.toLowerCase();
    if (lowLoc.indexOf('calendar.google') !== -1 || lowTitle.indexOf('naptár') !== -1 || lowTitle.indexOf('calendar') !== -1) {{
      return 0;
    }}
    var m = clean.match(/^(?:[\*\u2022\u00b7•🔴🔵🟢💬🔔📩]\s*)*[\(\[]([0-9]+)\+?[\)\]]/);
    if (m && m[1]) {{
      var v1 = parseInt(m[1], 10);
      return (v1 > 0 && v1 <= 9999) ? v1 : 0;
    }}
    m = clean.match(/(?:Inbox|Beérkező levelek|Beérkezett üzenetek|Messages|Üzenetek|Chats|Csevegések|Telegram|Slack|Discord|Messenger|WhatsApp|Google Chat|Chat)\s*(?:Web)?\s*[\(\[]([0-9]+)\+?[\)\]]/i);
    if (m && m[1]) {{
      var v2 = parseInt(m[1], 10);
      return (v2 > 0 && v2 <= 9999) ? v2 : 0;
    }}
    m = clean.match(/\b([0-9]+)\s*(?:unread|olvasatlan|új üzenet|new messages?)\b/i);
    if (m && m[1]) {{
      var v3 = parseInt(m[1], 10);
      return (v3 > 0 && v3 <= 9999) ? v3 : 0;
    }}
    return 0;
  }}

  function __extractLabelUnreadNumber(lbl) {{
    if (!lbl) return 0;
    var m = lbl.match(/([0-9]+)\s*(?:olvasatlan|unread|új üzenet|new messages?)/i) ||
            lbl.match(/(?:olvasatlan|unread|új üzenet|new messages?)[^0-9]{{0,12}}([0-9]+)/i);
    if (m && m[1]) {{
      var n = parseInt(m[1], 10);
      return (!isNaN(n) && n > 0 && n <= 9999) ? n : 0;
    }}
    return 0;
  }}

  function __isHiddenOrMuted(el) {{
    if (!el) return true;
    if (el.hidden) return true;
    var cls = (el.className && typeof el.className === 'string') ? el.className.toLowerCase() : '';
    if (/(?:^|\s)(?:is-muted|muted|hide|hidden|is-hidden)(?:\s|$)/.test(cls)) return true;
    if (el.style && el.style.display === 'none') return true;
    return false;
  }}

  function __collectDocsUnread() {{
    var docs = [document];
    if (typeof document.querySelectorAll === 'function') {{
      try {{
        var frames = document.querySelectorAll('iframe');
        for (var i = 0; i < frames.length; i++) {{
          try {{
            if (frames[i].contentDocument && typeof frames[i].contentDocument.querySelectorAll === 'function') {{
              docs.push(frames[i].contentDocument);
            }}
          }} catch (e) {{}}
        }}
      }} catch (e) {{}}
    }}
    return docs;
  }}

  function __extractDomUnreadForDoc(doc, loc) {{
    if (!doc || typeof doc.querySelectorAll !== 'function') return 0;
    var best = 0;
    try {{
      if (loc.indexOf('mail.google') !== -1) {{
        var gm = doc.querySelector('a[href*="#inbox"] .bsU, .nav-count, [data-tooltip*="Beérkező"] .bsU, [data-tooltip*="Inbox"] .bsU');
        if (gm && gm.textContent) {{
          var gn = parseInt(gm.textContent.trim(), 10);
          if (!isNaN(gn) && gn > 0) best = Math.max(best, gn);
        }}
      }}
      if (loc.indexOf('calendar.google') !== -1) {{
        var calAlerts = doc.querySelectorAll('[role="alertdialog"], [aria-label*="reminder" i], [aria-label*="emlékeztető" i], [aria-label*="notification" i], [aria-label*="értesítés" i]');
        var activeAlerts = 0;
        for (var ca = 0; ca < calAlerts.length; ca++) {{
          if (!__isHiddenOrMuted(calAlerts[ca])) {{
            var albl = (calAlerts[ca].getAttribute('aria-label') || calAlerts[ca].textContent || '').trim();
            if (albl && !/(?:értesítések beállítása|notification settings)/i.test(albl)) {{
              activeAlerts += 1;
            }}
          }}
        }}
        return activeAlerts > 0 ? activeAlerts : 0;
      }}
      if (loc.indexOf('chat.google') !== -1 || loc.indexOf('/chat') !== -1) {{
        var homeTotal = 0;
        var sectionTotal = 0;
        var navEls = doc.querySelectorAll('[role="navigation"] [aria-label], [role="tablist"] [aria-label]');
        for (var ci = 0; ci < navEls.length; ci++) {{
          var clbl = (navEls[ci].getAttribute('aria-label') || '').trim();
          if (!/(?:unread|olvasatlan|új üzenet)/i.test(clbl)) continue;
          if (/mark as unread|megjelölés olvasatlanként/i.test(clbl)) continue;
          var cn = __extractLabelUnreadNumber(clbl);
          if (cn > 0) {{
            if (/(?:home|kezdőlap|all|összes)/i.test(clbl)) {{
              homeTotal = Math.max(homeTotal, cn);
            }} else {{
              sectionTotal += cn;
            }}
          }}
        }}
        var chatRowTotal = 0;
        var chatRows = doc.querySelectorAll('[role="treeitem"], [role="listitem"], [role="row"], [data-unread-count]');
        for (var cj = 0; cj < chatRows.length; cj++) {{
          var cr = chatRows[cj];
          var dc = cr.getAttribute('data-unread-count');
          if (dc !== null && dc !== '') {{
            var dcn = parseInt(dc, 10);
            if (!isNaN(dcn) && dcn > 0) {{ chatRowTotal += dcn; continue; }}
          }}
          var crlbl = (cr.getAttribute('aria-label') || '').trim();
          if (!crlbl || !/(?:unread|olvasatlan)/i.test(crlbl)) continue;
          if (/mark as unread|megjelölés olvasatlanként/i.test(crlbl)) continue;
          var crn = __extractLabelUnreadNumber(crlbl);
          chatRowTotal += (crn > 0 ? crn : 1);
        }}
        best = Math.max(best, homeTotal, sectionTotal, chatRowTotal);
      }}
      if (loc.indexOf('messenger.com') !== -1) {{
        var msgNavCount = 0;
        var msgNavs = doc.querySelectorAll('[role="navigation"] [aria-label]');
        for (var mi = 0; mi < msgNavs.length; mi++) {{
          var mlbl = (msgNavs[mi].getAttribute('aria-label') || '').trim();
          if (/(?:unread|olvasatlan)/i.test(mlbl) && !/mark as unread|megjelölés olvasatlanként/i.test(mlbl)) {{
            var mn = __extractLabelUnreadNumber(mlbl);
            if (mn > 0) msgNavCount = Math.max(msgNavCount, mn);
          }}
        }}
        var msgRowCount = 0;
        var msgRows = doc.querySelectorAll('[role="row"], [role="listitem"], [data-testid="mwthreadlist-item"]');
        for (var mj = 0; mj < msgRows.length; mj++) {{
          var mr = msgRows[mj];
          var rAria = (mr.getAttribute('aria-label') || '').toLowerCase();
          var hasUnreadHint = (/(?:unread|olvasatlan)/.test(rAria) && !/mark as unread|megjelölés olvasatlanként/.test(rAria));
          if (!hasUnreadHint && mr.querySelector) {{
            if (mr.querySelector('[aria-label*="Mark as read" i], [aria-label*="Megjelölés olvasottként" i]')) hasUnreadHint = true;
          }}
          if (!hasUnreadHint && mr.querySelector) {{
            var unreadChild = mr.querySelector('[aria-label*="unread" i], [aria-label*="olvasatlan" i]');
            if (unreadChild) {{
              var uLbl = (unreadChild.getAttribute('aria-label') || '').toLowerCase();
              if (!/mark as unread|megjelölés olvasatlanként/.test(uLbl)) hasUnreadHint = true;
            }}
          }}
          if (hasUnreadHint) msgRowCount += 1;
        }}
        best = Math.max(best, msgNavCount, msgRowCount);
      }}
      if (loc.indexOf('telegram.org') !== -1) {{
        var tgChatSum = 0;
        var tgBadges = doc.querySelectorAll('.chatlist-chat .dialog-subtitle-badge.unread, .chatlist-chat .badge.unread, .ListItem.Chat .Badge, .ListItem.Chat .ChatBadge, [data-peer-id] .unread');
        for (var ti = 0; ti < tgBadges.length; ti++) {{
          var tb = tgBadges[ti];
          var parentRow = tb.closest ? tb.closest('.chatlist-chat, .ListItem.Chat, [data-peer-id]') : null;
          if (__isHiddenOrMuted(tb) || (parentRow && __isHiddenOrMuted(parentRow))) continue;
          var ttxt = (tb.textContent || '').trim();
          if (!ttxt || ttxt === '@') {{
            tgChatSum += 1;
          }} else {{
            var tn = parseInt(ttxt.replace(/[^0-9]/g, ''), 10);
            if (!isNaN(tn) && tn > 0) tgChatSum += tn;
          }}
        }}
        if (tgChatSum === 0) {{
          var folderBadges = doc.querySelectorAll('.folders-tabs .badge, .Tab .Badge, [data-unread-count]');
          for (var fi = 0; fi < folderBadges.length; fi++) {{
            var fb = folderBadges[fi];
            if (__isHiddenOrMuted(fb)) continue;
            var dcAttr = fb.getAttribute('data-unread-count');
            if (dcAttr) {{
              var dcn2 = parseInt(dcAttr, 10);
              if (!isNaN(dcn2) && dcn2 > 0) tgChatSum = Math.max(tgChatSum, dcn2);
            }} else {{
              var ftxt = (fb.textContent || '').trim();
              var fn = parseInt(ftxt.replace(/[^0-9]/g, ''), 10);
              if (!isNaN(fn) && fn > 0) tgChatSum = Math.max(tgChatSum, fn);
            }}
          }}
        }}
        best = Math.max(best, tgChatSum);
      }}
    }} catch (e) {{}}
    return best;
  }}

  function __syncUnreadToTitle() {{
    if (!__isTopUnread || typeof document.title === 'undefined') return;
    try {{
      var loc = (window.location && window.location.href ? window.location.href : TAB_BASE_URL).toLowerCase();
      var baseTitle = __stripInjectedTitlePrefix(document.title || '');
      var rawTitleCount = __extractRawTitleUnread(baseTitle, loc);
      var domCount = 0;
      var docs = __collectDocsUnread();
      for (var d = 0; d < docs.length; d++) {{
        domCount = Math.max(domCount, __extractDomUnreadForDoc(docs[d], loc));
      }}
      var finalCount = Math.max(rawTitleCount, __appBadgeCount, domCount, __notifUnreadCount);
      finalCount = Math.max(0, Math.min(9999, finalCount));

      if (finalCount > 0 && rawTitleCount !== finalCount) {{
        var targetTitle = '(' + finalCount + ') ' + (baseTitle || 'TabbedClient');
        if (document.title !== targetTitle) {{
          __lastInjectedCount = finalCount;
          document.title = targetTitle;
        }}
      }} else if (finalCount === 0 && __lastInjectedCount > 0) {{
        __lastInjectedCount = 0;
        if (document.title !== baseTitle) {{
          document.title = baseTitle;
        }}
      }} else if (finalCount === rawTitleCount) {{
        __lastInjectedCount = 0;
      }}
    }} catch (err) {{}}
  }}

  function __scheduleUnreadSync() {{
    if (!__isTopUnread || typeof setTimeout !== 'function') return;
    if (__unreadSyncTimer && typeof clearTimeout === 'function') clearTimeout(__unreadSyncTimer);
    __unreadSyncTimer = setTimeout(__syncUnreadToTitle, 180);
  }}

  window.__tabbedResetNotifUnread = function() {{
    __notifUnreadCount = 0;
    __scheduleUnreadSync();
  }};

  if (__isTopUnread) {{
    if (typeof window.addEventListener === 'function') {{
      window.addEventListener('message', function(e) {{
        if (e && e.data && e.data.__tabbedUnreadSignal) {{
          var sig = e.data.__tabbedUnreadSignal;
          if (typeof sig.badge === 'number') __appBadgeCount = sig.badge;
          if (sig.notif) __notifUnreadCount = Math.min(9999, __notifUnreadCount + 1);
          __scheduleUnreadSync();
        }}
      }});
    }}
    document.addEventListener('visibilitychange', function() {{
      if (!document.hidden && __notifUnreadCount > 0) {{
        __notifUnreadCount = 0;
        __scheduleUnreadSync();
      }}
    }});
    function __attachWinUnreadObs() {{
      try {{
        var root = document.documentElement || document.body;
        if (root && typeof MutationObserver === 'function' && !window.__tabbedWinDomObs) {{
          window.__tabbedWinDomObs = new MutationObserver(__scheduleUnreadSync);
          window.__tabbedWinDomObs.observe(root, {{ subtree: true, characterData: true, childList: true }});
        }}
      }} catch (e) {{}}
      __syncUnreadToTitle();
    }}
    if (document.readyState === 'loading') {{
      document.addEventListener('DOMContentLoaded', __attachWinUnreadObs);
    }} else if (typeof document.querySelectorAll === 'function') {{
      __attachWinUnreadObs();
    }}
    if (typeof setInterval === 'function') {{
      setInterval(__syncUnreadToTitle, 2500);
    }}
  }}
}})();"#,
        base_url_json = base_url_json
    )
}

fn ensure_tab_webview<R: Runtime>(app: &AppHandle<R>, tab: &TabItem) {
    let label = webview_label_for_tab(&tab.id);
    if app.get_webview(&label).is_some() {
        return;
    }
    let Some(win) = app.get_window("main") else {
        return;
    };
    let Ok(parsed_url) = Url::parse(&tab.url) else {
        return;
    };

    let state = app.state::<AppState>();
    let profiles_dir = state.profiles_dir.lock().unwrap().clone();
    let profile_id = if tab.profile_id.is_empty() {
        tab.profile.clone()
    } else {
        tab.profile_id.clone()
    };
    let data_dir = profiles_dir.join(if profile_id.is_empty() { "default" } else { &profile_id });
    let _ = std::fs::create_dir_all(&data_dir);

    let base_url_nav = tab.url.clone();
    let base_url_popup = tab.url.clone();
    let tab_id_title = tab.id.clone();
    let tab_label_dl = label.clone();
    let app_handle_nav = app.clone();
    let app_handle_nw = app.clone();
    let app_handle_dl = app.clone();
    let app_handle_title = app.clone();
    let app_handle_popup = app.clone();
    let data_dir_popup = data_dir.clone();

    let external_link_script = build_external_link_script(&tab.url);
    let external_link_script_popup = external_link_script.clone();

    let builder = WebviewBuilder::new(label.clone(), WebviewUrl::External(parsed_url))
        .data_directory(data_dir)
        .disable_drag_drop_handler()
        .zoom_hotkeys_enabled(true)
        .initialization_script_for_all_frames(external_link_script)
        .on_download(move |_wv, event| handle_download_event(&app_handle_dl, event, None))
        .on_navigation(move |target_url| {
            let s = target_url.as_str();
            if let Some((forced, in_bg)) = extract_forced_external_url(s) {
                open_external_url(&app_handle_nav, &forced, in_bg);
                return false;
            }
            if is_external_link(&base_url_nav, s) {
                open_external_url(&app_handle_nav, s, false);
                return false;
            }
            true
        })
        .on_new_window(move |url, features| {
            let url_str = url.as_str();
            if let Some((forced, in_bg)) = extract_forced_external_url(url_str) {
                open_external_url(&app_handle_nw, &forced, in_bg);
                return NewWindowResponse::Deny;
            }
            if !url_str.is_empty() && is_in_app_download_url(url_str) {
                let app_nav = app_handle_nw.clone();
                let lbl_nav = tab_label_dl.clone();
                let dl_url = url.clone();
                let _ = app_handle_nw.run_on_main_thread(move || {
                    if let Some(wv) = app_nav.get_webview(&lbl_nav) {
                        let _ = wv.navigate(dl_url);
                    }
                });
                return NewWindowResponse::Deny;
            }
            if !url_str.is_empty()
                && !url_str.starts_with("about:")
                && !url_str.starts_with("javascript:")
                && is_external_link(&base_url_popup, url_str)
            {
                open_external_url(&app_handle_nw, url_str, false);
                return NewWindowResponse::Deny;
            }
            let pid = POPUP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let popup_label = format!("popup-{}", pid);
            let base_inner = base_url_popup.clone();
            let base_inner_nw = base_url_popup.clone();
            let app_popup_nav = app_handle_popup.clone();
            let app_popup_nw = app_handle_popup.clone();
            let app_popup_dl = app_handle_popup.clone();
            let popup_label_nav = popup_label.clone();
            let popup_label_dl = popup_label.clone();
            let popup_builder =
                WebviewWindowBuilder::new(&app_handle_popup, popup_label, WebviewUrl::External(url))
                    .data_directory(data_dir_popup.clone())
                    .disable_drag_drop_handler()
                    .zoom_hotkeys_enabled(true)
                    .initialization_script_for_all_frames(external_link_script_popup.clone())
                    .on_download(move |_wv, event| {
                        handle_download_event(&app_popup_dl, event, Some(&popup_label_dl))
                    })
                    .window_features(features)
                    .title("TabbedClient")
                    .on_navigation(move |u| {
                        let us = u.as_str();
                        if let Some((forced, in_bg)) = extract_forced_external_url(us) {
                            open_external_url(&app_popup_nav, &forced, in_bg);
                            if let Some(pw) = app_popup_nav.get_webview_window(&popup_label_nav) {
                                let _ = pw.close();
                            }
                            return false;
                        }
                        if is_external_link(&base_inner, us) {
                            open_external_url(&app_popup_nav, us, false);
                            if let Some(pw) = app_popup_nav.get_webview_window(&popup_label_nav) {
                                let _ = pw.close();
                            }
                            return false;
                        }
                        true
                    })
                    .on_new_window(move |u, _| {
                        let us = u.as_str();
                        if let Some((forced, in_bg)) = extract_forced_external_url(us) {
                            open_external_url(&app_popup_nw, &forced, in_bg);
                            return NewWindowResponse::Deny;
                        }
                        if !us.is_empty()
                            && !us.starts_with("about:")
                            && !us.starts_with("javascript:")
                            && is_external_link(&base_inner_nw, us)
                        {
                            open_external_url(&app_popup_nw, us, false);
                            return NewWindowResponse::Deny;
                        }
                        NewWindowResponse::Allow
                    });
            match popup_builder.build() {
                Ok(popup_win) => NewWindowResponse::Create { window: popup_win },
                Err(_) => NewWindowResponse::Allow,
            }
        })
        .on_document_title_changed(move |_wv: Webview<R>, title: String| {
            let st = app_handle_title.state::<AppState>();
            let mut changed = false;
            {
                let mut cfg = st.config.lock().unwrap();
                if let Some(t) = cfg.tabs.iter_mut().find(|t| t.id == tab_id_title) {
                    let count = extract_unread_count_with_url(&title, &t.url);
                    let effective = if t.notifications_enabled { count } else { 0 };
                    if t.unread_count != effective {
                        t.unread_count = effective;
                        changed = true;
                    }
                }
            }
            if changed {
                sync_all_views(&app_handle_title);
            }
        });

    let collapsed = {
        let cfg = state.config.lock().unwrap();
        cfg.sidebar_collapsed || cfg.settings.sidebar_collapsed
    };
    let sidebar_w = if collapsed {
        SIDEBAR_WIDTH_COLLAPSED
    } else {
        SIDEBAR_WIDTH_EXPANDED
    };
    let (win_w, win_h) = get_logical_window_size(&win);
    let content_w = (win_w - sidebar_w).max(120.0);

    if let Ok(wv) = win.add_child(
        builder,
        LogicalPosition::new(sidebar_w, 0.0),
        LogicalSize::new(content_w, win_h),
    ) {
        if (tab.zoom_level - 1.0).abs() > 0.001 {
            let _ = wv.set_zoom(tab.zoom_level);
        }
        let is_active_now = {
            let cfg = state.config.lock().unwrap();
            cfg.active_tab_id.as_deref() == Some(tab.id.as_str())
        };
        if is_active_now {
            let _ = wv.show();
        } else {
            let _ = wv.hide();
        }
        state.created_tabs.lock().unwrap().insert(tab.id.clone());
    }
}

fn preload_tabs_in_order<R: Runtime>(app: &AppHandle<R>, active_id: &str) {
    let mut tabs: Vec<TabItem> = {
        let state = app.state::<AppState>();
        let cfg = state.config.lock().unwrap();
        cfg.tabs.clone()
    };
    tabs.sort_by_key(|t| t.order);
    let queue: Vec<TabItem> = tabs.into_iter().filter(|t| t.id != active_id).collect();
    if queue.is_empty() {
        return;
    }
    let app_bg = app.clone();
    std::thread::spawn(move || {
        for tab in queue {
            std::thread::sleep(std::time::Duration::from_millis(350));
            let app_step = app_bg.clone();
            let _ = app_bg.run_on_main_thread(move || {
                let exists = {
                    let st = app_step.state::<AppState>();
                    let cfg = st.config.lock().unwrap();
                    cfg.tabs.iter().any(|t| t.id == tab.id)
                };
                if exists {
                    ensure_tab_webview(&app_step, &tab);
                }
            });
        }
    });
}

fn switch_to_tab<R: Runtime>(app: &AppHandle<R>, target_id: &str) {
    let state = app.state::<AppState>();
    let target_tab = {
        let mut cfg = state.config.lock().unwrap();
        if target_id == "home" {
            cfg.active_tab_id = Some("home".to_string());
            None
        } else {
            let found = cfg.tabs.iter().find(|t| t.id == target_id).cloned();
            if found.is_some() {
                cfg.active_tab_id = Some(target_id.to_string());
            } else {
                cfg.active_tab_id = Some("home".to_string());
            }
            found
        }
    };

    if let Some(ref tab) = target_tab {
        ensure_tab_webview(app, tab);
    }

    let created = state.created_tabs.lock().unwrap().clone();
    let is_home = target_tab.is_none();

    if let Some(wl) = app.get_webview("welcome") {
        if is_home {
            let _ = wl.show();
        } else {
            let _ = wl.hide();
        }
    }
    for tid in created {
        if let Some(wv) = app.get_webview(&webview_label_for_tab(&tid)) {
            let show = target_tab.as_ref().map(|t| t.id == tid).unwrap_or(false);
            if show {
                let _ = wv.show();
                let _ = wv.eval("if(window.__tabbedResetNotifUnread){window.__tabbedResetNotifUnread();}");
            } else {
                let _ = wv.hide();
            }
        }
    }

    if let Some(win) = app.get_window("main") {
        let title = match &target_tab {
            Some(t) => format!("{} — TabbedClient", if t.title.is_empty() { &t.name } else { &t.title }),
            None => format!("TabbedClient v{}", APP_VERSION),
        };
        let _ = win.set_title(&title);
    }

    save_config_to_disk(&state);
    sync_all_views(app);
}

fn show_welcome_modal<R: Runtime>(app: &AppHandle<R>, view_name: &str) {
    let state = app.state::<AppState>();
    if view_name != "edit-tab" {
        *state.editing_tab_id.lock().unwrap() = None;
    }
    *state.welcome_view.lock().unwrap() = view_name.to_string();
    switch_to_tab(app, "home");
}

fn show_sidebar_context_menu<R: Runtime>(app: &AppHandle<R>, tab_id: &str) {
    let Some(win) = app.get_window("main") else {
        return;
    };
    let state = app.state::<AppState>();
    *state.context_tab_id.lock().unwrap() = Some(tab_id.to_string());

    let (has_service, is_muted, idx, total) = {
        let cfg = state.config.lock().unwrap();
        if tab_id == "home" {
            (false, false, 0usize, cfg.tabs.len())
        } else if let Some((i, t)) = cfg.tabs.iter().enumerate().find(|(_, t)| t.id == tab_id) {
            (true, !t.notifications_enabled, i, cfg.tabs.len())
        } else {
            (false, false, 0usize, cfg.tabs.len())
        }
    };

    let Ok(item_home) = MenuItem::with_id(app, "ctx_home", "Kezdőlap", true, None::<&str>) else { return; };
    let Ok(item_reset) = MenuItem::with_id(app, "ctx_reset", "Visszatérés a kezdőoldalra", has_service, None::<&str>) else { return; };
    let Ok(item_reload) = MenuItem::with_id(app, "ctx_reload", "Frissítés", has_service, None::<&str>) else { return; };
    let Ok(item_edit) = MenuItem::with_id(app, "ctx_edit", "Szolgáltatás szerkesztése", has_service, None::<&str>) else { return; };
    let mute_label = if is_muted { "Értesítések engedélyezése" } else { "Értesítések némítása" };
    let Ok(item_mute) = MenuItem::with_id(app, "ctx_mute", mute_label, has_service, None::<&str>) else { return; };
    let Ok(item_up) = MenuItem::with_id(app, "ctx_up", "Mozgatás feljebb", has_service && idx > 0, None::<&str>) else { return; };
    let Ok(item_down) = MenuItem::with_id(app, "ctx_down", "Mozgatás lejjebb", has_service && idx + 1 < total, None::<&str>) else { return; };
    let Ok(sep) = PredefinedMenuItem::separator(app) else { return; };
    let Ok(item_del) = MenuItem::with_id(app, "ctx_delete", "Szolgáltatás törlése", has_service, None::<&str>) else { return; };

    if let Ok(menu) = Menu::with_items(app, &[&item_home, &item_reset, &item_reload, &item_edit, &item_mute, &item_up, &item_down, &sep, &item_del]) {
        let _ = win.popup_menu(&menu);
    }
}

#[tauri::command]
async fn ui_ipc(app: AppHandle, payload: Value) -> Result<(), String> {
    let msg_type = payload.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let state = app.state::<AppState>();

    match msg_type {
        "SIDEBAR_READY" | "WELCOME_READY" => {
            sync_all_views(&app);
        }
        "SET_COLLAPSED" => {
            let collapsed = payload.get("collapsed").and_then(|v| v.as_bool()).unwrap_or(false);
            {
                let mut cfg = state.config.lock().unwrap();
                cfg.sidebar_collapsed = collapsed;
                cfg.settings.sidebar_collapsed = collapsed;
            }
            save_config_to_disk(&state);
            layout_all_webviews(&app);
            sync_all_views(&app);
        }
        "SET_THEME" => {
            if let Some(theme) = payload.get("theme").and_then(|v| v.as_str()) {
                {
                    let mut cfg = state.config.lock().unwrap();
                    cfg.theme = theme.to_string();
                    cfg.settings.theme = theme.to_string();
                }
                save_config_to_disk(&state);
                sync_all_views(&app);
            }
        }
        "SET_SETTINGS" => {
            if let Some(settings_obj) = payload.get("settings").and_then(|v| v.as_object()) {
                {
                    let mut cfg = state.config.lock().unwrap();
                    if let Some(v) = settings_obj.get("minimizeToTrayOnClose").and_then(|x| x.as_bool()) {
                        cfg.settings.minimize_to_tray_on_close = v;
                    }
                    if let Some(v) = settings_obj.get("startMinimized").and_then(|x| x.as_bool()) {
                        cfg.settings.start_minimized = v;
                    }
                    if let Some(t) = settings_obj.get("theme").and_then(|x| x.as_str()) {
                        cfg.theme = t.to_string();
                        cfg.settings.theme = t.to_string();
                    }
                    if let Some(c) = settings_obj.get("sidebarCollapsed").and_then(|x| x.as_bool()) {
                        cfg.sidebar_collapsed = c;
                        cfg.settings.sidebar_collapsed = c;
                    }
                }
                save_config_to_disk(&state);
                layout_all_webviews(&app);
                sync_all_views(&app);
            }
        }
        "OPEN_ADD_TAB" => show_welcome_modal(&app, "add-tab"),
        "OPEN_EDIT_TAB" => {
            if let Some(tid) = payload.get("id").or_else(|| payload.get("tabId")).and_then(|v| v.as_str()) {
                *state.editing_tab_id.lock().unwrap() = Some(tid.to_string());
                *state.welcome_view.lock().unwrap() = "edit-tab".to_string();
                sync_all_views(&app);
            }
        }
        "OPEN_SETTINGS" => show_welcome_modal(&app, "settings"),
        "CANCEL_MODAL" => {
            *state.editing_tab_id.lock().unwrap() = None;
            *state.welcome_view.lock().unwrap() = "dashboard".to_string();
            sync_all_views(&app);
        }
        "SWITCH_TAB" => {
            let tab_id = payload
                .get("id")
                .or_else(|| payload.get("tabId"))
                .and_then(|v| v.as_str())
                .unwrap_or("home");
            *state.editing_tab_id.lock().unwrap() = None;
            *state.welcome_view.lock().unwrap() = "dashboard".to_string();
            switch_to_tab(&app, tab_id);
        }
        "RELOAD_TAB" => {
            if let Some(tid) = payload.get("id").or_else(|| payload.get("tabId")).and_then(|v| v.as_str()) {
                if let Some(wv) = app.get_webview(&webview_label_for_tab(tid)) {
                    let _ = wv.eval("window.location.reload();");
                }
            }
        }
        "RESET_TAB_URL" => {
            if let Some(tid) = payload.get("id").or_else(|| payload.get("tabId")).and_then(|v| v.as_str()) {
                let url_opt = state.config.lock().unwrap().tabs.iter().find(|t| t.id == tid).map(|t| t.url.clone());
                if let Some(u) = url_opt {
                    if let Ok(parsed) = Url::parse(&u) {
                        if let Some(wv) = app.get_webview(&webview_label_for_tab(tid)) {
                            let _ = wv.navigate(parsed);
                        }
                    }
                }
            }
        }
        "SHOW_CONTEXT_MENU" => {
            let tid = payload
                .get("id")
                .or_else(|| payload.get("tabId"))
                .and_then(|v| v.as_str())
                .unwrap_or("home");
            show_sidebar_context_menu(&app, tid);
        }
        "TOGGLE_MUTE" => {
            if let Some(tid) = payload.get("id").or_else(|| payload.get("tabId")).and_then(|v| v.as_str()) {
                {
                    let mut cfg = state.config.lock().unwrap();
                    if let Some(t) = cfg.tabs.iter_mut().find(|t| t.id == tid) {
                        t.notifications_enabled = !t.notifications_enabled;
                        if !t.notifications_enabled {
                            t.unread_count = 0;
                        }
                    }
                }
                save_config_to_disk(&state);
                sync_all_views(&app);
            }
        }
        "MOVE_TAB" => {
            if let Some(tid) = payload.get("id").or_else(|| payload.get("tabId")).and_then(|v| v.as_str()) {
                let dir = payload.get("direction").and_then(|v| v.as_i64()).unwrap_or(0);
                {
                    let mut cfg = state.config.lock().unwrap();
                    if let Some(idx) = cfg.tabs.iter().position(|t| t.id == tid) {
                        let new_idx = if dir < 0 { idx.saturating_sub(1) } else { (idx + 1).min(cfg.tabs.len().saturating_sub(1)) };
                        if idx != new_idx {
                            cfg.tabs.swap(idx, new_idx);
                            for (i, t) in cfg.tabs.iter_mut().enumerate() {
                                t.order = i;
                            }
                        }
                    }
                }
                save_config_to_disk(&state);
                sync_all_views(&app);
            }
        }
        "ADD_TAB" => {
            let title = payload
                .get("title")
                .or_else(|| payload.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("Új szolgáltatás")
                .trim()
                .to_string();
            let profile = payload
                .get("profile")
                .or_else(|| payload.get("profileId"))
                .and_then(|v| v.as_str())
                .unwrap_or("work")
                .trim()
                .to_string();
            let url = payload
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("https://example.com")
                .trim()
                .to_string();
            let (icon_mode, icon, custom_icon) = resolve_tab_icon_fields(&payload, &title, &url);
            let uid = POPUP_COUNTER.fetch_add(1, Ordering::Relaxed);
            let new_id = format!("tab-win-{}", uid);
            let new_tab = TabItem {
                id: new_id.clone(),
                title: title.clone(),
                name: title,
                url: url.clone(),
                icon,
                icon_mode,
                custom_icon,
                profile: profile.clone(),
                profile_id: profile,
                notifications_enabled: true,
                unread_count: 0,
                order: 0,
                favicon: String::new(),
                favicon_url: format!("{}/favicon.ico", url.trim_end_matches('/')),
                zoom_level: 1.0,
            };
            {
                let mut cfg = state.config.lock().unwrap();
                cfg.tabs.push(new_tab);
                for (i, t) in cfg.tabs.iter_mut().enumerate() {
                    t.order = i;
                }
            }
            *state.editing_tab_id.lock().unwrap() = None;
            *state.welcome_view.lock().unwrap() = "dashboard".to_string();
            save_config_to_disk(&state);
            switch_to_tab(&app, &new_id);
        }
        "EDIT_TAB" => {
            let fallback_id = state.editing_tab_id.lock().unwrap().clone().unwrap_or_default();
            let tid = payload
                .get("id")
                .or_else(|| payload.get("tabId"))
                .and_then(|v| v.as_str())
                .unwrap_or(&fallback_id)
                .to_string();
            let mut recreate_webview = false;
            let mut found = false;
            if !tid.is_empty() {
                let mut cfg = state.config.lock().unwrap();
                if let Some(t) = cfg.tabs.iter_mut().find(|t| t.id == tid) {
                    found = true;
                    let old_url = t.url.clone();
                    let old_profile = if t.profile_id.is_empty() { t.profile.clone() } else { t.profile_id.clone() };
                    let title = payload
                        .get("title")
                        .or_else(|| payload.get("name"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| t.title.clone());
                    let profile = payload
                        .get("profile")
                        .or_else(|| payload.get("profileId"))
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| old_profile.clone());
                    let url = payload
                        .get("url")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| old_url.clone());
                    let (icon_mode, icon, custom_icon) = resolve_tab_icon_fields(&payload, &title, &url);
                    t.title = title.clone();
                    t.name = title;
                    t.url = url.clone();
                    t.profile = profile.clone();
                    t.profile_id = profile.clone();
                    t.icon = icon;
                    t.icon_mode = icon_mode;
                    t.custom_icon = custom_icon;
                    if url != old_url {
                        t.favicon = String::new();
                        t.favicon_url = format!("{}/favicon.ico", url.trim_end_matches('/'));
                    }
                    recreate_webview = url != old_url || profile != old_profile;
                }
            }
            if recreate_webview {
                state.created_tabs.lock().unwrap().remove(&tid);
                if let Some(wv) = app.get_webview(&webview_label_for_tab(&tid)) {
                    let _ = wv.close();
                }
            }
            *state.editing_tab_id.lock().unwrap() = None;
            *state.welcome_view.lock().unwrap() = "dashboard".to_string();
            if found {
                save_config_to_disk(&state);
                switch_to_tab(&app, &tid);
            } else {
                sync_all_views(&app);
            }
        }
        "DELETE_TAB" => {
            if let Some(tid) = payload.get("id").or_else(|| payload.get("tabId")).and_then(|v| v.as_str()) {
                let was_active = {
                    let mut cfg = state.config.lock().unwrap();
                    cfg.tabs.retain(|t| t.id != tid);
                    for (i, t) in cfg.tabs.iter_mut().enumerate() {
                        t.order = i;
                    }
                    cfg.active_tab_id.as_deref() == Some(tid)
                };
                state.created_tabs.lock().unwrap().remove(tid);
                if let Some(wv) = app.get_webview(&webview_label_for_tab(tid)) {
                    let _ = wv.close();
                }
                save_config_to_disk(&state);
                if was_active {
                    switch_to_tab(&app, "home");
                } else {
                    sync_all_views(&app);
                }
            }
        }
        "REVEAL_DOWNLOAD_PATH" => {
            let target = payload
                .get("path")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            let app_c = app.clone();
            let _ = app.run_on_main_thread(move || {
                if let Some(p) = target {
                    if p.exists() {
                        if tauri_plugin_opener::reveal_item_in_dir(&p).is_ok() {
                            return;
                        }
                        if let Some(parent) = p.parent() {
                            let _ = tauri_plugin_opener::open_path(parent, None::<&str>);
                            return;
                        }
                    }
                }
                if let Ok(dl_dir) = app_c.path().download_dir() {
                    let _ = tauri_plugin_opener::open_path(dl_dir, None::<&str>);
                }
            });
        }
        "OPEN_DOWNLOAD_PATH" => {
            let target = payload
                .get("path")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from);
            let app_c = app.clone();
            let _ = app.run_on_main_thread(move || {
                if let Some(p) = target {
                    if p.exists() {
                        let _ = tauri_plugin_opener::open_path(p, None::<&str>);
                        return;
                    }
                }
                if let Ok(dl_dir) = app_c.path().download_dir() {
                    let _ = tauri_plugin_opener::open_path(dl_dir, None::<&str>);
                }
            });
        }
        _ => {}
    }

    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_window("main") {
                let _ = win.unminimize();
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![ui_ipc])
        .on_menu_event(|app_h, event| {
            let state = app_h.state::<AppState>();
            let target_tid = state.context_tab_id.lock().unwrap().clone();
            match event.id.as_ref() {
                "ctx_home" => switch_to_tab(app_h, "home"),
                "ctx_edit" => {
                    if let Some(tid) = target_tid {
                        *state.editing_tab_id.lock().unwrap() = Some(tid);
                        show_welcome_modal(app_h, "edit-tab");
                    }
                }
                "ctx_reset" => {
                    if let Some(tid) = target_tid {
                        let url_opt = state.config.lock().unwrap().tabs.iter().find(|t| t.id == tid).map(|t| t.url.clone());
                        if let Some(u) = url_opt {
                            if let Ok(parsed) = Url::parse(&u) {
                                if let Some(wv) = app_h.get_webview(&webview_label_for_tab(&tid)) {
                                    let _ = wv.navigate(parsed);
                                }
                            }
                        }
                    }
                }
                "ctx_reload" => {
                    if let Some(tid) = target_tid {
                        if let Some(wv) = app_h.get_webview(&webview_label_for_tab(&tid)) {
                            let _ = wv.eval("window.location.reload();");
                        }
                    }
                }
                "ctx_mute" => {
                    if let Some(tid) = target_tid {
                        {
                            let mut cfg = state.config.lock().unwrap();
                            if let Some(t) = cfg.tabs.iter_mut().find(|t| t.id == tid) {
                                t.notifications_enabled = !t.notifications_enabled;
                                if !t.notifications_enabled {
                                    t.unread_count = 0;
                                }
                            }
                        }
                        save_config_to_disk(&state);
                        sync_all_views(app_h);
                    }
                }
                "ctx_up" | "ctx_down" => {
                    if let Some(tid) = target_tid {
                        let dir: i64 = if event.id.as_ref() == "ctx_up" { -1 } else { 1 };
                        {
                            let mut cfg = state.config.lock().unwrap();
                            if let Some(idx) = cfg.tabs.iter().position(|t| t.id == tid) {
                                let new_idx = if dir < 0 { idx.saturating_sub(1) } else { (idx + 1).min(cfg.tabs.len().saturating_sub(1)) };
                                if idx != new_idx {
                                    cfg.tabs.swap(idx, new_idx);
                                    for (i, t) in cfg.tabs.iter_mut().enumerate() {
                                        t.order = i;
                                    }
                                }
                            }
                        }
                        save_config_to_disk(&state);
                        sync_all_views(app_h);
                    }
                }
                "ctx_delete" => {
                    if let Some(tid) = target_tid {
                        let was_active = {
                            let mut cfg = state.config.lock().unwrap();
                            cfg.tabs.retain(|t| t.id != tid);
                            for (i, t) in cfg.tabs.iter_mut().enumerate() {
                                t.order = i;
                            }
                            cfg.active_tab_id.as_deref() == Some(tid.as_str())
                        };
                        state.created_tabs.lock().unwrap().remove(&tid);
                        if let Some(wv) = app_h.get_webview(&webview_label_for_tab(&tid)) {
                            let _ = wv.close();
                        }
                        save_config_to_disk(&state);
                        if was_active {
                            switch_to_tab(app_h, "home");
                        } else {
                            sync_all_views(app_h);
                        }
                    }
                }
                _ => {}
            }
        })
        .setup(|app| {
            let local_data_dir = app
                .path()
                .app_local_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let cfg_path = local_data_dir.join("config.json");
            let profiles_dir = local_data_dir.join("profiles");
            let _ = std::fs::create_dir_all(&profiles_dir);

            let initial_cfg = load_or_init_config(&cfg_path);
            let collapsed = initial_cfg.sidebar_collapsed || initial_cfg.settings.sidebar_collapsed;
            let start_minimized = initial_cfg.settings.start_minimized;
            let initial_active = initial_cfg
                .active_tab_id
                .clone()
                .unwrap_or_else(|| "home".to_string());

            {
                let state = app.state::<AppState>();
                *state.config.lock().unwrap() = initial_cfg;
                *state.config_path.lock().unwrap() = cfg_path;
                *state.profiles_dir.lock().unwrap() = profiles_dir;
            }

            let window = WindowBuilder::new(app, "main")
                .title(format!("TabbedClient v{}", APP_VERSION))
                .inner_size(1280.0, 840.0)
                .min_inner_size(760.0, 520.0)
                .visible(!start_minimized)
                .build()?;

            let sidebar_w = if collapsed {
                SIDEBAR_WIDTH_COLLAPSED
            } else {
                SIDEBAR_WIDTH_EXPANDED
            };
            let (win_w, win_h) = get_logical_window_size(&window);
            let content_w = (win_w - sidebar_w).max(120.0);

            window.add_child(
                WebviewBuilder::new("sidebar", WebviewUrl::App("sidebar.html".into())),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(sidebar_w, win_h),
            )?;

            window.add_child(
                WebviewBuilder::new("welcome", WebviewUrl::App("welcome.html".into())),
                LogicalPosition::new(sidebar_w, 0.0),
                LogicalSize::new(content_w, win_h),
            )?;

            let show_i = MenuItem::with_id(app, "tray_show", "Ablak megjelenítése / elrejtése", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "tray_quit", "Végleges kilépés", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip(format!("TabbedClient v{} - Zero Telemetry", APP_VERSION));
            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _tray = tray_builder
                .on_menu_event(|app_h, event| match event.id.as_ref() {
                    "tray_show" => {
                        if let Some(win) = app_h.get_window("main") {
                            if win.is_visible().unwrap_or(false) {
                                let _ = win.hide();
                            } else {
                                let _ = win.unminimize();
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                    }
                    "tray_quit" => app_h.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app_h = tray.app_handle();
                        if let Some(win) = app_h.get_window("main") {
                            let _ = win.unminimize();
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                })
                .build(app)?;

            switch_to_tab(app.handle(), &initial_active);
            preload_tabs_in_order(app.handle(), &initial_active);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                WindowEvent::Resized(_) => {
                    layout_all_webviews(window.app_handle());
                }
                WindowEvent::CloseRequested { api, .. } => {
                    let app_h = window.app_handle();
                    let minimize_to_tray = app_h
                        .state::<AppState>()
                        .config
                        .lock()
                        .unwrap()
                        .settings
                        .minimize_to_tray_on_close;
                    if minimize_to_tray {
                        let _ = window.hide();
                        api.prevent_close();
                    }
                }
                _ => {}
            }
        })
        .run(tauri::generate_context!())
        .expect("Hiba történt a TabbedClient Tauri alkalmazás futtatásakor");
}
