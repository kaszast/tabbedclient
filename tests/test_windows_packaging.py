#!/usr/bin/env python3
"""
Egységtesztek a Windows telepítőkészlethez, a Tauri v2 több-WebView konfigurációhoz
és a desktop/tabbedclient_windows.py profil-/IPC-kezeléséhez.
"""

import json
import os
import tempfile
import unittest
from unittest.mock import patch

import desktop.tabbedclient_windows as win_runner


class TestWindowsPackagingAndRunner(unittest.TestCase):

    def setUp(self):
        self.project_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

    def test_tauri_v2_multi_webview_and_windows_bundle_config(self):
        """Ellenőrzi a Tauri v2 Windows NSIS/WiX csomagolási és multi-webview konfigurációját."""
        tauri_conf = os.path.join(self.project_root, "src-tauri", "tauri.conf.json")
        with open(tauri_conf, "r", encoding="utf-8") as f:
            cfg = json.load(f)

        self.assertEqual(cfg.get("version"), "1.22.0")
        bundle = cfg.get("bundle", {})
        self.assertIn("icons/icon.ico", bundle.get("icon", []))
        win_cfg = bundle.get("windows", {})
        self.assertEqual(win_cfg.get("nsis", {}).get("installerIcon"), "icons/icon.ico")
        self.assertNotIn("languages", win_cfg.get("nsis", {}))
        self.assertIn("upgradeCode", win_cfg.get("wix", {}))

        cargo_toml = os.path.join(self.project_root, "src-tauri", "Cargo.toml")
        with open(cargo_toml, "r", encoding="utf-8") as f:
            cargo = f.read()
        self.assertIn('features = ["tray-icon", "unstable"]', cargo)
        self.assertIn("tauri-plugin-single-instance", cargo)
        self.assertIn("tauri-plugin-opener", cargo)
        self.assertIn("tauri-plugin-notification", cargo)
        self.assertIn("windows-sys", cargo)
        self.assertIn("raw-window-handle", cargo)
        self.assertTrue(os.path.isfile(os.path.join(self.project_root, "src-tauri", "build.rs")))
        caps_path = os.path.join(self.project_root, "src-tauri", "capabilities", "default.json")
        self.assertTrue(os.path.isfile(caps_path))
        with open(caps_path, "r", encoding="utf-8") as f:
            caps = json.load(f)
        self.assertIn("opener:default", caps.get("permissions", []))
        self.assertIn("notification:default", caps.get("permissions", []))

        main_rs = os.path.join(self.project_root, "src-tauri", "src", "main.rs")
        with open(main_rs, "r", encoding="utf-8") as f:
            rust_src = f.read()
        self.assertIn("add_child", rust_src)
        self.assertIn("data_directory", rust_src)
        self.assertIn("ui_ipc", rust_src)
        self.assertIn("NewWindowResponse::Create", rust_src)
        self.assertIn("tauri_plugin_single_instance::init", rust_src)
        self.assertIn("tauri_plugin_opener::open_url", rust_src)
        self.assertIn("tauri_plugin_notification::init", rust_src)
        self.assertIn("disable_drag_drop_handler", rust_src)
        self.assertIn("zoom_hotkeys_enabled(true)", rust_src)
        self.assertIn("initialization_script_for_all_frames", rust_src)
        self.assertIn("run_on_main_thread", rust_src)
        self.assertIn("tabbed-external-force.invalid", rust_src)
        self.assertIn("on_download", rust_src)
        self.assertIn("DownloadEvent::Requested", rust_src)
        self.assertIn("is_in_app_download_url", rust_src)
        self.assertIn("usercontent.google.com", rust_src)
        self.assertIn("REVEAL_DOWNLOAD_PATH", rust_src)
        self.assertIn("OPEN_DOWNLOAD_PATH", rust_src)
        self.assertIn("build_external_link_script", rust_src)
        self.assertIn("preload_tabs_in_order", rust_src)
        self.assertIn("extract_unread_count_with_url", rust_src)
        self.assertIn("spawn_windows_url_no_activate", rust_src)
        self.assertIn("restore_foreground_window_win32", rust_src)
        self.assertIn("LockSetForegroundWindow", rust_src)
        self.assertIn('"EDIT_TAB"', rust_src)

    def test_tauri_external_link_script_left_click_and_ctrl_background(self):
        """Node VM-ben ellenőrzi a Windows WebView2 injektált szkriptjét bal és Ctrl+bal klikkre."""
        import re
        import subprocess
        main_rs = os.path.join(self.project_root, "src-tauri", "src", "main.rs")
        with open(main_rs, "r", encoding="utf-8") as f:
            rust_src = f.read()
        m = re.search(r'r#+"\(function\(\)\{\{([\s\S]*?)\}\}\)\(\);"#+', rust_src)
        self.assertIsNotNone(m, "A build_external_link_script JS blokknak léteznie kell a main.rs-ben")
        raw_js = "(function(){" + m.group(1) + "})();"
        js_code = raw_js.replace("{{", "{").replace("}}", "}").replace("{base_url_json}", '"https://mail.google.com"')

        node_script = """
const assert = require('assert');
const vm = require('vm');
const opened = [];
const listeners = {};
const win = {
  location: { href: 'https://mail.google.com/mail/u/0/#inbox', assign: () => {} },
  open: (u) => { opened.push(u); return null; }
};
const doc = {
  addEventListener: (type, fn) => { listeners[type] = listeners[type] || []; listeners[type].push(fn); }
};
const ctx = vm.createContext({ window: win, document: doc, URL, URLSearchParams, Date, encodeURIComponent, console });
vm.runInContext(""" + json.dumps(js_code) + """, ctx);

function fire(type, href, extra) {
  let prevented = false, stopped = false;
  const a = { href, getAttribute: (k) => k === 'href' ? href : null, hasAttribute: () => false };
  const evt = Object.assign({
    type,
    button: 0,
    ctrlKey: false,
    metaKey: false,
    target: { closest: () => a },
    preventDefault: () => { prevented = true; },
    stopPropagation: () => { stopped = true; }
  }, extra || {});
  (listeners[type] || []).forEach(fn => fn(evt));
  return { prevented, stopped };
}

// 1. Sima bal klikk külső linkre -> bg=0
const r1 = fire('click', 'https://example.com/cikk');
assert.strictEqual(r1.prevented, true);
assert.strictEqual(opened.pop(), 'https://tabbed-external-force.invalid/?bg=0&u=' + encodeURIComponent('https://example.com/cikk'));

// 2. Ctrl+bal klikk -> bg=1 (háttérben)
const r2 = fire('click', 'https://example.com/hatter', { ctrlKey: true });
assert.strictEqual(r2.prevented, true);
assert.strictEqual(opened.pop(), 'https://tabbed-external-force.invalid/?bg=1&u=' + encodeURIComponent('https://example.com/hatter'));

// 3. Belső Gmail link sima bal klikk -> nem akadályozza
const prevLen = opened.length;
const r3 = fire('click', 'https://mail.google.com/mail/u/0/#sent');
assert.strictEqual(r3.prevented, false);
assert.strictEqual(opened.length, prevLen);

// 4. Belső Gmail link Ctrl+bal klikk -> bg=1 külső megnyitás
const r4 = fire('click', 'https://mail.google.com/mail/u/0/#sent', { ctrlKey: true });
assert.strictEqual(r4.prevented, true);
assert.strictEqual(opened.pop(), 'https://tabbed-external-force.invalid/?bg=1&u=' + encodeURIComponent('https://mail.google.com/mail/u/0/#sent'));
"""
        proc = subprocess.run(["node", "-e", node_script], capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, f"Node VM JS teszt hiba:\n{proc.stderr}\n{proc.stdout}")

    def test_tauri_unread_badge_and_notification_vm(self):
        """Node VM-ben ellenőrzi a Windows WebView2 setAppBadge és Notification -> title jelzést."""
        import re
        import subprocess
        main_rs = os.path.join(self.project_root, "src-tauri", "src", "main.rs")
        with open(main_rs, "r", encoding="utf-8") as f:
            rust_src = f.read()
        m = re.search(r'r#+"\(function\(\)\{\{([\s\S]*?)\}\}\)\(\);"#+', rust_src)
        self.assertIsNotNone(m)
        raw_js = "(function(){" + m.group(1) + "})();"
        js_code = raw_js.replace("{{", "{").replace("}}", "}")

        cal_js = js_code.replace("{base_url_json}", '"https://calendar.google.com"')
        node_script = """
const assert = require('assert');
const vm = require('vm');
const timers = [];
const listeners = {};
function FakeOrigNotif() {}
FakeOrigNotif.permission = 'default';
const win = {
  location: { href: 'https://calendar.google.com/calendar/u/0/r', assign: () => {} },
  open: () => null,
  addEventListener: () => {},
  Notification: FakeOrigNotif
};
win.top = win;
const doc = {
  title: 'Google Naptár - 2026. december 3.',
  hidden: true,
  readyState: 'complete',
  querySelectorAll: () => [],
  querySelector: () => null,
  addEventListener: (t, fn) => { listeners[t] = listeners[t] || []; listeners[t].push(fn); }
};
const nav = {};
const ctx = vm.createContext({
  window: win, document: doc, navigator: nav, URL, URLSearchParams, Date, encodeURIComponent, console,
  setTimeout: (fn) => { timers.push(fn); return timers.length; },
  clearTimeout: () => {},
  setInterval: () => 1
});
vm.runInContext(""" + json.dumps(cal_js) + """, ctx);

// Alapból Calendar dátummal 0 marad
assert.strictEqual(doc.title, 'Google Naptár - 2026. december 3.');

// Rejtett Naptár fülön érkező Notification -> '(1) Google Naptár...'
assert.strictEqual(win.Notification.permission, 'granted');
new win.Notification('Megbeszélés 10 perc múlva', {});
while (timers.length) timers.shift()();
assert.ok(doc.title.startsWith('(1) '), 'Calendar Notification után (1) prefixet várunk: ' + doc.title);

// Fülre kattintás (visibilitychange -> !hidden) nullázza
doc.hidden = false;
(listeners['visibilitychange'] || []).forEach(fn => fn());
while (timers.length) timers.shift()();
assert.strictEqual(doc.title, 'Google Naptár - 2026. december 3.');

// setAppBadge(6) -> '(6) ...'
nav.setAppBadge(6);
while (timers.length) timers.shift()();
assert.ok(doc.title.startsWith('(6) '), 'setAppBadge(6) után (6) prefixet várunk: ' + doc.title);
"""
        proc = subprocess.run(["node", "-e", node_script], capture_output=True, text=True)
        self.assertEqual(proc.returncode, 0, f"Windows unread VM teszt hiba:\n{proc.stderr}\n{proc.stdout}")

    def test_windows_installer_kit_files_and_ci_workflow_exist(self):
        """Ellenőrzi a Windows telepítőkészlet fájljait, NSIS szkriptet és GitHub Actions workflow-t."""
        required_files = [
            "Telepites.bat",
            "Uninstall_TabbedClient.bat",
            "scripts/install_windows.ps1",
            "scripts/uninstall_windows.ps1",
            "scripts/windows_installer.nsi",
            ".github/workflows/build-windows.yml",
        ]
        for rel in required_files:
            full = os.path.join(self.project_root, rel)
            self.assertTrue(os.path.isfile(full), f"Hiányzó Windows telepítőfájl: {rel}")

        with open(os.path.join(self.project_root, ".github/workflows/build-windows.yml"), "r", encoding="utf-8") as f:
            ci_yml = f.read()
        self.assertIn("windows-latest", ci_yml)
        self.assertIn("tauri build --bundles nsis,msi", ci_yml)
        self.assertIn("build-linux:", ci_yml)
        self.assertIn("publish-release:", ci_yml)
        self.assertIn("contents: write", ci_yml)
        self.assertIn("gh release create", ci_yml)

    def test_windows_runner_ipc_and_localappdata_isolation(self):
        """Teszteli a tabbedclient_windows.py IPC állapotkezelését ideiglenes LOCALAPPDATA könyvtárban."""
        with tempfile.TemporaryDirectory() as tmpdir:
            cfg_path = os.path.join(tmpdir, "config.json")
            prof_dir = os.path.join(tmpdir, "profiles")
            os.makedirs(prof_dir, exist_ok=True)
            with patch.object(win_runner, "USER_DATA_DIR", tmpdir), \
                 patch.object(win_runner, "PROFILES_DIR", prof_dir), \
                 patch.object(win_runner, "CONFIG_PATH", cfg_path), \
                 patch.object(win_runner, "launch_service_window") as mock_launch:
                st = win_runner.handle_ui_ipc({
                    "type": "ADD_TAB",
                    "title": "Teszt Gmail",
                    "url": "https://mail.google.com",
                    "profile": "work"
                })
                self.assertEqual(len(st["tabs"]), 1)
                self.assertEqual(st["tabs"][0]["profile"], "work")
                mock_launch.assert_called_once()

                st2 = win_runner.handle_ui_ipc({"type": "SET_THEME", "theme": "nordic"})
                self.assertEqual(st2["theme"], "nordic")
                self.assertTrue(os.path.isfile(cfg_path))

                tab_id = st2["tabs"][0]["id"]
                st3 = win_runner.handle_ui_ipc({
                    "type": "EDIT_TAB",
                    "id": tab_id,
                    "title": "Frissített Gmail",
                    "url": "https://mail.google.com/mail/u/1",
                    "profile": "personal",
                    "iconMode": "custom",
                    "customIcon": "data:image/png;base64,TESTICON"
                })
                self.assertEqual(st3["tabs"][0]["title"], "Frissített Gmail")
                self.assertEqual(st3["tabs"][0]["url"], "https://mail.google.com/mail/u/1")
                self.assertEqual(st3["tabs"][0]["profile"], "personal")
                self.assertEqual(st3["tabs"][0]["iconMode"], "custom")
                self.assertEqual(st3["tabs"][0]["customIcon"], "data:image/png;base64,TESTICON")


if __name__ == "__main__":
    unittest.main()
