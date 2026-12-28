package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.PojavApplication.sExecutorService;

import android.app.AlertDialog;
import android.content.res.ColorStateList;
import android.database.Cursor;
import android.graphics.Color;
import android.graphics.Outline;
import android.net.Uri;
import android.os.Bundle;
import android.provider.OpenableColumns;
import android.text.Editable;
import android.text.TextUtils;
import android.text.TextWatcher;
import android.util.Log;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewOutlineProvider;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import android.widget.ImageButton;
import android.widget.ImageView;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;
import androidx.recyclerview.widget.DiffUtil;
import androidx.recyclerview.widget.GridLayoutManager;
import androidx.recyclerview.widget.ListAdapter;
import androidx.recyclerview.widget.RecyclerView;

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
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Objects;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Landscape Wide 2-Column Modrinth Mods Store & Installed Mods Manager.
 *
 * Features:
 *  - Compact 46dp single-row header (Back, Search + Clear, Segmented Store/Installed, FPS/Popular filters)
 *  - Conditional 1-line amber Vanilla banner with accurate inactive mod counter
 *  - GridLayoutManager(2) + DiffUtil RecyclerViews with 44dp rounded Modrinth icons (2GB RAM safe)
 *  - Strict FPS Boost filter: excludes Iris Shaders / Oculus / shader loaders and prioritizes
 *    real performance mods (Sodium, Lithium, FerriteCore, Entity Culling, ImmediatelyFast)
 *  - Lightweight Skeleton placeholders, clean Error+Retry card, and Empty State
 */
public class DragonModsFragment extends Fragment implements DragonThemeManager.ThemeChangeListener {
    public static final String TAG = "DragonModsFragment";
    private static final String MODRINTH_API = "https://api.modrinth.com/v2";
    private static final Pattern MC_VER_PATTERN = Pattern.compile("(1\\.\\d+(?:\\.\\d+)?)");

    // Genuine low-end performance mods boosted to the top of "FPS Boost"
    private static final List<String> PRIORITY_FPS_SLUGS = Arrays.asList(
            "sodium",
            "lithium",
            "ferrite-core",
            "entityculling",
            "immediatelyfast",
            "modernfix",
            "dynamic-fps",
            "clumps",
            "starlight",
            "krypton",
            "noisium",
            "embeddium"
    );

    // Shaders & heavy visual mods strictly excluded from "FPS Boost"
    private static final String[] SHADER_EXCLUDED_KEYWORDS = new String[]{
            "iris", "shader", "oculus", "optifine", "complementary", "bsl", "sildur", "distant horizons", "dh-"
    };

    private View mRoot;
    private ImageButton mBtnBack, mBtnClearSearch;
    private View mSearchBox, mSegmentedGroup, mVanillaBanner, mStateCard, mBtnRetry;
    private EditText mSearchInput;
    private TextView mTabStore, mTabInstalled, mChipFps, mChipPopular, mBtnImportJar;
    private TextView mVanillaText, mCountBadge, mBtnInstallFabric, mStateMessage, mRetryText;
    private ImageView mRetryIcon;
    private RecyclerView mStoreRecycler, mInstalledRecycler;

    private StoreAdapter mStoreAdapter;
    private InstalledAdapter mInstalledAdapter;

    private File mModsDir;
    private String mDetectedMcVersion = "";
    private String mDetectedLoader = "";
    private String mActiveFilter = "fps";
    private String mLastQuery = "";
    private boolean mShowingInstalled = false;
    private int mInstalledModCount = 0;

    private final Set<String> mInstalledSlugsAndFiles = new HashSet<>();
    private final Set<String> mInstallingProjectIds = new HashSet<>();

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
        mBtnBack = view.findViewById(R.id.btn_mods_back);
        mSearchBox = view.findViewById(R.id.mods_search_box);
        mSearchInput = view.findViewById(R.id.mods_search_input);
        mBtnClearSearch = view.findViewById(R.id.btn_mods_search_clear);
        mSegmentedGroup = view.findViewById(R.id.mods_segmented_group);
        mTabStore = view.findViewById(R.id.tab_mods_store);
        mTabInstalled = view.findViewById(R.id.tab_mods_installed);
        mChipFps = view.findViewById(R.id.chip_mod_fps);
        mChipPopular = view.findViewById(R.id.chip_mod_popular);
        mBtnImportJar = view.findViewById(R.id.btn_import_jar_mod);

        mVanillaBanner = view.findViewById(R.id.mods_vanilla_banner);
        mVanillaText = view.findViewById(R.id.mods_vanilla_text);
        mCountBadge = view.findViewById(R.id.mods_count_badge);
        mBtnInstallFabric = view.findViewById(R.id.btn_install_fabric_quick);

        mStoreRecycler = view.findViewById(R.id.mods_store_recycler);
        mInstalledRecycler = view.findViewById(R.id.mods_installed_recycler);
        mStateCard = view.findViewById(R.id.mods_state_card);
        mStateMessage = view.findViewById(R.id.mods_state_message);
        mBtnRetry = view.findViewById(R.id.btn_mods_retry);
        mRetryIcon = view.findViewById(R.id.icon_mods_retry);
        mRetryText = view.findViewById(R.id.text_mods_retry);

        mVanillaText.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_vanilla_hint)));
        mBtnInstallFabric.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_install_fabric_btn)));
        mBtnImportJar.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_import_jar)));

        mStoreAdapter = new StoreAdapter();
        mStoreRecycler.setLayoutManager(new GridLayoutManager(requireContext(), 2));
        mStoreRecycler.setItemAnimator(null);
        mStoreRecycler.setAdapter(mStoreAdapter);

        mInstalledAdapter = new InstalledAdapter();
        mInstalledRecycler.setLayoutManager(new GridLayoutManager(requireContext(), 2));
        mInstalledRecycler.setItemAnimator(null);
        mInstalledRecycler.setAdapter(mInstalledAdapter);

        setupListeners();
        DragonThemeManager.addThemeChangeListener(this);

        applyTheme(DragonThemeManager.getPalette());
        resolveActiveProfileAsync(() -> {
            switchMode(false);
            refreshInstalledListAsync();
            performSearch("");
        });
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        DragonThemeManager.removeThemeChangeListener(this);
    }

    @Override
    public void onDragonThemeChanged(@NonNull DragonThemeManager.Palette palette) {
        if (!isAdded() || getActivity() == null) return;
        getActivity().runOnUiThread(() -> {
            applyTheme(palette);
            mStoreAdapter.notifyDataSetChanged();
            mInstalledAdapter.notifyDataSetChanged();
        });
    }

    private void setupListeners() {
        mBtnBack.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            requireActivity().onBackPressed();
        });
        DragonUiUtils.applyPressScale(mBtnBack);

        mBtnInstallFabric.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), FabricInstallFragment.class, FabricInstallFragment.TAG, null);
        });
        DragonUiUtils.applyPressScale(mBtnInstallFabric);

        mTabStore.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            switchMode(false);
        });
        mTabInstalled.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            switchMode(true);
        });

        mBtnClearSearch.setOnClickListener(v -> {
            mSearchInput.setText("");
            if (!mShowingInstalled) {
                performSearch("");
            } else {
                refreshInstalledListAsync();
            }
        });

        mSearchInput.addTextChangedListener(new TextWatcher() {
            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                mBtnClearSearch.setVisibility(s != null && s.length() > 0 ? View.VISIBLE : View.GONE);
                if (mShowingInstalled) {
                    refreshInstalledListAsync();
                }
            }

            @Override
            public void afterTextChanged(Editable s) {}
        });

        mSearchInput.setOnEditorActionListener((v, actionId, event) -> {
            if (actionId == EditorInfo.IME_ACTION_SEARCH) {
                String q = mSearchInput.getText().toString().trim();
                if (!mShowingInstalled) {
                    performSearch(q);
                } else {
                    refreshInstalledListAsync();
                }
                return true;
            }
            return false;
        });

        mChipFps.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mActiveFilter = "fps";
            mSearchInput.setText("");
            updateFilterChips();
            performSearch("");
        });
        mChipPopular.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mActiveFilter = "popular";
            mSearchInput.setText("");
            updateFilterChips();
            performSearch("");
        });

        mBtnImportJar.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mImportJarLauncher.launch(new String[]{"application/java-archive", "application/octet-stream", "*/*"});
        });

        mBtnRetry.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            performSearch(mLastQuery);
        });
        DragonUiUtils.applyPressScale(mBtnRetry);
    }

    private void applyTheme(@NonNull DragonThemeManager.Palette p) {
        if (getContext() == null || !isAdded()) return;
        mRoot.setBackgroundColor(p.surface0);
        mBtnBack.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 10f));
        mBtnBack.setImageTintList(ColorStateList.valueOf(p.accent));
        mSearchBox.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairline, 10f));
        mSegmentedGroup.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairline, 10f));

        mVanillaBanner.setBackground(DragonUiUtils.makeSurfaceCard(
                requireContext(), Color.argb(34, 245, 158, 11), Color.argb(120, 245, 158, 11), 10f));
        mCountBadge.setBackground(DragonUiUtils.makePillBadge(
                requireContext(), Color.argb(46, 245, 158, 11), Color.TRANSPARENT));
        mBtnInstallFabric.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 8f));
        mBtnInstallFabric.setTextColor(p.onAccent);

        mBtnImportJar.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 9f));
        mBtnImportJar.setTextColor(p.accent);

        mStateCard.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        mBtnRetry.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 10f));
        mRetryIcon.setImageTintList(ColorStateList.valueOf(p.accent));
        mRetryText.setTextColor(p.accent);

        updateTabPills();
        updateFilterChips();
    }

    private void resolveActiveProfileAsync(@NonNull Runnable onDone) {
        sExecutorService.execute(() -> {
            LauncherProfiles.load();
            MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
            File gameDir = Tools.getGameDirPath(prof);
            File modsDir = new File(gameDir, "mods");
            if (!modsDir.exists()) modsDir.mkdirs();

            String verId = prof.lastVersionId != null ? prof.lastVersionId : "";
            String lower = verId.toLowerCase(Locale.US);
            String loader;
            if (lower.contains("fabric")) loader = "fabric";
            else if (lower.contains("quilt")) loader = "quilt";
            else if (lower.contains("neoforge")) loader = "neoforge";
            else if (lower.contains("forge")) loader = "forge";
            else loader = "";

            Matcher m = MC_VER_PATTERN.matcher(verId);
            String mcVer = m.find() ? m.group(1) : "";

            mModsDir = modsDir;
            mDetectedLoader = loader;
            mDetectedMcVersion = mcVer;

            Tools.runOnUiThread(() -> {
                if (!isAdded()) return;
                mVanillaBanner.setVisibility(mDetectedLoader.isEmpty() ? View.VISIBLE : View.GONE);
                onDone.run();
            });
        });
    }

    private void switchMode(boolean showInstalled) {
        mShowingInstalled = showInstalled;
        mStoreRecycler.setVisibility(showInstalled ? View.GONE : View.VISIBLE);
        mInstalledRecycler.setVisibility(showInstalled ? View.VISIBLE : View.GONE);

        mChipFps.setVisibility(showInstalled ? View.GONE : View.VISIBLE);
        mChipPopular.setVisibility(showInstalled ? View.GONE : View.VISIBLE);
        mBtnImportJar.setVisibility(showInstalled ? View.VISIBLE : View.GONE);

        updateTabPills();

        if (showInstalled) {
            refreshInstalledListAsync();
        } else {
            mStateCard.setVisibility(View.GONE);
            if (mStoreAdapter.getItemCount() == 0) {
                performSearch(mSearchInput.getText().toString().trim());
            }
        }
    }

    private void updateTabPills() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();

        String installedLabel = getString(R.string.dragon_mods_tab_installed);
        if (mInstalledModCount > 0) {
            installedLabel = installedLabel + " " + BiDiUtils.ltr("(" + mInstalledModCount + ")");
        }
        mTabInstalled.setText(installedLabel);

        mTabStore.setBackground(!mShowingInstalled
                ? DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.argb(120, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)))
                : null);
        mTabStore.setTextColor(!mShowingInstalled ? p.accent : p.textSecondary);

        mTabInstalled.setBackground(mShowingInstalled
                ? DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.argb(120, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)))
                : null);
        mTabInstalled.setTextColor(mShowingInstalled ? p.accent : p.textSecondary);
    }

    private void updateFilterChips() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        boolean isFps = "fps".equals(mActiveFilter);
        mChipFps.setBackground(DragonUiUtils.makeSelectableSurface(requireContext(), isFps, 9f));
        mChipFps.setTextColor(isFps ? p.accent : p.textSecondary);
        mChipPopular.setBackground(DragonUiUtils.makeSelectableSurface(requireContext(), !isFps, 9f));
        mChipPopular.setTextColor(!isFps ? p.accent : p.textSecondary);
    }

    private void showSkeletons() {
        mStateCard.setVisibility(View.GONE);
        mStoreRecycler.setVisibility(View.VISIBLE);
        List<ModEntry> skeletons = new ArrayList<>(6);
        for (int i = 0; i < 6; i++) {
            ModEntry sk = new ModEntry();
            sk.projectId = "__skeleton_" + i;
            sk.isSkeleton = true;
            skeletons.add(sk);
        }
        mStoreAdapter.submitList(skeletons);
    }

    private void performSearch(String query) {
        mLastQuery = query;
        showSkeletons();

        sExecutorService.execute(() -> {
            try {
                boolean isFpsMode = "fps".equals(mActiveFilter) && query.isEmpty();
                List<String> facets = new ArrayList<>();
                facets.add("[\"project_type:mod\"]");
                if (isFpsMode) {
                    facets.add("[\"categories:optimization\"]");
                }
                if (!mDetectedLoader.isEmpty()) {
                    facets.add("[\"categories:" + mDetectedLoader + "\"]");
                }
                if (!mDetectedMcVersion.isEmpty()) {
                    facets.add("[\"versions:" + mDetectedMcVersion + "\"]");
                }
                String facetsJson = "[" + TextUtils.join(",", facets) + "]";
                String urlStr = MODRINTH_API + "/search?limit=35&index=downloads"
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
                        item.slug = getStr(o, "slug", "").toLowerCase(Locale.US);
                        item.title = getStr(o, "title", "Mod");
                        item.description = getStr(o, "description", "");
                        item.iconUrl = getStr(o, "icon_url", "");
                        item.downloads = o.has("downloads") && !o.get("downloads").isJsonNull()
                                ? o.get("downloads").getAsLong() : 0L;

                        if (item.projectId.isEmpty()) continue;

                        // Strictly remove Iris Shaders / Oculus / Shader loaders from FPS Boost filter
                        if (isFpsMode && isShaderOrVisualMod(item, o)) {
                            continue;
                        }
                        item.installed = isAlreadyInstalled(item);
                        entries.add(item);
                    }
                }

                // In FPS Boost mode, sort genuine performance mods (Sodium, Lithium, FerriteCore, Entity Culling, ImmediatelyFast) first
                if (isFpsMode) {
                    Collections.sort(entries, (a, b) -> {
                        int pa = getFpsPriorityRank(a);
                        int pb = getFpsPriorityRank(b);
                        if (pa != pb) return Integer.compare(pa, pb);
                        return Long.compare(b.downloads, a.downloads);
                    });
                }

                Tools.runOnUiThread(() -> {
                    if (!isAdded() || mShowingInstalled) return;
                    if (entries.isEmpty()) {
                        mStoreAdapter.submitList(Collections.emptyList());
                        mStateCard.setVisibility(View.VISIBLE);
                        mStateMessage.setText(R.string.dragon_mods_no_results);
                        mBtnRetry.setVisibility(View.GONE);
                    } else {
                        mStateCard.setVisibility(View.GONE);
                        mStoreAdapter.submitList(entries);
                    }
                });
            } catch (Exception e) {
                Log.e(TAG, "Modrinth search failed", e);
                Tools.runOnUiThread(() -> {
                    if (!isAdded() || mShowingInstalled) return;
                    mStoreAdapter.submitList(Collections.emptyList());
                    mStateCard.setVisibility(View.VISIBLE);
                    String msg = e.getMessage() != null ? e.getMessage() : "Network error";
                    mStateMessage.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_error_fmt, msg)));
                    mBtnRetry.setVisibility(View.VISIBLE);
                });
            }
        });
    }

    private static boolean isShaderOrVisualMod(@NonNull ModEntry item, @NonNull JsonObject rawObj) {
        String combined = (item.slug + " " + item.title + " " + item.description).toLowerCase(Locale.US);
        for (String banned : SHADER_EXCLUDED_KEYWORDS) {
            if (combined.contains(banned)) return true;
        }
        if (rawObj.has("categories") && rawObj.get("categories").isJsonArray()) {
            JsonArray cats = rawObj.getAsJsonArray("categories");
            for (JsonElement c : cats) {
                if (c != null && !c.isJsonNull()) {
                    String cat = c.getAsString().toLowerCase(Locale.US);
                    if (cat.contains("shader")) return true;
                }
            }
        }
        return false;
    }

    private static int getFpsPriorityRank(@NonNull ModEntry item) {
        for (int i = 0; i < PRIORITY_FPS_SLUGS.size(); i++) {
            String key = PRIORITY_FPS_SLUGS.get(i);
            if (item.slug.equals(key) || item.slug.contains(key)) {
                return i;
            }
        }
        return 1000;
    }

    private boolean isAlreadyInstalled(@NonNull ModEntry item) {
        String slug = item.slug != null ? item.slug.toLowerCase(Locale.US) : "";
        String slugNoDash = slug.replace("-", "");
        synchronized (mInstalledSlugsAndFiles) {
            for (String f : mInstalledSlugsAndFiles) {
                if (!slug.isEmpty() && (f.contains(slug) || (!slugNoDash.isEmpty() && f.contains(slugNoDash)))) {
                    return true;
                }
            }
        }
        return false;
    }

    private void installModFromModrinth(@NonNull ModEntry entry) {
        if (mInstallingProjectIds.contains(entry.projectId)) return;
        mInstallingProjectIds.add(entry.projectId);
        mStoreAdapter.notifyDataSetChanged();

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

                if (mModsDir != null && !mModsDir.exists()) mModsDir.mkdirs();
                File target = new File(mModsDir, fileName);
                downloadToFile(fileUrl, target);

                Tools.runOnUiThread(() -> {
                    mInstallingProjectIds.remove(entry.projectId);
                    if (!isAdded()) return;
                    entry.installed = true;
                    mStoreAdapter.notifyDataSetChanged();
                    refreshInstalledListAsync();
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_mods_installed_toast, entry.title)),
                            Toast.LENGTH_SHORT).show();
                });
            } catch (Exception e) {
                Log.e(TAG, "Failed to install mod " + entry.title, e);
                Tools.runOnUiThread(() -> {
                    mInstallingProjectIds.remove(entry.projectId);
                    if (!isAdded()) return;
                    mStoreAdapter.notifyDataSetChanged();
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_mods_error_fmt, e.getMessage())),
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
                if (mModsDir != null && !mModsDir.exists()) mModsDir.mkdirs();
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
                Tools.runOnUiThread(() -> {
                    if (!isAdded()) return;
                    refreshInstalledListAsync();
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_mods_installed_toast, finalName)),
                            Toast.LENGTH_SHORT).show();
                });
            } catch (Exception e) {
                Tools.runOnUiThread(() -> {
                    if (!isAdded()) return;
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_mods_error_fmt, e.getMessage())),
                            Toast.LENGTH_LONG).show();
                });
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

    private void refreshInstalledListAsync() {
        final String filter = mSearchInput != null ? mSearchInput.getText().toString().trim().toLowerCase(Locale.US) : "";
        sExecutorService.execute(() -> {
            File[] files = mModsDir != null ? mModsDir.listFiles() : null;
            List<InstalledMod> allMods = new ArrayList<>();
            List<InstalledMod> filteredMods = new ArrayList<>();
            Set<String> namesSet = new HashSet<>();

            if (files != null) {
                for (File f : files) {
                    String lower = f.getName().toLowerCase(Locale.US);
                    if (f.isFile() && (lower.endsWith(".jar") || lower.endsWith(".jar.disabled"))) {
                        boolean enabled = lower.endsWith(".jar");
                        String clean = f.getName().replaceAll("(?i)\\.disabled$", "");
                        InstalledMod im = new InstalledMod(f.getAbsolutePath(), clean, f.length(), enabled);
                        allMods.add(im);
                        namesSet.add(lower);
                        if (filter.isEmpty() || clean.toLowerCase(Locale.US).contains(filter)) {
                            filteredMods.add(im);
                        }
                    }
                }
            }
            Collections.sort(filteredMods, (a, b) -> a.displayName.compareToIgnoreCase(b.displayName));
            synchronized (mInstalledSlugsAndFiles) {
                mInstalledSlugsAndFiles.clear();
                mInstalledSlugsAndFiles.addAll(namesSet);
            }

            int totalCount = allMods.size();
            Tools.runOnUiThread(() -> {
                if (!isAdded()) return;
                mInstalledModCount = totalCount;
                updateTabPills();

                // Fix Vanilla mod count contradiction: explicitly clarify inactive mods when Vanilla!
                if (mDetectedLoader.isEmpty() && totalCount > 0) {
                    mCountBadge.setVisibility(View.VISIBLE);
                    mCountBadge.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_count_inactive_fmt, totalCount)));
                } else if (mDetectedLoader.isEmpty()) {
                    mCountBadge.setVisibility(View.GONE);
                } else {
                    mCountBadge.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_count_fmt, totalCount)));
                }

                mInstalledAdapter.submitList(filteredMods);

                if (mShowingInstalled) {
                    if (filteredMods.isEmpty()) {
                        mStateCard.setVisibility(View.VISIBLE);
                        mStateMessage.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_empty)));
                        mBtnRetry.setVisibility(View.GONE);
                    } else {
                        mStateCard.setVisibility(View.GONE);
                    }
                }
            });
        });
    }

    // ==================== 2-Column Store RecyclerView Adapter (DiffUtil) ====================
    private class StoreAdapter extends ListAdapter<ModEntry, StoreAdapter.VH> {
        StoreAdapter() {
            super(new DiffUtil.ItemCallback<ModEntry>() {
                @Override
                public boolean areItemsTheSame(@NonNull ModEntry oldItem, @NonNull ModEntry newItem) {
                    return Objects.equals(oldItem.projectId, newItem.projectId);
                }

                @Override
                public boolean areContentsTheSame(@NonNull ModEntry oldItem, @NonNull ModEntry newItem) {
                    return oldItem.isSkeleton == newItem.isSkeleton
                            && oldItem.installed == newItem.installed
                            && oldItem.downloads == newItem.downloads
                            && Objects.equals(oldItem.title, newItem.title)
                            && Objects.equals(oldItem.iconUrl, newItem.iconUrl);
                }
            });
        }

        @NonNull
        @Override
        public VH onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
            View v = LayoutInflater.from(parent.getContext()).inflate(R.layout.item_dragon_mod_store, parent, false);
            return new VH(v);
        }

        @Override
        public void onBindViewHolder(@NonNull VH h, int position) {
            ModEntry entry = getItem(position);
            DragonThemeManager.Palette p = DragonThemeManager.getPalette();

            h.card.setBackground(DragonUiUtils.makeSurfaceCard(h.card.getContext(), p.surface1, p.hairline, 12f));
            h.icon.setBackground(DragonUiUtils.makeSurfaceCard(h.icon.getContext(), p.surface2, p.hairlineSoft, 10f));

            if (entry.isSkeleton) {
                h.title.setText("████████████");
                h.title.setTextColor(p.surface2);
                h.desc.setText("██████████████████\n████████████");
                h.desc.setTextColor(p.surface2);
                h.downloads.setText("████");
                h.downloads.setTextColor(p.surface2);
                h.icon.setImageDrawable(null);
                h.installBtn.setVisibility(View.INVISIBLE);
                return;
            }

            h.installBtn.setVisibility(View.VISIBLE);
            h.title.setText(BiDiUtils.ltr(entry.title));
            h.title.setTextColor(p.textPrimary);
            h.desc.setText(entry.description);
            h.desc.setTextColor(p.textSecondary);
            h.downloads.setText(BiDiUtils.ltr(formatDownloads(entry.downloads)));
            h.downloads.setTextColor(p.accent);

            DragonModIconLoader.getInstance(h.icon.getContext()).loadIcon(entry.iconUrl, h.icon);

            boolean installing = mInstallingProjectIds.contains(entry.projectId);
            if (installing) {
                h.installBtn.setEnabled(false);
                h.installBtn.setText("…");
                h.installBtn.setBackground(DragonUiUtils.makeSurfaceCard(h.installBtn.getContext(), p.surface2, p.hairline, 9f));
                h.installBtn.setTextColor(p.textSecondary);
            } else if (entry.installed) {
                h.installBtn.setEnabled(true);
                h.installBtn.setText(R.string.dragon_mods_installed_ok);
                h.installBtn.setBackground(DragonUiUtils.makeSurfaceCard(
                        h.installBtn.getContext(), Color.argb(38, 16, 185, 129), Color.argb(130, 16, 185, 129), 9f));
                h.installBtn.setTextColor(Color.parseColor("#10B981"));
            } else {
                h.installBtn.setEnabled(true);
                h.installBtn.setText(R.string.dragon_mods_install_btn);
                h.installBtn.setBackground(DragonUiUtils.makeGradientPlayButton(h.installBtn.getContext(), 9f));
                h.installBtn.setTextColor(p.onAccent);
            }

            h.installBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                installModFromModrinth(entry);
            });
        }

        class VH extends RecyclerView.ViewHolder {
            final View card;
            final ImageView icon;
            final TextView title, desc, downloads, installBtn;

            VH(@NonNull View itemView) {
                super(itemView);
                card = itemView.findViewById(R.id.mod_store_card);
                icon = itemView.findViewById(R.id.mod_store_icon);
                title = itemView.findViewById(R.id.mod_store_title);
                desc = itemView.findViewById(R.id.mod_store_desc);
                downloads = itemView.findViewById(R.id.mod_store_downloads);
                installBtn = itemView.findViewById(R.id.mod_store_install_btn);

                DragonUiUtils.applyTabularNumbers(downloads);
                DragonUiUtils.applyPressScale(installBtn);

                // Crisp 10dp rounded corners on mod icon without heavy BitmapShader allocations
                final float radiusPx = DragonUiUtils.dpF(itemView.getContext(), 10f);
                icon.setOutlineProvider(new ViewOutlineProvider() {
                    @Override
                    public void getOutline(View view, Outline outline) {
                        outline.setRoundRect(0, 0, view.getWidth(), view.getHeight(), radiusPx);
                    }
                });
                icon.setClipToOutline(true);
            }
        }
    }

    // ==================== 2-Column Installed Mods RecyclerView Adapter (DiffUtil) ====================
    private class InstalledAdapter extends ListAdapter<InstalledMod, InstalledAdapter.VH> {
        InstalledAdapter() {
            super(new DiffUtil.ItemCallback<InstalledMod>() {
                @Override
                public boolean areItemsTheSame(@NonNull InstalledMod oldItem, @NonNull InstalledMod newItem) {
                    return Objects.equals(oldItem.filePath, newItem.filePath);
                }

                @Override
                public boolean areContentsTheSame(@NonNull InstalledMod oldItem, @NonNull InstalledMod newItem) {
                    return oldItem.enabled == newItem.enabled
                            && oldItem.sizeBytes == newItem.sizeBytes
                            && Objects.equals(oldItem.displayName, newItem.displayName);
                }
            });
        }

        @NonNull
        @Override
        public VH onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
            View v = LayoutInflater.from(parent.getContext()).inflate(R.layout.item_dragon_mod_installed, parent, false);
            return new VH(v);
        }

        @Override
        public void onBindViewHolder(@NonNull VH h, int position) {
            InstalledMod mod = getItem(position);
            DragonThemeManager.Palette p = DragonThemeManager.getPalette();

            h.card.setBackground(DragonUiUtils.makeSurfaceCard(h.card.getContext(), p.surface1, p.hairline, 12f));
            h.name.setText(BiDiUtils.ltr(mod.displayName));
            h.name.setTextColor(mod.enabled ? p.textPrimary : p.textSecondary);

            String sizeStr = BiDiUtils.ltr(String.format(Locale.US, "%.1f KB", mod.sizeBytes / 1024f));
            String stateStr = getString(mod.enabled ? R.string.dragon_mods_enabled : R.string.dragon_mods_disabled);
            h.meta.setText(sizeStr + " • " + stateStr);
            h.meta.setTextColor(mod.enabled ? Color.parseColor("#10B981") : Color.parseColor("#F59E0B"));

            h.toggleBtn.setText(mod.enabled ? R.string.dragon_mods_disable_btn : R.string.dragon_mods_enable_btn);
            h.toggleBtn.setBackground(DragonUiUtils.makeSelectableSurface(h.toggleBtn.getContext(), mod.enabled, 9f));
            h.toggleBtn.setTextColor(mod.enabled ? p.accent : p.textSecondary);

            h.toggleBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                File modFile = new File(mod.filePath);
                File renamed = mod.enabled
                        ? new File(modFile.getParentFile(), modFile.getName() + ".disabled")
                        : new File(modFile.getParentFile(), modFile.getName().replaceAll("(?i)\\.disabled$", ""));
                modFile.renameTo(renamed);
                refreshInstalledListAsync();
            });

            h.deleteBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                new AlertDialog.Builder(requireContext())
                        .setTitle(R.string.dragon_mods_delete_title)
                        .setMessage(mod.displayName)
                        .setPositiveButton(android.R.string.ok, (dlg, w) -> {
                            new File(mod.filePath).delete();
                            refreshInstalledListAsync();
                        })
                        .setNegativeButton(android.R.string.cancel, null)
                        .show();
            });
        }

        class VH extends RecyclerView.ViewHolder {
            final View card;
            final TextView name, meta, toggleBtn;
            final ImageButton deleteBtn;

            VH(@NonNull View itemView) {
                super(itemView);
                card = itemView.findViewById(R.id.mod_installed_card);
                name = itemView.findViewById(R.id.mod_installed_name);
                meta = itemView.findViewById(R.id.mod_installed_meta);
                toggleBtn = itemView.findViewById(R.id.mod_installed_toggle_btn);
                deleteBtn = itemView.findViewById(R.id.mod_installed_delete_btn);
                DragonUiUtils.applyTabularNumbers(meta);
                DragonUiUtils.applyPressScale(toggleBtn);
            }
        }
    }

    private static String httpGet(String urlStr) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(12000);
        conn.setReadTimeout(16000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.0.0 (github.com/Ahmaddragon11/DragonLauncher)");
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
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.0.0 (github.com/Ahmaddragon11/DragonLauncher)");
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
        if (dl >= 1_000_000) return String.format(Locale.US, "↓ %.1fM", dl / 1_000_000.0);
        if (dl >= 1_000) return String.format(Locale.US, "↓ %.1fK", dl / 1_000.0);
        return "↓ " + dl;
    }

    private static class ModEntry {
        String projectId;
        String slug;
        String title;
        String description;
        String iconUrl;
        long downloads;
        boolean installed;
        boolean isSkeleton;
    }

    private static class InstalledMod {
        final String filePath;
        final String displayName;
        final long sizeBytes;
        final boolean enabled;

        InstalledMod(String filePath, String displayName, long sizeBytes, boolean enabled) {
            this.filePath = filePath;
            this.displayName = displayName;
            this.sizeBytes = sizeBytes;
            this.enabled = enabled;
        }
    }
}
