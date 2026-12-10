use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

use crate::{
    DEFAULT_RAM_MB_FOR_INSTANCE, Instance, InstanceKind, IntoIoError, IntoJsonError, JsonFileError,
    Loader, info,
};

/// Configuration for a specific instance.
/// Not to be confused with [`crate::json::VersionDetails`]. That one
/// is launcher agnostic data provided from mojang, this one is
/// DragonLauncher specific information.
///
/// Stored in:
/// - Client: `DragonLauncher/instances/<NAME>/config.json`
/// - Server: `DragonLauncher/servers/<NAME>/config.json`
///
/// See the documentation of each field for more information.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct InstanceConfigJson {
    /// Memory allocation in MB
    // Since: v0.1
    pub ram_in_mb: usize,
    /// **Default: `Vanilla` (meaning, no loader)**
    // Since: v0.1
    pub mod_type: Loader,
    /// More metadata about the mod type
    // Since: v0.5.0
    pub mod_type_info: Option<ModTypeInfo>,

    /// Use a different **launcher-provided** java version.
    /// Prioritized over [`Self::java_override`]
    // Since: v0.5.1
    pub java_override_version: Option<usize>,
    /// Use a different **user-provided** `java` binary (path)
    // Since: v0.1
    pub java_override: Option<String>,

    /// Show logs in launcher (`true`, default) or raw console output AKA `stdout`/`stderr` (`false`).
    // Since: v0.3
    pub enable_logger: Option<bool>,
    /// Extra Java arguments
    // Since: v0.3
    pub java_args: Option<Vec<String>>,
    /// Extra game arguments
    // Since: v0.3
    pub game_args: Option<Vec<String>>,

    /// Previously used to indicate if a version was downloaded from Omniarchive
    // Since: v0.3.1 - v0.4.1
    #[deprecated(since = "0.4.2", note = "migrated to BetterJSONs, so no longer needed")]
    pub omniarchive: Option<serde_json::Value>,

    /// Classic server mode (default: `false`).
    /// - `false`: client or non-classic server
    /// - `true`: classic server (ZIP download, no `stop` command)
    // Since: v0.3.1
    pub is_classic_server: Option<bool>,
    /// Whether this is a server, not a client
    is_server: Option<bool>,

    /// Close launcher after client starts, **deprecated**
    // Since: v0.4
    #[deprecated(since = "0.5.2", note = "Use launcher-wide settings instead")]
    close_on_start: Option<bool>,
    // Since: v0.4.2
    pub global_settings: Option<GlobalSettings>,

    /// Whether global launcher-wide Java arguments will be used
    /// (default: `true`)
    pub global_java_args_enable: Option<bool>,

    /// Per-instance performance preset (JVM/G1GC flags and, for clients,
    /// `options.txt` tweaks applied at launch).
    ///
    /// **Default: `Default`** (no preset; launching is unchanged)
    #[serde(default, skip_serializing_if = "PerformanceProfile::is_default")]
    pub performance_profile: PerformanceProfile,
    /// Whether the performance profile's JVM preset is applied at launch.
    /// `None` means "apply when the profile is not `Default`".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance_jvm_preset_enabled: Option<bool>,
    /// Whether the performance profile's `options.txt` tweaks are applied
    /// at launch (clients only). `None` means "apply when the profile is
    /// not `Default`".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance_options_txt_enabled: Option<bool>,
    /// Whether the deep animation/effect `options.txt` tweaks (view
    /// bobbing off, FOV/screen effect scales at 0, etc.) are applied on
    /// top of the profile's patches. `None` means "on only for
    /// [`PerformanceProfile::ExtremePerformance`]".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance_deep_tweaks_enabled: Option<bool>,

    /// Controls how this instance's pre-launch prefix commands interact with global pre-launch prefix.
    /// See [`PreLaunchPrefixMode`] documentation for more info.
    ///
    /// **Default: `CombineGlobalLocal`**
    pub pre_launch_prefix_mode: Option<PreLaunchPrefixMode>,
    /// **Client and Server**
    /// Custom jar configuration for using alternative client/server jars.
    /// Replaces default Minecraft jar while using assets from the configured version.
    ///
    /// Useful for:
    /// - Modified client jars (e.g., Cypress, Omniarchive)
    /// - Custom modded or external jars
    /// - Custom server implementations
    ///
    /// **Default: `None`** (uses official Minecraft jar)
    pub custom_jar: Option<CustomJarConfig>,
    /// Information related to the currently-installed
    /// version of the game
    version_info: Option<VersionInfo>,
    /// An override for the main class when launching the game.
    /// Mainly only used for debugging purposes.
    pub main_class_override: Option<String>,

    #[serde(flatten)]
    _extra: HashMap<String, serde_json::Value>,
}

impl InstanceConfigJson {
    #[must_use]
    pub fn new(kind: InstanceKind, is_classic_server: bool, version_info: VersionInfo) -> Self {
        #[allow(deprecated)]
        Self {
            mod_type: Loader::Vanilla,
            java_override_version: None,
            java_override: None,
            ram_in_mb: DEFAULT_RAM_MB_FOR_INSTANCE,
            enable_logger: Some(true),
            java_args: None,
            game_args: None,

            is_server: Some(kind.is_server()),
            is_classic_server: Some(is_classic_server),

            omniarchive: None,
            close_on_start: None,
            global_settings: None,
            global_java_args_enable: None,
            performance_profile: PerformanceProfile::Default,
            performance_jvm_preset_enabled: None,
            performance_options_txt_enabled: None,
            performance_deep_tweaks_enabled: None,
            custom_jar: None,
            pre_launch_prefix_mode: None,
            mod_type_info: None,

            version_info: Some(version_info),
            main_class_override: None,
            _extra: HashMap::new(),
        }
    }

    /// Returns a String containing the Java argument to
    /// allocate the configured amount of RAM.
    #[must_use]
    pub fn get_ram_argument(&self) -> String {
        format!("-Xmx{}M", self.ram_in_mb)
    }

    /// Loads the launcher-specific instance configuration from disk,
    /// based on a path to the root of the instance directory.
    ///
    /// # Errors
    /// - `dir`/`config.json` doesn't exist or isn't a file
    /// - `config.json` file couldn't be loaded
    /// - `config.json` couldn't be parsed into valid JSON
    pub async fn read_from_dir(dir: &Path) -> Result<Self, JsonFileError> {
        let config_json_path = dir.join("config.json");
        let config_json = tokio::fs::read_to_string(&config_json_path)
            .await
            .path(config_json_path)?;
        Ok(serde_json::from_str(&config_json).json(config_json)?)
    }

    /// Loads the launcher-specific instance configuration from disk,
    /// based on a specific `InstanceSelection`
    ///
    /// # Errors
    /// - `config.json` file couldn't be loaded
    /// - `config.json` couldn't be parsed into valid JSON
    pub async fn read(instance: &Instance) -> Result<Self, JsonFileError> {
        Self::read_from_dir(&instance.get_instance_path()).await
    }

    /// Saves the launcher-specific instance configuration to disk,
    /// based on a path to the root of the instance directory.
    ///
    /// # Errors
    /// - `config.json` file couldn't be written to
    pub async fn save_to_dir(&self, dir: &Path) -> Result<(), JsonFileError> {
        let config_json_path = dir.join("config.json");
        let config_json = serde_json::to_string_pretty(self).json_to()?;
        tokio::fs::write(&config_json_path, config_json)
            .await
            .path(config_json_path)?;
        Ok(())
    }

    /// Saves the launcher-specific instance configuration to disk,
    /// based on a specific `InstanceSelection`
    ///
    /// # Errors
    /// - `config.json` file couldn't be written to
    /// - `self` couldn't be serialized into valid JSON
    pub async fn save(&self, instance: &Instance) -> Result<(), JsonFileError> {
        self.save_to_dir(&instance.get_instance_path()).await
    }

    #[must_use]
    pub fn get_window_size(&self, global: Option<&GlobalSettings>) -> (Option<u32>, Option<u32>) {
        let local = self.global_settings.as_ref();
        (
            local
                .and_then(|n| n.window_width)
                .or(global.and_then(|n| n.window_width)),
            local
                .and_then(|n| n.window_height)
                .or(global.and_then(|n| n.window_height)),
        )
    }

    /// Gets Java arguments (combining them with global args based on configuration)
    #[must_use]
    #[allow(clippy::missing_panics_doc)] // Won't panic
    pub fn get_java_args(&self, global_args: &[String]) -> Vec<String> {
        let use_global_args = self.global_java_args_enable.unwrap_or(true);
        let mut instance_args = self.java_args.clone().unwrap_or_default();

        if use_global_args {
            instance_args.extend(global_args.iter().filter(|n| !n.trim().is_empty()).cloned());
        }
        instance_args.retain(|n| !n.trim().is_empty());
        instance_args
    }

    /// Effective performance profile: this instance's profile wins, then
    /// the instance-level [`GlobalSettings::default_performance_profile`],
    /// then the launcher-wide one. Falls back to [`PerformanceProfile::Default`].
    #[must_use]
    pub fn resolved_performance_profile(
        &self,
        global: Option<&GlobalSettings>,
    ) -> PerformanceProfile {
        if !self.performance_profile.is_default() {
            return self.performance_profile;
        }
        if let Some(profile) = self
            .global_settings
            .as_ref()
            .and_then(|n| n.default_performance_profile)
        {
            return profile;
        }
        global
            .and_then(|n| n.default_performance_profile)
            .unwrap_or_default()
    }

    /// Whether the resolved performance profile's JVM preset should be
    /// merged into the launch Java arguments.
    #[must_use]
    pub fn should_apply_performance_jvm_presets(&self, global: Option<&GlobalSettings>) -> bool {
        !self.resolved_performance_profile(global).is_default()
            && self.performance_jvm_preset_enabled.unwrap_or(true)
    }

    /// Whether the resolved performance profile's `options.txt` tweaks
    /// should be applied at launch (clients only).
    #[must_use]
    pub fn should_apply_performance_options_txt(&self, global: Option<&GlobalSettings>) -> bool {
        !self.resolved_performance_profile(global).is_default()
            && self.performance_options_txt_enabled.unwrap_or(true)
    }

    /// Whether the deep animation/effect `options.txt` tweaks should be
    /// applied on top of the resolved profile's patches. Defaults to on
    /// only for [`PerformanceProfile::ExtremePerformance`], so existing
    /// profiles keep their previous behaviour unless opted in.
    #[must_use]
    pub fn should_apply_deep_tweaks(&self, global: Option<&GlobalSettings>) -> bool {
        let profile = self.resolved_performance_profile(global);
        !profile.is_default()
            && self
                .performance_deep_tweaks_enabled
                .unwrap_or_else(|| profile.deep_tweaks_by_default())
    }

    /// Gets pre-launch prefix commands, (empty if none).
    ///
    /// Whether to combine with global prefixes, and how,
    /// depends on the instance's [`PreLaunchPrefixMode`].
    #[must_use]
    pub fn build_launch_prefix(&mut self, global_prefix: &[String]) -> Vec<String> {
        let mode = self.pre_launch_prefix_mode.unwrap_or_default();

        let mut instance_prefix: Vec<String> = self
            .c_global_settings()
            .pre_launch_prefix
            .iter_mut()
            .flatten()
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty())
            .collect();

        let mut global_prefix: Vec<String> = global_prefix
            .iter()
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty())
            .collect();

        match mode {
            PreLaunchPrefixMode::Disable => instance_prefix,
            PreLaunchPrefixMode::CombineGlobalLocal => {
                global_prefix.extend(instance_prefix);
                global_prefix
            }
            PreLaunchPrefixMode::CombineLocalGlobal => {
                instance_prefix.extend(global_prefix);
                instance_prefix
            }
        }
    }

    /// Applies formatted environment variables from instance settings to the command.
    pub fn apply_env_vars(&self, cmd: &mut tokio::process::Command) {
        let env_vars: Vec<String> = self
            .global_settings
            .as_ref()
            .and_then(|n| n.env_vars.as_ref())
            .map_or_default(|vars| {
                vars.iter()
                    .map(|n| n.trim().to_owned())
                    .filter(|n| !n.is_empty())
                    .collect()
            });

        if env_vars.is_empty() {
            return;
        }
        info!("Environment variables: {env_vars:?}");
        for env_var in env_vars {
            if let Some((key, value)) = env_var.split_once('=')
                && !key.trim().is_empty()
            {
                cmd.env(key.trim(), value);
            }
        }
    }

    #[must_use]
    pub fn c_global_settings(&mut self) -> &mut GlobalSettings {
        self.global_settings.get_or_insert_default()
    }

    #[must_use]
    pub fn get_main_class_mode(&self) -> Option<MainClassMode> {
        self.custom_jar
            .as_ref()
            .is_some_and(|t| t.autoset_main_class)
            .then_some(MainClassMode::SafeFallback)
            .or(self
                .main_class_override
                .as_ref()
                .is_some_and(|n| !n.is_empty())
                .then_some(MainClassMode::Custom))
    }

    #[must_use]
    pub fn get_java_override(&self) -> Option<PathBuf> {
        fn inner(path: &str) -> Option<PathBuf> {
            if path.is_empty() {
                return None;
            }
            if (path.starts_with("~/") || path.starts_with("~\\"))
                && let Some(home_dir) = dirs::home_dir()
            {
                let without_tilde = &path[2..];
                let full_path = home_dir.join(without_tilde);
                return Some(full_path);
            }
            Some(PathBuf::from(path))
        }

        if self.java_override_version.is_some() {
            // Use that instead
            return None;
        }

        let java_override = self.java_override.as_ref()?.trim();
        let path = inner(java_override)?;

        if !path.exists() {
            return None;
        }

        Some(path)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ModTypeInfo {
    pub version: Option<String>,
    /// If an unofficial implementation of the loader
    /// was used, which one (eg: Legacy Fabric).
    pub backend_implementation: Option<String>,
    pub optifine_jar: Option<Arc<str>>,

    #[serde(flatten)]
    _extra: HashMap<String, serde_json::Value>,
}

impl ModTypeInfo {
    #[must_use]
    pub fn new_regular(version: String) -> Self {
        Self {
            version: Some(version),
            backend_implementation: None,
            optifine_jar: None,
            _extra: HashMap::new(),
        }
    }

    #[must_use]
    pub fn new_with_backend(version: String, backend: String) -> Self {
        Self {
            version: Some(version),
            backend_implementation: Some(backend),
            optifine_jar: None,
            _extra: HashMap::new(),
        }
    }
}

/// Settings that can both be set on a per-instance basis
/// and also have a global default.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct GlobalSettings {
    /// Custom window **width** for Minecraft in windowed mode
    /// (**Client Only**)
    // Since: v0.4.2
    pub window_width: Option<u32>,
    /// Custom window **height** for Minecraft in windowed mode
    /// (**Client Only**)
    // Since: v0.4.2
    pub window_height: Option<u32>,
    /// This is an optional list of commands to prepend
    /// to the launch command (e.g., "prime-run" for NVIDIA GPU usage on Linux).
    // Since: v0.5.0
    pub pre_launch_prefix: Option<Vec<String>>,
    /// This is an optional list of environment variables to set
    /// when launching the instance (e.g., "KEY=VALUE").
    // Since: v0.5.2
    pub env_vars: Option<Vec<String>>,
    /// Default performance profile to use when an instance's own
    /// profile is [`PerformanceProfile::Default`].
    /// `None` means no global default (i.e. `Default`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_performance_profile: Option<PerformanceProfile>,

    #[serde(flatten)]
    _extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    is_special_lwjgl3: bool,
    #[serde(flatten)]
    _extra: HashMap<String, serde_json::Value>,
}

impl VersionInfo {
    #[must_use]
    pub fn new(version: &str) -> Self {
        Self {
            is_special_lwjgl3: version.ends_with("-lwjgl3"),
            _extra: HashMap::new(),
        }
    }
}

/// Defines how instance pre-launch prefix commands should interact with global pre-launch prefix commands
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PreLaunchPrefixMode {
    /// Only use instance prefix
    #[serde(rename = "disable")]
    Disable,
    /// Combine instance prefix + global prefix (in order)
    #[serde(rename = "combine_local_global")]
    CombineLocalGlobal,
    /// Combine global prefix + instance prefix (in order)
    #[serde(rename = "combine_global_local")]
    #[default]
    #[serde(other)]
    CombineGlobalLocal,
}

impl PreLaunchPrefixMode {
    #[must_use]
    pub const fn get_description(self) -> &'static str {
        match self {
            PreLaunchPrefixMode::Disable => "Only use instance prefix",
            PreLaunchPrefixMode::CombineGlobalLocal => "Global + instance",
            PreLaunchPrefixMode::CombineLocalGlobal => "Instance + global",
        }
    }

    #[must_use]
    pub const fn is_disabled(self) -> bool {
        matches!(self, PreLaunchPrefixMode::Disable)
    }
}

impl std::fmt::Display for PreLaunchPrefixMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PreLaunchPrefixMode::Disable => write!(f, "Disable"),
            PreLaunchPrefixMode::CombineGlobalLocal => write!(f, "Combine Global+Local (default)"),
            PreLaunchPrefixMode::CombineLocalGlobal => write!(f, "Combine Local+Global"),
        }
    }
}

/// Per-instance performance preset for Minecraft (Java) launches.
///
/// `Default` adds nothing at all, so instances saved before this setting
/// existed keep launching exactly as before. The other profiles only
/// control the *preset* JVM arguments and `options.txt` tweaks generated
/// by `ql_instances::performance`; user-supplied Java arguments always
/// win over preset arguments on conflicts.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PerformanceProfile {
    /// Mild G1GC tuning only; `options.txt` tweaks stay minimal.
    #[serde(rename = "balanced")]
    Balanced,
    /// Aikar-style G1GC tuning with lighter visual settings.
    #[serde(rename = "performance")]
    Performance,
    /// Aggressive G1GC tuning with the lightest visual settings that
    /// still keep environment lighting sane (no smooth lighting).
    #[serde(rename = "ultra_performance")]
    UltraPerformance,
    /// UltraPerformance-class JVM tuning plus the deepest vanilla
    /// `options.txt` set: animations/effects scaled off where vanilla
    /// allows it, no mipmaps, lowest sensible distances.
    #[serde(rename = "extreme_performance")]
    ExtremePerformance,
    /// Conservative tuning for weak machines: smallest code cache,
    /// tiered compilation stopped early, minimal visual settings.
    #[serde(rename = "low_end")]
    LowEnd,
    /// No preset: nothing extra is added and `options.txt` is untouched.
    ///
    /// NOTE: this variant MUST stay last — serde requires `#[serde(other)]`
    /// (unknown strings in old/new config files fall back to `Default`) on
    /// the final variant, otherwise the derive fails to compile.
    #[serde(rename = "default", other)]
    #[default]
    Default,
}

impl PerformanceProfile {
    pub const ALL: &[Self] = &[
        Self::Default,
        Self::Balanced,
        Self::Performance,
        Self::UltraPerformance,
        Self::ExtremePerformance,
        Self::LowEnd,
    ];

    #[must_use]
    pub const fn is_default(&self) -> bool {
        matches!(*self, Self::Default)
    }

    /// Whether the deep animation/effect `options.txt` tweaks are on by
    /// default for this profile (only [`Self::ExtremePerformance`]).
    /// Other profiles can still opt in via
    /// `performance_deep_tweaks_enabled`.
    #[must_use]
    pub const fn deep_tweaks_by_default(self) -> bool {
        matches!(self, Self::ExtremePerformance)
    }

    #[must_use]
    pub const fn get_description(self) -> &'static str {
        match self {
            Self::Default => "Default (no changes)",
            Self::Balanced => "Balanced",
            Self::Performance => "Performance",
            Self::UltraPerformance => "Ultra performance",
            Self::ExtremePerformance => "Extreme performance (deep tweaks)",
            Self::LowEnd => "Low-end (weak PCs)",
        }
    }

    /// Longer explanation shown under the profile picker in the UI.
    #[must_use]
    pub const fn get_details(self) -> &'static str {
        match self {
            Self::Default => {
                "Nothing extra is added to the Java arguments and options.txt is left untouched."
            }
            Self::Balanced => {
                "G1GC with a 200 ms pause target and modest young-generation sizing. \
                 options.txt only reduces particles and caps render/simulation distance at 12."
            }
            Self::Performance => {
                "Aikar-style G1GC (100 ms pause target, larger young generation, 8M regions \
                 on 4 GB+ heaps, code cache up to 384 MB scaled by allocated RAM). \
                 options.txt: render/simulation distance 10, minimal particles, no entity \
                 shadows or clouds, mipmaps 3."
            }
            Self::UltraPerformance => {
                "Aikar-style G1GC with a 50 ms pause target, 8-16M regions on large heaps \
                 and a code cache up to 512 MB scaled by allocated RAM. \
                 options.txt: render/simulation distance 8, minimal particles, smooth \
                 lighting and ambient occlusion off, no entity shadows/clouds, mipmaps 2, \
                 Fast graphics on versions that support it."
            }
            Self::ExtremePerformance => {
                "UltraPerformance-class G1GC (50 ms pause target, code cache up to 512 MB) \
                 plus the deepest vanilla options.txt set: render distance 6, simulation \
                 distance 5 (vanilla minimum), view bobbing off, FOV/screen effect scales \
                 at 0, minimal particles, smooth lighting/entity shadows/clouds/ambient \
                 occlusion off, no mipmaps, Fast graphics and VSync off where supported. \
                 Note: vanilla has no single 'disable all animations' switch - hand/item \
                 animations still play; those need a mod. This is the vanilla maximum."
            }
            Self::LowEnd => {
                "Conservative G1GC, tiered compilation stopped at level 1 and a small code \
                 cache (at most 128 MB) to limit startup and memory overhead. \
                 options.txt: render/simulation distance 6, minimal particles, smooth \
                 lighting/entity shadows/clouds/ambient occlusion off, mipmaps 1, \
                 Fast graphics on versions that support it."
            }
        }
    }
}

impl std::fmt::Display for PerformanceProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Default => write!(f, "Default"),
            Self::Balanced => write!(f, "Balanced"),
            Self::Performance => write!(f, "Performance"),
            Self::UltraPerformance => write!(f, "Ultra performance"),
            Self::ExtremePerformance => write!(f, "Extreme performance"),
            Self::LowEnd => write!(f, "Low-end"),
        }
    }
}

/// Configuration for using a custom Minecraft JAR file
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct CustomJarConfig {
    pub name: String,
    pub autoset_main_class: bool,
    #[serde(flatten)]
    _extra: HashMap<String, serde_json::Value>,
}

impl CustomJarConfig {
    #[must_use]
    pub fn new(name: String) -> Self {
        Self {
            name,
            autoset_main_class: false,
            _extra: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MainClassMode {
    SafeFallback,
    Custom,
}
