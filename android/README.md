# DragonLauncher Mobile (Android)

**DragonLauncher Mobile** is a lightweight Android edition of DragonLauncher built to **genuinely run Minecraft: Java Edition** on Android phones — with special engineering for **low-end / weak devices** (2 GB–4 GB RAM, Mali/Adreno/PowerVR GPUs, Android 5.0+).

## Key Features

- **Real Minecraft: Java Edition Runtime** — Runs genuine OpenJDK (`JRE 8`, `JRE 17`, `JRE 21`, `JRE 25`) + LWJGL 3/2 + Holy GL4ES + LTW (OpenGL 3.2+ over GLES 3) + OpenAL-Soft + Caciocavallo (for Forge, OptiFine, Fabric, Quilt, and Vanilla).
- **Smart Auto-JRE Manager** — Keeps the APK ultra-lightweight (~15–28 MB) and automatically downloads only the exact OpenJDK runtime needed for your phone's CPU (`arm64`, `arm`, `x86_64`, `x86`) and chosen Minecraft version.
- **Dragon Low-End Performance Engine** — 4 one-tap presets right on the home screen:
  - **Potato Ultra**: 55% resolution (-70% GPU load), Holy GL4ES + texture shrink + mipmap off, SerialGC (~80–120 MB less RAM), C1 fast JIT, `options.txt` auto-patcher (Render Distance 2, minimal particles, no clouds/shadows).
  - **Boost Fast**: 70% resolution, Holy GL4ES Turbo, low-pause G1GC, Render Distance 4.
  - **Balanced**: 85% resolution, Render Distance 6.
  - **Custom**: Full manual control without touching your `options.txt`.
- **Memory Guard & Live Dragon HUD** — Protects low-RAM phones from Android LMK crashes and provides an optional 1.5s-polled floating HUD pill showing live Free RAM, scale %, and active renderer.
- **4 Built-In Custom Control Presets + Visual Drag-and-Drop Editor**:
  - *Dragon Default (Balanced)* — Glowing obsidian-cyan D-pad, Sprint, Sneak toggle, Jump, Attack, Place/Use, Drop, Offhand, F3/F5/Tab/Chat/Mouse/Menu.
  - *Weak-Phone Lite* — Minimal overdraw for small screens.
  - *Dragon PvP Pro* — Oversized Hit/Use/Jump, Sprint lock, fast F5/Tab/ESC.
  - *Analog Joystick Pro* — Smooth virtual joystick with forward-lock.
- **Dragon Aurora Mobile Design & Full Arabic (RTL) + English UI** — 4 lightweight themes (*Dragon Aurora*, *Dragon Ember*, *Jade Dragon*, *Pure OLED Black*) with zero heavy blur passes.

## Build from Source

Requires JDK 21 (or 17), Android SDK (API 34), and Android NDK `25.2.9519653`.

```bash
cd android
# Download LTW renderer AAR if not present
curl -L https://github.com/PojavLauncherTeam/LTW/releases/download/7703f1c/ltw-release.aar -o app_pojavlauncher/libs/ltw-release.aar
./gradlew :jre_lwjgl3glfw:jar :arc_dns_injector:jar :forge_installer:jar :app_pojavlauncher:assembleRelease
```

Optional per-ABI lightweight build:

```bash
./gradlew :app_pojavlauncher:assembleRelease -PdragonAbiFilter=arm64-v8a
./gradlew :app_pojavlauncher:assembleRelease -PdragonAbiFilter=armeabi-v7a
```

## License & Upstream Credits

- DragonLauncher Mobile customizations & Dragon Low-End Engine: **GPL-3.0** by **AHMADDRAGON**.
- Native Java execution, LWJGL3/GLFW Android bridge, GL4ES/LTW integration, and base launcher engine are derived from [**PojavLauncher**](https://github.com/PojavLauncherTeam/PojavLauncher) (**LGPL-3.0**; upstream license retained in `android/LICENSE`).
- On-demand Android OpenJDK runtimes are downloaded from [**AngelAuraMC/angelauramc-openjdk-build**](https://github.com/AngelAuraMC/angelauramc-openjdk-build).
