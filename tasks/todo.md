# Feladatok: Univerzális Multi-Tab Web Kliens (Rambox alternatíva)

## 1. Követelményfeltárás és technológiai egyeztetés
- [x] Platform-korlátok tisztázása: TUI elhagyva, fókusz a grafikus platformokon (Linux, Windows, Android)
- [x] Keretrendszer kiválasztása: Tauri v2 (Rust backend + TypeScript/HTML/CSS frontend) jóváhagyva
- [x] Funkcionális követelmények rögzítése:
  - Fülek és munkamenetek: Fülönkénti/profilonkénti izoláció (multi-account, különálló cookie jar / data directory)
  - Fülkezelés: Beépített grafikus szerkesztőfelület, előre definiált gyorsgombok (pl. WhatsApp, Gmail, Slack, Telegram stb.) + tetszőleges egyedi URL, név és profilazonosító megadásával
  - Konfiguráció: Helyi JSON fájl, nulla külső hálózati kommunikáció / telemetria
  - Vertikális fülelrendezés desktopon és mobilon
- [x] Rendszerértesítések és badge jelzések kezelése:
  - Fülönkénti olvasatlan számláló / állapotjelző pötty a vertikális fülsávban
  - Natív értesítések továbbítása a háttérben lévő fülekről
- [x] Rendszertálca (System Tray / App Indicator) és háttérben futás:
  - Bezáráskor (X) minimalizálás a rendszertálcára
  - Tálcamenü: Ablak megjelenítése / elrejtése, végleges kilépés
- [x] Mobil (Android) felület viselkedése:
  - Asztali nézetben állandó bal oldali vertikális sáv
  - Mobilon összecsukódó, érintéssel/gombbal előhívható fiók (Drawer)
- [x] Adatvédelmi és biztonsági kör: Indulásnál elegendő a tiszta helyi tárolás (standard local config + platform natív webview adatmappák), nincs szükség induláskor PIN-re vagy titkosításra.

## 2. Architektúra és tervezés
- [x] Részletes architektúra és adatfolyam specifikáció elkészítése (`docs/spec.md`)
- [x] 10 professzionális képernyőterv bemutatása, jóváhagyott témák kiválasztva:
  - 1. Slate Studio (Sötét)
  - 2. Nordic Crisp (Világos)
  - 3. JetBrains Obsidian (Sötét mérnöki)
  - 8. Solarized Paper (Világos szépia)
  - 10. Enterprise Cobalt (Világos vállalati)
  - Témaváltás perzisztálása helyi konfigurációban
  - Asztali összecsukható (compact / icon-only) vertikális sáv támogatása

## 3. Implementáció
- [x] UI és moduláris frontend réteg kialakítása
  - [x] HTML keretrendszer: vertikális fülsáv (összecsukható), webview nézet, sablon modál és beállítások (`src/index.html`)
  - [x] 5 téma CSS implementációja (Slate, Nordic, JetBrains, Solarized, Enterprise) és kompakt mód stílusok (`src/styles.css`)
  - [x] Alkalmazáslogika: Témakezelő, Fülkezelő, Profil/Partíció kezelő, Értesítési híd (`src/app.js`)
  - [x] Alapértelmezett konfiguráció és sablonok (`src/config.js`)
- [x] Backend és integrációs réteg
  - [x] Tauri v2 konfiguráció és projektstruktúra (`src-tauri/tauri.conf.json`, `Cargo.toml`, `src-tauri/src/main.rs`)
  - [x] Linux WebKitGTK multi-account futtató modul (`desktop/tabbedclient.py`)
- [x] Automatizált tesztek
  - [x] Konfiguráció, fülkezelési és tématesztek (`tests/test_tabs.js`, `tests/test_themes.js`)

## 4. Validáció és tesztelés
- [x] Tesztek futtatása és ellenőrzése (`npm test` sikeres, zöld)
- [x] Asztali és mobil integráció ellenőrzése, dokumentáció (`docs/BUILD_GUIDE.md`)

## 5. Review és hibajavítások (2026-10-23)
- [x] Egységteszt mock javítás a `tests/test_tabs.js`-ben (`querySelector: () => dummyEl()`)
- [x] Rendszertálca (AyatanaAppIndicator3) és háttérműködés implementálása a `desktop/tabbedclient.py`-ban
- [x] HTML5 `show-notification` és `notify::title` olvasatlan számláló / badge integráció
- [x] Biztonságos jogosultságkezelés a `desktop/tabbedclient.py`-ban (`_on_permission_request`)
- [x] Fülek sorrendezésének és fülönkénti értesítés-némításnak a megvalósítása (kontextusmenü + irányítópult)
- [x] Specifikáció szerinti sablonok (9 db) és konfigurációs séma konszolidálása (`src/config.js`, `src/welcome.html`)
- [x] Tauri ikonok és perzisztens konfigurációkezelés (`src-tauri/icons/`, `src-tauri/src/main.rs`)
- [x] Végrehajtható és telepíthető csomagok előállítása Linux (.deb + .tar.gz) és Windows (.zip) platformra (`npm run build:packages`)
- [x] Külső hivatkozások kezelése: `target="_blank"`, `window.open` és külső domainek (pl. Gmail "View in browser", hírlevél linkek) megnyitása a rendszer alapértelmezett böngészőjében (`_on_decide_policy`, `_on_create_webview`)
- [x] Fül-ikonok méretének 2x-esre növelése (16px -> 32px, faviconek és SVG-k, 40px konténer) mind normál, mind összecsukott oldalsávban (`src/styles.css`, `src/sidebar.html`, `tests/test_themes.js`)
- [x] 8 darab hivatalos ikon terv elkészítése (`resources/icons/`), felhasználói kiválasztás (5. Bento Multi-Grid) és teljes körű rendszer-integrációja (asztali indító, tray, webes címsor, többféle felbontású PNG/ICO/SVG és telepítőcsomagok)
- [x] Zorin OS / GNOME tálca- és asztali integráció javítása: `set_default_icon_list` többméretes X11 `_NET_WM_ICON` regisztráció, `StartupWMClass=tabbedclient` egyezés, automatikus `~/.local/share/applications` launcher regisztráció és `install_desktop_entry.sh` eszköz, Debian csomag `postinst`/`postrm` gyorsítótár-frissítésekkel
- [x] Debian (.deb) csomagfuttatási hiba és jogosultságkezelés elhárítása: XDG Base Directory specifikáció (`~/.config/tabbedclient` és `~/.local/share/tabbedclient`) bevezetése a `/usr/share/tabbedclient` alatti PermissionError ellen, deprecated `set_wmclass` figyelmeztetés megszüntetése, frissített csomagok újraépítése.
- [x] Külső böngészőben nyíló linkek és oldal-nagyítás (Ctrl+görgő, Ctrl+/-, Ctrl0) javítása: JavaScript által vezérelt átirányítások és popup-blokkolt linkek elfogása a WebKit policy-döntésekben, Gio AppInfo + xdg-open külső hívás, Gdk.EventMask és set_zoom_level eseménykezelés beépítése.
- [x] Részletes README.md dokumentáció és képernyőkép-generáló automatizmus (`scripts/generate_screenshots.py`, 12 db képernyőkép a `docs/screenshots/` mappában az 5 témáról, modálokról és funkciókról), git commit elkészítése.
- [x] Valódi ablakfelületi képernyőképek generálása (TabbedClientWindow + Broadway), 6 darab anonymizált minta-szolgáltatás (Gmail, Slack, WhatsApp, Telegram, Naptár, Notion) és kényes sorok szűrése, Git commit elkészítése.
- [x] Drag & drop csatolás és Messenger duplikáció javítása (v1.7)
- [x] Szolgáltatás-specifikus csatolás-irányítás és duplikációmentesítés (v1.8):
  - [x] Gmail: kizárólag a `Filedata` csatolmány-input töltése (`drop` és `window` dispatch elhagyása a 2x csatolás megszüntetésére)
  - [x] Messenger: kizárólag a chat szerkesztő kap `drop` eseményt (`window.dispatchEvent` elhagyása a 2x csatolás megszüntetésére)
  - [x] Telegram: csevegőmező (`.input-message-input`) `paste` eseményének visszaállítása
  - [x] Verziószám léptetése 1.8-ra, tesztek (`npm test` 8/8 zöld), csomagok újraépítése (`tabbedclient_1.8_all.deb`)
- [x] Gmail pop-up blokkoló figyelmeztetés és `window.open()` kezelés javítása (v1.9):
  - [x] `set_javascript_can_open_windows_automatically(True)` bekapcsolása a WebView beállításokban
  - [x] `_on_create_webview` átalakítása: `None` helyett `new_with_related_view` alapú rejtett elnyelő (külső linkeknél) és `ready-to-show` tranziens ablak (belső / `about:blank` pop-upoknál)
  - [x] Verziószám léptetése 1.9-re, új pop-up egységtesztek (`npm test` 8/8 zöld), csomagok újraépítése (`tabbedclient_1.9_all.deb`)
- [x] Windows telepítőkészlet és natív Tauri v2 multi-webview támogatás (v1.10):
  - [x] `src-tauri/` kibővítése valódi több-WebView-s WebView2 profil-izolációval (`add_child`, `data_directory`, `ui_ipc`, NSIS/WiX `icon.ico` csomagolás, `1.10.0` SemVer)
  - [x] GitHub Actions CI munkafolyamat (`.github/workflows/build-windows.yml`) natív `.exe` és `.msi` telepítők fordításához `windows-latest` környezetben
  - [x] Lokális Windows telepítőkészlet (`Telepites.bat`, `install_windows.ps1`, `uninstall_windows.ps1`, `scripts/windows_installer.nsi`) és továbbfejlesztett `desktop/tabbedclient_windows.py`
  - [x] Verziószám léptetése 1.10-re, új Windows tesztek (`npm test` 9/9 zöld) és `dist/tabbedclient-1.10-windows-installer.zip` előállítása
- [x] GitHub Actions Windows build hiba és Node.js 20 warning javítása (v1.11):
  - [x] `src-tauri/src/main.rs`: `Builder::on_menu_event` átvitele (az `App::on_menu_event` fordítási hiba elhárítása) és felesleges változók eltávolítása
  - [x] `src-tauri/tauri.conf.json`: nem támogatott NSIS `"Hungarian"` nyelv eltávolítása a bundler hiba ellen
  - [x] `.github/workflows/build-windows.yml`: `@v5` Node 24 actionök és gyors `@tauri-apps/cli@^2.0.0` fordítás
  - [x] Verziószám 1.11-re növelve, tesztek (`npm test` 9/9 zöld) és csomagok újraépítve (`dist/`)
- [x] `tauri::Webview<R>` `set_visible` -> `show()` / `hide()` javítás a `src-tauri/src/main.rs`-ben (v1.12):
  - [x] `wv.hide()` és `wl.show()`/`hide()` csere, tesztek (`npm test` 9/9 zöld) és csomagok újraépítve (`dist/`)
- [x] GitHub Releases automatikus publikálás (Windows + Linux telepítők, v1.13):
  - [x] `build-linux` (`.deb`, `.tar.gz`, `.zip`) és `publish-release` jobok hozzáadása a `.github/workflows/build-windows.yml`-hez (`contents: write`, `gh release create/upload`)
  - [x] Verziószám 1.13-ra növelve, tesztek (`npm test` 9/9 zöld) és `dist/` csomagok újraépítve
- [x] Windows Tauri v2 hibajavítások és szolgáltatás-szerkesztés (v1.14):
  - [x] `tauri-plugin-single-instance` és `tauri-plugin-opener` bekötése (egypéldányos ablak-előtérbe hozás + natív külső link és séma megnyitás, üres popup ablak bezárással és Ctrl/középső-klikk elkapással)
  - [x] `zoom_hotkeys_enabled(true)` + `disable_drag_drop_handler()` beállítása a szolgáltatás WebView-kon (Ctrl+egérgörgős nagyítás + HTML5 Drag & Drop fájlcsatolás)
  - [x] Szolgáltatások szerkesztése (`EDIT_TAB`) a kezdőlapról és az oldalsáv helyi menüjéből (`welcome.html`, `main.rs`, `tabbedclient.py`, `tabbedclient_windows.py`)
  - [x] Verziószám 1.14-re növelve, tesztek (`npm test` 9/9 zöld) és `dist/` csomagok újraépítve
- [x] Windows külső link-megnyitás finomhangolása (`Ctrl+bal klikk`, all-frames, főszálas indítás, v1.15):
  - [x] `initialization_script_for_all_frames`, kényszerített külső URL (`Ctrl`/középső klikk és nem-HTTP sémák), `app.run_on_main_thread` + `spawn_external_open` és pontosított Google/auth URL szűrés
  - [x] Verziószám 1.15-re növelve, tesztek (`npm test` 9/9 zöld) és `dist/` csomagok újraépítve
- [x] Új alapértelmezett `bento` téma és új alkalmazásikon (v1.16):
  - [x] `resources/icons/bento-dashboard.svg` megrajzolása a kért bal oldali ikon alapján, `src-tauri/icons/*` (PNG-k, SVG, ICO, tray) újragenerálása
  - [x] `bento` téma felvétele és alapértelmezetté tétele minden felületen és backendben (`styles.css`, `config.js`, `welcome.html`, `sidebar.html`, `index.html`, `app.js`, `tabbedclient.py`, `tabbedclient_windows.py`, `main.rs`, `config.json.template`)
  - [x] Verziószám 1.16-ra növelve, tesztek (`npm test` 9/9 zöld) és `dist/` csomagok újraépítve
- [x] Testreszabható fül-ikonok és oldal-ikon alapértelmezés (v1.17):
  - [x] Induláskor alapértelmezett oldal-favicon megjelenítése fallbackkel (`site` mód minden fülön, `unreadcountfavicon` kiszűrésével)
  - [x] Ikoncsere UI a felvétel/szerkesztés nézetben (`Oldal ikonja`, `Beépített ikonok`, `Saját kép feltöltése / URL` + élő előnézet) és perzisztencia mindhárom backendben (`sidebar.html`, `welcome.html`, `config.js`, `tabbedclient.py`, `tabbedclient_windows.py`, `main.rs`)
  - [x] Verziószám 1.17-re növelve, tesztek (`npm test` 9/9 zöld) és `dist/` csomagok újraépítve
- [x] Linux `edit-tab` háttérszinkron-ütközés javítása (v1.18):
  - [x] `welcome.html`: `activeModalMode` védelem és `OPEN_EDIT_TAB` küldése Dashboard szerkesztéskor, hogy a háttérfülek `sync_all_views()` frissítései ne állítsák vissza az ikonválasztót `site` alapértelmezettre
  - [x] `tabbedclient.py` és `main.rs`: `OPEN_EDIT_TAB` kezelése, `tests/test_tabs.js` VM regressziós teszt, `1.18` verzió és `dist/` csomagok újraépítése
