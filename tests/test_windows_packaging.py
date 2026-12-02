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

        self.assertEqual(cfg.get("version"), "1.20.0")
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
        self.assertIn('"EDIT_TAB"', rust_src)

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
