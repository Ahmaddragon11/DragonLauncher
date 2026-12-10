<img align="left" style="width: 140px" width="140" src="assets/icon/dragon_logo.png" />

<b>DragonLauncher</b>

**DragonLauncher by AHMADDRAGON** — MADE WITH AHMADDRAGON

- Created by: **AHMADDRAGON**
- License: **GNU GPL-3.0-only** (see `LICENSE`; copyright notices for
  bundled code are retained there and in source headers, as required
  by the GPL).

A simple, powerful, cross-platform Minecraft launcher by AHMADDRAGON:
lightweight GUI, built-in mod/modpack stores, instances, mod-loader
installers, and support for old Minecraft versions via Omniarchive,
with full Arabic UI (RTL layout) and distinctive dark themes.

# DragonLauncher identity and changes

- Fully branded as **DragonLauncher** by AHMADDRAGON: Rust
  package/binary `dragon_launcher`, application ID
  `io.github.AHMADDRAGON.DragonLauncher`, and packaging files
  (RPM spec, Nix flake/modules, GitHub workflows, `.desktop` /
  AppStream metainfo, Debian control, macOS `Info.plist`).
- New Dragon Ember identity by AHMADDRAGON: procedurally generated dragon
  logo/icons (all PNG sizes + `.ico`), default "Dragon Ember" theme
  (charcoal + ember orange) plus a second "Jade Dragon" theme
  (deep jade green + gold), orange CLI branding, replaced ASCII logo,
  and updated AppStream branding colors.
- Separate application data: data/cache folders are named
  `DragonLauncher`, and the system keyring service is `DragonLauncher`.
- Auto-update is disabled by default (`auto_update` feature off).
- All branding, About screen, CLI author and download User-Agent are
  DragonLauncher / AHMADDRAGON only. Non-essential upstream extras
  (Discord Rich Presence tab, community links, historical changelog
  screen) were removed from the UI; Discord presence is also forced
  off in saved configs.
- New distinctive dark themes: **Obsidian Cyan**, **Void Violet** and
  **Blood Moon**, alongside Dragon Ember (default) and Jade Dragon.
  Pill-shaped tabs, accent-highlighted selected instance, and larger
  Play/Mods/Files actions give DragonLauncher its own look.
- Full Arabic UI: Settings → Appearance → Language = العربية covers
  the main screens, settings tabs, Edit, Mods, Create, Files, Worlds,
  Screenshots, Logs (including crash hints), with advanced shaping
  and an RTL mirrored main layout (sidebar on the right).
- UX improvements across the launcher: clearer mods store (content-type
  and filter hints, results-count header, download tooltips, better
  empty/loading/warning states), mods management page (section headings,
  clearer empty state and selection/update counts), mod description page
  (section heading, clearer loading/error states), instance creation
  page (version-search and naming hints), presets page heading, home
  footer and welcome-screen branding, dragon logo in the home
  footer/empty states/About page, welcome feature line, and theme
  hints plus per-theme previews in Settings.
- Performance improvements (no behavior changes): buffered logger
  without per-line flushes and with correct per-line type prefixes,
  bounded in-memory log history and image caches, game-log reading that
  retains only diagnostic-matching lines for crash detection (with fast
  paths for censoring and ANSI stripping/recoloring), larger buffered
  streams, library-migration fast paths that skip filesystem syscalls
  when libraries are already in place, and a lower default idle UI
  tick rate (3 FPS, still adjustable in Settings).
- Dedicated setup program (`dragon_installer`, built separately with
  `cargo build --release -p dragon_installer`): when run, it asks
  whether to create a desktop shortcut and whether to start
  DragonLauncher with the computer (autostart), applies your choices
  (Windows shortcut/registry, Linux `.desktop` files, macOS LaunchAgent),
  and can launch DragonLauncher afterwards. It expects
  `dragon_launcher[.exe]` next to it (or `$DRAGON_LAUNCHER_EXE`).
- New **Files** tab: browse the selected instance's `.minecraft` folder
  inside DragonLauncher (folders navigate in place, files open
  externally, with a dedicated "Open in File Manager" button) instead of
  always opening the system file manager. The main-screen Files button
  now opens this tab.
- New **Screenshots** tab: shows screenshots taken in-game (F2) from the
  selected instance (`screenshots/` folder) as a thumbnail grid; click
  one to open it, or use "Open Folder" for the system file manager.
- Improved sidebar and tabs: labeled/tooltipped sidebar actions
  (Search, New folder, Settings), a "New Instance" button and an
  "Instances" heading, Play/Edit/Logs/Files/Screenshots tabs
  (Ctrl+1..5), clearer Notes empty/editing states, and an Edit tab with
  a heading, kind-aware rename field, and a working
  "Edit server.properties" button.
- Faster mods store: debounced search (250 ms, stale queries dropped)
  and throttled icon downloads (16 per tick instead of all at once).
- Arabic UI language: Settings → Appearance → Language offers
  English/العربية with advanced shaping and RTL layout. Long dialogs
  inside Edit/Create and rare error paths may still show English.
- Strong features: per-instance ready-made Minecraft block icons
  (12 procedural pixel-art textures in `assets/instance_icons/`, shown
  in the sidebar, Play screen, cards, and pickable in Edit), per-instance
  custom skin picker with preview (stored under the instance; wearing it
  in-game uses a skin-supporting setup/mod such as CustomSkinLoader),
  a Worlds tab (world icons/dates from `saves/`, open folder, and
  timestamped backups under `.minecraft/backups/`), a Storage panel in
  Settings → Launcher (instances/servers/cache/logs/Java disk usage),
  crash hints in the Logs tab derived from the game log, mod profiles
  in the Mods sidebar (save the enabled set by name, re-apply it to
  toggle mods to match, delete profiles), a duplicate-mod detector
  banner, guidance in the mod-updates pane, performance presets in
  Edit (Low/Balanced/High RAM + GC flags applied to the instance),
  an instance stats line (mods/worlds/screenshots counts), screenshot
  dates + delete in the gallery, an instance card grid on the home
  screen when nothing is selected, and a Ctrl+K command palette.

# Build from source

Fast one-step Windows build (from Linux/Colab, cross-compiles a real
Windows EXE via MinGW; skip LTO for speed):

```sh
bash scripts/build-fast-one-step.sh
```

Native build:

```sh
cargo build --release
```

The executable will be called `dragon_launcher.exe` on Windows and
`dragon_launcher` on other platforms, under `target/release/`.

# File Locations

DragonLauncher uses its own folders:

- **Windows**: `C:/Users/YOUR_USERNAME/AppData/Roaming/DragonLauncher/`
- **macOS**: `/Users/YOURNAME/Library/Application Support/DragonLauncher/`
- **Linux/FreeBSD**: `~/.local/share/DragonLauncher/`

Structure:

- Instances located at `DragonLauncher/instances/YOUR_INSTANCE/`
  - `.minecraft` located at `YOUR_INSTANCE/.minecraft/`
- Logs in `DragonLauncher/logs/`

# Licensing and Credits

- This launcher is licensed under the **GNU General Public
  License v3** (see `LICENSE`). Copyright notices for bundled code
  are retained in `LICENSE` and source headers as required by the GPL.
- DragonLauncher was created by **AHMADDRAGON** — MADE WITH AHMADDRAGON.
- Some assets have additional licensing ([more info](assets/README.md)).
