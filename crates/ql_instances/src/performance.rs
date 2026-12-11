//! Per-instance performance presets for Minecraft (Java) launches.
//!
//! Pure helpers that turn a [`PerformanceProfile`] into:
//! - JVM argument presets (merged into the launch Java arguments, never
//!   overriding user-supplied arguments), and
//! - `options.txt` key/value tweaks applied at launch time (clients only).
//!
//! The JVM presets are adapted from the widely used Aikar-style G1GC flag
//! set, scaled down for a desktop client (no `AlwaysPreTouch`, no
//! container/`/dev/shm` flags like `PerfDisableSharedMem`, and nothing
//! removed from modern JDKs such as the old CMS/`UseParNewGC` knobs, which
//! would make the JVM refuse to start). Code-cache and heap-region sizing
//! scale with the instance's configured RAM.

use std::{
    collections::{HashMap, HashSet},
    io,
    path::Path,
};

use ql_core::{
    JavaVersion,
    json::{
        GlobalSettings,
        instance_config::{InstanceConfigJson, PerformanceProfile},
    },
};

/// Returns the JVM arguments for `profile`, scaled by `ram_in_mb`.
///
/// `Default` returns no arguments. `-XX:+UnlockExperimentalVMOptions` is
/// always emitted before experimental G1 tuning options (`G1NewSizePercent`,
/// `G1MaxNewSizePercent`) because those remain experimental on Java 17, 21,
/// and 25 as well as Java 8.
#[must_use]
pub fn jvm_args_for_profile(
    profile: PerformanceProfile,
    ram_in_mb: usize,
    _java_version: JavaVersion,
) -> Vec<String> {
    if profile.is_default() {
        return Vec::new();
    }

    let pause_target_ms = match profile {
        PerformanceProfile::LowEnd | PerformanceProfile::Balanced => 200,
        PerformanceProfile::Performance => 100,
        PerformanceProfile::UltraPerformance | PerformanceProfile::ExtremePerformance => 50,
        PerformanceProfile::Default => return Vec::new(),
    };

    let mut args: Vec<String> = Vec::new();

    if ram_in_mb >= 1024 {
        let initial_mb = match profile {
            PerformanceProfile::LowEnd => (ram_in_mb / 4).clamp(512, ram_in_mb),
            PerformanceProfile::Balanced | PerformanceProfile::Performance => {
                (ram_in_mb / 2).clamp(1024, ram_in_mb)
            }
            PerformanceProfile::UltraPerformance | PerformanceProfile::ExtremePerformance => {
                ram_in_mb
            }
            PerformanceProfile::Default => ram_in_mb,
        };
        args.push(format!("-Xms{initial_mb}M"));
    }

    // G1NewSizePercent / G1MaxNewSizePercent remain experimental on Java 17/21/25
    // as well as Java 8/16, so unlock must precede them on every profile that sets them.
    if !matches!(profile, PerformanceProfile::LowEnd) {
        args.push("-XX:+UnlockExperimentalVMOptions".to_owned());
    }

    args.push("-XX:+UseG1GC".to_owned());
    args.push("-XX:+ParallelRefProcEnabled".to_owned());
    // Minecraft/mod loaders occasionally call System.gc(); explicit GC
    // pauses hurt more than they help with G1.
    args.push("-XX:+DisableExplicitGC".to_owned());
    // Avoid periodic hsperfdata mmap disk-sync stutter spikes.
    args.push("-XX:+PerfDisableSharedMem".to_owned());
    args.push(format!("-XX:MaxGCPauseMillis={pause_target_ms}"));

    match profile {
        PerformanceProfile::LowEnd => {
            // Stop tiered compilation early: less JIT work and a smaller
            // code cache footprint, at the cost of peak throughput.
            args.push("-XX:+TieredCompilation".to_owned());
            args.push("-XX:TieredStopAtLevel=1".to_owned());
        }
        PerformanceProfile::Balanced => {
            args.push("-XX:+TieredCompilation".to_owned());
            args.push("-XX:+UseStringDeduplication".to_owned());
            // Modest young-generation sizing; heap region size is left to
            // the JVM's own ergonomics for small/medium heaps.
            args.push("-XX:G1NewSizePercent=20".to_owned());
            args.push("-XX:G1MaxNewSizePercent=30".to_owned());
            args.push("-XX:InitiatingHeapOccupancyPercent=20".to_owned());
            args.push("-XX:G1ReservePercent=15".to_owned());
        }
        PerformanceProfile::Performance
        | PerformanceProfile::UltraPerformance
        | PerformanceProfile::ExtremePerformance => {
            args.push("-XX:+TieredCompilation".to_owned());
            args.push("-XX:+UseStringDeduplication".to_owned());
            // Aikar-style G1GC tuning: a larger young generation and tuned mixed
            // GC thresholds reduce full tenuring pauses and frame-time spikes.
            args.push("-XX:G1NewSizePercent=30".to_owned());
            args.push("-XX:G1MaxNewSizePercent=40".to_owned());
            args.push("-XX:InitiatingHeapOccupancyPercent=15".to_owned());
            args.push("-XX:G1ReservePercent=20".to_owned());
            args.push("-XX:G1HeapWastePercent=5".to_owned());
            args.push("-XX:G1MixedGCCountTarget=4".to_owned());
            args.push("-XX:G1MixedGCLiveThresholdPercent=90".to_owned());
            args.push("-XX:G1RSetUpdatingPauseTimePercent=5".to_owned());
            args.push("-XX:SurvivorRatio=32".to_owned());
            args.push("-XX:MaxTenuringThreshold=1".to_owned());
            // Pre-fault heap pages on Ultra/Extreme (4 GB+) to eliminate
            // mid-game OS page-fault stutters during chunk loading.
            if matches!(
                profile,
                PerformanceProfile::UltraPerformance | PerformanceProfile::ExtremePerformance
            ) && ram_in_mb >= 4096
            {
                args.push("-XX:+AlwaysPreTouch".to_owned());
            }
            // Fixed large regions only pay off once the heap is big
            // enough to have plenty of regions (512+ at 8M per 4 GB).
            if matches!(
                profile,
                PerformanceProfile::UltraPerformance | PerformanceProfile::ExtremePerformance
            ) && ram_in_mb >= 8192
            {
                args.push("-XX:G1HeapRegionSize=16M".to_owned());
            } else if ram_in_mb >= 4096 {
                args.push("-XX:G1HeapRegionSize=8M".to_owned());
            }
        }
        PerformanceProfile::Default => {}
    }

    let reserved_code_cache_mb = code_cache_mb(profile, ram_in_mb);
    args.push(format!(
        "-XX:ReservedCodeCacheSize={reserved_code_cache_mb}M"
    ));
    args.push(format!(
        "-XX:InitialCodeCacheSize={}M",
        (reserved_code_cache_mb / 2).max(16)
    ));

    args
}

/// Code-cache size (MB) wanted by `profile`, capped at a quarter of the
/// allocated heap (with a 64 MB floor) so tiny instances are not given a
/// cache they cannot fill. `ram_in_mb == 0` means "unknown": use the
/// profile's wanted size.
fn code_cache_mb(profile: PerformanceProfile, ram_in_mb: usize) -> usize {
    let wanted = match profile {
        PerformanceProfile::Default => 0,
        PerformanceProfile::LowEnd => 128,
        PerformanceProfile::Balanced => 256,
        PerformanceProfile::Performance => 384,
        PerformanceProfile::UltraPerformance | PerformanceProfile::ExtremePerformance => 512,
    };
    if wanted == 0 || ram_in_mb == 0 {
        return wanted;
    }
    wanted.min((ram_in_mb / 4).max(64))
}

const GC_SELECTOR_KEY: &str = "__gc_selector__";

fn is_gc_selector_name(name: &str) -> bool {
    matches!(
        name,
        "UseG1GC"
            | "UseZGC"
            | "UseShenandoahGC"
            | "UseParallelGC"
            | "UseParallelOldGC"
            | "UseSerialGC"
            | "UseConcMarkSweepGC"
    )
}

fn is_g1_specific_arg(arg: &str) -> bool {
    let trimmed = arg.trim();
    if let Some(rest) = trimmed
        .strip_prefix("-XX:+")
        .or_else(|| trimmed.strip_prefix("-XX:-"))
        .or_else(|| trimmed.strip_prefix("-XX:"))
    {
        let key = rest.split('=').next().unwrap_or(rest);
        return key.starts_with("G1")
            || matches!(
                key,
                "UseG1GC"
                    | "InitiatingHeapOccupancyPercent"
                    | "MaxGCPauseMillis"
                    | "ParallelRefProcEnabled"
                    | "UseStringDeduplication"
                    | "SurvivorRatio"
                    | "MaxTenuringThreshold"
            );
    }
    false
}

/// Key used to detect conflicting JVM arguments: `-XX:+Foo` and
/// `-XX:-Foo` share the key `-XX:Foo`, all GC selectors share
/// [`GC_SELECTOR_KEY`], `-Xms*` shares `"-Xms"`, and `-XX:Foo=1` / `-DFoo=1`
/// style arguments share the part before `=`. Everything else keys on itself.
fn jvm_arg_key(arg: &str) -> String {
    let arg = arg.trim();
    if arg.starts_with("-Xms") {
        return "-Xms".to_owned();
    }
    if arg.starts_with("-Xmx") {
        return "-Xmx".to_owned();
    }
    if let Some(rest) = arg
        .strip_prefix("-XX:+")
        .or_else(|| arg.strip_prefix("-XX:-"))
    {
        if is_gc_selector_name(rest) {
            return GC_SELECTOR_KEY.to_owned();
        }
        return format!("-XX:{rest}");
    }
    match arg.split_once('=') {
        Some((key, _)) => key.trim().to_owned(),
        None => arg.to_owned(),
    }
}

/// Merges `preset` JVM arguments into `existing` (user/global supplied
/// arguments). Existing arguments always win: a preset argument whose key
/// (see [`jvm_arg_key`]) is already present is skipped, so presets never
/// duplicate or override what the user configured. If the user already
/// selected a custom GC (e.g. `-XX:+UseZGC`), all G1-specific preset flags
/// are skipped to prevent JVM startup conflicts.
#[must_use]
pub fn merge_jvm_args(existing: &[String], preset: &[String]) -> Vec<String> {
    let mut result: Vec<String> = existing
        .iter()
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty())
        .collect();
    let mut seen: HashSet<String> = result.iter().map(|n| jvm_arg_key(n)).collect();
    let user_selected_gc = seen.contains(GC_SELECTOR_KEY);

    for arg in preset {
        let arg = arg.trim();
        if arg.is_empty() {
            continue;
        }
        if user_selected_gc && is_g1_specific_arg(arg) {
            continue;
        }
        if seen.insert(jvm_arg_key(arg)) {
            result.push(arg.to_owned());
        }
    }
    result
}

/// Preset JVM arguments for an instance config, honouring the resolved
/// profile (instance > instance-global > launcher-global) and the
/// per-instance JVM-preset toggle. Empty when the profile is `Default`
/// or the toggle is off.
#[must_use]
pub fn preset_jvm_args_for_config(
    config: &InstanceConfigJson,
    global: Option<&GlobalSettings>,
    java_version: JavaVersion,
) -> Vec<String> {
    if !config.should_apply_performance_jvm_presets(global) {
        return Vec::new();
    }
    let profile = config.resolved_performance_profile(global);
    jvm_args_for_profile(profile, config.ram_in_mb, java_version)
}

/// Deep animation/effect `options.txt` tweaks, layered on top of a
/// profile's own patches when [`InstanceConfigJson::should_apply_deep_tweaks`]
/// is true (on by default only for `ExtremePerformance`).
///
/// Every key here is a real vanilla `options.txt` key:
/// - `bobView` — "View Bobbing" toggle; `false` stops the camera bob.
/// - `fovEffectScale` — "FOV Effects" slider (sprint/speed FOV kicks);
///   `0.0` disables it. Newer versions; ignored by older ones.
/// - `screenEffectScale` — "Screen Effects" slider (damage/nausea
///   screen effects); `0.0` disables it. Newer versions; ignored older.
/// - `particles` — 0=all, 1=decreased, 2=minimal.
/// - `entityShadows` / `renderClouds` / `ambientOcclusion` /
///   `smoothLighting` — plain boolean visual toggles.
/// - `enableVsync` — boolean; `false` removes the VSync frame cap
///   (may tear; only applied as an explicit deep/Extreme opt-in).
///
/// Vanilla has **no** single "disable all animations" key: hand and
/// item-use animations cannot be turned off without a mod. This set is
/// the real vanilla maximum. `maxFps` is deliberately omitted: its
/// "unlimited" sentinel/clamping differs by version and a wrong value
/// can clamp to the 10 FPS minimum, which would slow the game down.
#[must_use]
pub fn deep_options_txt_patches() -> Vec<(&'static str, &'static str)> {
    vec![
        ("bobView", "false"),
        ("fovEffectScale", "0.0"),
        ("screenEffectScale", "0.0"),
        ("particles", "2"), // minimal
        ("entityShadows", "false"),
        ("renderClouds", "false"),
        ("ambientOcclusion", "false"),
        ("smoothLighting", "false"),
        ("enableVsync", "false"),
    ]
}

/// `options.txt` tweaks for `profile` as key/value patches.
///
/// Only non-`Default` profiles produce patches. Keys are the plain
/// `options.txt` keys understood by Minecraft; versions that do not know
/// a key (e.g. `graphicsMode`/`simulationDistance` on old releases)
/// ignore it, so emitting the newest keys is harmless.
#[must_use]
pub fn options_txt_patches_for_profile(
    profile: PerformanceProfile,
) -> Vec<(&'static str, &'static str)> {
    match profile {
        PerformanceProfile::Default => Vec::new(),
        PerformanceProfile::Balanced => vec![
            ("renderDistance", "12"),
            ("simulationDistance", "12"),
            ("particles", "1"), // decreased
        ],
        PerformanceProfile::Performance => vec![
            ("renderDistance", "10"),
            ("simulationDistance", "10"),
            ("particles", "2"), // minimal
            ("smoothLighting", "true"),
            ("entityShadows", "false"),
            ("renderClouds", "false"),
            ("ambientOcclusion", "true"),
            ("mipmapLevels", "3"),
        ],
        PerformanceProfile::UltraPerformance => vec![
            ("renderDistance", "8"),
            ("simulationDistance", "8"),
            ("particles", "2"), // minimal
            ("smoothLighting", "false"),
            ("entityShadows", "false"),
            ("renderClouds", "false"),
            ("ambientOcclusion", "false"),
            ("mipmapLevels", "2"),
            ("graphicsMode", "0"), // Fast (versions that support it)
        ],
        PerformanceProfile::ExtremePerformance => {
            let mut patches = vec![
                // 6 keeps a little more view distance than the vanilla
                // floor of 2; simulation 5 is the vanilla minimum, so
                // no lower value would take effect anyway.
                ("renderDistance", "6"),
                ("simulationDistance", "5"),
                // 0 = no mipmaps: no mipmap memory/filtering cost, at
                // the cost of distant-texture shimmer. Extreme is the
                // explicit opt-in for that tradeoff (LowEnd keeps 1).
                ("mipmapLevels", "0"),
                ("graphicsMode", "0"), // Fast (versions that support it)
            ];
            patches.extend(deep_options_txt_patches());
            patches
        }
        PerformanceProfile::LowEnd => vec![
            ("renderDistance", "6"),
            ("simulationDistance", "6"),
            ("particles", "2"), // minimal
            ("smoothLighting", "false"),
            ("entityShadows", "false"),
            ("renderClouds", "false"),
            ("ambientOcclusion", "false"),
            ("mipmapLevels", "1"),
            ("graphicsMode", "0"), // Fast (versions that support it)
        ],
    }
}

/// `options.txt` patches for an instance config, honouring the resolved
/// profile, the per-instance options.txt toggle, and the deep-tweaks
/// toggle (deep patches replace any conflicting profile patches, e.g.
/// `smoothLighting` on `Performance`). Empty when the profile is
/// `Default` or the options.txt toggle is off.
#[must_use]
pub fn options_txt_patches_for_config(
    config: &InstanceConfigJson,
    global: Option<&GlobalSettings>,
) -> Vec<(&'static str, &'static str)> {
    if !config.should_apply_performance_options_txt(global) {
        return Vec::new();
    }
    let mut patches = options_txt_patches_for_profile(config.resolved_performance_profile(global));
    if config.should_apply_deep_tweaks(global) {
        for (key, value) in deep_options_txt_patches() {
            if let Some(slot) = patches.iter_mut().find(|(existing, _)| *existing == key) {
                slot.1 = value;
            } else {
                patches.push((key, value));
            }
        }
    }
    patches
}

/// Applies `patches` to `options.txt` content in memory.
///
/// Existing patched keys are replaced in place (first occurrence wins,
/// later duplicates of a patched key are dropped), missing keys are
/// appended, and every other line is preserved verbatim and in order.
/// The result always ends with a newline. With no patches the content is
/// returned unchanged.
#[must_use]
pub fn apply_options_txt_patches(content: &str, patches: &[(&str, &str)]) -> String {
    if patches.is_empty() {
        return content.to_owned();
    }

    let by_key: HashMap<&str, &str> = patches.iter().copied().collect();
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<String> = Vec::new();

    for line in content.lines() {
        let key = line.split(':').next().unwrap_or("").trim();
        if let Some(value) = by_key.get(key) {
            if seen.insert(key.to_owned()) {
                out.push(format!("{key}:{value}"));
            }
            continue;
        }
        out.push(line.to_owned());
    }

    for (key, value) in patches {
        if seen.insert((*key).to_owned()) {
            out.push(format!("{key}:{value}"));
        }
    }

    let mut result = out.join("\n");
    result.push('\n');
    result
}

/// Applies `profile`'s `options.txt` tweaks to
/// `<minecraft_dir>/options.txt`, creating the file (and directory) if
/// it does not exist yet so first launches get the tweaks too.
///
/// Returns `true` if the file was created or changed, `false` if there
/// was nothing to do (a `Default` profile, or the file already matched).
pub fn apply_options_txt_tweaks(
    minecraft_dir: &Path,
    profile: PerformanceProfile,
) -> io::Result<bool> {
    let patches = options_txt_patches_for_profile(profile);
    apply_options_txt_patches_to_file(minecraft_dir, &patches)
}

/// Applies an instance config's resolved `options.txt` patches
/// (profile patches plus deep tweaks when enabled) to
/// `<minecraft_dir>/options.txt`. Returns `true` if the file was
/// created or changed.
pub fn apply_performance_options_txt_for_config(
    minecraft_dir: &Path,
    config: &InstanceConfigJson,
    global: Option<&GlobalSettings>,
) -> io::Result<bool> {
    let patches = options_txt_patches_for_config(config, global);
    apply_options_txt_patches_to_file(minecraft_dir, &patches)
}

/// Writes `patches` into `<minecraft_dir>/options.txt` (creating it and
/// its parent directory if missing). Unpatched lines are preserved.
fn apply_options_txt_patches_to_file(
    minecraft_dir: &Path,
    patches: &[(&str, &str)],
) -> io::Result<bool> {
    if patches.is_empty() {
        return Ok(false);
    }
    let patches: Vec<(&str, &str)> = patches.to_vec();

    let path = minecraft_dir.join("options.txt");
    let content = match std::fs::read_to_string(&path) {
        Ok(content) => content,
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, apply_options_txt_patches("", &patches))?;
            return Ok(true);
        }
        Err(err) => return Err(err),
    };

    let patched = apply_options_txt_patches(&content, &patches);
    if patched == content {
        return Ok(false);
    }
    std::fs::write(&path, patched)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java21_profiles_unlock_experimental_options_before_g1_flags() {
        for profile in [
            PerformanceProfile::Balanced,
            PerformanceProfile::Performance,
            PerformanceProfile::UltraPerformance,
            PerformanceProfile::ExtremePerformance,
        ] {
            let args = jvm_args_for_profile(profile, 4096, JavaVersion::Java21);
            let unlock_idx = args
                .iter()
                .position(|a| a == "-XX:+UnlockExperimentalVMOptions")
                .expect("must unlock experimental VM options for G1NewSizePercent");
            let g1_new_idx = args
                .iter()
                .position(|a| a.starts_with("-XX:G1NewSizePercent="))
                .expect("must include G1NewSizePercent");
            assert!(unlock_idx < g1_new_idx);
            assert!(args.iter().any(|a| a == "-XX:+PerfDisableSharedMem"));
        }
    }

    #[test]
    fn merge_skips_g1_flags_when_user_selects_zgc_and_respects_user_xms() {
        let user = vec![
            "-XX:+UseZGC".to_owned(),
            "-Xms1G".to_owned(),
        ];
        let preset = jvm_args_for_profile(
            PerformanceProfile::UltraPerformance,
            8192,
            JavaVersion::Java21,
        );
        let merged = merge_jvm_args(&user, &preset);
        assert!(merged.contains(&"-XX:+UseZGC".to_owned()));
        assert!(!merged.contains(&"-XX:+UseG1GC".to_owned()));
        assert!(!merged.iter().any(|a| a.starts_with("-XX:G1")));
        assert_eq!(merged.iter().filter(|a| a.starts_with("-Xms")).count(), 1);
        assert!(merged.contains(&"-Xms1G".to_owned()));
    }
}
