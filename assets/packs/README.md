# Brand image packs — categorization plan

Status on 2026-12-10 (updated): the primary icon arrived in `user_art/` and
`assets/icon/` was regenerated from it (all sizes + multi-size `.ico`); the
32-icon glass pack was extracted to `glass-icons/`. The other chat images
(glow banner, wide banner, UI sheet, icons sheet) have not landed on disk
yet — place them in `user_art/` with the names below when ready.

## Searched on 2026-12-10 (nothing matched)

- `work/my-launcher/user_art/` — exists, empty (0 files)
- `%USERPROFILE%\Downloads` — no image dated 2026-12-09 or later; the three
  large 2026-12-08 files were opened and ruled out:
  - `gpt-image-2.6-asset_7586e4c725cd5d37a1e71aa4e046ed7f.png` (2880x2880) —
    blue neon dragon-head/`</>` emblem, not the orange/blue pentagon dragon
  - `gpt-image-2.6-asset_f32eb0e44fb55d179731fded2592a381.png` (3840x2160) —
    anime cat/lake/mountain landscape, not a dragon banner
  - `Gemini_Generated_Image_hxtj19hxtj19hxtj.jpeg` (2048x2048) —
    "OMNI CHEAT PRO BEDROCK ADDON" Minecraft character, not DragonLauncher
- `%USERPROFILE%\Documents`, `%USERPROFILE%\Pictures`, `%USERPROFILE%\Desktop`
  — no matching recent png/jpg/webp (only pre-existing repo assets/screenshots)
- `%APPDATA%/Local/Temp/opencode` (`...\AppData\Local\Temp\opencode`) —
  scripts/zips only, 0 image files (contains `make_icon_packs.py`)
- `%USERPROFILE%\.cache\opencode` — only 1296x894 browser-export screenshots
  dated 2026-12-10, no brand images

## Expected files in `user_art/` (exact names) and destination

Category **useful** = shipped/used as real assets (app icon source, banners).
Category **reference** = design references only; keep in the repo under
`assets/packs/reference/` but do **not** embed in the binary (no
`include_bytes!`/`include_dir!`/resource references to them).

| # | Description | Expected file: `user_art/…` | Destination: `assets/packs/…` |
|---|-------------|------------------------------|-------------------------------|
| 1 | Primary square icon: orange/blue pentagon dragon + grass block | `icon-primary-source.png` | `useful/icon-primary-source.png`, and regenerated app icon (below) |
| 2 | Glowing wide dragon banner | `banner-glow.png` | `useful/banner-glow.png` |
| 3 | Wide "Minecraft Java Rust Launcher" banner | `banner-wide.png` | `useful/banner-wide.png` |
| 4 | UI mockup sheet | `ui-mockup-sheet.png` | `reference/ui-mockup-sheet.png` |
| 5 | Icons/badges sheet | `icons-sheet.png` | `reference/icons-sheet.png` |

## Regeneration (once the files above are in `user_art/`)

Run (argument order matters — primary, banner-wide, banner-glow, ui sheet,
icons sheet):

```powershell
python "$env:LOCALAPPDATA\Temp\opencode\make_icon_packs.py" `
  "C:\Users\ahms\Documents\opencode\quantum_launcher\work\my-launcher\user_art\icon-primary-source.png" `
  "C:\Users\ahms\Documents\opencode\quantum_launcher\work\my-launcher\user_art\banner-wide.png" `
  "C:\Users\ahms\Documents\opencode\quantum_launcher\work\my-launcher\user_art\banner-glow.png" `
  "C:\Users\ahms\Documents\opencode\quantum_launcher\work\my-launcher\user_art\ui-mockup-sheet.png" `
  "C:\Users\ahms\Documents\opencode\quantum_launcher\work\my-launcher\user_art\icons-sheet.png"
```

That script center-crops the primary icon to square and writes:

- `assets/icon/dragon_logo.png`
- `assets/icon/dragon_logo_highres.png`
- `assets/icon/32x32/dragon_logo.png`, `128x128/dragon_logo.png`,
  `256x256/dragon_logo.png`, `512x512/dragon_logo.png`
- `assets/icon/dragon_logo.ico` (multi-size: 16/24/32/48/64/128/256)

and copies the 5 sources into `useful/` / `reference/` as tabulated above.
Visually verify image 1 is the pentagon-dragon/grass-block icon before
running it; do not substitute any other square image found on disk.
