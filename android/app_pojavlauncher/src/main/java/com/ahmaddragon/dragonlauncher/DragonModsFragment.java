package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.PojavApplication.sExecutorService;

import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.res.ColorStateList;
import android.database.Cursor;
import android.graphics.Color;
import android.graphics.Outline;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.OpenableColumns;
import android.text.Editable;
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
import android.widget.PopupMenu;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.appcompat.widget.SwitchCompat;
import androidx.fragment.app.Fragment;
import androidx.recyclerview.widget.DiffUtil;
import androidx.recyclerview.widget.GridLayoutManager;
import androidx.recyclerview.widget.ListAdapter;
import androidx.recyclerview.widget.RecyclerView;

import com.google.gson.JsonObject;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.fragments.FabricInstallFragment;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.Set;

/**
 * DragonLauncher Mobile v4.0 — Unified Content Store & Per-Instance Manager.
 *
 * Clean Two-Bar Landscape Architecture:
 *  - Bar 1 (44dp): Back + Target Instance Selector Pill + Search Box + [الكل | MR | CF]
 *  - Bar 2 (38dp): [المودات | الشيدرز | حزم الموارد | المودباكات] + [المتجر | المثبّت (X)] + Filter/Sort Menu
 *  - Smart Compatibility Guards (Vanilla warning + Install Fabric; Shaders missing Iris/Oculus + 1-Tap Install)
 *  - Two-Pane Content Details Sheet (Gallery + Version Picker + Deps + Size)
 *  - Recursive Auto-Dependency Resolution + Modrinth SHA-1 Batch Mod Update Checker + Undo Delete Bar
 */
public class DragonModsFragment extends Fragment implements DragonThemeManager.ThemeChangeListener {
    public static final String TAG = "DragonModsFragment";
    public static final String ARG_INITIAL_TYPE = "dragon_initial_content_type";

    private View mRoot;
    private ImageButton mBtnBack, mBtnClearSearch;
    private View mInstancePill, mInstanceDot, mSearchBox, mSourceGroup, mSegmentedGroup, mHeaderDivider;
    private TextView mInstancePillText;
    private EditText mSearchInput;
    private TextView mChipSourceAll, mChipSourceMr, mChipSourceCf;
    private TextView mTabTypeMods, mTabTypeShaders, mTabTypePacks, mTabTypeModpacks;
    private TextView mTabStore, mTabInstalled, mBtnFilterMenu;

    private View mGuardBanner, mInstalledToolbar, mStateCard, mUndoBar;
    private ImageView mGuardIcon;
    private TextView mGuardText, mGuardActionBtn;
    private TextView mBtnCheckUpdates, mBtnUpdateAll, mBtnExportList, mBtnImportContent;
    private TextView mStateMessage, mStateActionBtn;
    private TextView mUndoText, mUndoBtn;

    private RecyclerView mStoreRecycler, mInstalledRecycler;
    private StoreAdapter mStoreAdapter;
    private InstalledAdapter mInstalledAdapter;

    // Active Target Instance State (Isolated!)
    private String mTargetProfileKey = "";
    private MinecraftProfile mTargetProfile;
    private File mActiveContentDir;
    private String mDetectedMcVersion = "1.16.5";
    private String mDetectedLoader = "vanilla";

    // Store State
    private String mActiveContentType = ModStoreRepository.TYPE_MOD;
    private String mActiveSource = ModStoreRepository.SOURCE_ALL;
    private String mActiveSort = ModStoreRepository.SORT_FPS;
    private boolean mFilterByActiveVersion = true;
    private boolean mShowingInstalled = false;
    private String mLastQuery = "";
    private int mInstalledCount = 0;

    // Infinite Pagination State
    private final List<ModStoreRepository.StoreModItem> mAccumulatedStoreItems = new ArrayList<>();
    private final Set<String> mLoadedKeys = new HashSet<>();
    private int mCurrentPage = 0;
    private int mTotalHits = 0;
    private volatile boolean mIsLoadingPage = false;
    private volatile boolean mHasMorePages = true;
    private volatile int mSearchGeneration = 0;

    private final Set<String> mInstalledSlugsAndFiles = new HashSet<>();
    private final Set<String> mInstallingKeys = new HashSet<>();
    private final Map<String, ModStoreRepository.UpdateCandidate> mAvailableUpdates = new HashMap<>();

    // Undo Delete State
    private final Handler mUndoHandler = new Handler(Looper.getMainLooper());
    private File mPendingDeletedOriginal;
    private File mPendingDeletedBackup;
    private final Runnable mFinalizeDeleteRunnable = this::finalizePendingDelete;

    private ActivityResultLauncher<String[]> mImportLauncher;

    public DragonModsFragment() {
        super(R.layout.fragment_dragon_mods);
    }

    @Override
    public void onCreate(@Nullable Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        if (getArguments() != null) {
            String initType = getArguments().getString(ARG_INITIAL_TYPE);
            if (ModStoreRepository.TYPE_SHADER.equals(initType)
                    || ModStoreRepository.TYPE_RESOURCEPACK.equals(initType)
                    || ModStoreRepository.TYPE_MODPACK.equals(initType)
                    || ModStoreRepository.TYPE_MOD.equals(initType)) {
                mActiveContentType = initType;
                if (ModStoreRepository.TYPE_SHADER.equals(initType)) {
                    mActiveSort = ModStoreRepository.SORT_LOWEND_SHADERS;
                } else if (!ModStoreRepository.TYPE_MOD.equals(initType)) {
                    mActiveSort = ModStoreRepository.SORT_DOWNLOADS;
                }
            }
        }
        mImportLauncher = registerForActivityResult(new ActivityResultContracts.OpenDocument(), uri -> {
            if (uri != null) importLocalContentFile(uri);
        });
    }

    @Override
    public void onViewCreated(@NonNull View view, @Nullable Bundle savedInstanceState) {
        mRoot = view;
        bindViews(view);
        initTargetInstance(null);
        setupRecyclers();
        setupListeners();

        DragonThemeManager.addThemeChangeListener(this);
        applyTheme(DragonThemeManager.getPalette());
        refreshInstanceUI();
        refreshInstalledList();
        refreshSearchHint();
        updateCompatibilityGuard();
        executeSearch(mLastQuery, true);
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        finalizePendingDelete();
        DragonThemeManager.removeThemeChangeListener(this);
    }

    @Override
    public void onDragonThemeChanged(@NonNull DragonThemeManager.Palette palette) {
        if (!isAdded() || getActivity() == null) return;
        getActivity().runOnUiThread(() -> {
            applyTheme(palette);
            if (mStoreAdapter != null) mStoreAdapter.notifyDataSetChanged();
            if (mInstalledAdapter != null) mInstalledAdapter.notifyDataSetChanged();
        });
    }

    private void bindViews(@NonNull View v) {
        mBtnBack = v.findViewById(R.id.btn_mods_back);
        mInstancePill = v.findViewById(R.id.mods_instance_pill);
        mInstanceDot = v.findViewById(R.id.mods_instance_dot);
        mInstancePillText = v.findViewById(R.id.mods_instance_pill_text);
        mSearchBox = v.findViewById(R.id.mods_search_box);
        mSearchInput = v.findViewById(R.id.mods_search_input);
        mBtnClearSearch = v.findViewById(R.id.btn_mods_clear_search);
        mSourceGroup = v.findViewById(R.id.mods_source_group);
        mChipSourceAll = v.findViewById(R.id.chip_source_all);
        mChipSourceMr = v.findViewById(R.id.chip_source_mr);
        mChipSourceCf = v.findViewById(R.id.chip_source_cf);

        mTabTypeMods = v.findViewById(R.id.tab_type_mods);
        mTabTypeShaders = v.findViewById(R.id.tab_type_shaders);
        mTabTypePacks = v.findViewById(R.id.tab_type_resourcepacks);
        mTabTypeModpacks = v.findViewById(R.id.tab_type_modpacks);
        mSegmentedGroup = v.findViewById(R.id.mods_segmented_group);
        mTabStore = v.findViewById(R.id.mods_tab_store);
        mTabInstalled = v.findViewById(R.id.mods_tab_installed);
        mBtnFilterMenu = v.findViewById(R.id.btn_mods_filter_menu);
        mHeaderDivider = v.findViewById(R.id.mods_header_divider);

        mGuardBanner = v.findViewById(R.id.mods_guard_banner);
        mGuardIcon = v.findViewById(R.id.mods_guard_icon);
        mGuardText = v.findViewById(R.id.mods_guard_text);
        mGuardActionBtn = v.findViewById(R.id.mods_guard_action_btn);

        mInstalledToolbar = v.findViewById(R.id.mods_installed_toolbar);
        mBtnCheckUpdates = v.findViewById(R.id.btn_check_updates);
        mBtnUpdateAll = v.findViewById(R.id.btn_update_all);
        mBtnExportList = v.findViewById(R.id.btn_export_list);
        mBtnImportContent = v.findViewById(R.id.btn_import_content);

        mStoreRecycler = v.findViewById(R.id.mods_store_recycler);
        mInstalledRecycler = v.findViewById(R.id.mods_installed_recycler);
        mStateCard = v.findViewById(R.id.mods_state_card);
        mStateMessage = v.findViewById(R.id.mods_state_message);
        mStateActionBtn = v.findViewById(R.id.mods_state_action_btn);

        mUndoBar = v.findViewById(R.id.mods_undo_bar);
        mUndoText = v.findViewById(R.id.mods_undo_text);
        mUndoBtn = v.findViewById(R.id.mods_undo_btn);
    }

    private void initTargetInstance(@Nullable String requestedKey) {
        LauncherProfiles.load();
        String key = requestedKey;
        if (key == null || key.isEmpty()) {
            key = DragonInstanceManager.getCurrentProfileKey();
        }
        MinecraftProfile prof = LauncherProfiles.mainProfileJson.profiles.get(key);
        if (prof == null) {
            prof = LauncherProfiles.getCurrentProfile();
            key = DragonInstanceManager.getCurrentProfileKey();
        }
        mTargetProfileKey = key;
        mTargetProfile = prof;
        DragonInstanceManager.ensureProfileIsolated(key, prof);
        mDetectedMcVersion = DragonInstanceManager.detectMcVersion(prof.lastVersionId);
        mDetectedLoader = DragonInstanceManager.detectLoader(prof.lastVersionId);
        mActiveContentDir = DragonInstanceManager.getContentDir(prof, mActiveContentType);
    }

    private void setupRecyclers() {
        mStoreAdapter = new StoreAdapter();
        GridLayoutManager storeLm = new GridLayoutManager(requireContext(), 2);
        storeLm.setSpanSizeLookup(new GridLayoutManager.SpanSizeLookup() {
            @Override
            public int getSpanSize(int position) {
                int type = mStoreAdapter.getItemViewType(position);
                return type == StoreAdapter.TYPE_FOOTER ? 2 : 1;
            }
        });
        mStoreRecycler.setLayoutManager(storeLm);
        mStoreRecycler.setAdapter(mStoreAdapter);
        mStoreRecycler.setItemAnimator(null);
        mStoreRecycler.addOnScrollListener(new RecyclerView.OnScrollListener() {
            @Override
            public void onScrolled(@NonNull RecyclerView rv, int dx, int dy) {
                if (dy <= 0 || mShowingInstalled || mIsLoadingPage || !mHasMorePages) return;
                int lastVisible = storeLm.findLastVisibleItemPosition();
                int total = mStoreAdapter.getItemCount();
                if (total > 0 && lastVisible >= total - 4) {
                    loadNextStorePage();
                }
            }
        });

        mInstalledAdapter = new InstalledAdapter();
        mInstalledRecycler.setLayoutManager(new GridLayoutManager(requireContext(), 2));
        mInstalledRecycler.setAdapter(mInstalledAdapter);
        mInstalledRecycler.setItemAnimator(null);
    }

    private void setupListeners() {
        mBtnBack.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            if (getActivity() != null) getActivity().onBackPressed();
        });

        mInstancePill.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            showInstancePickerDialog();
        });

        mSearchInput.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
            @Override public void onTextChanged(CharSequence s, int start, int before, int count) {
                mBtnClearSearch.setVisibility(s.length() > 0 ? View.VISIBLE : View.GONE);
                if (mShowingInstalled) {
                    refreshInstalledList();
                }
            }
            @Override public void afterTextChanged(Editable s) {}
        });
        mSearchInput.setOnEditorActionListener((v, actionId, event) -> {
            if (actionId == EditorInfo.IME_ACTION_SEARCH) {
                String q = mSearchInput.getText().toString().trim();
                if (mShowingInstalled) refreshInstalledList();
                else executeSearch(q, true);
                return true;
            }
            return false;
        });
        mBtnClearSearch.setOnClickListener(v -> {
            mSearchInput.setText("");
            if (mShowingInstalled) refreshInstalledList();
            else executeSearch("", true);
        });

        // Source Switcher
        mChipSourceAll.setOnClickListener(v -> switchSource(ModStoreRepository.SOURCE_ALL));
        mChipSourceMr.setOnClickListener(v -> switchSource(ModStoreRepository.SOURCE_MODRINTH));
        mChipSourceCf.setOnClickListener(v -> switchSource(ModStoreRepository.SOURCE_CURSEFORGE));

        // 4 Content Type Tabs
        mTabTypeMods.setOnClickListener(v -> switchContentType(ModStoreRepository.TYPE_MOD));
        mTabTypeShaders.setOnClickListener(v -> switchContentType(ModStoreRepository.TYPE_SHADER));
        mTabTypePacks.setOnClickListener(v -> switchContentType(ModStoreRepository.TYPE_RESOURCEPACK));
        mTabTypeModpacks.setOnClickListener(v -> switchContentType(ModStoreRepository.TYPE_MODPACK));

        // Store vs Installed Switcher
        mTabStore.setOnClickListener(v -> switchInstalledMode(false));
        mTabInstalled.setOnClickListener(v -> switchInstalledMode(true));

        // Filter / Sort Dropdown Menu
        mBtnFilterMenu.setOnClickListener(v -> showFilterSortPopup(v));

        // Installed Toolbar Actions
        mBtnCheckUpdates.setOnClickListener(v -> checkForModUpdates());
        mBtnUpdateAll.setOnClickListener(v -> applyAllModUpdates());
        mBtnExportList.setOnClickListener(v -> exportInstalledList());
        mBtnImportContent.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mImportLauncher.launch(new String[]{"*/*"});
        });

        mUndoBtn.setOnClickListener(v -> undoPendingDelete());
        mStateActionBtn.setOnClickListener(v -> {
            if (ModStoreRepository.SOURCE_CURSEFORGE.equals(mActiveSource) && !ApiConfig.isCurseForgeConfigured()) {
                showCurseForgeKeyDialog();
            } else {
                executeSearch(mLastQuery, true);
            }
        });
    }

    private void showInstancePickerDialog() {
        List<DragonInstanceManager.InstanceSummary> instances = DragonInstanceManager.listInstanceSummaries();
        if (instances.isEmpty()) return;

        String[] items = new String[instances.size()];
        int checked = 0;
        for (int i = 0; i < instances.size(); i++) {
            DragonInstanceManager.InstanceSummary s = instances.get(i);
            String loaderDisp = DragonInstanceManager.detectLoaderDisplay(s.versionId);
            String meta = getString(R.string.dragon_store_instance_meta_fmt,
                    BiDiUtils.ltr(loaderDisp), BiDiUtils.ltr(s.mcVersion), s.modsCount, s.shadersCount);
            items[i] = BiDiUtils.isolate(s.displayName + "\n" + meta);
            if (s.key.equals(mTargetProfileKey)) checked = i;
        }

        new AlertDialog.Builder(requireContext())
                .setTitle(R.string.dragon_store_pick_instance_title)
                .setSingleChoiceItems(items, checked, (dlg, which) -> {
                    DragonInstanceManager.InstanceSummary chosen = instances.get(which);
                    // Persist chosen profile as active so everything stays consistent
                    if (LauncherPreferences.DEFAULT_PREF != null) {
                        LauncherPreferences.DEFAULT_PREF.edit()
                                .putString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, chosen.key)
                                .commit();
                    }
                    mAvailableUpdates.clear();
                    mBtnUpdateAll.setVisibility(View.GONE);
                    initTargetInstance(chosen.key);
                    refreshInstanceUI();
                    refreshInstalledList();
                    updateCompatibilityGuard();
                    if (!mShowingInstalled) {
                        executeSearch(mSearchInput.getText().toString().trim(), true);
                    }
                    dlg.dismiss();
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private void switchSource(@NonNull String src) {
        if (mActiveSource.equals(src)) return;
        mActiveSource = src;
        applyTheme(DragonThemeManager.getPalette());
        if (!mShowingInstalled) executeSearch(mSearchInput.getText().toString().trim(), true);
    }

    private void switchContentType(@NonNull String type) {
        if (mActiveContentType.equals(type)) return;
        mActiveContentType = type;
        if (ModStoreRepository.TYPE_SHADER.equals(type)) {
            mActiveSort = ModStoreRepository.SORT_LOWEND_SHADERS;
        } else if (ModStoreRepository.TYPE_MOD.equals(type)) {
            mActiveSort = ModStoreRepository.SORT_FPS;
        } else {
            mActiveSort = ModStoreRepository.SORT_DOWNLOADS;
        }
        mActiveContentDir = DragonInstanceManager.getContentDir(mTargetProfile, mActiveContentType);
        mAvailableUpdates.clear();
        mBtnUpdateAll.setVisibility(View.GONE);
        refreshSearchHint();
        applyTheme(DragonThemeManager.getPalette());
        refreshInstalledList();
        updateCompatibilityGuard();
        if (!mShowingInstalled) executeSearch(mSearchInput.getText().toString().trim(), true);
    }

    private void switchInstalledMode(boolean showInstalled) {
        mShowingInstalled = showInstalled;
        refreshSearchHint();
        applyTheme(DragonThemeManager.getPalette());
        if (showInstalled) {
            mStoreRecycler.setVisibility(View.GONE);
            mInstalledRecycler.setVisibility(View.VISIBLE);
            mInstalledToolbar.setVisibility(View.VISIBLE);
            mBtnCheckUpdates.setVisibility(ModStoreRepository.TYPE_MOD.equals(mActiveContentType) ? View.VISIBLE : View.GONE);
            refreshInstalledList();
        } else {
            mInstalledToolbar.setVisibility(View.GONE);
            mInstalledRecycler.setVisibility(View.GONE);
            mStoreRecycler.setVisibility(View.VISIBLE);
            if (mAccumulatedStoreItems.isEmpty()) {
                executeSearch(mSearchInput.getText().toString().trim(), true);
            } else {
                hideStateCard();
            }
        }
    }

    private void showFilterSortPopup(@NonNull View anchor) {
        PopupMenu menu = new PopupMenu(requireContext(), anchor);
        if (ModStoreRepository.TYPE_MOD.equals(mActiveContentType)) {
            menu.getMenu().add(0, 1, 0, R.string.dragon_store_sort_fps);
        } else if (ModStoreRepository.TYPE_SHADER.equals(mActiveContentType)) {
            menu.getMenu().add(0, 4, 0, R.string.dragon_store_sort_lowend_shaders);
        }
        menu.getMenu().add(0, 2, 1, R.string.dragon_store_sort_downloads);
        menu.getMenu().add(0, 3, 2, R.string.dragon_store_sort_newest);
        if (!ModStoreRepository.TYPE_MODPACK.equals(mActiveContentType)) {
            menu.getMenu().add(1, 5, 3, mFilterByActiveVersion
                    ? R.string.dragon_store_toggle_all_ver
                    : R.string.dragon_store_toggle_active_ver);
        }
        menu.setOnMenuItemClickListener(mi -> {
            switch (mi.getItemId()) {
                case 1: mActiveSort = ModStoreRepository.SORT_FPS; break;
                case 2: mActiveSort = ModStoreRepository.SORT_DOWNLOADS; break;
                case 3: mActiveSort = ModStoreRepository.SORT_NEWEST; break;
                case 4: mActiveSort = ModStoreRepository.SORT_LOWEND_SHADERS; break;
                case 5: mFilterByActiveVersion = !mFilterByActiveVersion; break;
            }
            if (!mShowingInstalled) executeSearch(mSearchInput.getText().toString().trim(), true);
            return true;
        });
        menu.show();
    }

    private void refreshInstanceUI() {
        if (!isAdded() || mTargetProfile == null) return;
        String loaderDisp = DragonInstanceManager.detectLoaderDisplay(mTargetProfile.lastVersionId);
        int dotColor;
        switch (mDetectedLoader) {
            case "fabric": dotColor = Color.parseColor("#10B981"); break;
            case "forge":
            case "neoforge": dotColor = Color.parseColor("#F59E0B"); break;
            case "quilt": dotColor = Color.parseColor("#A855F7"); break;
            case "optifine": dotColor = Color.parseColor("#22D3EE"); break;
            default: dotColor = Color.parseColor("#94A3B8"); break;
        }
        mInstanceDot.setBackground(DragonUiUtils.makeSwatchCircle(requireContext(), dotColor, Color.TRANSPARENT));
        String shortLabel = loaderDisp + " " + mDetectedMcVersion;
        mInstancePillText.setText(BiDiUtils.isolate(getString(R.string.dragon_store_target_fmt, BiDiUtils.ltr(shortLabel))));
    }

    private void refreshSearchHint() {
        if (mShowingInstalled) {
            mSearchInput.setHint(R.string.dragon_store_search_installed);
            return;
        }
        int hintRes;
        if (ModStoreRepository.TYPE_SHADER.equals(mActiveContentType)) hintRes = R.string.dragon_store_search_shaders;
        else if (ModStoreRepository.TYPE_RESOURCEPACK.equals(mActiveContentType)) hintRes = R.string.dragon_store_search_packs;
        else if (ModStoreRepository.TYPE_MODPACK.equals(mActiveContentType)) hintRes = R.string.dragon_store_search_modpacks;
        else hintRes = R.string.dragon_store_search_mods;
        mSearchInput.setHint(hintRes);
    }

    private void updateCompatibilityGuard() {
        if (!isAdded() || mTargetProfile == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();

        if (ModStoreRepository.TYPE_MOD.equals(mActiveContentType) && "vanilla".equals(mDetectedLoader)) {
            mGuardBanner.setVisibility(View.VISIBLE);
            mGuardBanner.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(),
                    Color.argb(38, 245, 158, 11), Color.argb(120, 245, 158, 11), 10f));
            mGuardIcon.setImageTintList(ColorStateList.valueOf(Color.parseColor("#F59E0B")));
            mGuardText.setTextColor(Color.parseColor("#F59E0B"));
            mGuardText.setText(BiDiUtils.isolate(getString(R.string.dragon_store_vanilla_guard)));
            mGuardActionBtn.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_install_fabric_btn)));
            mGuardActionBtn.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.parseColor("#F59E0B"), Color.TRANSPARENT));
            mGuardActionBtn.setTextColor(Color.parseColor("#0B0F17"));
            mGuardActionBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                Tools.swapFragment(requireActivity(), FabricInstallFragment.class, FabricInstallFragment.TAG, null);
            });
            return;
        }

        if (ModStoreRepository.TYPE_SHADER.equals(mActiveContentType)
                && !DragonInstanceManager.hasShaderLoader(mTargetProfile)) {
            boolean isForge = "forge".equals(mDetectedLoader) || "neoforge".equals(mDetectedLoader);
            mGuardBanner.setVisibility(View.VISIBLE);
            mGuardBanner.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(),
                    Color.argb(34, 34, 211, 238), Color.argb(110, 34, 211, 238), 10f));
            mGuardIcon.setImageTintList(ColorStateList.valueOf(p.accent));
            mGuardText.setTextColor(p.textPrimary);
            mGuardText.setText(BiDiUtils.isolate(getString(isForge
                    ? R.string.dragon_store_shader_guard_forge
                    : R.string.dragon_store_shader_guard)));
            mGuardActionBtn.setText(BiDiUtils.isolate(getString(isForge
                    ? R.string.dragon_store_install_oculus_btn
                    : R.string.dragon_store_install_iris_btn)));
            mGuardActionBtn.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 999f));
            mGuardActionBtn.setTextColor(p.onAccent);
            mGuardActionBtn.setOnClickListener(v -> installShaderLoaderStackNow());
            return;
        }

        mGuardBanner.setVisibility(View.GONE);
    }

    private void installShaderLoaderStackNow() {
        if ("vanilla".equals(mDetectedLoader)) {
            Tools.swapFragment(requireActivity(), FabricInstallFragment.class, FabricInstallFragment.TAG, null);
            return;
        }
        String label = ("forge".equals(mDetectedLoader) || "neoforge".equals(mDetectedLoader)) ? "Oculus + Embeddium" : "Iris + Sodium";
        Toast.makeText(requireContext(), BiDiUtils.isolate(getString(R.string.dragon_store_installing_item_fmt, BiDiUtils.ltr(label))), Toast.LENGTH_SHORT).show();
        File modsDir = DragonInstanceManager.getContentDir(mTargetProfile, ModStoreRepository.TYPE_MOD);
        sExecutorService.execute(() -> {
            try {
                List<String> installed = ModStoreRepository.installShaderLoaderStack(mDetectedMcVersion, mDetectedLoader, modsDir, null);
                Tools.runOnUiThread(() -> {
                    if (!isAdded()) return;
                    Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                            R.string.dragon_mods_installed_with_deps_toast, BiDiUtils.ltr(label), installed.size())),
                            Toast.LENGTH_LONG).show();
                    updateCompatibilityGuard();
                });
            } catch (IOException e) {
                Tools.runOnUiThread(() -> {
                    if (!isAdded()) return;
                    Toast.makeText(requireContext(), BiDiUtils.isolate(getString(R.string.dragon_mods_error_fmt, e.getMessage())), Toast.LENGTH_LONG).show();
                });
            }
        });
    }

    private void executeSearch(@NonNull String query, boolean reset) {
        if (reset) {
            mSearchGeneration++;
            mLastQuery = query;
            mCurrentPage = 0;
            mTotalHits = 0;
            mHasMorePages = true;
            mAccumulatedStoreItems.clear();
            mLoadedKeys.clear();
            mStoreAdapter.showSkeleton();
            hideStateCard();
        }
        fetchPage(mSearchGeneration, mCurrentPage, reset);
    }

    private void loadNextStorePage() {
        if (mIsLoadingPage || !mHasMorePages) return;
        mCurrentPage++;
        mStoreAdapter.setFooterLoading(true);
        fetchPage(mSearchGeneration, mCurrentPage, false);
    }

    private void fetchPage(int gen, int pageIdx, boolean isReset) {
        mIsLoadingPage = true;
        final String source = mActiveSource;
        final String contentType = mActiveContentType;
        final String sortMode = mActiveSort;
        final String query = mLastQuery;
        final String mcVer = mDetectedMcVersion;
        final String loader = mDetectedLoader;
        final boolean filterByVer = mFilterByActiveVersion && !ModStoreRepository.TYPE_MODPACK.equals(contentType);

        sExecutorService.execute(() -> {
            try {
                ModStoreRepository.SearchPage page = ModStoreRepository.search(
                        source, contentType, query, sortMode, mcVer, loader, filterByVer, pageIdx);
                Tools.runOnUiThread(() -> {
                    if (!isAdded() || gen != mSearchGeneration) return;
                    mIsLoadingPage = false;

                    if (page.curseForgeKeyMissing && ModStoreRepository.SOURCE_CURSEFORGE.equals(source)) {
                        mStoreAdapter.clearAll();
                        showStateCard(getString(R.string.dragon_cf_key_missing_msg),
                                getString(R.string.dragon_cf_enter_key_btn));
                        return;
                    }

                    for (ModStoreRepository.StoreModItem item : page.items) {
                        if (mLoadedKeys.add(item.uniqueKey())) {
                            mAccumulatedStoreItems.add(item);
                        }
                    }
                    mTotalHits = Math.max(mTotalHits, page.totalHits);
                    mHasMorePages = page.hasMore;

                    if (mAccumulatedStoreItems.isEmpty()) {
                        mStoreAdapter.clearAll();
                        showStateCard(getString(R.string.dragon_mods_no_results), getString(R.string.dragon_mods_retry_btn));
                    } else {
                        hideStateCard();
                        mStoreAdapter.submitData(new ArrayList<>(mAccumulatedStoreItems), false, mHasMorePages, mTotalHits);
                    }
                });
            } catch (IOException e) {
                Tools.runOnUiThread(() -> {
                    if (!isAdded() || gen != mSearchGeneration) return;
                    mIsLoadingPage = false;
                    if (isReset) {
                        mStoreAdapter.clearAll();
                        showStateCard(getString(R.string.dragon_mods_error_fmt, e.getMessage()),
                                getString(R.string.dragon_mods_retry_btn));
                    } else {
                        mStoreAdapter.setFooterLoading(false);
                        Toast.makeText(requireContext(), R.string.dragon_mods_load_more_error, Toast.LENGTH_SHORT).show();
                    }
                });
            }
        });
    }

    private void installStoreItem(@NonNull ModStoreRepository.StoreModItem item, @Nullable JsonObject preselectedVer) {
        if (ModStoreRepository.TYPE_MODPACK.equals(item.contentType)) {
            final Context appCtx = requireContext().getApplicationContext();
            Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                    R.string.dragon_store_modpack_progress_fmt, BiDiUtils.ltr(item.title))), Toast.LENGTH_LONG).show();
            sExecutorService.execute(() -> {
                try {
                    ModStoreRepository.installModpackAsNewInstance(appCtx, item);
                    Tools.runOnUiThread(() -> {
                        if (!isAdded()) return;
                        Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                                R.string.dragon_store_modpack_created_toast, BiDiUtils.ltr(item.title))), Toast.LENGTH_LONG).show();
                    });
                } catch (Throwable e) {
                    Tools.runOnUiThread(() -> {
                        if (!isAdded()) return;
                        Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                                R.string.dragon_mods_error_fmt, e.getMessage())), Toast.LENGTH_LONG).show();
                    });
                }
            });
            return;
        }

        String key = item.uniqueKey();
        if (mInstallingKeys.contains(key)) return;
        mInstallingKeys.add(key);
        mStoreAdapter.notifyDataSetChanged();

        final File targetDir = DragonInstanceManager.getContentDir(mTargetProfile, item.contentType);
        final String mcVer = mDetectedMcVersion;
        final String loader = mDetectedLoader;
        Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                R.string.dragon_store_installing_item_fmt, BiDiUtils.ltr(item.title))), Toast.LENGTH_SHORT).show();

        sExecutorService.execute(() -> {
            try {
                ModStoreRepository.InstallResult res = ModStoreRepository.installItem(
                        item, preselectedVer, mcVer, loader, targetDir,
                        (primary, count, depNames) -> Tools.runOnUiThread(() -> {
                            if (!isAdded()) return;
                            Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                                    R.string.dragon_store_installing_deps_fmt,
                                    BiDiUtils.ltr(primary), count, BiDiUtils.ltr(String.join("، ", depNames)))),
                                    Toast.LENGTH_SHORT).show();
                        }));
                Tools.runOnUiThread(() -> {
                    mInstallingKeys.remove(key);
                    if (!isAdded()) return;
                    if (res.dependenciesInstalled > 0) {
                        Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                                R.string.dragon_mods_installed_with_deps_toast,
                                BiDiUtils.ltr(item.title), res.dependenciesInstalled)), Toast.LENGTH_LONG).show();
                    } else {
                        Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                                R.string.dragon_mods_installed_toast, BiDiUtils.ltr(item.title))), Toast.LENGTH_SHORT).show();
                    }
                    refreshInstalledList();
                    updateCompatibilityGuard();
                    mStoreAdapter.notifyDataSetChanged();
                });
            } catch (IOException e) {
                Tools.runOnUiThread(() -> {
                    mInstallingKeys.remove(key);
                    if (!isAdded()) return;
                    Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                            R.string.dragon_mods_error_fmt, e.getMessage())), Toast.LENGTH_LONG).show();
                    mStoreAdapter.notifyDataSetChanged();
                });
            }
        });
    }

    private void refreshInstalledList() {
        if (!isAdded() || mTargetProfile == null) return;
        mActiveContentDir = DragonInstanceManager.getContentDir(mTargetProfile, mActiveContentType);
        mInstalledSlugsAndFiles.clear();
        String baseExt = ModStoreRepository.TYPE_MOD.equals(mActiveContentType) ? ".jar" : ".zip";
        String disabledExt = baseExt + ".disabled";
        String filterQuery = mShowingInstalled ? mSearchInput.getText().toString().trim().toLowerCase(Locale.US) : "";

        List<InstalledEntry> entries = new ArrayList<>();
        File[] files = mActiveContentDir.listFiles();
        int totalCount = 0;
        if (files != null) {
            Arrays.sort(files, (a, b) -> a.getName().compareToIgnoreCase(b.getName()));
            for (File f : files) {
                if (!f.isFile()) continue;
                String name = f.getName();
                String lower = name.toLowerCase(Locale.US);
                boolean enabled = lower.endsWith(baseExt);
                boolean disabled = lower.endsWith(disabledExt);
                if (!enabled && !disabled) continue;

                totalCount++;
                String norm = lower.replace(".disabled", "").replace(baseExt, "").replaceAll("[^a-z0-9]", "");
                mInstalledSlugsAndFiles.add(norm);
                if (!filterQuery.isEmpty() && !lower.contains(filterQuery)) continue;

                ModStoreRepository.UpdateCandidate upd = mAvailableUpdates.get(name);
                entries.add(new InstalledEntry(f, name, f.length(), enabled, upd != null ? upd.newVersionNumber : null));
            }
        }
        mInstalledCount = totalCount;
        mTabInstalled.setText(BiDiUtils.isolate(String.format(Locale.US,
                getString(R.string.dragon_store_tab_installed_fmt), mInstalledCount)));

        if (mInstalledAdapter != null) mInstalledAdapter.submitList(entries);

        if (mShowingInstalled) {
            if (entries.isEmpty()) {
                int emptyRes = ModStoreRepository.TYPE_SHADER.equals(mActiveContentType)
                        ? R.string.dragon_store_empty_shaders
                        : (ModStoreRepository.TYPE_RESOURCEPACK.equals(mActiveContentType)
                        ? R.string.dragon_store_empty_packs
                        : R.string.dragon_mods_empty);
                showStateCard(getString(emptyRes), null);
            } else {
                hideStateCard();
            }
        }
    }

    private void checkForModUpdates() {
        if (!ModStoreRepository.TYPE_MOD.equals(mActiveContentType)) return;
        DragonUiUtils.hapticTap(mBtnCheckUpdates);
        mBtnCheckUpdates.setText(R.string.dragon_store_checking_updates);
        final File modsDir = DragonInstanceManager.getContentDir(mTargetProfile, ModStoreRepository.TYPE_MOD);
        final String mcVer = mDetectedMcVersion;
        final String loader = mDetectedLoader;
        sExecutorService.execute(() -> {
            try {
                Map<String, ModStoreRepository.UpdateCandidate> updates =
                        ModStoreRepository.checkModrinthUpdates(modsDir, mcVer, loader);
                Tools.runOnUiThread(() -> {
                    if (!isAdded()) return;
                    mBtnCheckUpdates.setText(R.string.dragon_store_check_updates_btn);
                    mAvailableUpdates.clear();
                    mAvailableUpdates.putAll(updates);
                    if (updates.isEmpty()) {
                        mBtnUpdateAll.setVisibility(View.GONE);
                        Toast.makeText(requireContext(), R.string.dragon_store_no_updates, Toast.LENGTH_SHORT).show();
                    } else {
                        mBtnUpdateAll.setVisibility(View.VISIBLE);
                        mBtnUpdateAll.setText(BiDiUtils.isolate(getString(R.string.dragon_store_update_all_btn, updates.size())));
                        Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                                R.string.dragon_store_updates_found_fmt, updates.size())), Toast.LENGTH_SHORT).show();
                    }
                    refreshInstalledList();
                });
            } catch (IOException e) {
                Tools.runOnUiThread(() -> {
                    if (!isAdded()) return;
                    mBtnCheckUpdates.setText(R.string.dragon_store_check_updates_btn);
                    Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                            R.string.dragon_mods_error_fmt, e.getMessage())), Toast.LENGTH_LONG).show();
                });
            }
        });
    }

    private void applyAllModUpdates() {
        if (mAvailableUpdates.isEmpty()) return;
        final List<ModStoreRepository.UpdateCandidate> jobs = new ArrayList<>(mAvailableUpdates.values());
        final File modsDir = DragonInstanceManager.getContentDir(mTargetProfile, ModStoreRepository.TYPE_MOD);
        mBtnUpdateAll.setEnabled(false);
        sExecutorService.execute(() -> {
            int updated = 0;
            for (ModStoreRepository.UpdateCandidate cand : jobs) {
                try {
                    ModStoreRepository.applyModUpdate(modsDir, cand);
                    updated++;
                } catch (IOException e) {
                    Log.w(TAG, "Failed updating " + cand.localFileName, e);
                }
            }
            final int done = updated;
            Tools.runOnUiThread(() -> {
                if (!isAdded()) return;
                mBtnUpdateAll.setEnabled(true);
                mBtnUpdateAll.setVisibility(View.GONE);
                mAvailableUpdates.clear();
                Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                        R.string.dragon_store_updates_done_toast, done)), Toast.LENGTH_LONG).show();
                refreshInstalledList();
            });
        });
    }

    private void exportInstalledList() {
        if (mActiveContentDir == null || !mActiveContentDir.isDirectory()) return;
        File[] files = mActiveContentDir.listFiles();
        StringBuilder sb = new StringBuilder();
        sb.append("DragonLauncher — ")
                .append(mTargetProfile != null ? mTargetProfile.name : "Instance")
                .append(" (").append(DragonInstanceManager.detectLoaderDisplay(mTargetProfile.lastVersionId))
                .append(" ").append(mDetectedMcVersion).append(")\n");
        int count = 0;
        if (files != null) {
            Arrays.sort(files, (a, b) -> a.getName().compareToIgnoreCase(b.getName()));
            for (File f : files) {
                if (!f.isFile()) continue;
                String n = f.getName();
                if (n.endsWith(".jar") || n.endsWith(".jar.disabled") || n.endsWith(".zip") || n.endsWith(".zip.disabled")) {
                    count++;
                    sb.append(count).append(". ").append(n).append("\n");
                }
            }
        }
        ClipboardManager cm = (ClipboardManager) requireContext().getSystemService(Context.CLIPBOARD_SERVICE);
        if (cm != null) {
            cm.setPrimaryClip(ClipData.newPlainText("DragonModsList", sb.toString()));
            Toast.makeText(requireContext(), BiDiUtils.isolate(getString(R.string.dragon_store_exported_toast, count)), Toast.LENGTH_SHORT).show();
        }
    }

    private void importLocalContentFile(@NonNull Uri uri) {
        String name = queryFileName(uri);
        if (name == null || name.isEmpty()) {
            name = ModStoreRepository.TYPE_MOD.equals(mActiveContentType) ? "imported_mod.jar" : "imported_pack.zip";
        }
        File target = new File(mActiveContentDir, name);
        try (InputStream in = requireContext().getContentResolver().openInputStream(uri);
             FileOutputStream out = new FileOutputStream(target)) {
            if (in == null) throw new IOException("Cannot read selected file");
            byte[] buf = new byte[16384];
            int n;
            while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
            Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                    R.string.dragon_mods_installed_toast, BiDiUtils.ltr(name))), Toast.LENGTH_SHORT).show();
            refreshInstalledList();
            updateCompatibilityGuard();
        } catch (IOException e) {
            Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                    R.string.dragon_mods_error_fmt, e.getMessage())), Toast.LENGTH_LONG).show();
        }
    }

    @Nullable
    private String queryFileName(@NonNull Uri uri) {
        try (Cursor c = requireContext().getContentResolver().query(uri, null, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) return c.getString(idx);
            }
        } catch (Throwable ignored) {}
        return null;
    }

    private void softDeleteWithUndo(@NonNull File file) {
        finalizePendingDelete();
        File trashDir = new File(requireContext().getCacheDir(), "dragon_trash");
        if (!trashDir.exists()) trashDir.mkdirs();
        File backup = new File(trashDir, file.getName() + ".bak");
        if (file.renameTo(backup)) {
            mPendingDeletedOriginal = file;
            mPendingDeletedBackup = backup;
            mUndoText.setText(BiDiUtils.isolate(getString(R.string.dragon_store_deleted_undo, BiDiUtils.ltr(file.getName()))));
            mUndoBar.setVisibility(View.VISIBLE);
            mUndoHandler.removeCallbacks(mFinalizeDeleteRunnable);
            mUndoHandler.postDelayed(mFinalizeDeleteRunnable, 5000L);
            refreshInstalledList();
            updateCompatibilityGuard();
        }
    }

    private void undoPendingDelete() {
        mUndoHandler.removeCallbacks(mFinalizeDeleteRunnable);
        if (mPendingDeletedBackup != null && mPendingDeletedOriginal != null && mPendingDeletedBackup.exists()) {
            mPendingDeletedBackup.renameTo(mPendingDeletedOriginal);
        }
        mPendingDeletedBackup = null;
        mPendingDeletedOriginal = null;
        if (mUndoBar != null) mUndoBar.setVisibility(View.GONE);
        refreshInstalledList();
        updateCompatibilityGuard();
    }

    private void finalizePendingDelete() {
        mUndoHandler.removeCallbacks(mFinalizeDeleteRunnable);
        if (mPendingDeletedBackup != null && mPendingDeletedBackup.exists()) {
            mPendingDeletedBackup.delete();
        }
        mPendingDeletedBackup = null;
        mPendingDeletedOriginal = null;
        if (mUndoBar != null) mUndoBar.setVisibility(View.GONE);
    }

    private void showCurseForgeKeyDialog() {
        EditText input = new EditText(requireContext());
        input.setSingleLine(true);
        input.setText(ApiConfig.isCurseForgeConfigured() ? ApiConfig.getCurseForgeApiKey() : "");
        input.setHint("$2a$10$...");
        new AlertDialog.Builder(requireContext())
                .setTitle(R.string.dragon_cf_key_dialog_title)
                .setMessage(BiDiUtils.isolate(getString(R.string.dragon_cf_key_dialog_msg)))
                .setView(input)
                .setPositiveButton(android.R.string.ok, (d, w) -> {
                    ApiConfig.setCustomCurseForgeApiKey(input.getText().toString());
                    executeSearch(mSearchInput.getText().toString().trim(), true);
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private boolean isItemAlreadyInstalled(@NonNull ModStoreRepository.StoreModItem item) {
        String normSlug = item.slug.toLowerCase(Locale.US).replaceAll("[^a-z0-9]", "");
        if (normSlug.length() < 3) return false;
        for (String existing : mInstalledSlugsAndFiles) {
            if (existing.contains(normSlug)) return true;
        }
        return false;
    }

    private void showStateCard(@NonNull String message, @Nullable String actionLabel) {
        mStateCard.setVisibility(View.VISIBLE);
        mStateMessage.setText(BiDiUtils.isolate(message));
        if (actionLabel != null) {
            mStateActionBtn.setVisibility(View.VISIBLE);
            mStateActionBtn.setText(actionLabel);
        } else {
            mStateActionBtn.setVisibility(View.GONE);
        }
    }

    private void hideStateCard() {
        if (mStateCard != null) mStateCard.setVisibility(View.GONE);
    }

    private void applyTheme(@NonNull DragonThemeManager.Palette p) {
        if (!isAdded() || getContext() == null) return;
        mRoot.setBackgroundColor(p.surface0);
        mInstancePill.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));
        mSearchBox.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairline, 999f));
        mSourceGroup.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface1, p.hairline));
        mSegmentedGroup.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface1, p.hairline));
        mBtnFilterMenu.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));
        mBtnFilterMenu.setTextColor(p.textPrimary);
        mHeaderDivider.setBackgroundColor(p.hairlineSoft);
        mStateCard.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        mStateActionBtn.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 999f));
        mStateActionBtn.setTextColor(p.onAccent);
        mBtnUpdateAll.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 999f));
        mBtnUpdateAll.setTextColor(p.onAccent);
        mUndoBar.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), Color.parseColor("#CC0A0F1A"), p.accent, 999f));

        stylePill(mChipSourceAll, ModStoreRepository.SOURCE_ALL.equals(mActiveSource), p);
        stylePill(mChipSourceMr, ModStoreRepository.SOURCE_MODRINTH.equals(mActiveSource), p);
        stylePill(mChipSourceCf, ModStoreRepository.SOURCE_CURSEFORGE.equals(mActiveSource), p);

        styleTabChip(mTabTypeMods, ModStoreRepository.TYPE_MOD.equals(mActiveContentType), p);
        styleTabChip(mTabTypeShaders, ModStoreRepository.TYPE_SHADER.equals(mActiveContentType), p);
        styleTabChip(mTabTypePacks, ModStoreRepository.TYPE_RESOURCEPACK.equals(mActiveContentType), p);
        styleTabChip(mTabTypeModpacks, ModStoreRepository.TYPE_MODPACK.equals(mActiveContentType), p);

        stylePill(mTabStore, !mShowingInstalled, p);
        stylePill(mTabInstalled, mShowingInstalled, p);
    }

    private void stylePill(@NonNull TextView tv, boolean active, @NonNull DragonThemeManager.Palette p) {
        if (active) {
            tv.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, p.accent));
            tv.setTextColor(p.accent);
        } else {
            tv.setBackground(null);
            tv.setTextColor(p.textSecondary);
        }
    }

    private void styleTabChip(@NonNull TextView tv, boolean active, @NonNull DragonThemeManager.Palette p) {
        if (active) {
            tv.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, p.accent));
            tv.setTextColor(p.accent);
        } else {
            tv.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface1, p.hairline));
            tv.setTextColor(p.textSecondary);
        }
    }

    // ==================== STORE ADAPTER (2-COL GRID + INFINITE FOOTER + SKELETON) ====================
    private class StoreAdapter extends RecyclerView.Adapter<RecyclerView.ViewHolder> {
        static final int TYPE_SKELETON = 0;
        static final int TYPE_ITEM = 1;
        static final int TYPE_FOOTER = 2;

        private final List<ModStoreRepository.StoreModItem> mData = new ArrayList<>();
        private boolean mSkeleton = false;
        private boolean mShowFooter = false;
        private boolean mFooterLoading = false;
        private int mTotal = 0;

        void showSkeleton() {
            mSkeleton = true;
            mShowFooter = false;
            mData.clear();
            notifyDataSetChanged();
        }

        void clearAll() {
            mSkeleton = false;
            mShowFooter = false;
            mData.clear();
            notifyDataSetChanged();
        }

        void submitData(@NonNull List<ModStoreRepository.StoreModItem> items, boolean loadingFooter, boolean hasMore, int total) {
            mSkeleton = false;
            mData.clear();
            mData.addAll(items);
            mFooterLoading = loadingFooter;
            mShowFooter = hasMore || loadingFooter || !items.isEmpty();
            mTotal = total;
            notifyDataSetChanged();
        }

        void setFooterLoading(boolean loading) {
            mFooterLoading = loading;
            if (mShowFooter && !mSkeleton) {
                notifyItemChanged(mData.size());
            }
        }

        @Override
        public int getItemViewType(int position) {
            if (mSkeleton) return TYPE_SKELETON;
            if (position >= mData.size()) return TYPE_FOOTER;
            return TYPE_ITEM;
        }

        @Override
        public int getItemCount() {
            if (mSkeleton) return 6;
            return mData.size() + (mShowFooter ? 1 : 0);
        }

        @NonNull
        @Override
        public RecyclerView.ViewHolder onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
            LayoutInflater inf = LayoutInflater.from(parent.getContext());
            if (viewType == TYPE_SKELETON) {
                return new SkeletonVH(inf.inflate(R.layout.item_dragon_mod_skeleton, parent, false));
            }
            if (viewType == TYPE_FOOTER) {
                return new FooterVH(inf.inflate(R.layout.item_dragon_mod_footer, parent, false));
            }
            return new StoreItemVH(inf.inflate(R.layout.item_dragon_mod_store, parent, false));
        }

        @Override
        public void onBindViewHolder(@NonNull RecyclerView.ViewHolder holder, int position) {
            DragonThemeManager.Palette p = DragonThemeManager.getPalette();
            if (holder instanceof SkeletonVH) {
                ((SkeletonVH) holder).card.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 12f));
                return;
            }
            if (holder instanceof FooterVH) {
                FooterVH f = (FooterVH) holder;
                f.spinner.setVisibility(mFooterLoading ? View.VISIBLE : View.GONE);
                f.counter.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_pagination_count,
                        BiDiUtils.formatNumber(mData.size()), BiDiUtils.formatNumber(Math.max(mData.size(), mTotal)))));
                f.loadMoreBtn.setVisibility(mHasMorePages && !mFooterLoading ? View.VISIBLE : View.GONE);
                f.loadMoreBtn.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 999f));
                f.loadMoreBtn.setTextColor(p.accent);
                f.loadMoreBtn.setOnClickListener(v -> loadNextStorePage());
                return;
            }

            ModStoreRepository.StoreModItem item = mData.get(position);
            StoreItemVH vh = (StoreItemVH) holder;
            vh.card.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface1, p.hairline, 12f));

            final int rPx = DragonUiUtils.dp(requireContext(), 10f);
            vh.icon.setOutlineProvider(new ViewOutlineProvider() {
                @Override
                public void getOutline(View v, Outline outline) {
                    outline.setRoundRect(0, 0, v.getWidth(), v.getHeight(), rPx);
                }
            });
            vh.icon.setClipToOutline(true);
            DragonModIconLoader.getInstance(requireContext()).loadIcon(item.iconUrl, vh.icon);

            boolean isCf = ModStoreRepository.BADGE_CF.equals(item.source);
            vh.sourceBadge.setText(item.source);
            if (isCf) {
                vh.sourceBadge.setTextColor(Color.parseColor("#F97316"));
                vh.sourceBadge.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(40, 249, 115, 22), Color.TRANSPARENT));
            } else {
                vh.sourceBadge.setTextColor(Color.parseColor("#10B981"));
                vh.sourceBadge.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(40, 16, 185, 129), Color.TRANSPARENT));
            }

            vh.title.setText(item.title);
            vh.desc.setText(item.description);
            vh.downloads.setText(BiDiUtils.formatCompactDownloads(item.downloads) + " ↓");
            DragonUiUtils.applyTabularNumbers(vh.downloads);

            if (item.heavyShader) {
                vh.heavyBadge.setVisibility(View.VISIBLE);
                vh.heavyBadge.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(40, 245, 158, 11), Color.TRANSPARENT));
            } else {
                vh.heavyBadge.setVisibility(View.GONE);
            }

            boolean installed = isItemAlreadyInstalled(item);
            boolean installing = mInstallingKeys.contains(item.uniqueKey());
            if (installing) {
                vh.installBtn.setText("…");
                vh.installBtn.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 9f));
                vh.installBtn.setTextColor(p.accent);
            } else if (installed && !ModStoreRepository.TYPE_MODPACK.equals(item.contentType)) {
                vh.installBtn.setText(R.string.dragon_mods_installed_ok);
                vh.installBtn.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 9f));
                vh.installBtn.setTextColor(Color.parseColor("#10B981"));
            } else {
                vh.installBtn.setText(R.string.dragon_mods_install_btn);
                vh.installBtn.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 9f));
                vh.installBtn.setTextColor(p.onAccent);
            }

            vh.card.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                DragonContentDetailsDialog.show(requireActivity(), item, mDetectedMcVersion, mDetectedLoader,
                        installed, (it, chosenVer) -> installStoreItem(it, chosenVer));
            });
            vh.installBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                installStoreItem(item, null);
            });
        }
    }

    private static class SkeletonVH extends RecyclerView.ViewHolder {
        final View card;
        SkeletonVH(@NonNull View v) {
            super(v);
            card = v.findViewById(R.id.skel_card);
        }
    }

    private static class FooterVH extends RecyclerView.ViewHolder {
        final ProgressBar spinner;
        final TextView counter, loadMoreBtn;
        FooterVH(@NonNull View v) {
            super(v);
            spinner = v.findViewById(R.id.mods_footer_spinner);
            counter = v.findViewById(R.id.mods_footer_counter);
            loadMoreBtn = v.findViewById(R.id.mods_footer_load_more_btn);
        }
    }

    private static class StoreItemVH extends RecyclerView.ViewHolder {
        final View card;
        final ImageView icon;
        final TextView sourceBadge, title, desc, downloads, heavyBadge, installBtn;
        StoreItemVH(@NonNull View v) {
            super(v);
            card = v.findViewById(R.id.mod_store_card);
            icon = v.findViewById(R.id.mod_store_icon);
            sourceBadge = v.findViewById(R.id.mod_store_source_badge);
            title = v.findViewById(R.id.mod_store_title);
            desc = v.findViewById(R.id.mod_store_desc);
            downloads = v.findViewById(R.id.mod_store_downloads);
            heavyBadge = v.findViewById(R.id.mod_store_heavy_badge);
            installBtn = v.findViewById(R.id.mod_store_install_btn);
        }
    }

    // ==================== INSTALLED ADAPTER (SWITCH + UPDATE BADGE + UNDO DELETE) ====================
    private static final class InstalledEntry {
        @NonNull final File file;
        @NonNull final String name;
        final long sizeBytes;
        final boolean enabled;
        @Nullable final String updateVersion;

        InstalledEntry(@NonNull File file, @NonNull String name, long sizeBytes, boolean enabled, @Nullable String updateVersion) {
            this.file = file;
            this.name = name;
            this.sizeBytes = sizeBytes;
            this.enabled = enabled;
            this.updateVersion = updateVersion;
        }

        @Override
        public boolean equals(Object o) {
            if (this == o) return true;
            if (!(o instanceof InstalledEntry)) return false;
            InstalledEntry that = (InstalledEntry) o;
            return sizeBytes == that.sizeBytes && enabled == that.enabled
                    && name.equals(that.name)
                    && Objects.equals(updateVersion, that.updateVersion);
        }

        @Override
        public int hashCode() {
            return Objects.hash(name, sizeBytes, enabled, updateVersion);
        }
    }

    private class InstalledAdapter extends ListAdapter<InstalledEntry, InstalledVH> {
        InstalledAdapter() {
            super(new DiffUtil.ItemCallback<InstalledEntry>() {
                @Override
                public boolean areItemsTheSame(@NonNull InstalledEntry a, @NonNull InstalledEntry b) {
                    return a.file.getAbsolutePath().equals(b.file.getAbsolutePath());
                }
                @Override
                public boolean areContentsTheSame(@NonNull InstalledEntry a, @NonNull InstalledEntry b) {
                    return a.equals(b);
                }
            });
        }

        @NonNull
        @Override
        public InstalledVH onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
            return new InstalledVH(LayoutInflater.from(parent.getContext()).inflate(R.layout.item_dragon_mod_installed, parent, false));
        }

        @Override
        public void onBindViewHolder(@NonNull InstalledVH vh, int position) {
            InstalledEntry item = getItem(position);
            DragonThemeManager.Palette p = DragonThemeManager.getPalette();
            vh.card.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 12f));
            vh.name.setText(item.name.replace(".disabled", ""));
            String sizeText = String.format(Locale.US, "%.1f KB", item.sizeBytes / 1024f);
            if (item.updateVersion != null) {
                vh.meta.setText(BiDiUtils.isolate(getString(R.string.dragon_store_update_badge) + " • " + BiDiUtils.ltr(item.updateVersion + " • " + sizeText)));
                vh.meta.setTextColor(p.accent);
            } else {
                String state = item.enabled ? getString(R.string.dragon_mods_enabled) : getString(R.string.dragon_mods_disabled);
                vh.meta.setText(BiDiUtils.isolate(state + " • " + BiDiUtils.ltr(sizeText)));
                vh.meta.setTextColor(item.enabled ? Color.parseColor("#10B981") : p.textMuted);
            }

            vh.toggleSwitch.setOnCheckedChangeListener(null);
            vh.toggleSwitch.setChecked(item.enabled);
            vh.toggleSwitch.setOnCheckedChangeListener((btn, isChecked) -> {
                DragonUiUtils.hapticTap(btn);
                String targetName = isChecked ? item.name.replace(".disabled", "") : (item.name.endsWith(".disabled") ? item.name : item.name + ".disabled");
                File target = new File(item.file.getParentFile(), targetName);
                if (item.file.renameTo(target)) {
                    refreshInstalledList();
                    updateCompatibilityGuard();
                }
            });

            vh.deleteBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                softDeleteWithUndo(item.file);
            });
        }
    }

    private static class InstalledVH extends RecyclerView.ViewHolder {
        final View card;
        final TextView name, meta;
        final SwitchCompat toggleSwitch;
        final ImageButton deleteBtn;
        InstalledVH(@NonNull View v) {
            super(v);
            card = v.findViewById(R.id.mod_installed_card);
            name = v.findViewById(R.id.mod_installed_name);
            meta = v.findViewById(R.id.mod_installed_meta);
            toggleSwitch = v.findViewById(R.id.mod_installed_switch);
            deleteBtn = v.findViewById(R.id.mod_installed_delete_btn);
        }
    }
}
