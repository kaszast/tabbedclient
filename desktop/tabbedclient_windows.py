#!/usr/bin/env python3
"""
TabbedClient — Windows Futtató és Indító Modul
Natív WebView2 (pywebview) vagy izolált Microsoft Edge App Mode profilokkal futtatja a szolgáltatásokat,
a konfigurációt és a profiladatokat a %LOCALAPPDATA%\\TabbedClient könyvtárban tárolva.
"""

import http.server
import json
import mimetypes
import os
import shutil
import socketserver
import subprocess
import sys
import threading
import urllib.parse
import uuid
import webbrowser

BASE_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC_DIR = os.path.join(BASE_DIR, "src")
TEMPLATE_CONFIG_PATH = os.path.join(BASE_DIR, "data", "config.json.template")
FALLBACK_CONFIG_PATH = os.path.join(BASE_DIR, "data", "config.json")
APP_VERSION = "1.19"


def resolve_windows_paths():
    local_app_data = os.environ.get("LOCALAPPDATA") or os.path.expanduser("~")
    user_data_dir = os.path.join(local_app_data, "TabbedClient")
    profiles_dir = os.path.join(user_data_dir, "profiles")
    config_path = os.path.join(user_data_dir, "config.json")
    return user_data_dir, profiles_dir, config_path


USER_DATA_DIR, PROFILES_DIR, CONFIG_PATH = resolve_windows_paths()


def ensure_windows_dirs():
    os.makedirs(PROFILES_DIR, exist_ok=True)
    for p in ("default", "work", "personal"):
        os.makedirs(os.path.join(PROFILES_DIR, p), exist_ok=True)
    if not os.path.exists(CONFIG_PATH):
        src = TEMPLATE_CONFIG_PATH if os.path.exists(TEMPLATE_CONFIG_PATH) else FALLBACK_CONFIG_PATH
        if os.path.exists(src):
            shutil.copy2(src, CONFIG_PATH)
CONFIG_LOCK = threading.Lock()


def load_config() -> dict:
    with CONFIG_LOCK:
        if os.path.exists(CONFIG_PATH):
            try:
                with open(CONFIG_PATH, "r", encoding="utf-8") as f:
                    cfg = json.load(f)
                    cfg["version"] = APP_VERSION
                    return cfg
            except Exception:
                pass
        return {
            "version": APP_VERSION,
            "theme": "bento",
            "sidebarCollapsed": False,
            "activeTabId": "home",
            "settings": {
                "theme": "bento",
                "sidebarCollapsed": False,
                "minimizeToTrayOnClose": True,
                "startMinimized": False,
                "hardwareAcceleration": True,
            },
            "tabs": [],
        }


def save_config(cfg: dict):
    with CONFIG_LOCK:
        cfg["version"] = APP_VERSION
        os.makedirs(os.path.dirname(CONFIG_PATH), exist_ok=True)
        with open(CONFIG_PATH, "w", encoding="utf-8") as f:
            json.dump(cfg, f, indent=2, ensure_ascii=False)


def find_windows_edge():
    """Megkeresi a Microsoft Edge vagy Chrome futtatható állományát Windows alatt."""
    possible_paths = [
        os.path.expandvars(r"%ProgramFiles(x86)%\Microsoft\Edge\Application\msedge.exe"),
        os.path.expandvars(r"%ProgramFiles%\Microsoft\Edge\Application\msedge.exe"),
        os.path.expandvars(r"%LocalAppData%\Microsoft\Edge\Application\msedge.exe"),
        os.path.expandvars(r"%ProgramFiles%\Google\Chrome\Application\chrome.exe"),
        os.path.expandvars(r"%LocalAppData%\Google\Chrome\Application\chrome.exe"),
    ]
    for p in possible_paths:
        if os.path.isfile(p):
            return p
    return shutil.which("msedge") or shutil.which("chrome")


def launch_service_window(tab: dict):
    """Megnyitja a kiválasztott szolgáltatást saját elszeparált Edge/Chrome App Mode munkamenetben."""
    url = (tab.get("url") or "").strip()
    if not url:
        return
    profile = tab.get("profile") or tab.get("profileId") or "default"
    profile_dir = os.path.join(PROFILES_DIR, profile)
    os.makedirs(profile_dir, exist_ok=True)

    edge_exe = find_windows_edge()
    if edge_exe:
        cmd = [
            edge_exe,
            f"--app={url}",
            f"--user-data-dir={profile_dir}",
            "--no-first-run",
            "--disable-sync",
            "--window-size=1280,840",
        ]
        subprocess.Popen(cmd)
    else:
        webbrowser.open(url)


def handle_ui_ipc(msg: dict) -> dict:
    msg_type = msg.get("type")
    cfg = load_config()

    if msg_type == "SET_THEME":
        theme = msg.get("theme", "bento")
        cfg["theme"] = theme
        cfg.setdefault("settings", {})["theme"] = theme
        save_config(cfg)
    elif msg_type == "SET_SETTINGS":
        settings = msg.get("settings") or {}
        if isinstance(settings, dict):
            cfg.setdefault("settings", {}).update(settings)
            save_config(cfg)
    elif msg_type == "SWITCH_TAB":
        tab_id = msg.get("id") or msg.get("tabId")
        tab = next((t for t in cfg.get("tabs", []) if t.get("id") == tab_id), None)
        if tab:
            launch_service_window(tab)
    elif msg_type == "ADD_TAB":
        title = (msg.get("title") or msg.get("name") or "Új szolgáltatás").strip()
        profile = msg.get("profile") or msg.get("profileId") or "work"
        url = (msg.get("url") or "https://example.com").strip()
        icon_mode = str(msg.get("iconMode") or ("custom" if msg.get("customIcon") else "site")).strip()
        custom_icon = str(msg.get("customIcon") or "").strip()
        icon = str(msg.get("icon") or "").strip()
        new_tab = {
            "id": f"tab-{uuid.uuid4().hex[:8]}",
            "title": title,
            "name": title,
            "url": url,
            "icon": icon,
            "iconMode": icon_mode if icon_mode in ("site", "builtin", "custom") else "site",
            "customIcon": custom_icon,
            "profile": profile,
            "profileId": profile,
            "notificationsEnabled": True,
            "unreadCount": 0,
            "order": len(cfg.get("tabs", [])),
        }
        cfg.setdefault("tabs", []).append(new_tab)
        save_config(cfg)
        launch_service_window(new_tab)
    elif msg_type == "EDIT_TAB":
        tab_id = msg.get("id") or msg.get("tabId")
        title = (msg.get("title") or msg.get("name") or "").strip()
        profile = (msg.get("profile") or msg.get("profileId") or "").strip()
        url = (msg.get("url") or "").strip()
        icon_mode = str(msg.get("iconMode") or "").strip()
        custom_icon = str(msg.get("customIcon") or "").strip()
        icon = str(msg.get("icon") or "").strip()
        for t in cfg.get("tabs", []):
            if t.get("id") == tab_id:
                if title:
                    t["title"] = title
                    t["name"] = title
                if url:
                    t["url"] = url
                if profile:
                    t["profile"] = profile
                    t["profileId"] = profile
                if icon_mode in ("site", "builtin", "custom"):
                    t["iconMode"] = icon_mode
                t["customIcon"] = custom_icon
                if icon:
                    t["icon"] = icon
                break
        save_config(cfg)
    elif msg_type == "DELETE_TAB":
        tab_id = msg.get("id") or msg.get("tabId")
        cfg["tabs"] = [t for t in cfg.get("tabs", []) if t.get("id") != tab_id]
        save_config(cfg)
    elif msg_type == "TOGGLE_MUTE":
        tab_id = msg.get("id") or msg.get("tabId")
        for t in cfg.get("tabs", []):
            if t.get("id") == tab_id:
                t["notificationsEnabled"] = not t.get("notificationsEnabled", True)
                break
        save_config(cfg)
    elif msg_type == "MOVE_TAB":
        tab_id = msg.get("id") or msg.get("tabId")
        direction = int(msg.get("direction", 0))
        tabs = cfg.get("tabs", [])
        idx = next((i for i, t in enumerate(tabs) if t.get("id") == tab_id), -1)
        if idx >= 0 and direction != 0:
            new_idx = max(0, min(len(tabs) - 1, idx + direction))
            if new_idx != idx:
                tabs[idx], tabs[new_idx] = tabs[new_idx], tabs[idx]
                for i, t in enumerate(tabs):
                    t["order"] = i
                save_config(cfg)

    return cfg


class _WindowsDashboardHandler(http.server.BaseHTTPRequestHandler):
    def log_message(self, format, *args):
        pass

    def _send_json(self, code: int, data: dict):
        body = json.dumps(data, ensure_ascii=False).encode("utf-8")
        self.send_response(code)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        parsed = urllib.parse.urlsplit(self.path)
        if parsed.path == "/api/state":
            self._send_json(200, load_config())
            return

        rel = parsed.path.lstrip("/") or "welcome.html"
        target = os.path.abspath(os.path.join(SRC_DIR, rel))
        if not target.startswith(os.path.abspath(SRC_DIR)) or not os.path.isfile(target):
            self.send_error(404)
            return

        if rel == "welcome.html":
            with open(target, "r", encoding="utf-8") as f:
                html = f.read()
            bridge_script = """<script>
window.TabbedWindowsBridge = {
  post: function(payload) {
    fetch('/api/ipc', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    }).then(r => r.json()).then(st => {
      if (window.syncFromBackend && st) window.syncFromBackend(st);
    }).catch(() => {});
  }
};
window.addEventListener('DOMContentLoaded', function() {
  fetch('/api/state').then(r => r.json()).then(st => {
    if (window.syncFromBackend && st) window.syncFromBackend(st);
  }).catch(() => {});
});
</script>"""
            html = html.replace("</head>", bridge_script + "\n</head>", 1)
            body = html.encode("utf-8")
            mime = "text/html; charset=utf-8"
        else:
            with open(target, "rb") as f:
                body = f.read()
            mime, _ = mimetypes.guess_type(target)
            mime = mime or "application/octet-stream"

        self.send_response(200)
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):
        if self.path != "/api/ipc":
            self.send_error(404)
            return
        length = int(self.headers.get("Content-Length", "0"))
        raw = self.rfile.read(length).decode("utf-8") if length > 0 else "{}"
        try:
            payload = json.loads(raw)
        except Exception:
            payload = {}
        updated = handle_ui_ipc(payload)
        self._send_json(200, updated)


class _ReusableTCPServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True


def run_windows():
    ensure_windows_dirs()
    server = _ReusableTCPServer(("127.0.0.1", 0), _WindowsDashboardHandler)
    port = server.server_address[1]
    dashboard_url = f"http://127.0.0.1:{port}/welcome.html"

    # 1. Próbálkozás pywebview (WebView2) használatával, ha telepítve van
    try:
        import webview

        threading.Thread(target=server.serve_forever, daemon=True).start()
        webview.create_window(
            title=f"TabbedClient v{APP_VERSION}",
            url=dashboard_url,
            width=1280,
            height=840,
            min_size=(400, 500),
        )
        webview.start(private_mode=False)
        server.shutdown()
        return
    except ImportError:
        pass

    # 2. Natív Microsoft Edge / Chrome App Mode indítás a helyi dashboarddal
    edge_exe = find_windows_edge()
    default_profile_dir = os.path.join(PROFILES_DIR, "default")
    if edge_exe:
        cmd = [
            edge_exe,
            f"--app={dashboard_url}",
            f"--user-data-dir={default_profile_dir}",
            "--no-first-run",
            "--disable-sync",
            "--window-size=1120,760",
        ]
        proc = subprocess.Popen(cmd)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        proc.wait()
        server.shutdown()
        return

    # 3. Fallback: alapértelmezett böngésző
    threading.Thread(target=server.serve_forever, daemon=True).start()
    webbrowser.open(dashboard_url)
    try:
        threading.Event().wait(300)
    except KeyboardInterrupt:
        pass
    finally:
        server.shutdown()


if __name__ == "__main__":
    run_windows()
