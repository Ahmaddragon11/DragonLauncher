package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.PojavApplication.sExecutorService;

import android.app.AlertDialog;
import android.database.Cursor;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.text.TextUtils;
import android.util.Log;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.fragments.FabricInstallFragment;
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
import java.util.Arrays;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Full-featured Modrinth Mods Store & Installed Mods Manager for DragonLauncher Mobile.
 *
 * Allows users to:
 *  - Browse and search Modrinth mods (including 1-tap FPS Boost mods like Sodium/Lithium/FerriteCore)
 *  - Auto-detect the active profile's Minecraft version and loader (Fabric, Forge, Quilt, NeoForge)
 *  - Download matching .jar files straight into the active profile's mods/ folder
 *  - Import local .jar mod files from phone storage straight into mods/
 *  - Enable, disable (.jar <-> .jar.disabled), and delete installed mods
 */
public class DragonModsFragment extends Fragment {
    public static final String TAG = "DragonModsFragment";
    private static final String MODRINTH_API = "https://api.modrinth.com/v2";
    private static final Pattern MC_VER_PATTERN = Pattern.compile("(1\\.\\d+(?:\\.\\d+)?)");

    private View mRoot;
    private TextView mCountBadge, mProfileInfo, mStoreStatus, mInstalledEmpty;
    private View mVanillaBanner;
    private TextView mTabStore, mTabInstalled;
    private View mPanelStore, mPanelInstalled;
    private EditText mSearchInput;
    private TextView mChipFps, mChipPopular;
    private LinearLayout mStoreList, mInstalledList;

    private File mModsDir;
    private String mDetectedMcVersion = "";
    private String mDetectedLoader = "";
    private String mActiveFilter = "fps";
    private boolean mShowingInstalled = false;

    private ActivityResultLauncher<String[]> mImportJarLauncher;

    public DragonModsFragment() {
        super(R.layout.fragment_dragon_mods);
    }

    @Override
    public void onCreate(@Nullable Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        mImportJarLauncher = registerForActivityResult(
                new ActivityResultContracts.OpenDocument(),
                uri -> {
                    if (uri != null) importLocalModJar(uri);
                }
        );
    }

    @Override
    public void onViewCreated(@NonNull View view, @Nullable Bundle savedInstanceState) {
        mRoot = view;
        mCountBadge = view.findViewById(R.id.mods_count_badge);
        mProfileInfo = view.findViewById(R.id.mods_active_profile_info);
        mVanillaBanner = view.findViewById(R.id.mods_vanilla_banner);
        mTabStore = view.findViewById(R.id.tab_mods_store);
        mTabInstalled = view.findViewById(R.id.tab_mods_installed);
        mPanelStore = view.findViewById(R.id.panel_mods_store);
        mPanelInstalled = view.findViewById(R.id.panel_mods_installed);
        mSearchInput = view.findViewById(R.id.mods_search_input);
        mChipFps = view.findViewById(R.id.chip_mod_fps);
        mChipPopular = view.findViewById(R.id.chip_mod_popular);
        mStoreStatus = view.findViewById(R.id.mods_store_status);
        mStoreList = view.findViewById(R.id.mods_store_list);
        mInstalledList = view.findViewById(R.id.mods_installed_list);
        mInstalledEmpty = view.findViewById(R.id.mods_installed_empty);

        view.findViewById(R.id.btn_install_fabric_quick).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), FabricInstallFragment.class, FabricInstallFragment.TAG, null));

        mTabStore.setOnClickListener(v -> switchMode(false));
        mTabInstalled.setOnClickListener(v -> switchMode(true));

        view.findViewById(R.id.btn_mods_search).setOnClickListener(v -> performSearch(mSearchInput.getText().toString().trim()));
        mSearchInput.setOnEditorActionListener((v, actionId, event) -> {
            if (actionId == EditorInfo.IME_ACTION_SEARCH) {
                performSearch(mSearchInput.getText().toString().trim());
                return true;
            }
            return false;
        });

        mChipFps.setOnClickListener(v -> {
            mActiveFilter = "fps";
            mSearchInput.setText("");
            updateFilterChips();
            performSearch("");
        });
        mChipPopular.setOnClickListener(v -> {
            mActiveFilter = "popular";
            mSearchInput.setText("");
            updateFilterChips();
            performSearch("");
        });

        view.findViewById(R.id.btn_import_jar_mod).setOnClickListener(v ->
                mImportJarLauncher.launch(new String[]{"application/java-archive", "application/octet-stream", "*/*"}));

        resolveActiveProfile();
        applyTheme();
        updateFilterChips();
        switchMode(false);
        refreshInstalledList();
        performSearch("");
    }

    private void applyTheme() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        if (mRoot != null) mRoot.setBackgroundColor(p.background);
        View header = mRoot.findViewById(R.id.mods_header_card);
        if (header != null) {
            header.setBackground(DragonThemeManager.makeCardDrawable(requireContext(), p.surface, p.stroke, 14f));
        }
    }

    private void resolveActiveProfile() {
        LauncherProfiles.load();
        MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
        File gameDir = Tools.getGameDirPath(prof);
        mModsDir = new File(gameDir, "mods");
        if (!mModsDir.exists()) mModsDir.mkdirs();

        String verId = prof.lastVersionId != null ? prof.lastVersionId : "";
        String lower = verId.toLowerCase(Locale.US);
        if (lower.contains("fabric")) mDetectedLoader = "fabric";
        else if (lower.contains("quilt")) mDetectedLoader = "quilt";
        else if (lower.contains("neoforge")) mDetectedLoader = "neoforge";
        else if (lower.contains("forge")) mDetectedLoader = "forge";
        else mDetectedLoader = "";

        Matcher m = MC_VER_PATTERN.matcher(verId);
        mDetectedMcVersion = m.find() ? m.group(1) : "";

        String loaderDisplay = mDetectedLoader.isEmpty() ? "Vanilla" : mDetectedLoader.toUpperCase(Locale.US);
        String verDisplay = mDetectedMcVersion.isEmpty() ? verId : mDetectedMcVersion;
        mProfileInfo.setText(getString(R.string.dragon_mods_active_profile_fmt,
                prof.name != null ? prof.name : verId, verDisplay, loaderDisplay));

        mVanillaBanner.setVisibility(mDetectedLoader.isEmpty() ? View.VISIBLE : View.GONE);
    }

    private void switchMode(boolean showInstalled) {
        mShowingInstalled = showInstalled;
        mPanelStore.setVisibility(showInstalled ? View.GONE : View.VISIBLE);
        mPanelInstalled.setVisibility(showInstalled ? View.VISIBLE : View.GONE);

        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        mTabStore.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), !showInstalled));
        mTabStore.setTextColor(!showInstalled ? p.accent : p.textSecondary);
        mTabInstalled.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), showInstalled));
        mTabInstalled.setTextColor(showInstalled ? p.accent : p.textSecondary);

        if (showInstalled) refreshInstalledList();
    }

    private void updateFilterChips() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        boolean isFps = "fps".equals(mActiveFilter);
        mChipFps.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), isFps));
        mChipFps.setTextColor(isFps ? p.accent : p.textSecondary);
        mChipPopular.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), !isFps));
        mChipPopular.setTextColor(!isFps ? p.accent : p.textSecondary);
    }

    private void performSearch(String query) {
        mStoreList.removeAllViews();
        mStoreStatus.setVisibility(View.VISIBLE);
        mStoreStatus.setText(R.string.dragon_mods_loading);

        sExecutorService.execute(() -> {
            try {
                List<String> facets = new ArrayList<>();
                facets.add("[\"project_type:mod\"]");
                if ("fps".equals(mActiveFilter) && query.isEmpty()) {
                    facets.add("[\"categories:optimization\"]");
                }
                if (!mDetectedLoader.isEmpty()) {
                    facets.add("[\"categories:" + mDetectedLoader + "\"]");
                }
                if (!mDetectedMcVersion.isEmpty()) {
                    facets.add("[\"versions:" + mDetectedMcVersion + "\"]");
                }
                String facetsJson = "[" + TextUtils.join(",", facets) + "]";
                String urlStr = MODRINTH_API + "/search?limit=25&index=downloads"
                        + "&facets=" + URLEncoder.encode(facetsJson, "UTF-8")
                        + (query.isEmpty() ? "" : "&query=" + URLEncoder.encode(query, "UTF-8"));

                String raw = httpGet(urlStr);
                if (raw == null) throw new IOException("Empty response from Modrinth");

                JsonObject root = JsonParser.parseString(raw).getAsJsonObject();
                JsonArray hits = root.getAsJsonArray("hits");
                List<ModEntry> entries = new ArrayList<>();
                if (hits != null) {
                    for (JsonElement el : hits) {
                        JsonObject o = el.getAsJsonObject();
                        ModEntry item = new ModEntry();
                        item.projectId = getStr(o, "project_id", "");
                        item.title = getStr(o, "title", "Mod");
                        item.description = getStr(o, "description", "");
                        item.downloads = o.has("downloads") && !o.get("downloads").isJsonNull()
                                ? o.get("downloads").getAsLong() : 0L;
                        if (!item.projectId.isEmpty()) entries.add(item);
                    }
                }

                if (!isAdded()) return;
                requireActivity().runOnUiThread(() -> renderStoreResults(entries));
            } catch (Exception e) {
                Log.e(TAG, "Modrinth search failed", e);
                if (!isAdded()) return;
                requireActivity().runOnUiThread(() -> {
                    mStoreStatus.setVisibility(View.VISIBLE);
                    mStoreStatus.setText(getString(R.string.dragon_mods_error_fmt, e.getMessage()));
                });
            }
        });
    }

    private void renderStoreResults(List<ModEntry> entries) {
        if (!isAdded() || getContext() == null) return;
        mStoreList.removeAllViews();
        if (entries.isEmpty()) {
            mStoreStatus.setVisibility(View.VISIBLE);
            mStoreStatus.setText(R.string.dragon_mods_no_results);
            return;
        }
        mStoreStatus.setVisibility(View.GONE);
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        float d = getResources().getDisplayMetrics().density;

        for (ModEntry entry : entries) {
            LinearLayout card = new LinearLayout(requireContext());
            card.setOrientation(LinearLayout.HORIZONTAL);
            card.setGravity(Gravity.CENTER_VERTICAL);
            card.setPadding(Math.round(12 * d), Math.round(11 * d), Math.round(12 * d), Math.round(11 * d));
            card.setBackground(DragonThemeManager.makeCardDrawable(requireContext(), p.surface, p.stroke, 12f));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            lp.bottomMargin = Math.round(8 * d);
            card.setLayoutParams(lp);

            LinearLayout textCol = new LinearLayout(requireContext());
            textCol.setOrientation(LinearLayout.VERTICAL);
            LinearLayout.LayoutParams textLp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
            textLp.setMarginEnd(Math.round(10 * d));
            textCol.setLayoutParams(textLp);

            TextView titleView = new TextView(requireContext());
            titleView.setText(entry.title);
            titleView.setTextColor(p.textPrimary);
            titleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
            titleView.setTypeface(null, android.graphics.Typeface.BOLD);
            titleView.setMaxLines(1);
            titleView.setEllipsize(TextUtils.TruncateAt.END);

            TextView descView = new TextView(requireContext());
            descView.setText(entry.description);
            descView.setTextColor(p.textSecondary);
            descView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
            descView.setMaxLines(2);
            descView.setEllipsize(TextUtils.TruncateAt.END);

            TextView dlView = new TextView(requireContext());
            dlView.setText(formatDownloads(entry.downloads));
            dlView.setTextColor(p.accent);
            dlView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10.5f);
            dlView.setPadding(0, Math.round(3 * d), 0, 0);

            textCol.addView(titleView);
            textCol.addView(descView);
            textCol.addView(dlView);

            TextView installBtn = new TextView(requireContext());
            installBtn.setText(R.string.dragon_mods_install_btn);
            installBtn.setTextColor(Color.parseColor("#04131C"));
            installBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f);
            installBtn.setTypeface(null, android.graphics.Typeface.BOLD);
            installBtn.setPadding(Math.round(14 * d), Math.round(9 * d), Math.round(14 * d), Math.round(9 * d));
            installBtn.setBackground(DragonThemeManager.makePlayButtonDrawable(requireContext()));
            installBtn.setOnClickListener(v -> installModFromModrinth(entry, installBtn));

            card.addView(textCol);
            card.addView(installBtn);
            mStoreList.addView(card);
        }
    }

    private void installModFromModrinth(ModEntry entry, TextView btn) {
        btn.setEnabled(false);
        btn.setText("...");
        sExecutorService.execute(() -> {
            try {
                StringBuilder urlBuilder = new StringBuilder(MODRINTH_API)
                        .append("/project/").append(URLEncoder.encode(entry.projectId, "UTF-8"))
                        .append("/version");
                List<String> q = new ArrayList<>();
                if (!mDetectedLoader.isEmpty()) {
                    q.add("loaders=" + URLEncoder.encode("[\"" + mDetectedLoader + "\"]", "UTF-8"));
                }
                if (!mDetectedMcVersion.isEmpty()) {
                    q.add("game_versions=" + URLEncoder.encode("[\"" + mDetectedMcVersion + "\"]", "UTF-8"));
                }
                if (!q.isEmpty()) {
                    urlBuilder.append("?").append(TextUtils.join("&", q));
                }

                String raw = httpGet(urlBuilder.toString());
                JsonArray versions = raw != null ? JsonParser.parseString(raw).getAsJsonArray() : null;

                // Fallback without strict loader filter if user is on Vanilla or mismatched version
                if (versions == null || versions.size() == 0) {
                    String fallbackRaw = httpGet(MODRINTH_API + "/project/" + URLEncoder.encode(entry.projectId, "UTF-8") + "/version");
                    versions = fallbackRaw != null ? JsonParser.parseString(fallbackRaw).getAsJsonArray() : null;
                }

                if (versions == null || versions.size() == 0) {
                    throw new IOException("No downloadable mod version found");
                }

                JsonObject chosen = versions.get(0).getAsJsonObject();
                JsonArray files = chosen.getAsJsonArray("files");
                if (files == null || files.size() == 0) {
                    throw new IOException("No JAR file attached to release");
                }
                JsonObject fileObj = files.get(0).getAsJsonObject();
                String fileUrl = getStr(fileObj, "url", "");
                String fileName = getStr(fileObj, "filename", entry.projectId + ".jar");
                if (fileUrl.isEmpty()) throw new IOException("Missing file URL");

                if (!mModsDir.exists()) mModsDir.mkdirs();
                File target = new File(mModsDir, fileName);
                downloadToFile(fileUrl, target);

                if (!isAdded()) return;
                requireActivity().runOnUiThread(() -> {
                    btn.setEnabled(true);
                    btn.setText(R.string.dragon_mods_installed_ok);
                    refreshInstalledList();
                    Toast.makeText(requireContext(),
                            getString(R.string.dragon_mods_installed_toast, entry.title),
                            Toast.LENGTH_SHORT).show();
                });
            } catch (Exception e) {
                Log.e(TAG, "Failed to install mod " + entry.title, e);
                if (!isAdded()) return;
                requireActivity().runOnUiThread(() -> {
                    btn.setEnabled(true);
                    btn.setText(R.string.dragon_mods_install_btn);
                    Toast.makeText(requireContext(),
                            getString(R.string.dragon_mods_error_fmt, e.getMessage()),
                            Toast.LENGTH_LONG).show();
                });
            }
        });
    }

    private void importLocalModJar(Uri uri) {
        sExecutorService.execute(() -> {
            try {
                String name = queryDisplayName(uri);
                if (name == null || name.trim().isEmpty()) {
                    name = "imported_mod_" + System.currentTimeMillis() + ".jar";
                }
                if (!name.toLowerCase(Locale.US).endsWith(".jar")) {
                    name = name + ".jar";
                }
                if (!mModsDir.exists()) mModsDir.mkdirs();
                File dest = new File(mModsDir, name);
                try (InputStream in = requireContext().getContentResolver().openInputStream(uri);
                     FileOutputStream out = new FileOutputStream(dest)) {
                    if (in == null) throw new IOException("Cannot read selected file");
                    byte[] buf = new byte[16384];
                    int read;
                    while ((read = in.read(buf)) != -1) {
                        out.write(buf, 0, read);
                    }
                }
                String finalName = name;
                if (!isAdded()) return;
                requireActivity().runOnUiThread(() -> {
                    refreshInstalledList();
                    Toast.makeText(requireContext(),
                            getString(R.string.dragon_mods_installed_toast, finalName),
                            Toast.LENGTH_SHORT).show();
                });
            } catch (Exception e) {
                if (!isAdded()) return;
                requireActivity().runOnUiThread(() -> Toast.makeText(requireContext(),
                        getString(R.string.dragon_mods_error_fmt, e.getMessage()),
                        Toast.LENGTH_LONG).show());
            }
        });
    }

    private String queryDisplayName(Uri uri) {
        try (Cursor c = requireContext().getContentResolver().query(uri, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) return c.getString(idx);
            }
        } catch (Exception ignored) {}
        return null;
    }

    private void refreshInstalledList() {
        if (!isAdded() || getContext() == null) return;
        mInstalledList.removeAllViews();
        File[] files = mModsDir != null ? mModsDir.listFiles() : null;
        List<File> mods = new ArrayList<>();
        if (files != null) {
            for (File f : files) {
                String n = f.getName().toLowerCase(Locale.US);
                if (f.isFile() && (n.endsWith(".jar") || n.endsWith(".jar.disabled"))) {
                    mods.add(f);
                }
            }
        }
        Collections.sort(mods, (a, b) -> a.getName().compareToIgnoreCase(b.getName()));
        mCountBadge.setText(getString(R.string.dragon_mods_count_fmt, mods.size()));

        if (mods.isEmpty()) {
            mInstalledEmpty.setVisibility(View.VISIBLE);
            return;
        }
        mInstalledEmpty.setVisibility(View.GONE);

        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        float d = getResources().getDisplayMetrics().density;

        for (File modFile : mods) {
            boolean enabled = modFile.getName().toLowerCase(Locale.US).endsWith(".jar");

            LinearLayout card = new LinearLayout(requireContext());
            card.setOrientation(LinearLayout.HORIZONTAL);
            card.setGravity(Gravity.CENTER_VERTICAL);
            card.setPadding(Math.round(12 * d), Math.round(10 * d), Math.round(12 * d), Math.round(10 * d));
            card.setBackground(DragonThemeManager.makeCardDrawable(requireContext(), p.surface, p.stroke, 12f));
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            lp.bottomMargin = Math.round(8 * d);
            card.setLayoutParams(lp);

            LinearLayout col = new LinearLayout(requireContext());
            col.setOrientation(LinearLayout.VERTICAL);
            col.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));

            String cleanName = modFile.getName().replace(".disabled", "");
            TextView nameView = new TextView(requireContext());
            nameView.setText(cleanName);
            nameView.setTextColor(enabled ? p.textPrimary : p.textSecondary);
            nameView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
            nameView.setTypeface(null, android.graphics.Typeface.BOLD);
            nameView.setMaxLines(1);
            nameView.setEllipsize(TextUtils.TruncateAt.END);

            TextView metaView = new TextView(requireContext());
            String sizeStr = String.format(Locale.US, "%.1f KB", modFile.length() / 1024f);
            metaView.setText(sizeStr + " • " + getString(enabled ? R.string.dragon_mods_enabled : R.string.dragon_mods_disabled));
            metaView.setTextColor(enabled ? Color.parseColor("#10B981") : Color.parseColor("#F59E0B"));
            metaView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);

            col.addView(nameView);
            col.addView(metaView);

            TextView toggleBtn = new TextView(requireContext());
            toggleBtn.setText(enabled ? R.string.dragon_mods_disable_btn : R.string.dragon_mods_enable_btn);
            toggleBtn.setTextColor(p.accent);
            toggleBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
            toggleBtn.setTypeface(null, android.graphics.Typeface.BOLD);
            toggleBtn.setPadding(Math.round(10 * d), Math.round(7 * d), Math.round(10 * d), Math.round(7 * d));
            toggleBtn.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), enabled));
            toggleBtn.setOnClickListener(v -> {
                File renamed = enabled
                        ? new File(modFile.getParentFile(), modFile.getName() + ".disabled")
                        : new File(modFile.getParentFile(), modFile.getName().replaceAll("(?i)\\.disabled$", ""));
                modFile.renameTo(renamed);
                refreshInstalledList();
            });

            TextView delBtn = new TextView(requireContext());
            delBtn.setText("✕");
            delBtn.setTextColor(Color.parseColor("#F87171"));
            delBtn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
            delBtn.setTypeface(null, android.graphics.Typeface.BOLD);
            delBtn.setPadding(Math.round(12 * d), Math.round(7 * d), Math.round(8 * d), Math.round(7 * d));
            delBtn.setOnClickListener(v -> new AlertDialog.Builder(requireContext())
                    .setTitle(R.string.dragon_mods_delete_title)
                    .setMessage(cleanName)
                    .setPositiveButton(android.R.string.ok, (dlg, w) -> {
                        modFile.delete();
                        refreshInstalledList();
                    })
                    .setNegativeButton(android.R.string.cancel, null)
                    .show());

            card.addView(col);
            card.addView(toggleBtn);
            card.addView(delBtn);
            mInstalledList.addView(card);
        }
    }

    private static String httpGet(String urlStr) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(15000);
        conn.setReadTimeout(20000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/0.9.0 (github.com/Ahmaddragon11/DragonLauncher)");
        int code = conn.getResponseCode();
        if (code < 200 || code >= 300) {
            conn.disconnect();
            throw new IOException("HTTP " + code);
        }
        try (InputStream in = new BufferedInputStream(conn.getInputStream());
             ByteArrayOutputStream out = new ByteArrayOutputStream()) {
            byte[] buf = new byte[8192];
            int n;
            while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
            return out.toString(StandardCharsets.UTF_8.name());
        } finally {
            conn.disconnect();
        }
    }

    private static void downloadToFile(String urlStr, File target) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(15000);
        conn.setReadTimeout(60000);
        conn.setInstanceFollowRedirects(true);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/0.9.0 (github.com/Ahmaddragon11/DragonLauncher)");
        int code = conn.getResponseCode();
        if (code < 200 || code >= 300) {
            conn.disconnect();
            throw new IOException("HTTP " + code);
        }
        try (InputStream in = new BufferedInputStream(conn.getInputStream(), 32768);
             FileOutputStream out = new FileOutputStream(target)) {
            byte[] buf = new byte[16384];
            int n;
            while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
        } finally {
            conn.disconnect();
        }
    }

    private static String getStr(JsonObject obj, String key, String fallback) {
        if (obj == null || !obj.has(key) || obj.get(key).isJsonNull()) return fallback;
        return obj.get(key).getAsString();
    }

    private static String formatDownloads(long dl) {
        if (dl >= 1_000_000) return String.format(Locale.US, "⬇ %.1fM", dl / 1_000_000.0);
        if (dl >= 1_000) return String.format(Locale.US, "⬇ %.1fK", dl / 1_000.0);
        return "⬇ " + dl;
    }

    private static class ModEntry {
        String projectId;
        String title;
        String description;
        long downloads;
    }
}
