<p align="center">
  <img width="140" src="assets/icon/dragon_logo.png" alt="DragonLauncher logo" />
</p>

<h1 align="center">DragonLauncher</h1>

<p align="center">
  A lightweight, cross-platform Minecraft launcher — instances, mod loaders,
  built-in Modrinth &amp; CurseForge stores, and a full Arabic (RTL) interface.
</p>

<p align="center">
  <a href="https://ahmaddragon11.github.io/DragonLauncher/"><img alt="Official Website" src="https://img.shields.io/badge/Website-DragonLauncher-22d3ee?style=for-the-badge&logo=googlechrome&logoColor=031520" /></a>
  <a href="https://github.com/Ahmaddragon11/DragonLauncher/releases"><img alt="Download Latest Release" src="https://img.shields.io/badge/Download-Latest%20Release-f59e0b?style=for-the-badge&logo=github&logoColor=1c0c02" /></a>
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0" src="https://img.shields.io/badge/License-GPL--3.0-blue.svg" /></a>
  <a href="https://github.com/Ahmaddragon11/DragonLauncher/actions"><img alt="Build status" src="https://img.shields.io/github/actions/workflow/status/Ahmaddragon11/DragonLauncher/build-windows.yml?branch=main" /></a>
  <a href="https://github.com/Ahmaddragon11/DragonLauncher/releases"><img alt="Latest release" src="https://img.shields.io/github/v/release/Ahmaddragon11/DragonLauncher" /></a>
  <a href="https://ahmaddragon11.github.io/DragonLauncher/"><img alt="GitHub Pages" src="https://img.shields.io/badge/GitHub%20Pages-Live-10b981.svg" /></a>
</p>

<p align="center">
  🌐 <strong>Official Website:</strong> <a href="https://ahmaddragon11.github.io/DragonLauncher/">https://ahmaddragon11.github.io/DragonLauncher/</a>
</p>

---

## Features

- **Instances, isolated and organized** — vanilla, Fabric, Forge, NeoForge,
  Quilt, OptiFine and Paper instances; folders in the sidebar, per-instance
  icons (block textures or edition icons), custom skins, notes, and
  custom JAR support.
- **Built-in mod & modpack stores** — browse Modrinth and CurseForge right
  inside the launcher. Downloads run **in the background**: you can keep
  using the launcher while mods/modpacks install, with progress, cancel,
  and retry built in. Resilient networking with timeouts and bounded retries.
- **Per-instance performance profiles** — Balanced / Performance /
  Ultra Performance / Extreme / Low-end presets that tune JVM (G1GC)
  arguments and apply `options.txt` optimizations (distance, particles,
  shadows, mipmaps, view-bobbing and screen effects) at launch. Your own
  arguments always win; old configs keep working unchanged.
- **Tabs for everything** — Play, Edit instance, Logs (with crash hints and
  one-click log sharing), an in-launcher **Files** browser for `.minecraft`,
  a **Screenshots** gallery, and a **Worlds** list with backups.
- **Mod management** — enable/disable mods, profiles (saved enabled sets),
  duplicate detection, update checks for installed mods.
- **Accounts** — Microsoft login, offline accounts, and Yggdrasil-style
  servers (e.g. Ely.by / LittleSkin).
- **Servers** — create and run Minecraft servers from the same launcher.
- **Arabic interface** — full Arabic UI with RTL layout (Settings →
  Appearance → Language), plus English.
- **Themes** — Dragon Aurora (default), Dragon Ember, Jade Dragon,
  Obsidian Cyan, Void Violet, Blood Moon, and more, light and dark.
- **Command palette (Ctrl+K)**, keyboard shortcuts, collapsible sidebar,
  and a fast, low-idle-CPU UI written in Rust (iced).

![Mods store](assets/screenshots/mod_store.png)

## Install (Windows)

1. Download the latest release from the
   [**Releases page**](https://github.com/Ahmaddragon11/DragonLauncher/releases):
   `DragonLauncher-<version>-windows-x64.exe` (or the `.zip`).
2. Run `DragonLauncher-...exe` directly — it is a **single unified file** that can run portably or install itself to `%LOCALAPPDATA%\DragonLauncher`, create/refresh Desktop & Start Menu shortcuts and icons, enable autostart, and auto-update itself from **Settings → Launcher**.

On Linux/macOS, build from source (below) — the multi-platform
[`Release`](.github/workflows/release.yml) workflow also publishes builds
for other targets when a version tag is pushed.

## Build from source

Requires a stable Rust toolchain (`rustup`).

```sh
cargo build --release
```

The unified binary lands in `target/release/dragon_launcher[.exe]`.

Fast Windows build (no LTO, optimized for quick iteration):

```sh
cargo build --release -p dragon_launcher
```

## Usage

1. Add an account (Microsoft or offline) in the account bar.
2. Create an instance: pick a Minecraft version and loader, name it.
3. Optionally open the **Mods** store and install mods — they download in
   the background while you keep using the launcher.
4. In **Edit instance → Performance**, pick a performance profile if you
   want the JVM/`options.txt` optimizations applied automatically.
5. Press **Play**.

## Platforms

| Platform | Status |
|---|---|
| Windows (x86_64) | ✅ CI-built on every push to `main`; releases published automatically |
| Android (ARM64 / ARM32 / x86 / x86_64) | ✅ **DragonLauncher Mobile** (`android/`) — Real Minecraft Java Edition launcher engineered for weak/low-end phones with auto JRE 8/17/21/25, GL4ES/LTW, custom controls & Arabic RTL |
| Linux (x86_64 / ARM) | ✅ Build from source; release workflow builds on tags |
| macOS (x86_64 / ARM) | ✅ Build from source; release workflow builds on tags |

## Screenshots

| | |
|---|---|
| ![Instance list](assets/screenshots/window.png) | ![Mod store](assets/screenshots/mod_store.png) |
| ![Mod management](assets/screenshots/mod_manage.png) | ![Logs](assets/screenshots/log.png) |
| ![Themes](assets/screenshots/themes.png) | ![Lightweight](assets/screenshots/lightweight.png) |

## File locations

DragonLauncher keeps its own data folders:

- **Windows**: `%APPDATA%\DragonLauncher\`
  (`C:\Users\<you>\AppData\Roaming\DragonLauncher\`)
- **macOS**: `~/Library/Application Support/DragonLauncher/`
- **Linux/FreeBSD**: `~/.local/share/DragonLauncher/`

```
DragonLauncher/
  instances/<instance>/.minecraft/
  logs/
```

## License & credits

DragonLauncher is licensed under the **GNU General Public License v3**
(`LICENSE`) by **AHMADDRAGON** — *MADE WITH AHMADDRAGON*.

It is a fork of [QuantumLauncher](https://github.com/Mrmayman/quantumlauncher)
(GPL-3.0); upstream copyright notices are retained as required by the
license. Some bundled assets have additional licensing — see
[`assets/README.md`](assets/README.md).
