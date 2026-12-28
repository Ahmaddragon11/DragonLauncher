package com.ahmaddragon.dragonlauncher;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.Build;
import android.os.Environment;
import android.os.StatFs;
import android.widget.Toast;

import androidx.annotation.NonNull;

import net.kdt.pojavlaunch.BuildConfig;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;
import java.util.Locale;

/**
 * Generates concise system diagnostics & hardware reports for weak-device tuning
 * and one-tap Telegram / GitHub support troubleshooting.
 */
public final class DragonDiagnostics {

    private DragonDiagnostics() {}

    public static long getFreeStorageBytes(@NonNull Context ctx) {
        try {
            File target = Tools.DIR_GAME_HOME != null ? new File(Tools.DIR_GAME_HOME) : ctx.getFilesDir();
            if (!target.exists()) target = Environment.getDataDirectory();
            StatFs stat = new StatFs(target.getAbsolutePath());
            return stat.getAvailableBytes();
        } catch (Throwable ignored) {
            return -1L;
        }
    }

    @NonNull
    public static String getPrimaryAbi() {
        if (Build.SUPPORTED_ABIS != null && Build.SUPPORTED_ABIS.length > 0) {
            return Build.SUPPORTED_ABIS[0];
        }
        return Build.CPU_ABI != null ? Build.CPU_ABI : "unknown";
    }

    @NonNull
    public static String buildCompactSummary(@NonNull Context ctx) {
        DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(ctx);
        long freeDisk = getFreeStorageBytes(ctx);
        String diskStr = freeDisk > 0 ? DragonStorageCleaner.formatSize(freeDisk) : "?";
        return String.format(Locale.US,
                "%s • Android %s (API %d) • %d/%d MB RAM • %s Free",
                getPrimaryAbi(),
                Build.VERSION.RELEASE,
                Build.VERSION.SDK_INT,
                dev.availRamMb,
                dev.totalRamMb,
                diskStr
        );
    }

    @NonNull
    public static String buildFullReport(@NonNull Context ctx) {
        DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(ctx);
        DragonPerformanceProfile activeProfile = DragonLowEndEngine.getCurrentProfile();
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        int resPct = prefs != null
                ? prefs.getInt("resolutionRatio", Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f))
                : Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f);
        int rd = prefs != null
                ? prefs.getInt(DragonLowEndEngine.PREF_RENDER_DISTANCE, activeProfile.renderDistance)
                : activeProfile.renderDistance;
        int ram = prefs != null
                ? prefs.getInt("allocation", LauncherPreferences.PREF_RAM_ALLOCATION)
                : LauncherPreferences.PREF_RAM_ALLOCATION;
        boolean serialGc = prefs != null && prefs.getBoolean(DragonLowEndEngine.PREF_USE_SERIAL_GC, activeProfile.useSerialGc);
        long freeDisk = getFreeStorageBytes(ctx);

        String activeInstance = "none";
        String activeVersion = "none";
        String activePlaytime = "0m";
        try {
            LauncherProfiles.load();
            MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
            if (prof != null) {
                activeInstance = prof.name != null ? prof.name : "unnamed";
                activeVersion = prof.lastVersionId != null ? prof.lastVersionId : "unknown";
                activePlaytime = DragonPlaytimeTracker.formatPlaytime(DragonPlaytimeTracker.getTotalSeconds(prof));
            }
        } catch (Throwable ignored) {}

        StringBuilder sb = new StringBuilder();
        sb.append("=== DragonLauncher Mobile Diagnostics ===\n");
        sb.append("App Version: ").append(BuildConfig.VERSION_NAME).append(" (").append(BuildConfig.VERSION_CODE).append(")\n");
        sb.append("Device: ").append(Build.MANUFACTURER).append(" ").append(Build.MODEL).append('\n');
        sb.append("Android: ").append(Build.VERSION.RELEASE).append(" (API ").append(Build.VERSION.SDK_INT).append(")\n");
        sb.append("CPU ABI: ").append(getPrimaryAbi()).append(" (").append(dev.cpuCores).append(" cores, 32bit=").append(dev.is32Bit).append(")\n");
        sb.append("RAM: ").append(dev.availRamMb).append(" / ").append(dev.totalRamMb).append(" MB (lowRam=").append(dev.isLowRamFlag).append(")\n");
        sb.append("Free Storage: ").append(freeDisk > 0 ? DragonStorageCleaner.formatSize(freeDisk) : "unknown").append('\n');
        sb.append("Perf Profile: ").append(activeProfile.id).append(" (Rec: ").append(dev.recommendedProfile.id).append(")\n");
        sb.append("Allocated RAM: ").append(ram).append(" MB | Res: ").append(resPct).append("% | RD: ").append(rd).append(" | SerialGC: ").append(serialGc).append('\n');
        sb.append("Renderer: ").append(LauncherPreferences.PREF_RENDERER).append('\n');
        sb.append("Installed JREs: ").append(DragonRuntimeDownloader.getInstalledSummary(ctx)).append('\n');
        sb.append("Active Instance: ").append(activeInstance).append(" [").append(activeVersion).append("] (").append(activePlaytime).append(")\n");
        return sb.toString();
    }

    public static void copyReportToClipboard(@NonNull Context ctx) {
        try {
            ClipboardManager cm = (ClipboardManager) ctx.getSystemService(Context.CLIPBOARD_SERVICE);
            if (cm != null) {
                cm.setPrimaryClip(ClipData.newPlainText("DragonDiagnostics", buildFullReport(ctx)));
                Toast.makeText(ctx, R.string.dragon_diag_copied_toast, Toast.LENGTH_SHORT).show();
            }
        } catch (Throwable ignored) {}
    }
}
