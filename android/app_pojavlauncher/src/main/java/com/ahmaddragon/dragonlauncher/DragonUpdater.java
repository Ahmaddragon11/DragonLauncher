package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.PojavApplication.sExecutorService;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.os.SystemClock;
import android.provider.Settings;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.core.content.FileProvider;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import net.kdt.pojavlaunch.BuildConfig;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * GitHub Releases Auto-Updater for DragonLauncher Mobile (ahmaddragon11/dragonlauncher).
 *
 * Flow:
 *  1. Queries /releases/latest (and falls back seamlessly to /releases if latest is a desktop .exe release).
 *  2. Selects the ABI-matched .apk asset (arm64-lite -> arm32-legacy -> universal).
 *  3. Compares semantic versions (SemVer after stripping 'v' and suffixes) against BuildConfig.VERSION_NAME.
 *  4. Downloads APK into External Downloads with live MB/MB, %, and MB/s progress.
 *  5. Checks Android 8+ canRequestPackageInstalls() permission and launches FileProvider APK install intent.
 *  6. Prompts clean app restart ("إعادة تشغيل الآن لتطبيق التعديلات") after launching installer or update completion.
 */
public final class DragonUpdater {
    private static final Pattern SEMVER_PATTERN = Pattern.compile("(\\d+)\\.(\\d+)(?:\\.(\\d+))?");

    public static final class ReleaseInfo {
        @NonNull public final String tagName;
        @NonNull public final String releaseNotes;
        @NonNull public final String apkName;
        @NonNull public final String apkDownloadUrl;
        public final long apkSizeBytes;

        public ReleaseInfo(@NonNull String tagName, @NonNull String releaseNotes,
                           @NonNull String apkName, @NonNull String apkDownloadUrl, long apkSizeBytes) {
            this.tagName = tagName;
            this.releaseNotes = releaseNotes;
            this.apkName = apkName;
            this.apkDownloadUrl = apkDownloadUrl;
            this.apkSizeBytes = apkSizeBytes;
        }
    }

    private DragonUpdater() {}

    /**
     * Checks GitHub for the latest Android APK release and presents the interactive update dialog.
     */
    public static void checkAndPrompt(@NonNull Activity activity) {
        Toast.makeText(activity, R.string.dragon_update_checking, Toast.LENGTH_SHORT).show();

        sExecutorService.execute(() -> {
            try {
                ReleaseInfo latest = fetchLatestMobileRelease();
                if (latest == null) {
                    activity.runOnUiThread(() -> {
                        if (!activity.isDestroyed()) {
                            Toast.makeText(activity, R.string.dragon_update_no_apk, Toast.LENGTH_LONG).show();
                        }
                    });
                    return;
                }

                boolean isNewer = compareSemVer(latest.tagName, BuildConfig.VERSION_NAME) > 0;
                activity.runOnUiThread(() -> {
                    if (activity.isDestroyed()) return;
                    if (!isNewer) {
                        new AlertDialog.Builder(activity)
                                .setTitle(R.string.dragon_update_up_to_date_title)
                                .setMessage(BiDiUtils.isolate(activity.getString(
                                        R.string.dragon_update_up_to_date_msg,
                                        BiDiUtils.ltr(BuildConfig.VERSION_NAME))))
                                .setPositiveButton(android.R.string.ok, null)
                                .show();
                    } else {
                        showUpdateAvailableDialog(activity, latest);
                    }
                });
            } catch (Exception e) {
                activity.runOnUiThread(() -> {
                    if (!activity.isDestroyed()) {
                        String msg = e.getMessage() != null ? e.getMessage() : "Network error";
                        Toast.makeText(activity, BiDiUtils.isolate(
                                activity.getString(R.string.dragon_update_error_fmt, msg)), Toast.LENGTH_LONG).show();
                    }
                });
            }
        });
    }

    private static void showUpdateAvailableDialog(@NonNull Activity activity, @NonNull ReleaseInfo release) {
        String sizeMb = release.apkSizeBytes > 0
                ? String.format(Locale.US, "%.1f MB", release.apkSizeBytes / (1024.0 * 1024.0))
                : "? MB";
        String notes = release.releaseNotes.trim();
        if (notes.length() > 600) notes = notes.substring(0, 597) + "...";
        if (notes.isEmpty()) notes = activity.getString(R.string.dragon_update_default_notes);

        String message = BiDiUtils.isolate(activity.getString(
                R.string.dragon_update_available_msg,
                BiDiUtils.ltr(release.tagName),
                BiDiUtils.ltr(BuildConfig.VERSION_NAME),
                BiDiUtils.ltr(sizeMb),
                notes
        ));

        new AlertDialog.Builder(activity)
                .setTitle(R.string.dragon_update_available_title)
                .setMessage(message)
                .setPositiveButton(R.string.dragon_update_download_btn, (d, w) -> downloadAndInstall(activity, release))
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private static void downloadAndInstall(@NonNull Activity activity, @NonNull ReleaseInfo release) {
        int pad = DragonUiUtils.dp(activity, 18f);
        LinearLayout box = new LinearLayout(activity);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(pad, pad, pad, pad);

        TextView statusTv = new TextView(activity);
        statusTv.setText(BiDiUtils.isolate(activity.getString(R.string.dragon_update_downloading_init, BiDiUtils.ltr(release.apkName))));
        statusTv.setTextSize(13f);
        statusTv.setTextColor(DragonThemeManager.getPalette().textPrimary);
        DragonUiUtils.applyTabularNumbers(statusTv);

        ProgressBar bar = new ProgressBar(activity, null, android.R.attr.progressBarStyleHorizontal);
        bar.setMax(100);
        bar.setProgress(0);
        LinearLayout.LayoutParams blp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        blp.topMargin = DragonUiUtils.dp(activity, 10f);
        bar.setLayoutParams(blp);

        TextView speedTv = new TextView(activity);
        speedTv.setTextSize(11.5f);
        speedTv.setTextColor(DragonThemeManager.getPalette().textSecondary);
        DragonUiUtils.applyTabularNumbers(speedTv);
        LinearLayout.LayoutParams slp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        slp.topMargin = DragonUiUtils.dp(activity, 6f);
        speedTv.setLayoutParams(slp);

        box.addView(statusTv);
        box.addView(bar);
        box.addView(speedTv);

        final boolean[] cancelled = new boolean[]{false};
        AlertDialog dialog = new AlertDialog.Builder(activity)
                .setTitle(R.string.dragon_update_downloading_title)
                .setView(box)
                .setCancelable(false)
                .setNegativeButton(android.R.string.cancel, (d, w) -> cancelled[0] = true)
                .create();
        dialog.show();

        sExecutorService.execute(() -> {
            File dlDir = activity.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS);
            if (dlDir == null) dlDir = activity.getCacheDir();
            if (!dlDir.exists()) dlDir.mkdirs();
            File targetApk = new File(dlDir, release.apkName);
            File tmpApk = new File(dlDir, release.apkName + ".part");

            HttpURLConnection conn = null;
            try {
                conn = (HttpURLConnection) new URL(release.apkDownloadUrl).openConnection();
                conn.setConnectTimeout(15000);
                conn.setReadTimeout(30000);
                conn.setInstanceFollowRedirects(true);
                conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/" + BuildConfig.VERSION_NAME);

                int code = conn.getResponseCode();
                if (code < 200 || code >= 300) throw new IOException("HTTP " + code);

                long totalBytes = conn.getContentLengthLong();
                if (totalBytes <= 0) totalBytes = release.apkSizeBytes;

                long downloaded = 0L;
                long startMs = SystemClock.elapsedRealtime();
                long lastUiMs = 0L;

                try (InputStream in = new BufferedInputStream(conn.getInputStream(), 16384);
                     FileOutputStream out = new FileOutputStream(tmpApk)) {
                    byte[] buf = new byte[16384];
                    int read;
                    while ((read = in.read(buf)) != -1) {
                        if (cancelled[0]) {
                            tmpApk.delete();
                            return;
                        }
                        out.write(buf, 0, read);
                        downloaded += read;

                        long now = SystemClock.elapsedRealtime();
                        if (now - lastUiMs >= 180L || (totalBytes > 0 && downloaded >= totalBytes)) {
                            lastUiMs = now;
                            final long dBytes = downloaded;
                            final long tBytes = totalBytes;
                            final double elapsedSec = Math.max(0.1, (now - startMs) / 1000.0);
                            final double speedMb = (dBytes / (1024.0 * 1024.0)) / elapsedSec;
                            final int pct = tBytes > 0 ? (int) Math.min(100L, (dBytes * 100L) / tBytes) : 0;

                            activity.runOnUiThread(() -> {
                                if (!dialog.isShowing() || activity.isDestroyed()) return;
                                bar.setIndeterminate(tBytes <= 0);
                                bar.setProgress(pct);
                                double curMb = dBytes / (1024.0 * 1024.0);
                                double totMb = tBytes / (1024.0 * 1024.0);
                                statusTv.setText(BiDiUtils.ltr(String.format(Locale.US, "%.1f / %.1f MB (%d%%)", curMb, totMb, pct)));
                                speedTv.setText(BiDiUtils.ltr(String.format(Locale.US, "%.2f MB/s", speedMb)));
                            });
                        }
                    }
                }

                if (targetApk.exists()) targetApk.delete();
                if (!tmpApk.renameTo(targetApk)) throw new IOException("Could not save APK file");

                activity.runOnUiThread(() -> {
                    if (dialog.isShowing()) dialog.dismiss();
                    if (!activity.isDestroyed()) {
                        launchApkInstallerWithPermissionCheck(activity, targetApk);
                    }
                });
            } catch (Exception e) {
                if (tmpApk.exists()) tmpApk.delete();
                activity.runOnUiThread(() -> {
                    if (dialog.isShowing()) dialog.dismiss();
                    if (!activity.isDestroyed() && !cancelled[0]) {
                        String msg = e.getMessage() != null ? e.getMessage() : "Download failed";
                        Toast.makeText(activity, BiDiUtils.isolate(
                                activity.getString(R.string.dragon_update_error_fmt, msg)), Toast.LENGTH_LONG).show();
                    }
                });
            } finally {
                if (conn != null) conn.disconnect();
            }
        });
    }

    private static void launchApkInstallerWithPermissionCheck(@NonNull Activity activity, @NonNull File apkFile) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && !activity.getPackageManager().canRequestPackageInstalls()) {
            new AlertDialog.Builder(activity)
                    .setTitle(R.string.dragon_update_perm_title)
                    .setMessage(R.string.dragon_update_perm_msg)
                    .setPositiveButton(R.string.dragon_update_perm_open_btn, (d, w) -> {
                        try {
                            Intent permIntent = new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                                    Uri.parse("package:" + activity.getPackageName()));
                            activity.startActivity(permIntent);
                        } catch (Throwable ignored) {}
                        // Offer immediate retry button once user returns from system permission screen
                        new AlertDialog.Builder(activity)
                                .setTitle(R.string.dragon_update_install_ready_title)
                                .setMessage(R.string.dragon_update_perm_retry_msg)
                                .setPositiveButton(R.string.dragon_update_install_now_btn, (d2, w2) ->
                                        launchApkInstallIntent(activity, apkFile))
                                .setNegativeButton(android.R.string.cancel, null)
                                .show();
                    })
                    .setNegativeButton(android.R.string.cancel, null)
                    .show();
            return;
        }
        launchApkInstallIntent(activity, apkFile);
    }

    private static void launchApkInstallIntent(@NonNull Activity activity, @NonNull File apkFile) {
        try {
            Uri uri = FileProvider.getUriForFile(activity, BuildConfig.APPLICATION_ID + ".fileprovider", apkFile);
            Intent installIntent = new Intent(Intent.ACTION_VIEW);
            installIntent.setDataAndType(uri, "application/vnd.android.package-archive");
            installIntent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_ACTIVITY_NEW_TASK);
            activity.startActivity(installIntent);

            // Show post-install restart prompt so user can restart cleanly with 1 tap
            new AlertDialog.Builder(activity)
                    .setTitle(R.string.dragon_update_restart_title)
                    .setMessage(R.string.dragon_update_restart_msg)
                    .setPositiveButton(R.string.dragon_update_restart_btn, (d, w) -> restartAppCleanly(activity))
                    .setNegativeButton(android.R.string.ok, null)
                    .show();
        } catch (Throwable e) {
            Toast.makeText(activity, BiDiUtils.isolate(
                    activity.getString(R.string.dragon_update_error_fmt, e.getMessage())), Toast.LENGTH_LONG).show();
        }
    }

    /**
     * Checks if MY_PACKAGE_REPLACED flagged a freshly installed update and displays a clean restart dialog.
     */
    public static void checkPostUpdateNotice(@NonNull Activity activity) {
        if (LauncherPreferences.DEFAULT_PREF == null) return;
        String updatedVer = LauncherPreferences.DEFAULT_PREF.getString(DragonPackageReplacedReceiver.PREF_JUST_UPDATED_VERSION, "");
        if (updatedVer != null && !updatedVer.isEmpty()) {
            LauncherPreferences.DEFAULT_PREF.edit()
                    .remove(DragonPackageReplacedReceiver.PREF_JUST_UPDATED_VERSION)
                    .apply();
            new AlertDialog.Builder(activity)
                    .setTitle(R.string.dragon_update_restart_title)
                    .setMessage(BiDiUtils.isolate(activity.getString(
                            R.string.dragon_update_completed_msg, BiDiUtils.ltr(updatedVer))))
                    .setPositiveButton(R.string.dragon_update_restart_btn, (d, w) -> restartAppCleanly(activity))
                    .setNegativeButton(android.R.string.ok, null)
                    .show();
        }
    }

    public static void restartAppCleanly(@NonNull Context ctx) {
        Intent launch = ctx.getPackageManager().getLaunchIntentForPackage(ctx.getPackageName());
        if (launch == null) return;
        launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK);
        ctx.startActivity(launch);
        android.os.Process.killProcess(android.os.Process.myPid());
    }

    // ==================== GITHUB RELEASES FETCHER & SEMVER ====================
    @Nullable
    private static ReleaseInfo fetchLatestMobileRelease() throws IOException {
        // 1. Check /releases/latest first
        try {
            String latestJson = httpGetJson(DeveloperConfig.GITHUB_API_LATEST_RELEASE);
            JsonObject latestObj = JsonParser.parseString(latestJson).getAsJsonObject();
            ReleaseInfo fromLatest = parseApkRelease(latestObj);
            if (fromLatest != null) return fromLatest;
        } catch (IOException ignored) {
            // Fall through to releases list (handles repos where /releases/latest is desktop .exe)
        }

        // 2. Fallback to newest non-draft release containing Android .apk assets
        String listJson = httpGetJson(DeveloperConfig.GITHUB_API_RELEASES_LIST);
        JsonArray arr = JsonParser.parseString(listJson).getAsJsonArray();
        for (JsonElement el : arr) {
            if (!el.isJsonObject()) continue;
            JsonObject obj = el.getAsJsonObject();
            if (obj.has("draft") && obj.get("draft").getAsBoolean()) continue;
            ReleaseInfo info = parseApkRelease(obj);
            if (info != null) return info;
        }
        return null;
    }

    @Nullable
    private static ReleaseInfo parseApkRelease(@NonNull JsonObject rel) {
        if (!rel.has("assets") || !rel.get("assets").isJsonArray()) return null;
        JsonArray assets = rel.getAsJsonArray("assets");
        if (assets.size() == 0) return null;

        boolean is64Bit = Build.SUPPORTED_64_BIT_ABIS != null && Build.SUPPORTED_64_BIT_ABIS.length > 0;
        String preferredToken = is64Bit ? "arm64" : "arm32";

        JsonObject bestAsset = null;
        JsonObject universalAsset = null;
        JsonObject anyApkAsset = null;

        for (JsonElement el : assets) {
            if (!el.isJsonObject()) continue;
            JsonObject asset = el.getAsJsonObject();
            String name = asset.has("name") && !asset.get("name").isJsonNull()
                    ? asset.get("name").getAsString() : "";
            String lower = name.toLowerCase(Locale.US);
            if (!lower.endsWith(".apk")) continue;

            if (anyApkAsset == null) anyApkAsset = asset;
            if (lower.contains(preferredToken)) {
                bestAsset = asset;
                break;
            }
            if (lower.contains("universal")) {
                universalAsset = asset;
            }
        }

        JsonObject chosen = bestAsset != null ? bestAsset : (universalAsset != null ? universalAsset : anyApkAsset);
        if (chosen == null) return null;

        String tag = rel.has("tag_name") && !rel.get("tag_name").isJsonNull()
                ? rel.get("tag_name").getAsString() : "";
        String body = rel.has("body") && !rel.get("body").isJsonNull()
                ? rel.get("body").getAsString() : "";
        String apkName = chosen.get("name").getAsString();
        String dlUrl = chosen.get("browser_download_url").getAsString();
        long size = chosen.has("size") && !chosen.get("size").isJsonNull() ? chosen.get("size").getAsLong() : 0L;
        if (tag.isEmpty() || dlUrl.isEmpty()) return null;

        return new ReleaseInfo(tag, body, apkName, dlUrl, size);
    }

    /**
     * Compares semantic versions after stripping leading 'v' and suffixes like '-mobile'.
     * Returns >0 if candidate > current, 0 if equal, <0 if older.
     */
    public static int compareSemVer(@Nullable String candidate, @Nullable String current) {
        int[] a = parseSemVerParts(candidate);
        int[] b = parseSemVerParts(current);
        for (int i = 0; i < 3; i++) {
            if (a[i] != b[i]) return Integer.compare(a[i], b[i]);
        }
        return 0;
    }

    private static int[] parseSemVerParts(@Nullable String raw) {
        int[] parts = new int[]{0, 0, 0};
        if (raw == null) return parts;
        String clean = raw.trim();
        if (clean.startsWith("v") || clean.startsWith("V")) clean = clean.substring(1);
        Matcher m = SEMVER_PATTERN.matcher(clean);
        if (m.find()) {
            try {
                parts[0] = Integer.parseInt(m.group(1));
                parts[1] = Integer.parseInt(m.group(2));
                parts[2] = m.group(3) != null ? Integer.parseInt(m.group(3)) : 0;
            } catch (NumberFormatException ignored) {}
        }
        return parts;
    }

    @NonNull
    private static String httpGetJson(@NonNull String urlStr) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(10000);
        conn.setReadTimeout(12000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/" + BuildConfig.VERSION_NAME);
        conn.setRequestProperty("Accept", "application/vnd.github+json");
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) throw new IOException("GitHub HTTP " + code);
            try (InputStream in = new BufferedInputStream(conn.getInputStream());
                 ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                byte[] buf = new byte[8192];
                int n;
                while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
                return out.toString(StandardCharsets.UTF_8.name());
            }
        } finally {
            conn.disconnect();
        }
    }
}
