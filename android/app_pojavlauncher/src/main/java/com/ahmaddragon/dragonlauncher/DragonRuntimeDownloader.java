package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.Architecture.ARCH_ARM;
import static net.kdt.pojavlaunch.Architecture.ARCH_ARM64;
import static net.kdt.pojavlaunch.Architecture.ARCH_X86;
import static net.kdt.pojavlaunch.Architecture.ARCH_X86_64;
import static net.kdt.pojavlaunch.PojavApplication.sExecutorService;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.util.Log;
import android.widget.Toast;

import com.kdt.mcgui.ProgressLayout;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.multirt.MultiRTUtils;
import net.kdt.pojavlaunch.multirt.Runtime;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import java.io.BufferedInputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.util.List;

/**
 * Smart On-Demand Android OpenJDK JRE Manager (JRE 8 / 17 / 21 / 25).
 *
 * Keeps the DragonLauncher Mobile APK ultra-lightweight (~25MB) for weak phones
 * with small storage, while automatically downloading and installing the exact
 * ARM64/ARM32/x86/x86_64 OpenJDK runtime needed for whichever Minecraft Java
 * version the user chooses to play!
 */
public final class DragonRuntimeDownloader {
    private static final String TAG = "DragonRuntimeDownloader";
    private static final String BASE_URL =
            "https://github.com/AngelAuraMC/angelauramc-openjdk-build/releases/download/download/";

    private DragonRuntimeDownloader() {}

    public static String getArchSlug(int deviceArch) {
        switch (deviceArch) {
            case ARCH_ARM64: return "arm64";
            case ARCH_ARM: return "arm";
            case ARCH_X86_64: return "x86_64";
            case ARCH_X86: return "x86";
            default: return "arm64";
        }
    }

    /**
     * Maps any Minecraft Java major requirement to the best available Android OpenJDK build.
     */
    public static int resolveSupportedMajor(int requiredMajor) {
        if (requiredMajor <= 8) return 8;
        if (requiredMajor <= 17) return 17;
        if (requiredMajor <= 21) return 21;
        // x86 32-bit does not have a JRE 25 build in upstream releases
        if (Tools.DEVICE_ARCHITECTURE == ARCH_X86) return 21;
        return 25;
    }

    public static String getRuntimeName(int majorVersion) {
        return "Dragon-JRE-" + resolveSupportedMajor(majorVersion);
    }

    public static String getDownloadUrl(int majorVersion, int deviceArch) {
        int resolved = resolveSupportedMajor(majorVersion);
        String arch = getArchSlug(deviceArch);
        return BASE_URL + "jre" + resolved + "-android-" + arch + ".tar.xz";
    }

    /**
     * Checks if a valid, working runtime is already installed for the requested Java major version.
     */
    public static String findInstalledRuntimeName(int requiredMajor) {
        int target = resolveSupportedMajor(requiredMajor);
        List<Runtime> runtimes = MultiRTUtils.getRuntimes();

        // 1. Exact major version match (important for Java 8 vs Java 17 vs Java 21)
        for (Runtime rt : runtimes) {
            if (rt.versionString != null && rt.javaVersion == target) {
                return rt.name;
            }
        }
        // 2. For Java 17+, allow a newer compatible JRE if exact isn't installed
        if (target >= 17) {
            Runtime best = null;
            for (Runtime rt : runtimes) {
                if (rt.versionString != null && rt.javaVersion >= requiredMajor) {
                    if (best == null || rt.javaVersion < best.javaVersion) {
                        best = rt;
                    }
                }
            }
            if (best != null) return best.name;
        }
        return null;
    }

    /**
     * Synchronously downloads and installs the requested OpenJDK JRE for this phone's CPU.
     * Intended to run on a background worker thread (e.g., during MinecraftDownloader or Runtime Manager).
     *
     * @return the installed runtime name on success, or null on failure
     */
    public static String downloadAndInstallSync(Context context, int majorVersion) {
        int resolved = resolveSupportedMajor(majorVersion);
        String runtimeName = getRuntimeName(resolved);
        String urlStr = getDownloadUrl(resolved, Tools.DEVICE_ARCHITECTURE);
        File cacheDir = Tools.DIR_CACHE != null ? Tools.DIR_CACHE : context.getCacheDir();
        File tmpArchive = new File(cacheDir, "dragon_jre_" + resolved + ".tar.xz");

        Log.i(TAG, "Downloading " + runtimeName + " from " + urlStr);
        ProgressLayout.setProgress(ProgressLayout.UNPACK_RUNTIME, 0,
                R.string.dragon_jre_downloading, resolved, 0f, 0f);

        HttpURLConnection conn = null;
        try {
            URL url = new URL(urlStr);
            conn = openWithRedirects(url, 6);
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) {
                throw new IOException("HTTP " + code + " downloading " + urlStr);
            }

            long totalBytes = conn.getContentLengthLong();
            if (tmpArchive.exists()) tmpArchive.delete();
            if (tmpArchive.getParentFile() != null) tmpArchive.getParentFile().mkdirs();

            long downloaded = 0;
            byte[] buffer = new byte[16384];
            try (InputStream in = new BufferedInputStream(conn.getInputStream(), 32768);
                 FileOutputStream out = new FileOutputStream(tmpArchive)) {
                int read;
                long lastUiUpdate = 0;
                while ((read = in.read(buffer)) != -1) {
                    out.write(buffer, 0, read);
                    downloaded += read;
                    long now = System.currentTimeMillis();
                    if (now - lastUiUpdate >= 180) {
                        lastUiUpdate = now;
                        int pct = totalBytes > 0 ? (int) Math.min(95, (downloaded * 95L) / totalBytes) : 50;
                        float dlMb = downloaded / (1024f * 1024f);
                        float totalMb = totalBytes > 0 ? totalBytes / (1024f * 1024f) : 26f;
                        ProgressLayout.setProgress(ProgressLayout.UNPACK_RUNTIME, pct,
                                R.string.dragon_jre_downloading, resolved, dlMb, totalMb);
                    }
                }
            }

            if (tmpArchive.length() < 1024 * 1024) {
                throw new IOException("Downloaded JRE archive appears truncated (" + tmpArchive.length() + " bytes)");
            }

            ProgressLayout.setProgress(ProgressLayout.UNPACK_RUNTIME, 96,
                    R.string.dragon_jre_installing, resolved);

            try (FileInputStream fis = new FileInputStream(tmpArchive)) {
                MultiRTUtils.installRuntimeNamed(Tools.NATIVE_LIB_DIR, fis, runtimeName);
            }
            MultiRTUtils.postPrepare(runtimeName);

            Runtime verified = MultiRTUtils.forceReread(runtimeName);
            if (verified == null || verified.versionString == null) {
                throw new IOException("Installed JRE failed verification (missing release metadata)");
            }

            // Set as default runtime if user didn't have any valid runtime yet
            if (LauncherPreferences.DEFAULT_PREF != null) {
                String currentDefault = LauncherPreferences.DEFAULT_PREF.getString("defaultRuntime", "");
                if (currentDefault == null || currentDefault.isEmpty() || MultiRTUtils.read(currentDefault).versionString == null) {
                    LauncherPreferences.PREF_DEFAULT_RUNTIME = runtimeName;
                    LauncherPreferences.DEFAULT_PREF.edit().putString("defaultRuntime", runtimeName).apply();
                }
            }

            Log.i(TAG, "Successfully installed " + runtimeName + " (" + verified.versionString + ")");
            return runtimeName;
        } catch (Throwable t) {
            Log.e(TAG, "Failed to download/install " + runtimeName, t);
            return null;
        } finally {
            if (conn != null) conn.disconnect();
            if (tmpArchive.exists()) {
                // Always free temp archive space immediately for low-storage phones
                tmpArchive.delete();
            }
            ProgressLayout.clearProgress(ProgressLayout.UNPACK_RUNTIME);
        }
    }

    private static HttpURLConnection openWithRedirects(URL url, int maxRedirects) throws IOException {
        URL current = url;
        for (int i = 0; i < maxRedirects; i++) {
            HttpURLConnection conn = (HttpURLConnection) current.openConnection();
            conn.setInstanceFollowRedirects(false);
            conn.setConnectTimeout(20000);
            conn.setReadTimeout(60000);
            conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/" + net.kdt.pojavlaunch.BuildConfig.VERSION_NAME + " (Android)");
            int status = conn.getResponseCode();
            if (status == HttpURLConnection.HTTP_MOVED_TEMP
                    || status == HttpURLConnection.HTTP_MOVED_PERM
                    || status == HttpURLConnection.HTTP_SEE_OTHER
                    || status == 307 || status == 308) {
                String location = conn.getHeaderField("Location");
                conn.disconnect();
                if (location == null) throw new IOException("Redirect without Location header");
                current = new URL(current, location);
                continue;
            }
            return conn;
        }
        throw new IOException("Too many redirects downloading JRE");
    }

    /**
     * Opens a clean 1-tap Java Runtime Manager dialog letting users inspect and install
     * real Android OpenJDK JRE 8, JRE 17, JRE 21, or JRE 25.
     */
    public static void showQuickRuntimeDialog(Activity activity, Runnable onChanged) {
        final int[] versions = new int[]{8, 17, 21, 25};
        final String[] labels = new String[versions.length];
        for (int i = 0; i < versions.length; i++) {
            int v = versions[i];
            String installed = findExactInstalledName(v);
            String mcRange;
            switch (v) {
                case 8: mcRange = "MC 1.7 – 1.16.5"; break;
                case 17: mcRange = "MC 1.17 – 1.20.4"; break;
                case 21: mcRange = "MC 1.20.5 – 1.21+"; break;
                default: mcRange = "MC Next-Gen"; break;
            }
            String status = installed != null
                    ? activity.getString(R.string.dragon_jre_status_installed)
                    : activity.getString(R.string.dragon_jre_status_download);
            labels[i] = BiDiUtils.isolate("Java " + v + " (" + mcRange + ") — " + status);
        }

        new AlertDialog.Builder(activity)
                .setTitle(BiDiUtils.isolate(activity.getString(R.string.dragon_jre_manager_title)))
                .setItems(labels, (dialog, which) -> {
                    int selectedMajor = versions[which];
                    String existing = findExactInstalledName(selectedMajor);
                    if (existing != null) {
                        LauncherPreferences.PREF_DEFAULT_RUNTIME = existing;
                        LauncherPreferences.DEFAULT_PREF.edit().putString("defaultRuntime", existing).commit();
                        Toast.makeText(activity,
                                BiDiUtils.isolate(activity.getString(R.string.dragon_jre_selected_toast, BiDiUtils.ltr(existing))),
                                Toast.LENGTH_SHORT).show();
                        if (onChanged != null) onChanged.run();
                    } else {
                        Toast.makeText(activity,
                                BiDiUtils.isolate(activity.getString(R.string.dragon_jre_starting_download, selectedMajor)),
                                Toast.LENGTH_SHORT).show();
                        sExecutorService.execute(() -> {
                            String name = downloadAndInstallSync(activity, selectedMajor);
                            activity.runOnUiThread(() -> {
                                if (name != null) {
                                    Toast.makeText(activity,
                                            BiDiUtils.isolate(activity.getString(R.string.dragon_jre_ready_toast, selectedMajor)),
                                            Toast.LENGTH_LONG).show();
                                    if (onChanged != null) onChanged.run();
                                } else {
                                    Toast.makeText(activity,
                                            BiDiUtils.isolate(activity.getString(R.string.dragon_jre_failed_toast, selectedMajor)),
                                            Toast.LENGTH_LONG).show();
                                }
                            });
                        });
                    }
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private static String findExactInstalledName(int major) {
        List<Runtime> runtimes = MultiRTUtils.getRuntimes();
        for (Runtime rt : runtimes) {
            if (rt.versionString != null && rt.javaVersion == major) return rt.name;
        }
        return null;
    }

    public static String getInstalledSummary(Context ctx) {
        List<Runtime> runtimes = MultiRTUtils.getRuntimes();
        StringBuilder sb = new StringBuilder();
        for (Runtime rt : runtimes) {
            if (rt.versionString != null && rt.javaVersion > 0) {
                if (sb.length() > 0) sb.append(" • ");
                sb.append("JRE ").append(rt.javaVersion);
            }
        }
        if (sb.length() == 0) {
            return ctx.getString(R.string.dragon_jre_auto_on_play);
        }
        return sb.toString();
    }
}
