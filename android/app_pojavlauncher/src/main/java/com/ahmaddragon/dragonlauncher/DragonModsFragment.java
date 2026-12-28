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
import android.widget.LinearLayout;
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

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.fragments.FabricInstallFragment;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Objects;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Landscape Wide 2-Column Dual-Store Mods Catalog (Modrinth + CurseForge) & Installed Mods Manager.
 *
 * Features:
 *  - True Infinite Scroll Pagination (loads next 20 items when reaching last 4 items) + Footer Counter & Fallback Button
 *  - Dual-Store Switcher ([ الكل | Modrinth | CurseForge ]) with colored MR (emerald) / CF (orange) card badges
 *  - Auto-filters by active profile MC version & loader with 1-tap "كل الإصدارات" toggle
 *  - Automatic required-dependency installation (e.g. Fabric API)
 *  - SwitchCompat toggle in Installed tab (mod.jar <-> mod.jar.disabled)
 *  - Strict LTR descriptions for English mods, 1dp hairline below filter bar, 2GB-RAM-safe icon caching
 */
public class DragonModsFragment extends Fragment implements DragonThemeManager.ThemeChangeListener {
    public static final String TAG = "DragonModsFragment";
    private static final Pattern MC_VER_PATTERN = Pattern.compile("(1\\.\\d+(?:\\.\\d+)?)");

    private View mRoot;
    private ImageButton mBtnBack, mBtnClearSearch;
    private View mSearchBox, mSegmentedGroup, mFilterBar, mSourceGroup, mHeaderDivider;
    private View mVanillaBanner, mStateCard, mBtnRetry;
    private EditText mSearchInput;
    private TextView mTabStore, mTabInstalled, mBtnImportJar;
    private TextView mChipSourceAll, mChipSourceMr, mChipSourceCf;
    private TextView mChipFps, mChipPopular, mChipVersionFilter;
    private TextView mVanillaText, mCountBadge, mBtnInstallFabric, mStateMessage, mRetryText;
    private ImageView mRetryIcon;
    private RecyclerView mStoreRecycler, mInstalledRecycler;

    private StoreAdapter mStoreAdapter;
    private InstalledAdapter mInstalledAdapter;

    private File mModsDir;
    private String mDetectedMcVersion = "";
    private String mDetectedLoader = "";
    private String mActiveSource = ModStoreRepository.SOURCE_ALL;
    private String mActiveFilter = "fps";
    private boolean mFilterByActiveVersion = true;
    private String mLastQuery = "";
    private boolean mShowingInstalled = false;
    private int mInstalledModCount = 0;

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
        mBtnImportJar = view.findViewById(R.id.btn_import_jar_mod);

        mFilterBar = view.findViewById(R.id.mods_filter_bar);
        mSourceGroup = view.findViewById(R.id.mods_source_group);
        mChipSourceAll = view.findViewById(R.id.chip_source_all);
        mChipSourceMr = view.findViewById(R.id.chip_source_modrinth);
        mChipSourceCf = view.findViewById(R.id.chip_source_curseforge);
        mChipFps = view.findViewById(R.id.chip_mod_fps);
        mChipPopular = view.findViewById(R.id.chip_mod_popular);
        mChipVersionFilter = view.findViewById(R.id.chip_mod_version_filter);
        mHeaderDivider = view.findViewById(R.id.mods_header_divider);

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
        GridLayoutManager storeLm = new GridLayoutManager(requireContext(), 2);
        storeLm.setSpanSizeLookup(new GridLayoutManager.SpanSizeLookup() {
            @Override
            public int getSpanSize(int position) {
                return mStoreAdapter.getItemViewType(position) == StoreAdapter.TYPE_FOOTER ? 2 : 1;
            }
        });
        mStoreRecycler.setLayoutManager(storeLm);
        mStoreRecycler.setItemAnimator(null);
        mStoreRecycler.setAdapter(mStoreAdapter);
        mStoreRecycler.addOnScrollListener(new RecyclerView.OnScrollListener() {
            @Override
            public void onScrolled(@NonNull RecyclerView recyclerView, int dx, int dy) {
                if (dy <= 0 || mShowingInstalled || mIsLoadingPage || !mHasMorePages) return;
                int total = storeLm.getItemCount();
                int lastVisible = storeLm.findLastVisibleItemPosition();
                if (total > 0 && lastVisible >= total - 4) {
                    loadNextStorePage();
                }
            }
        });

        mInstalledAdapter = new InstalledAdapter();
        mInstalledRecycler.setLayoutManager(new GridLayoutManager(requireContext(), 2));
        mInstalledRecycler.setItemAnimator(null);
        mInstalledRecycler.setAdapter(mInstalledAdapter);

        setupListeners();
        DragonThemeManager.addThemeChangeListener(this);

        applyTheme(DragonThemeManager.getPalette());
        resolveActiveProfileAsync(() -> {
            updateVersionFilterChip();
            switchMode(false);
            refreshInstalledListAsync();
            startFreshSearch("");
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

        mChipSourceAll.setOnClickListener(v -> selectSource(ModStoreRepository.SOURCE_ALL, v));
        mChipSourceMr.setOnClickListener(v -> selectSource(ModStoreRepository.SOURCE_MODRINTH, v));
        mChipSourceCf.setOnClickListener(v -> selectSource(ModStoreRepository.SOURCE_CURSEFORGE, v));

        mBtnClearSearch.setOnClickListener(v -> {
            mSearchInput.setText("");
            if (!mShowingInstalled) {
                startFreshSearch("");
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
                    startFreshSearch(q);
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
            startFreshSearch("");
        });
        mChipPopular.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mActiveFilter = "popular";
            mSearchInput.setText("");
            updateFilterChips();
            startFreshSearch("");
        });
        mChipVersionFilter.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mFilterByActiveVersion = !mFilterByActiveVersion;
            updateVersionFilterChip();
            startFreshSearch(mSearchInput.getText().toString().trim());
        });

        mBtnImportJar.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mImportJarLauncher.launch(new String[]{"application/java-archive", "application/octet-stream", "*/*"});
        });

        mBtnRetry.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            if (ModStoreRepository.SOURCE_CURSEFORGE.equals(mActiveSource) && !ApiConfig.isCurseForgeConfigured()) {
                promptCurseForgeApiKeyDialog();
            } else {
                startFreshSearch(mLastQuery);
            }
        });
        DragonUiUtils.applyPressScale(mBtnRetry);
    }

    private void selectSource(@NonNull String source, @NonNull View clicked) {
        DragonUiUtils.hapticTap(clicked);
        if (mActiveSource.equals(source)) return;
        mActiveSource = source;
        updateSourceChips();
        startFreshSearch(mSearchInput.getText().toString().trim());
    }

    private void promptCurseForgeApiKeyDialog() {
        if (getContext() == null) return;
        EditText input = new EditText(requireContext());
        input.setSingleLine(true);
        input.setHint("$2a$10$...");
        input.setText(ApiConfig.isCurseForgeConfigured() ? ApiConfig.getCurseForgeApiKey() : "");
        int pad = DragonUiUtils.dp(requireContext(), 16f);
        LinearLayout wrap = new LinearLayout(requireContext());
        wrap.setPadding(pad, pad / 2, pad, pad / 2);
        wrap.addView(input, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        new AlertDialog.Builder(requireContext())
                .setTitle(R.string.dragon_cf_key_dialog_title)
                .setMessage(BiDiUtils.isolate(getString(R.string.dragon_cf_key_dialog_msg)))
                .setView(wrap)
                .setPositiveButton(android.R.string.ok, (d, w) -> {
                    ApiConfig.setCustomCurseForgeApiKey(input.getText().toString());
                    startFreshSearch(mLastQuery);
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private void applyTheme(@NonNull DragonThemeManager.Palette p) {
        if (getContext() == null || !isAdded()) return;
        mRoot.setBackgroundColor(p.surface0);
        mBtnBack.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 10f));
        mBtnBack.setImageTintList(ColorStateList.valueOf(p.accent));
        mSearchBox.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairline, 10f));
        mSegmentedGroup.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairline, 10f));
        mSourceGroup.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairline, 10f));
        mHeaderDivider.setBackgroundColor(p.hairlineSoft);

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
        updateSourceChips();
        updateFilterChips();
        updateVersionFilterChip();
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
        mFilterBar.setVisibility(showInstalled ? View.GONE : View.VISIBLE);
        mBtnImportJar.setVisibility(showInstalled ? View.VISIBLE : View.GONE);

        updateTabPills();

        if (showInstalled) {
            refreshInstalledListAsync();
        } else {
            mStateCard.setVisibility(View.GONE);
            if (mAccumulatedStoreItems.isEmpty()) {
                startFreshSearch(mSearchInput.getText().toString().trim());
            }
        }
    }

    private void updateTabPills() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();

        String installedLabel = getString(R.string.dragon_mods_tab_installed);
        if (mInstalledModCount > 0) {
            installedLabel = installedLabel + " " + BiDiUtils.ltr(String.format(Locale.US, "(%d)", mInstalledModCount));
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

        if (mCountBadge != null) {
            if (mDetectedLoader.isEmpty() && mInstalledModCount > 0) {
                mCountBadge.setVisibility(View.VISIBLE);
                mCountBadge.setText(BiDiUtils.isolate(getString(R.string.dragon_mods_count_inactive_fmt, mInstalledModCount)));
            } else {
                mCountBadge.setVisibility(View.GONE);
            }
        }
    }

    private void updateSourceChips() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        styleSourceChip(mChipSourceAll, ModStoreRepository.SOURCE_ALL.equals(mActiveSource), p.accent, p);
        styleSourceChip(mChipSourceMr, ModStoreRepository.SOURCE_MODRINTH.equals(mActiveSource), Color.parseColor("#10B981"), p);
        styleSourceChip(mChipSourceCf, ModStoreRepository.SOURCE_CURSEFORGE.equals(mActiveSource), Color.parseColor("#F97316"), p);
    }

    private void styleSourceChip(TextView tv, boolean active, int color, DragonThemeManager.Palette p) {
        if (active) {
            int bg = Color.argb(42, Color.red(color), Color.green(color), Color.blue(color));
            int stroke = Color.argb(135, Color.red(color), Color.green(color), Color.blue(color));
            tv.setBackground(DragonUiUtils.makePillBadge(requireContext(), bg, stroke));
            tv.setTextColor(color);
        } else {
            tv.setBackground(null);
            tv.setTextColor(p.textSecondary);
        }
    }

    private void updateFilterChips() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        boolean fps = "fps".equals(mActiveFilter);

        mChipFps.setBackground(fps
                ? DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.argb(125, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)))
                : DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));
        mChipFps.setTextColor(fps ? p.accent : p.textSecondary);

        mChipPopular.setBackground(!fps
                ? DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.argb(125, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)))
                : DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));
        mChipPopular.setTextColor(!fps ? p.accent : p.textSecondary);
    }

    private void updateVersionFilterChip() {
        if (getContext() == null || mChipVersionFilter == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        boolean hasDetected = !mDetectedMcVersion.isEmpty() || !mDetectedLoader.isEmpty();
        boolean active = mFilterByActiveVersion && hasDetected;

        if (active) {
            String tag = (mDetectedLoader.isEmpty() ? "" : (mDetectedLoader + " ")) + mDetectedMcVersion;
            mChipVersionFilter.setText(BiDiUtils.ltr(tag.trim()));
            mChipVersionFilter.setBackground(DragonUiUtils.makePillBadge(
                    requireContext(), p.accentContainer, Color.argb(125, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent))));
            mChipVersionFilter.setTextColor(p.accent);
        } else {
            mChipVersionFilter.setText(R.string.dragon_mods_all_versions);
            mChipVersionFilter.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));
            mChipVersionFilter.setTextColor(p.textSecondary);
        }
    }

    // ==================== INFINITE SCROLL SEARCH ====================
    private void startFreshSearch(@NonNull String query) {
        mLastQuery = query;
        mSearchGeneration++;
        mCurrentPage = 0;
        mTotalHits = 0;
        mHasMorePages = true;
        mIsLoadingPage = false;
        mAccumulatedStoreItems.clear();
        mLoadedKeys.clear();

        mStateCard.setVisibility(View.GONE);
        mStoreAdapter.showSkeletonPlaceholders();
        loadNextStorePage();
    }

    private void loadNextStorePage() {
        if (mIsLoadingPage || !mHasMorePages) return;
        mIsLoadingPage = true;
        final int gen = mSearchGeneration;
        final int pageToFetch = mCurrentPage;
        final String query = mLastQuery;
        final String source = mActiveSource;
        final String filter = mActiveFilter;
        final String mcVer = mDetectedMcVersion;
        final String loader = mDetectedLoader;
        final boolean filterByVer = mFilterByActiveVersion;

        if (pageToFetch > 0) {
            mStoreAdapter.setFooterState(true, mHasMorePages, mAccumulatedStoreItems.size(), mTotalHits);
        }

        sExecutorService.execute(() -> {
            try {
                ModStoreRepository.SearchPage page = ModStoreRepository.search(
                        source, query, filter, mcVer, loader, filterByVer, pageToFetch);

                Tools.runOnUiThread(() -> {
                    if (!isAdded() || gen != mSearchGeneration) return;
                    mIsLoadingPage = false;

                    if (page.curseForgeKeyMissing && pageToFetch == 0) {
                        mHasMorePages = false;
                        mStoreAdapter.submitRealItems(new ArrayList<>(), false, false, 0, 0);
                        showStateCard(BiDiUtils.isolate(getString(R.string.dragon_cf_key_missing_msg)), true, true);
                        return;
                    }

                    for (ModStoreRepository.StoreModItem item : page.items) {
                        if (mLoadedKeys.add(item.uniqueKey())) {
                            mAccumulatedStoreItems.add(item);
                        }
                    }
                    mCurrentPage = pageToFetch + 1;
                    mTotalHits = Math.max(page.totalHits, mAccumulatedStoreItems.size());
                    mHasMorePages = page.hasMore;

                    if (mAccumulatedStoreItems.isEmpty()) {
                        mStoreAdapter.submitRealItems(new ArrayList<>(), false, false, 0, 0);
                        showStateCard(getString(R.string.dragon_mods_no_results), false, false);
                    } else {
                        mStateCard.setVisibility(View.GONE);
                        mStoreAdapter.submitRealItems(
                                new ArrayList<>(mAccumulatedStoreItems),
                                false,
                                mHasMorePages,
                                mAccumulatedStoreItems.size(),
                                mTotalHits
                        );
                    }
                });
            } catch (Exception e) {
                Log.w(TAG, "Mod store search failed", e);
                Tools.runOnUiThread(() -> {
                    if (!isAdded() || gen != mSearchGeneration) return;
                    mIsLoadingPage = false;
                    if (mAccumulatedStoreItems.isEmpty()) {
                        mStoreAdapter.submitRealItems(new ArrayList<>(), false, false, 0, 0);
                        showStateCard(BiDiUtils.isolate(getString(R.string.dragon_mods_error_fmt,
                                e.getMessage() != null ? e.getMessage() : "Network error")), true, false);
                    } else {
                        mStoreAdapter.setFooterState(false, true, mAccumulatedStoreItems.size(), mTotalHits);
                        Toast.makeText(requireContext(), R.string.dragon_mods_load_more_error, Toast.LENGTH_SHORT).show();
                    }
                });
            }
        });
    }

    private void showStateCard(@NonNull String message, boolean showActionBtn, boolean isApiKeyAction) {
        if (mShowingInstalled && !mInstalledAdapter.getCurrentList().isEmpty()) return;
        mStateMessage.setText(message);
        mStateCard.setVisibility(View.VISIBLE);
        mBtnRetry.setVisibility(showActionBtn ? View.VISIBLE : View.GONE);
        if (showActionBtn) {
            mRetryText.setText(isApiKeyAction ? R.string.dragon_cf_enter_key_btn : R.string.dragon_mods_retry_btn);
        }
    }

    private void installStoreMod(@NonNull ModStoreRepository.StoreModItem item) {
        String key = item.uniqueKey();
        if (mInstallingKeys.contains(key)) return;
        mInstallingKeys.add(key);
        mStoreAdapter.notifyDataSetChanged();

        sExecutorService.execute(() -> {
            try {
                File dir = mModsDir;
                if (dir == null) {
                    LauncherProfiles.load();
                    dir = new File(Tools.getGameDirPath(LauncherProfiles.getCurrentProfile()), "mods");
                    if (!dir.exists()) dir.mkdirs();
                    mModsDir = dir;
                }
                ModStoreRepository.InstallResult result = ModStoreRepository.installMod(
                        item, mDetectedMcVersion, mDetectedLoader, dir);

                Tools.runOnUiThread(() -> {
                    mInstallingKeys.remove(key);
                    mInstalledSlugsAndFiles.add(item.slug.toLowerCase(Locale.US));
                    mInstalledSlugsAndFiles.add(result.primaryFileName.toLowerCase(Locale.US));
                    if (!isAdded()) return;
                    if (result.dependenciesInstalled > 0) {
                        Toast.makeText(requireContext(),
                                BiDiUtils.isolate(getString(R.string.dragon_mods_installed_with_deps_toast,
                                        BiDiUtils.ltr(item.title), result.dependenciesInstalled)),
                                Toast.LENGTH_LONG).show();
                    } else {
                        Toast.makeText(requireContext(),
                                BiDiUtils.isolate(getString(R.string.dragon_mods_installed_toast, BiDiUtils.ltr(item.title))),
                                Toast.LENGTH_SHORT).show();
                    }
                    refreshInstalledListAsync();
                    mStoreAdapter.notifyDataSetChanged();
                });
            } catch (Exception e) {
                Tools.runOnUiThread(() -> {
                    mInstallingKeys.remove(key);
                    if (!isAdded()) return;
                    mStoreAdapter.notifyDataSetChanged();
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_mods_error_fmt,
                                    e.getMessage() != null ? e.getMessage() : "Error")),
                            Toast.LENGTH_LONG).show();
                });
            }
        });
    }

    // ==================== INSTALLED MODS MANAGER ====================
    private void refreshInstalledListAsync() {
        final String filter = mSearchInput != null ? mSearchInput.getText().toString().trim().toLowerCase(Locale.US) : "";
        sExecutorService.execute(() -> {
            File dir = mModsDir;
            List<InstalledModItem> items = new ArrayList<>();
            Set<String> installedIndex = new HashSet<>();
            int totalCount = 0;

            if (dir != null && dir.exists()) {
                File[] files = dir.listFiles();
                if (files != null) {
                    Arrays.sort(files, (a, b) -> a.getName().compareToIgnoreCase(b.getName()));
                    for (File f : files) {
                        String name = f.getName();
                        boolean enabled = name.endsWith(".jar");
                        boolean disabled = name.endsWith(".jar.disabled");
                        if (!enabled && !disabled) continue;
                        totalCount++;
                        String lower = name.toLowerCase(Locale.US);
                        installedIndex.add(lower);
                        if (!filter.isEmpty() && !lower.contains(filter)) continue;
                        items.add(new InstalledModItem(f, name, enabled, f.length()));
                    }
                }
            }

            final int finalTotal = totalCount;
            Tools.runOnUiThread(() -> {
                if (!isAdded()) return;
                mInstalledModCount = finalTotal;
                mInstalledSlugsAndFiles.clear();
                mInstalledSlugsAndFiles.addAll(installedIndex);
                updateTabPills();
                mInstalledAdapter.submitList(items);
                mStoreAdapter.notifyDataSetChanged();

                if (mShowingInstalled) {
                    if (items.isEmpty()) {
                        showStateCard(BiDiUtils.isolate(getString(R.string.dragon_mods_empty)), false, false);
                    } else {
                        mStateCard.setVisibility(View.GONE);
                    }
                }
            });
        });
    }

    private void setModEnabled(@NonNull File file, boolean enable) {
        String name = file.getName();
        File target;
        if (enable && name.endsWith(".jar.disabled")) {
            target = new File(file.getParentFile(), name.substring(0, name.length() - ".disabled".length()));
        } else if (!enable && name.endsWith(".jar")) {
            target = new File(file.getParentFile(), name + ".disabled");
        } else {
            return;
        }
        if (file.renameTo(target)) {
            refreshInstalledListAsync();
        }
    }

    private void confirmDeleteMod(@NonNull File file) {
        new AlertDialog.Builder(requireContext())
                .setTitle(R.string.dragon_mods_delete_title)
                .setMessage(BiDiUtils.ltr(file.getName()))
                .setPositiveButton(R.string.global_delete, (d, w) -> {
                    file.delete();
                    refreshInstalledListAsync();
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private void importLocalModJar(@NonNull Uri uri) {
        sExecutorService.execute(() -> {
            try {
                File dir = mModsDir;
                if (dir == null) {
                    LauncherProfiles.load();
                    dir = new File(Tools.getGameDirPath(LauncherProfiles.getCurrentProfile()), "mods");
                    if (!dir.exists()) dir.mkdirs();
                    mModsDir = dir;
                }
                String fileName = queryDisplayName(uri);
                if (fileName == null || fileName.trim().isEmpty()) {
                    fileName = "imported-mod-" + System.currentTimeMillis() + ".jar";
                }
                if (!fileName.endsWith(".jar")) fileName = fileName + ".jar";

                File dest = new File(dir, fileName);
                try (InputStream in = requireContext().getContentResolver().openInputStream(uri);
                     FileOutputStream out = new FileOutputStream(dest)) {
                    if (in == null) throw new IOException("Cannot read selected file");
                    byte[] buf = new byte[16384];
                    int n;
                    while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
                }

                final String finalName = fileName;
                Tools.runOnUiThread(() -> {
                    if (!isAdded()) return;
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_mods_installed_toast, BiDiUtils.ltr(finalName))),
                            Toast.LENGTH_SHORT).show();
                    refreshInstalledListAsync();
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
        try (Cursor cursor = requireContext().getContentResolver().query(uri, null, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                int idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) return cursor.getString(idx);
            }
        } catch (Throwable ignored) {}
        return null;
    }

    private boolean isModInstalled(@NonNull ModStoreRepository.StoreModItem item) {
        String slugLower = item.slug.toLowerCase(Locale.US);
        String slugCompact = slugLower.replace("-", "").replace("_", "");
        for (String existing : mInstalledSlugsAndFiles) {
            if (existing.contains(slugLower) || (!slugCompact.isEmpty() && existing.replace("-", "").replace("_", "").contains(slugCompact))) {
                return true;
            }
        }
        return false;
    }

    // ==================== STORE ADAPTER (SKELETON + DUAL-STORE CARDS + PAGINATION FOOTER) ====================
    private class StoreAdapter extends RecyclerView.Adapter<RecyclerView.ViewHolder> {
        static final int TYPE_SKELETON = 0;
        static final int TYPE_ITEM = 1;
        static final int TYPE_FOOTER = 2;

        private final List<ModStoreRepository.StoreModItem> mItems = new ArrayList<>();
        private boolean mShowingSkeleton = false;
        private boolean mFooterLoading = false;
        private boolean mFooterHasMore = false;
        private int mFooterLoadedCount = 0;
        private int mFooterTotalCount = 0;

        void showSkeletonPlaceholders() {
            mShowingSkeleton = true;
            mItems.clear();
            notifyDataSetChanged();
        }

        void submitRealItems(@NonNull List<ModStoreRepository.StoreModItem> items,
                             boolean loadingMore, boolean hasMore, int loadedCount, int totalCount) {
            mShowingSkeleton = false;
            mItems.clear();
            mItems.addAll(items);
            mFooterLoading = loadingMore;
            mFooterHasMore = hasMore;
            mFooterLoadedCount = loadedCount;
            mFooterTotalCount = totalCount;
            notifyDataSetChanged();
        }

        void setFooterState(boolean loadingMore, boolean hasMore, int loadedCount, int totalCount) {
            mFooterLoading = loadingMore;
            mFooterHasMore = hasMore;
            mFooterLoadedCount = loadedCount;
            mFooterTotalCount = totalCount;
            if (!mShowingSkeleton && !mItems.isEmpty()) {
                notifyItemChanged(mItems.size());
            }
        }

        @Override
        public int getItemCount() {
            if (mShowingSkeleton) return 6;
            if (mItems.isEmpty()) return 0;
            return mItems.size() + 1; // +1 for full-span pagination footer
        }

        @Override
        public int getItemViewType(int position) {
            if (mShowingSkeleton) return TYPE_SKELETON;
            if (position == mItems.size()) return TYPE_FOOTER;
            return TYPE_ITEM;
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
            return new ItemVH(inf.inflate(R.layout.item_dragon_mod_store, parent, false));
        }

        @Override
        public void onBindViewHolder(@NonNull RecyclerView.ViewHolder holder, int position) {
            DragonThemeManager.Palette p = DragonThemeManager.getPalette();
            if (holder instanceof SkeletonVH) {
                SkeletonVH s = (SkeletonVH) holder;
                s.card.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairlineSoft, 12f));
                s.icon.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, Color.TRANSPARENT, 10f));
                s.title.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, Color.TRANSPARENT, 6f));
                s.sub.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, Color.TRANSPARENT, 6f));
                return;
            }
            if (holder instanceof FooterVH) {
                FooterVH f = (FooterVH) holder;
                f.spinner.setVisibility(mFooterLoading ? View.VISIBLE : View.GONE);
                f.counter.setText(BiDiUtils.isolate(getString(
                        R.string.dragon_mods_pagination_count,
                        BiDiUtils.formatNumber(mFooterLoadedCount),
                        BiDiUtils.formatNumber(mFooterTotalCount)
                )));
                f.counter.setTextColor(p.textSecondary);
                DragonUiUtils.applyTabularNumbers(f.counter);
                boolean showBtn = !mFooterLoading && mFooterHasMore;
                f.loadMoreBtn.setVisibility(showBtn ? View.VISIBLE : View.GONE);
                if (showBtn) {
                    f.loadMoreBtn.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 9f));
                    f.loadMoreBtn.setTextColor(p.accent);
                    f.loadMoreBtn.setOnClickListener(v -> {
                        DragonUiUtils.hapticTap(v);
                        loadNextStorePage();
                    });
                }
                return;
            }

            ModStoreRepository.StoreModItem item = mItems.get(position);
            ItemVH vh = (ItemVH) holder;
            vh.card.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 12f));
            vh.icon.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairlineSoft, 10f));

            // Source Badge: MR (Emerald) vs CF (Orange)
            boolean isCf = ModStoreRepository.BADGE_CF.equals(item.source);
            int badgeColor = isCf ? Color.parseColor("#F97316") : Color.parseColor("#10B981");
            vh.sourceBadge.setText(item.source);
            vh.sourceBadge.setTextColor(badgeColor);
            vh.sourceBadge.setBackground(DragonUiUtils.makePillBadge(
                    requireContext(),
                    Color.argb(40, Color.red(badgeColor), Color.green(badgeColor), Color.blue(badgeColor)),
                    Color.TRANSPARENT
            ));

            vh.title.setText(item.title);
            vh.desc.setText(item.description);
            vh.downloads.setText(BiDiUtils.formatCompactDownloads(item.downloads) + " ⬇");
            vh.downloads.setTextColor(p.accent);
            DragonUiUtils.applyTabularNumbers(vh.downloads);

            DragonModIconLoader.getInstance(requireContext()).loadIcon(item.iconUrl, vh.icon);

            boolean installing = mInstallingKeys.contains(item.uniqueKey());
            boolean installed = isModInstalled(item);
            if (installing) {
                vh.installBtn.setText("…");
                vh.installBtn.setEnabled(false);
                vh.installBtn.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairline, 9f));
                vh.installBtn.setTextColor(p.textSecondary);
            } else if (installed) {
                vh.installBtn.setText(R.string.dragon_mods_installed_ok);
                vh.installBtn.setEnabled(true);
                vh.installBtn.setBackground(DragonUiUtils.makeSurfaceCard(
                        requireContext(), Color.argb(38, 16, 185, 129), Color.argb(120, 16, 185, 129), 9f));
                vh.installBtn.setTextColor(Color.parseColor("#10B981"));
            } else {
                vh.installBtn.setText(R.string.dragon_mods_install_btn);
                vh.installBtn.setEnabled(true);
                vh.installBtn.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 9f));
                vh.installBtn.setTextColor(p.onAccent);
            }
            vh.installBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                installStoreMod(item);
            });
        }
    }

    private static class SkeletonVH extends RecyclerView.ViewHolder {
        final View card, icon, title, sub;
        SkeletonVH(@NonNull View v) {
            super(v);
            card = v.findViewById(R.id.skel_card);
            icon = v.findViewById(R.id.skel_icon);
            title = v.findViewById(R.id.skel_title);
            sub = v.findViewById(R.id.skel_sub);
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

    private static class ItemVH extends RecyclerView.ViewHolder {
        final View card;
        final ImageView icon;
        final TextView sourceBadge, title, desc, downloads, installBtn;
        ItemVH(@NonNull View v) {
            super(v);
            card = v.findViewById(R.id.mod_store_card);
            icon = v.findViewById(R.id.mod_store_icon);
            sourceBadge = v.findViewById(R.id.mod_store_source_badge);
            title = v.findViewById(R.id.mod_store_title);
            desc = v.findViewById(R.id.mod_store_desc);
            downloads = v.findViewById(R.id.mod_store_downloads);
            installBtn = v.findViewById(R.id.mod_store_install_btn);

            final float r = DragonUiUtils.dpF(v.getContext(), 10f);
            icon.setOutlineProvider(new ViewOutlineProvider() {
                @Override
                public void getOutline(View view, Outline outline) {
                    outline.setRoundRect(0, 0, view.getWidth(), view.getHeight(), r);
                }
            });
            icon.setClipToOutline(true);
            DragonUiUtils.applyPressScale(installBtn);
        }
    }

    // ==================== INSTALLED MODS ADAPTER WITH SWITCHCOMPAT ====================
    private static class InstalledModItem {
        final File file;
        final String name;
        final boolean enabled;
        final long sizeBytes;
        InstalledModItem(File file, String name, boolean enabled, long sizeBytes) {
            this.file = file;
            this.name = name;
            this.enabled = enabled;
            this.sizeBytes = sizeBytes;
        }
    }

    private class InstalledAdapter extends ListAdapter<InstalledModItem, InstalledVH> {
        InstalledAdapter() {
            super(new DiffUtil.ItemCallback<InstalledModItem>() {
                @Override
                public boolean areItemsTheSame(@NonNull InstalledModItem a, @NonNull InstalledModItem b) {
                    return a.file.getAbsolutePath().equals(b.file.getAbsolutePath());
                }

                @Override
                public boolean areContentsTheSame(@NonNull InstalledModItem a, @NonNull InstalledModItem b) {
                    return a.enabled == b.enabled && a.sizeBytes == b.sizeBytes && a.name.equals(b.name);
                }
            });
        }

        @NonNull
        @Override
        public InstalledVH onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
            View v = LayoutInflater.from(parent.getContext()).inflate(R.layout.item_dragon_mod_installed, parent, false);
            return new InstalledVH(v);
        }

        @Override
        public void onBindViewHolder(@NonNull InstalledVH vh, int position) {
            InstalledModItem item = getItem(position);
            DragonThemeManager.Palette p = DragonThemeManager.getPalette();
            vh.card.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 12f));

            vh.name.setText(item.name);
            String sizeText = String.format(Locale.US, "%.1f KB", item.sizeBytes / 1024f);
            String stateText = getString(item.enabled ? R.string.dragon_mods_enabled : R.string.dragon_mods_disabled);
            vh.meta.setText(BiDiUtils.isolate(stateText + " • " + BiDiUtils.ltr(sizeText)));
            vh.meta.setTextColor(item.enabled ? Color.parseColor("#10B981") : p.textMuted);

            vh.toggleSwitch.setOnCheckedChangeListener(null);
            vh.toggleSwitch.setChecked(item.enabled);
            vh.toggleSwitch.setThumbTintList(new ColorStateList(
                    new int[][]{new int[]{android.R.attr.state_checked}, new int[]{}},
                    new int[]{p.accent, p.textSecondary}
            ));
            vh.toggleSwitch.setTrackTintList(new ColorStateList(
                    new int[][]{new int[]{android.R.attr.state_checked}, new int[]{}},
                    new int[]{p.accentContainer, p.surface2}
            ));
            vh.toggleSwitch.setOnCheckedChangeListener((btn, isChecked) -> {
                DragonUiUtils.hapticTap(btn);
                setModEnabled(item.file, isChecked);
            });

            vh.deleteBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                confirmDeleteMod(item.file);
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
