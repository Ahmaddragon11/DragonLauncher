package com.ahmaddragon.dragonlauncher;

import android.content.SharedPreferences;
import android.os.SystemClock;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.util.Locale;

/**
 * Zero-overhead per-instance playtime tracker persisted in SharedPreferences.
 * Records session duration between MainActivity.onResume() and onPause().
 */
public final class DragonPlaytimeTracker {
    private static final String KEY_PREFIX = "dragon_playtime_sec_";

    private static long sSessionStartMs = 0L;
    @Nullable private static String sActiveKey = null;

    private DragonPlaytimeTracker() {}

    public static void startSession(@Nullable MinecraftProfile profile) {
        sActiveKey = resolveKey(profile);
        sSessionStartMs = SystemClock.elapsedRealtime();
    }

    public static void stopSession() {
        if (sSessionStartMs <= 0L || sActiveKey == null) return;
        long elapsedSec = (SystemClock.elapsedRealtime() - sSessionStartMs) / 1000L;
        String key = sActiveKey;
        sSessionStartMs = 0L;
        sActiveKey = null;
        if (elapsedSec < 5L) return;

        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        long prev = prefs.getLong(KEY_PREFIX + key, 0L);
        prefs.edit().putLong(KEY_PREFIX + key, prev + elapsedSec).apply();
    }

    public static long getTotalSeconds(@Nullable MinecraftProfile profile) {
        String key = resolveKey(profile);
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null || key == null) return 0L;
        return Math.max(0L, prefs.getLong(KEY_PREFIX + key, 0L));
    }

    @NonNull
    public static String formatPlaytime(long totalSeconds) {
        if (totalSeconds < 60L) return "0m";
        long totalMin = totalSeconds / 60L;
        long hours = totalMin / 60L;
        long mins = totalMin % 60L;
        if (hours > 0L) {
            return mins > 0L
                    ? String.format(Locale.US, "%dh %dm", hours, mins)
                    : String.format(Locale.US, "%dh", hours);
        }
        return String.format(Locale.US, "%dm", mins);
    }

    @Nullable
    private static String resolveKey(@Nullable MinecraftProfile profile) {
        if (profile == null) return null;
        if (profile.instanceId != null && !profile.instanceId.trim().isEmpty()) {
            return DragonInstanceManager.sanitizeInstanceId(profile.instanceId);
        }
        if (profile.name != null && !profile.name.trim().isEmpty()) {
            return DragonInstanceManager.sanitizeInstanceId(profile.name);
        }
        return "default_instance";
    }
}
