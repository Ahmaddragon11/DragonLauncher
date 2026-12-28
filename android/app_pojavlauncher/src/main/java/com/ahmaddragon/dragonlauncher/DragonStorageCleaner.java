package com.ahmaddragon.dragonlauncher;

import android.content.Context;
import android.os.Environment;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import net.kdt.pojavlaunch.Tools;

import java.io.File;
import java.util.Locale;

/**
 * Lightweight Storage & Safe Cache Manager for low-storage Android devices.
 *
 * Scans and safely clears ONLY regenerable caches/logs/old update APKs.
 * NEVER touches saves/, mods/, shaderpacks/, resourcepacks/, config/, or user accounts.
 */
public final class DragonStorageCleaner {

    public static final class StorageReport {
        public final long iconCacheBytes;
        public final long shaderCacheBytes;
        public final long logsBytes;
        public final long oldApksBytes;
        public final long instancesTotalBytes;

        public StorageReport(long iconCacheBytes, long shaderCacheBytes, long logsBytes,
                             long oldApksBytes, long instancesTotalBytes) {
            this.iconCacheBytes = iconCacheBytes;
            this.shaderCacheBytes = shaderCacheBytes;
            this.logsBytes = logsBytes;
            this.oldApksBytes = oldApksBytes;
            this.instancesTotalBytes = instancesTotalBytes;
        }

        public long getCleanableBytes() {
            return iconCacheBytes + shaderCacheBytes + logsBytes + oldApksBytes;
        }
    }

    private DragonStorageCleaner() {}

    @NonNull
    public static StorageReport scan(@NonNull Context ctx) {
        Context app = ctx.getApplicationContext();
        long iconBytes = folderSize(new File(app.getCacheDir(), "dragon_mod_icons"));
        long shaderBytes = (Tools.DIR_CACHE != null)
                ? folderSize(new File(Tools.DIR_CACHE, "dragon_gl_shader_cache"))
                : folderSize(new File(app.getCacheDir(), "dragon_gl_shader_cache"));

        long logsBytes = 0L;
        if (Tools.DIR_GAME_HOME != null) {
            File latestLog = new File(Tools.DIR_GAME_HOME, "latestlog.txt");
            if (latestLog.isFile()) logsBytes += latestLog.length();
            File instancesDir = new File(Tools.DIR_GAME_HOME, DragonInstanceManager.DIR_INSTANCES);
            File[] instList = instancesDir.listFiles();
            if (instList != null) {
                for (File inst : instList) {
                    if (!inst.isDirectory()) continue;
                    logsBytes += folderSize(new File(inst, "logs"));
                    logsBytes += folderSize(new File(inst, "crash-reports"));
                    logsBytes += folderSize(new File(inst, "webcache"));
                    logsBytes += folderSize(new File(inst, "webcache2"));
                }
            }
        }
        if (Tools.DIR_GAME_NEW != null) {
            File rootGame = new File(Tools.DIR_GAME_NEW);
            logsBytes += folderSize(new File(rootGame, "logs"));
            logsBytes += folderSize(new File(rootGame, "crash-reports"));
        }

        long apksBytes = oldUpdateApksSize(app);
        long instancesBytes = (Tools.DIR_GAME_HOME != null)
                ? folderSize(new File(Tools.DIR_GAME_HOME, DragonInstanceManager.DIR_INSTANCES))
                : 0L;

        return new StorageReport(iconBytes, shaderBytes, logsBytes, apksBytes, instancesBytes);
    }

    /**
     * Safely deletes regenerable caches, logs, crash reports, and downloaded update APKs.
     *
     * @return total bytes freed
     */
    public static long cleanSafeCaches(@NonNull Context ctx) {
        Context app = ctx.getApplicationContext();
        long freed = 0L;

        try {
            DragonModIconLoader.getInstance(app).clearMemoryCache();
        } catch (Throwable ignored) {}

        freed += deleteChildrenCounting(new File(app.getCacheDir(), "dragon_mod_icons"));
        if (Tools.DIR_CACHE != null) {
            freed += deleteChildrenCounting(new File(Tools.DIR_CACHE, "dragon_gl_shader_cache"));
        } else {
            freed += deleteChildrenCounting(new File(app.getCacheDir(), "dragon_gl_shader_cache"));
        }

        if (Tools.DIR_GAME_HOME != null) {
            File instancesDir = new File(Tools.DIR_GAME_HOME, DragonInstanceManager.DIR_INSTANCES);
            File[] instList = instancesDir.listFiles();
            if (instList != null) {
                for (File inst : instList) {
                    if (!inst.isDirectory()) continue;
                    freed += deleteChildrenCounting(new File(inst, "logs"));
                    freed += deleteChildrenCounting(new File(inst, "crash-reports"));
                    freed += deleteChildrenCounting(new File(inst, "webcache"));
                    freed += deleteChildrenCounting(new File(inst, "webcache2"));
                }
            }
        }
        if (Tools.DIR_GAME_NEW != null) {
            File rootGame = new File(Tools.DIR_GAME_NEW);
            freed += deleteChildrenCounting(new File(rootGame, "logs"));
            freed += deleteChildrenCounting(new File(rootGame, "crash-reports"));
        }

        freed += purgeOldUpdateApks(app, null);
        return freed;
    }

    /**
     * Deletes downloaded DragonLauncher-Mobile-*.apk files (and .part leftovers),
     * optionally keeping a specific filename that is currently being installed.
     */
    public static long purgeOldUpdateApks(@NonNull Context ctx, @Nullable String keepFileName) {
        File dlDir = ctx.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS);
        if (dlDir == null || !dlDir.isDirectory()) return 0L;
        File[] files = dlDir.listFiles();
        if (files == null) return 0L;
        long freed = 0L;
        for (File f : files) {
            if (!f.isFile()) continue;
            String n = f.getName();
            if (keepFileName != null && keepFileName.equals(n)) continue;
            String lower = n.toLowerCase(Locale.US);
            if (lower.startsWith("dragonlauncher") && (lower.endsWith(".apk") || lower.endsWith(".apk.part"))) {
                long len = f.length();
                if (f.delete()) freed += len;
            }
        }
        return freed;
    }

    private static long oldUpdateApksSize(@NonNull Context ctx) {
        File dlDir = ctx.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS);
        if (dlDir == null || !dlDir.isDirectory()) return 0L;
        File[] files = dlDir.listFiles();
        if (files == null) return 0L;
        long total = 0L;
        for (File f : files) {
            if (!f.isFile()) continue;
            String lower = f.getName().toLowerCase(Locale.US);
            if (lower.startsWith("dragonlauncher") && (lower.endsWith(".apk") || lower.endsWith(".apk.part"))) {
                total += f.length();
            }
        }
        return total;
    }

    public static long folderSize(@Nullable File target) {
        if (target == null || !target.exists()) return 0L;
        if (target.isFile()) return target.length();
        long sum = 0L;
        File[] children = target.listFiles();
        if (children != null) {
            for (File c : children) {
                sum += folderSize(c);
            }
        }
        return sum;
    }

    public static long deleteChildrenCounting(@Nullable File dir) {
        if (dir == null || !dir.isDirectory()) return 0L;
        File[] children = dir.listFiles();
        if (children == null) return 0L;
        long freed = 0L;
        for (File c : children) {
            freed += deleteRecursiveCounting(c);
        }
        return freed;
    }

    public static long deleteRecursiveCounting(@Nullable File target) {
        if (target == null || !target.exists()) return 0L;
        long total = 0L;
        if (target.isDirectory()) {
            File[] children = target.listFiles();
            if (children != null) {
                for (File c : children) total += deleteRecursiveCounting(c);
            }
        } else {
            total += target.length();
        }
        target.delete();
        return total;
    }

    @NonNull
    public static String formatSize(long bytes) {
        if (bytes >= 1024L * 1024L * 1024L) {
            return String.format(Locale.US, "%.2f GB", bytes / (1024.0 * 1024.0 * 1024.0));
        }
        if (bytes >= 1024L * 1024L) {
            return String.format(Locale.US, "%.1f MB", bytes / (1024.0 * 1024.0));
        }
        if (bytes >= 1024L) {
            return String.format(Locale.US, "%.0f KB", bytes / 1024.0);
        }
        return String.format(Locale.US, "%d B", Math.max(0L, bytes));
    }
}
