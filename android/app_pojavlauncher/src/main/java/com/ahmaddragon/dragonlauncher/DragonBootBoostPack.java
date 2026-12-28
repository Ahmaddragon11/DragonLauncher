package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.PojavApplication.sExecutorService;

import android.app.Activity;
import android.app.AlertDialog;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * 1-Click Boot Boost Pack installer for Fabric / Forge / Quilt profiles.
 *
 * Installs genuine boot & FPS accelerators matching the active instance's exact Minecraft version
 * and loader (LazyDFU / ModernFix + FerriteCore + Lithium + Sodium / Embeddium), drastically
 * slashing DataFixerUpper initialization time and RAM usage on weak 2GB phones.
 */
public final class DragonBootBoostPack {
    private static final String MODRINTH_API = "https://api.modrinth.com/v2";
    private static final Pattern MC_VER_PATTERN = Pattern.compile("(1\\.\\d+(?:\\.\\d+)?)");

    private DragonBootBoostPack() {}

    public static boolean isSupportedLoader(@Nullable String versionId) {
        if (versionId == null) return false;
        String lower = versionId.toLowerCase(Locale.US);
        return lower.contains("fabric") || lower.contains("forge") || lower.contains("quilt");
    }

    public static void installForActiveProfile(@NonNull Activity activity, @Nullable Runnable onComplete) {
        LauncherProfiles.load();
        MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
        String verId = prof != null && prof.lastVersionId != null ? prof.lastVersionId : "";
        String lower = verId.toLowerCase(Locale.US);
        String loader;
        if (lower.contains("fabric")) loader = "fabric";
        else if (lower.contains("quilt")) loader = "quilt";
        else if (lower.contains("neoforge")) loader = "neoforge";
        else if (lower.contains("forge")) loader = "forge";
        else loader = "";

        if (loader.isEmpty()) {
            Toast.makeText(activity, R.string.dragon_boot_pack_need_loader, Toast.LENGTH_LONG).show();
            return;
        }

        Matcher m = MC_VER_PATTERN.matcher(verId);
        String mcVer = m.find() ? m.group(1) : "";
        File gameDir = Tools.getGameDirPath(prof);
        File modsDir = new File(gameDir, "mods");
        if (!modsDir.exists()) modsDir.mkdirs();

        // Build target mod slugs tailored to loader & MC version
        List<String> slugs = new ArrayList<>();
        slugs.add("modernfix");
        if (isVersionBefore1194(mcVer)) {
            slugs.add("lazydfu");
        }
        slugs.add("ferrite-core");
        if ("fabric".equals(loader) || "quilt".equals(loader)) {
            slugs.add("lithium");
            slugs.add("sodium");
        } else {
            slugs.add("embeddium");
            slugs.add("canary");
        }
        slugs.add("entityculling");
        slugs.add("dynamic-fps");

        // Build lightweight progress dialog
        int pad = DragonUiUtils.dp(activity, 18f);
        LinearLayout container = new LinearLayout(activity);
        container.setOrientation(LinearLayout.VERTICAL);
        container.setPadding(pad, pad, pad, pad);

        TextView statusTv = new TextView(activity);
        statusTv.setText(BiDiUtils.isolate(activity.getString(R.string.dragon_boot_pack_installing, BiDiUtils.ltr(loader + " " + mcVer))));
        statusTv.setTextSize(13f);
        statusTv.setTextColor(DragonThemeManager.getPalette().textPrimary);

        ProgressBar progressBar = new ProgressBar(activity, null, android.R.attr.progressBarStyleHorizontal);
        progressBar.setMax(slugs.size());
        progressBar.setProgress(0);
        LinearLayout.LayoutParams plp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        plp.topMargin = DragonUiUtils.dp(activity, 12f);
        progressBar.setLayoutParams(plp);

        container.addView(statusTv);
        container.addView(progressBar);

        AlertDialog dialog = new AlertDialog.Builder(activity)
                .setTitle(R.string.dragon_boot_pack_title)
                .setView(container)
                .setCancelable(false)
                .create();
        dialog.show();

        sExecutorService.execute(() -> {
            int installed = 0;
            List<String> installedNames = new ArrayList<>();
            for (int i = 0; i < slugs.size(); i++) {
                String slug = slugs.get(i);
                final int step = i + 1;
                activity.runOnUiThread(() -> {
                    if (!activity.isDestroyed()) {
                        statusTv.setText(BiDiUtils.isolate(
                                activity.getString(R.string.dragon_boot_pack_step, BiDiUtils.ltr(slug), step, slugs.size())));
                        progressBar.setProgress(step);
                    }
                });
                if (isModPrefixAlreadyInstalled(modsDir, slug)) {
                    continue;
                }
                try {
                    if (downloadCompatibleMod(slug, loader, mcVer, modsDir)) {
                        installed++;
                        installedNames.add(slug);
                    }
                } catch (Throwable ignored) {}
            }

            final int totalInstalled = installed;
            final String joined = android.text.TextUtils.join(", ", installedNames);
            activity.runOnUiThread(() -> {
                if (dialog.isShowing()) dialog.dismiss();
                if (activity.isDestroyed()) return;
                if (totalInstalled > 0) {
                    Toast.makeText(activity, BiDiUtils.isolate(
                            activity.getString(R.string.dragon_boot_pack_done, totalInstalled, BiDiUtils.ltr(joined))),
                            Toast.LENGTH_LONG).show();
                } else {
                    Toast.makeText(activity, R.string.dragon_boot_pack_none, Toast.LENGTH_LONG).show();
                }
                if (onComplete != null) onComplete.run();
            });
        });
    }

    private static boolean isVersionBefore1194(@Nullable String mcVer) {
        if (mcVer == null || mcVer.isEmpty()) return true;
        try {
            String[] parts = mcVer.split("\\.");
            int minor = parts.length >= 2 ? Integer.parseInt(parts[1]) : 16;
            int patch = parts.length >= 3 ? Integer.parseInt(parts[2]) : 0;
            return minor < 19 || (minor == 19 && patch < 4);
        } catch (NumberFormatException ignored) {
            return false;
        }
    }

    private static boolean isModPrefixAlreadyInstalled(@NonNull File modsDir, @NonNull String slug) {
        File[] files = modsDir.listFiles();
        if (files == null) return false;
        String token = slug.toLowerCase(Locale.US).replace("-", "").replace("_", "");
        for (File f : files) {
            if (!f.isFile()) continue;
            String n = f.getName().toLowerCase(Locale.US);
            if (!n.endsWith(".jar") && !n.endsWith(".jar.disabled")) continue;
            String norm = n.replace("-", "").replace("_", "");
            if (norm.contains(token)) return true;
        }
        return false;
    }

    private static boolean downloadCompatibleMod(@NonNull String slug, @NonNull String loader,
                                                 @NonNull String mcVersion, @NonNull File modsDir) throws IOException {
        StringBuilder url = new StringBuilder(MODRINTH_API)
                .append("/project/").append(URLEncoder.encode(slug, "UTF-8")).append("/version?");
        url.append("loaders=").append(URLEncoder.encode("[\"" + loader + "\"]", "UTF-8"));
        if (!mcVersion.isEmpty()) {
            url.append("&game_versions=").append(URLEncoder.encode("[\"" + mcVersion + "\"]", "UTF-8"));
        }

        String json = httpGetString(url.toString());
        JsonArray arr = JsonParser.parseString(json).getAsJsonArray();
        if (arr.size() == 0) return false;

        JsonObject best = arr.get(0).getAsJsonObject();
        JsonArray files = best.getAsJsonArray("files");
        if (files == null || files.size() == 0) return false;

        JsonObject targetFile = files.get(0).getAsJsonObject();
        for (JsonElement el : files) {
            JsonObject f = el.getAsJsonObject();
            if (f.has("primary") && f.get("primary").getAsBoolean()) {
                targetFile = f;
                break;
            }
        }
        String dlUrl = targetFile.get("url").getAsString();
        String fileName = targetFile.get("filename").getAsString();
        File out = new File(modsDir, fileName);
        if (out.exists() && out.length() > 0) return true;

        httpDownloadFile(dlUrl, out);
        return out.exists() && out.length() > 0;
    }

    private static String httpGetString(String urlStr) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(10000);
        conn.setReadTimeout(12000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/" + net.kdt.pojavlaunch.BuildConfig.VERSION_NAME);
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) throw new IOException("HTTP " + code);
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

    private static void httpDownloadFile(String urlStr, File dest) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(12000);
        conn.setReadTimeout(25000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/" + net.kdt.pojavlaunch.BuildConfig.VERSION_NAME);
        File tmp = new File(dest.getParentFile(), dest.getName() + ".part");
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) throw new IOException("HTTP " + code);
            try (InputStream in = new BufferedInputStream(conn.getInputStream());
                 FileOutputStream fos = new FileOutputStream(tmp)) {
                byte[] buf = new byte[16384];
                int n;
                while ((n = in.read(buf)) != -1) fos.write(buf, 0, n);
            }
            if (dest.exists()) dest.delete();
            if (!tmp.renameTo(dest)) {
                throw new IOException("Rename failed");
            }
        } finally {
            if (tmp.exists()) tmp.delete();
            conn.disconnect();
        }
    }
}
