package com.ahmaddragon.dragonlauncher;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import net.kdt.pojavlaunch.BuildConfig;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

/**
 * Central API configuration for DragonLauncher Mobile.
 *
 * CurseForge Core API key resolution order:
 *  1. User-entered override saved in Settings (SharedPreferences: dragon_curseforge_api_key)
 *  2. BuildConfig.CURSEFORGE_API_KEY (injected from CURSEFORGE_API_KEY env / local.properties / curseforge_key.txt)
 */
public final class ApiConfig {
    public static final String PREF_CURSEFORGE_API_KEY = "dragon_curseforge_api_key";

    /**
     * Default compile-time CurseForge Core API key.
     * Override cleanly via local.properties (CURSEFORGE_API_KEY=...) or Settings -> Misc.
     */
    public static final String CURSEFORGE_API_KEY = BuildConfig.CURSEFORGE_API_KEY;

    private ApiConfig() {}

    @NonNull
    public static String getCurseForgeApiKey() {
        if (LauncherPreferences.DEFAULT_PREF != null) {
            String custom = LauncherPreferences.DEFAULT_PREF.getString(PREF_CURSEFORGE_API_KEY, "");
            if (custom != null && !custom.trim().isEmpty()) {
                return custom.trim();
            }
        }
        return CURSEFORGE_API_KEY != null ? CURSEFORGE_API_KEY.trim() : "";
    }

    public static boolean isCurseForgeConfigured() {
        String key = getCurseForgeApiKey();
        return !key.isEmpty() && !"DUMMY".equalsIgnoreCase(key);
    }

    public static void setCustomCurseForgeApiKey(@Nullable String key) {
        if (LauncherPreferences.DEFAULT_PREF == null) return;
        String cleaned = key != null ? key.trim() : "";
        LauncherPreferences.DEFAULT_PREF.edit()
                .putString(PREF_CURSEFORGE_API_KEY, cleaned)
                .apply();
    }
}
