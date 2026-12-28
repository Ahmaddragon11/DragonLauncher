package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.Architecture.is32BitsDevice;
import static net.kdt.pojavlaunch.Tools.getTotalDeviceMemory;
import static net.kdt.pojavlaunch.Tools.openPath;
import static net.kdt.pojavlaunch.Tools.shareLog;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.text.TextUtils;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.EditText;
import android.widget.GridLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.annotation.DrawableRes;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.widget.SwitchCompat;
import androidx.fragment.app.Fragment;

import net.kdt.pojavlaunch.BuildConfig;
import net.kdt.pojavlaunch.CustomControlsActivity;
import net.kdt.pojavlaunch.LauncherActivity;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.contracts.OpenDocumentWithExtension;
import net.kdt.pojavlaunch.fragments.GamepadMapperFragment;
import net.kdt.pojavlaunch.multirt.MultiRTConfigDialog;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.tasks.MinecraftDownloader;
import net.kdt.pojavlaunch.utils.LocaleUtils;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;

/**
 * Production-grade Two-Pane Master-Detail Landscape Settings screen for DragonLauncher Mobile.
 *
 * Completely replaces the raw Pojav PreferenceList with DragonLauncher's unified design system:
 *  - Start Pane (32%): Back header ("→ الإعدادات") + 7 unified vector-icon categories (including About & Updates)
 *  - End Pane (68%): Rounded Surface_1 cards with themed Switches, Sliders (tnum), Pickers,
 *    Live Color Swatch Theme Selector, BiDi-safe .minecraft folder & log tools, Developer card, and GitHub Auto-Updater.
 */
public class DragonSettingsFragment extends Fragment implements DragonThemeManager.ThemeChangeListener {
    public static final String TAG = "DragonSettingsFragment";
    public static final String ARG_INITIAL_CATEGORY = "initial_category";

    public static final int CAT_PERFORMANCE = 0;
    public static final int CAT_VIDEO = 1;
    public static final int CAT_CONTROLS = 2;
    public static final int CAT_JAVA = 3;
    public static final int CAT_APPEARANCE = 4;
    public static final int CAT_MISC = 5;
    public static final int CAT_ABOUT = 6;

    private View mRoot, mMasterPane, mDivider, mBackBtn;
    private ImageView mBackIcon;
    private TextView mHeaderTitle;
    private LinearLayout mCategoryList, mDetailContainer;
    private ScrollView mDetailScroll;

    private int mSelectedCategory = CAT_PERFORMANCE;
    private MultiRTConfigDialog mMultiRTDialog;

    private final ActivityResultLauncher<Object> mVmInstallLauncher =
            registerForActivityResult(new OpenDocumentWithExtension("xz"), data -> {
                if (data != null && getContext() != null) {
                    Tools.installRuntimeFromUri(getContext(), data);
                }
            });

    public DragonSettingsFragment() {
        super(R.layout.fragment_dragon_settings);
    }

    @Override
    public void onViewCreated(@NonNull View view, @Nullable Bundle savedInstanceState) {
        mRoot = view.findViewById(R.id.dragon_settings_root);
        mMasterPane = view.findViewById(R.id.settings_master_pane);
        mDivider = view.findViewById(R.id.settings_divider);
        mBackBtn = view.findViewById(R.id.btn_settings_back);
        mBackIcon = view.findViewById(R.id.icon_settings_back);
        mHeaderTitle = view.findViewById(R.id.title_settings_header);
        mCategoryList = view.findViewById(R.id.settings_category_list);
        mDetailContainer = view.findViewById(R.id.settings_detail_container);
        mDetailScroll = view.findViewById(R.id.settings_detail_scroll);

        if (getArguments() != null) {
            mSelectedCategory = getArguments().getInt(ARG_INITIAL_CATEGORY, CAT_PERFORMANCE);
        }

        mBackBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            requireActivity().onBackPressed();
        });
        DragonUiUtils.applyPressScale(mBackBtn);

        DragonThemeManager.addThemeChangeListener(this);
        renderAll();
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        DragonThemeManager.removeThemeChangeListener(this);
    }

    @Override
    public void onDragonThemeChanged(@NonNull DragonThemeManager.Palette palette) {
        if (!isAdded() || getActivity() == null) return;
        getActivity().runOnUiThread(this::renderAll);
    }

    private SharedPreferences prefs() {
        return LauncherPreferences.DEFAULT_PREF;
    }

    private void syncPrefs() {
        if (getContext() != null) {
            LauncherPreferences.loadPreferences(getContext());
        }
    }

    private void renderAll() {
        if (!isAdded() || getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();

        mRoot.setBackgroundColor(p.surface0);
        mMasterPane.setBackgroundColor(p.railSurface);
        mDivider.setBackgroundColor(p.hairlineSoft);
        mBackBtn.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 10f));
        mBackIcon.setImageTintList(ColorStateList.valueOf(p.accent));
        mHeaderTitle.setTextColor(p.textPrimary);

        renderCategories(p);
        renderDetailPane(p);
    }

    private void renderCategories(@NonNull DragonThemeManager.Palette p) {
        mCategoryList.removeAllViews();

        addCategoryItem(CAT_PERFORMANCE, R.drawable.ic_dragon_bolt,
                getString(R.string.dragon_settings_cat_perf), p);
        addCategoryItem(CAT_VIDEO, R.drawable.ic_dragon_video,
                getString(R.string.dragon_settings_cat_video), p);
        addCategoryItem(CAT_CONTROLS, R.drawable.ic_dragon_controls,
                getString(R.string.dragon_settings_cat_controls), p);
        addCategoryItem(CAT_JAVA, R.drawable.ic_dragon_java,
                getString(R.string.dragon_settings_cat_java), p);
        addCategoryItem(CAT_APPEARANCE, R.drawable.ic_dragon_palette,
                getString(R.string.dragon_settings_cat_appearance), p);
        addCategoryItem(CAT_MISC, R.drawable.ic_dragon_sliders,
                getString(R.string.dragon_settings_cat_misc), p);
        addCategoryItem(CAT_ABOUT, R.drawable.ic_dragon_info,
                getString(R.string.dragon_settings_cat_about), p);
    }

    private void addCategoryItem(int catId, @DrawableRes int iconRes, String title, DragonThemeManager.Palette p) {
        boolean selected = (catId == mSelectedCategory);
        int dp8 = DragonUiUtils.dp(requireContext(), 8f);
        int dp10 = DragonUiUtils.dp(requireContext(), 10f);

        LinearLayout row = new LinearLayout(requireContext());
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setMinimumHeight(DragonUiUtils.dp(requireContext(), 42f));
        row.setPaddingRelative(dp10, dp8, dp10, dp8);
        row.setClickable(true);
        row.setFocusable(true);
        row.setBackground(selected
                ? DragonUiUtils.makeSelectableSurface(requireContext(), true, 11f)
                : DragonUiUtils.makeRippleCard(requireContext(), Color.TRANSPARENT, Color.TRANSPARENT, 11f));

        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.bottomMargin = DragonUiUtils.dp(requireContext(), 4f);
        row.setLayoutParams(lp);

        ImageView icon = new ImageView(requireContext());
        int iconPx = DragonUiUtils.dp(requireContext(), 18f);
        icon.setLayoutParams(new LinearLayout.LayoutParams(iconPx, iconPx));
        icon.setImageResource(iconRes);
        icon.setImageTintList(ColorStateList.valueOf(selected ? p.accent : p.textSecondary));

        TextView tv = new TextView(requireContext());
        LinearLayout.LayoutParams tvLp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        tvLp.setMarginStart(DragonUiUtils.dp(requireContext(), 8f));
        tv.setLayoutParams(tvLp);
        tv.setText(BiDiUtils.isolate(title));
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f);
        tv.setTextColor(selected ? p.accent : p.textPrimary);
        tv.setTypeface(null, selected ? android.graphics.Typeface.BOLD : android.graphics.Typeface.NORMAL);
        tv.setMaxLines(1);
        tv.setEllipsize(TextUtils.TruncateAt.END);
        tv.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        row.addView(icon);
        row.addView(tv);
        row.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            if (mSelectedCategory != catId) {
                mSelectedCategory = catId;
                renderAll();
                mDetailScroll.scrollTo(0, 0);
            }
        });
        mCategoryList.addView(row);
    }

    private void renderDetailPane(@NonNull DragonThemeManager.Palette p) {
        mDetailContainer.removeAllViews();
        switch (mSelectedCategory) {
            case CAT_PERFORMANCE:
                buildPerformanceCategory(p);
                break;
            case CAT_VIDEO:
                buildVideoCategory(p);
                break;
            case CAT_CONTROLS:
                buildControlsCategory(p);
                break;
            case CAT_JAVA:
                buildJavaCategory(p);
                break;
            case CAT_APPEARANCE:
                buildAppearanceCategory(p);
                break;
            case CAT_MISC:
                buildMiscCategory(p);
                break;
            case CAT_ABOUT:
                buildAboutCategory(p);
                break;
        }
    }

    // ==================== CATEGORY 1: DRAGON PERFORMANCE ====================
    @SuppressLint("ApplySharedPref")
    private void buildPerformanceCategory(@NonNull DragonThemeManager.Palette p) {
        addDetailHeader(getString(R.string.dragon_settings_cat_perf),
                getString(R.string.dragon_boost_pref_summary), p);

        LinearLayout gpuCard = addCard(p);
        addSliderRow(gpuCard, getString(R.string.mcl_setting_title_resolution_scaler),
                getString(R.string.dragon_boost_resolution_desc),
                25, 100, 5, Math.max(25, Math.min(100, Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f))),
                "%", val -> {
                    prefs().edit().putInt("resolutionRatio", val).commit();
                    syncPrefs();
                    DragonLowEndEngine.markCustomProfile(requireContext());
                }, p);
        addCardDivider(gpuCard, p);

        int currentRd = prefs().getInt(DragonLowEndEngine.PREF_RENDER_DISTANCE,
                DragonLowEndEngine.getCurrentProfile().renderDistance);
        addSliderRow(gpuCard, getString(R.string.dragon_boost_rd_title),
                getString(R.string.dragon_boost_rd_desc),
                2, 12, 1, Math.max(2, Math.min(12, currentRd)),
                " ch", val -> {
                    prefs().edit().putInt(DragonLowEndEngine.PREF_RENDER_DISTANCE, val).commit();
                    syncPrefs();
                    DragonLowEndEngine.markCustomProfile(requireContext());
                }, p);
        addCardDivider(gpuCard, p);

        addSwitchRow(gpuCard, getString(R.string.dragon_boost_patch_options_title),
                getString(R.string.dragon_boost_patch_options_desc),
                prefs().getBoolean(DragonLowEndEngine.PREF_AUTO_PATCH_OPTIONS, true),
                checked -> prefs().edit().putBoolean(DragonLowEndEngine.PREF_AUTO_PATCH_OPTIONS, checked).apply(), p);
        addCardDivider(gpuCard, p);

        addSwitchRow(gpuCard, getString(R.string.dragon_boost_mipmap_title),
                getString(R.string.dragon_boost_mipmap_desc),
                prefs().getBoolean(DragonLowEndEngine.PREF_GL_DISABLE_MIPMAP, true),
                checked -> prefs().edit().putBoolean(DragonLowEndEngine.PREF_GL_DISABLE_MIPMAP, checked).apply(), p);
        addCardDivider(gpuCard, p);

        addSwitchRow(gpuCard, getString(R.string.dragon_boost_skiptex_title),
                getString(R.string.dragon_boost_skiptex_desc),
                prefs().getBoolean(DragonLowEndEngine.PREF_GL_SKIP_TEX_COPIES, false),
                checked -> prefs().edit().putBoolean(DragonLowEndEngine.PREF_GL_SKIP_TEX_COPIES, checked).apply(), p);
        addCardDivider(gpuCard, p);

        String[] shrinkNames = getResources().getStringArray(R.array.dragon_gl_shrink_names);
        String[] shrinkVals = getResources().getStringArray(R.array.dragon_gl_shrink_values);
        addPickerRow(gpuCard, getString(R.string.dragon_boost_shrink_title),
                prefs().getString(DragonLowEndEngine.PREF_GL_SHRINK, "0"),
                shrinkNames, shrinkVals,
                val -> prefs().edit().putString(DragonLowEndEngine.PREF_GL_SHRINK, val).apply(), p);

        LinearLayout memCard = addCard(p);
        addSwitchRow(memCard, getString(R.string.dragon_boost_memguard_title),
                getString(R.string.dragon_boost_memguard_desc),
                prefs().getBoolean(DragonLowEndEngine.PREF_MEMORY_GUARD, true),
                checked -> prefs().edit().putBoolean(DragonLowEndEngine.PREF_MEMORY_GUARD, checked).apply(), p);
        addCardDivider(memCard, p);

        addSwitchRow(memCard, getString(R.string.dragon_boost_serialgc_title),
                getString(R.string.dragon_boost_serialgc_desc),
                prefs().getBoolean(DragonLowEndEngine.PREF_USE_SERIAL_GC, false),
                checked -> prefs().edit().putBoolean(DragonLowEndEngine.PREF_USE_SERIAL_GC, checked).apply(), p);
        addCardDivider(memCard, p);

        addSwitchRow(memCard, getString(R.string.dragon_boost_thermal_title),
                getString(R.string.dragon_boost_thermal_desc),
                prefs().getBoolean(DragonLowEndEngine.PREF_ANTI_OVERHEAT, false),
                checked -> prefs().edit().putBoolean(DragonLowEndEngine.PREF_ANTI_OVERHEAT, checked).apply(), p);
        addCardDivider(memCard, p);

        addSwitchRow(memCard, getString(R.string.dragon_boost_hud_title),
                getString(R.string.dragon_boost_hud_desc),
                prefs().getBoolean(DragonLowEndEngine.PREF_SHOW_HUD, true),
                checked -> prefs().edit().putBoolean(DragonLowEndEngine.PREF_SHOW_HUD, checked).apply(), p);
        addCardDivider(memCard, p);

        addActionRow(memCard, R.drawable.ic_dragon_refresh,
                getString(R.string.dragon_perf_reset_title),
                getString(R.string.dragon_perf_reset_desc),
                () -> {
                    DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(requireContext());
                    DragonLowEndEngine.applyProfile(requireContext(), dev.recommendedProfile);
                    Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                            R.string.dragon_perf_reset_toast, dev.recommendedProfile.getDisplayName(requireContext()))),
                            Toast.LENGTH_LONG).show();
                    renderAll();
                }, p);
    }

    // ==================== CATEGORY 2: VIDEO & RENDERER ====================
    private void buildVideoCategory(@NonNull DragonThemeManager.Palette p) {
        addDetailHeader(getString(R.string.dragon_settings_cat_video),
                getString(R.string.preference_video_description), p);

        LinearLayout card = addCard(p);
        Tools.RenderersList renderers = Tools.getCompatibleRenderers(requireContext());
        addPickerRow(card, getString(R.string.mcl_setting_category_renderer),
                LauncherPreferences.PREF_RENDERER,
                renderers.rendererDisplayNames,
                renderers.rendererIds.toArray(new String[0]),
                val -> {
                    prefs().edit().putString("renderer", val).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        addSliderRow(card, getString(R.string.mcl_setting_title_resolution_scaler),
                getString(R.string.mcl_setting_subtitle_resolution_scaler),
                25, 100, 5, Math.max(25, Math.min(100, Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f))),
                "%", val -> {
                    prefs().edit().putInt("resolutionRatio", val).commit();
                    syncPrefs();
                    DragonLowEndEngine.markCustomProfile(requireContext());
                }, p);
        addCardDivider(card, p);

        addSwitchRow(card, getString(R.string.mcl_setting_title_use_surface_view),
                getString(R.string.mcl_setting_subtitle_use_surface_view),
                LauncherPreferences.PREF_USE_ALTERNATE_SURFACE,
                checked -> {
                    prefs().edit().putBoolean("alternate_surface", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        addSwitchRow(card, getString(R.string.preference_force_vsync_title),
                getString(R.string.preference_force_vsync_description),
                LauncherPreferences.PREF_FORCE_VSYNC,
                checked -> {
                    prefs().edit().putBoolean("force_vsync", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            addSwitchRow(card, getString(R.string.preference_sustained_performance_title),
                    getString(R.string.preference_sustained_performance_description),
                    LauncherPreferences.PREF_SUSTAINED_PERFORMANCE,
                    checked -> {
                        prefs().edit().putBoolean("sustainedPerformance", checked).apply();
                        syncPrefs();
                    }, p);
            addCardDivider(card, p);
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            addSwitchRow(card, getString(R.string.mcl_setting_title_ignore_notch),
                    getString(R.string.mcl_setting_subtitle_ignore_notch),
                    LauncherPreferences.PREF_IGNORE_NOTCH,
                    checked -> {
                        prefs().edit().putBoolean("ignoreNotch", checked).apply();
                        syncPrefs();
                    }, p);
            addCardDivider(card, p);
        }

        addSwitchRow(card, getString(R.string.preference_vsync_in_zink_title),
                getString(R.string.preference_vsync_in_zink_description),
                LauncherPreferences.PREF_VSYNC_IN_ZINK,
                checked -> {
                    prefs().edit().putBoolean("vsync_in_zink", checked).apply();
                    syncPrefs();
                }, p);
    }

    // ==================== CATEGORY 3: CONTROLS ====================
    private void buildControlsCategory(@NonNull DragonThemeManager.Palette p) {
        addDetailHeader(getString(R.string.dragon_settings_cat_controls),
                getString(R.string.preference_control_description), p);

        LinearLayout quickCard = addCard(p);
        addActionRow(quickCard, R.drawable.ic_dragon_controls,
                getString(R.string.dragon_btn_open_editor),
                getString(R.string.preference_edit_controls_summary),
                () -> startActivity(new Intent(requireContext(), CustomControlsActivity.class)), p);
        addCardDivider(quickCard, p);

        addActionRow(quickCard, R.drawable.ic_dragon_dpad,
                getString(R.string.dragon_ctrl_preset_title),
                DragonControlsManager.getPresetDisplayName(requireContext(), DragonControlsManager.getActivePresetId()),
                () -> DragonControlsManager.showPresetPickerDialog(requireActivity(), (id, path) -> renderAll()), p);
        addCardDivider(quickCard, p);

        addActionRow(quickCard, R.drawable.ic_dragon_sliders,
                getString(R.string.dragon_btn_gamepad),
                getString(R.string.preference_remap_controller_description),
                () -> Tools.swapFragment(requireActivity(), GamepadMapperFragment.class, GamepadMapperFragment.TAG, null), p);

        LinearLayout touchCard = addCard(p);
        addSliderRow(touchCard, getString(R.string.mcl_setting_title_buttonscale),
                getString(R.string.mcl_setting_subtitle_buttonscale),
                50, 200, 5, Math.round(LauncherPreferences.PREF_BUTTONSIZE),
                "%", val -> {
                    prefs().edit().putInt("buttonscale", val).apply();
                    syncPrefs();
                }, p);
        addCardDivider(touchCard, p);

        addSliderRow(touchCard, getString(R.string.mcl_setting_title_longpresstrigger),
                getString(R.string.mcl_setting_subtitle_longpresstrigger),
                100, 1000, 25, LauncherPreferences.PREF_LONGPRESS_TRIGGER,
                " ms", val -> {
                    prefs().edit().putInt("timeLongPressTrigger", val).apply();
                    syncPrefs();
                }, p);
        addCardDivider(touchCard, p);

        addSwitchRow(touchCard, getString(R.string.mcl_disable_gestures),
                getString(R.string.mcl_disable_gestures_subtitle),
                LauncherPreferences.PREF_DISABLE_GESTURES,
                checked -> {
                    prefs().edit().putBoolean("disableGestures", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(touchCard, p);

        addSwitchRow(touchCard, getString(R.string.mcl_disable_swap_hand),
                getString(R.string.mcl_disable_swap_hand_subtitle),
                LauncherPreferences.PREF_DISABLE_SWAP_HAND,
                checked -> {
                    prefs().edit().putBoolean("disableDoubleTap", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(touchCard, p);

        addSliderRow(touchCard, getString(R.string.mcl_setting_title_mousespeed),
                getString(R.string.mcl_setting_subtitle_mousespeed),
                25, 300, 5, Math.round(LauncherPreferences.PREF_MOUSESPEED * 100f),
                "%", val -> {
                    prefs().edit().putInt("mousespeed", val).apply();
                    syncPrefs();
                }, p);
        addCardDivider(touchCard, p);

        addSwitchRow(touchCard, getString(R.string.preference_mouse_start_title),
                getString(R.string.preference_mouse_start_description),
                LauncherPreferences.PREF_VIRTUAL_MOUSE_START,
                checked -> {
                    prefs().edit().putBoolean("mouse_start", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(touchCard, p);

        addSwitchRow(touchCard, getString(R.string.preference_enable_gyro_title),
                getString(R.string.preference_enable_gyro_description),
                LauncherPreferences.PREF_ENABLE_GYRO,
                checked -> {
                    prefs().edit().putBoolean("enableGyro", checked).apply();
                    syncPrefs();
                }, p);
    }

    // ==================== CATEGORY 4: JAVA TWEAKS ====================
    private void buildJavaCategory(@NonNull DragonThemeManager.Palette p) {
        addDetailHeader(getString(R.string.dragon_settings_cat_java),
                getString(R.string.preference_java_description), p);

        LinearLayout card = addCard(p);
        addActionRow(card, R.drawable.ic_dragon_java,
                getString(R.string.dragon_jre_manager_title),
                DragonRuntimeDownloader.getInstalledSummary(requireContext()),
                () -> DragonRuntimeDownloader.showQuickRuntimeDialog(requireActivity(), this::renderAll), p);
        addCardDivider(card, p);

        addActionRow(card, R.drawable.ic_dragon_download,
                getString(R.string.multirt_title),
                getString(R.string.multirt_subtitle),
                () -> {
                    if (mMultiRTDialog == null) {
                        mMultiRTDialog = new MultiRTConfigDialog();
                        mMultiRTDialog.prepare(requireContext(), mVmInstallLauncher);
                    }
                    mMultiRTDialog.show();
                }, p);
        addCardDivider(card, p);

        int deviceRam = getTotalDeviceMemory(requireContext());
        int maxRam = (is32BitsDevice() || deviceRam < 2048)
                ? Math.min(1024, Math.max(512, deviceRam))
                : Math.max(512, deviceRam - (deviceRam < 3064 ? 800 : 1024));
        int currentRam = Math.max(256, Math.min(maxRam, LauncherPreferences.PREF_RAM_ALLOCATION));

        addSliderRow(card, getString(R.string.mcl_memory_allocation),
                getString(R.string.mcl_memory_allocation_subtitle),
                256, maxRam, 16, currentRam,
                " MB", val -> {
                    prefs().edit().putInt("allocation", val).commit();
                    syncPrefs();
                    DragonLowEndEngine.markCustomProfile(requireContext());
                }, p);
        addCardDivider(card, p);

        String currentArgs = LauncherPreferences.PREF_CUSTOM_JAVA_ARGS;
        String argsSummary = (currentArgs != null && !currentArgs.trim().isEmpty())
                ? currentArgs
                : getString(R.string.mcl_setting_subtitle_javaargs);
        addActionRow(card, R.drawable.ic_dragon_edit,
                getString(R.string.mcl_setting_title_javaargs),
                argsSummary,
                this::showJvmArgsDialog, p);
        addCardDivider(card, p);

        addSwitchRow(card, getString(R.string.mcl_setting_java_sandbox),
                getString(R.string.mcl_setting_java_sandbox_subtitle),
                LauncherPreferences.PREF_JAVA_SANDBOX,
                checked -> {
                    prefs().edit().putBoolean("java_sandbox", checked).apply();
                    syncPrefs();
                }, p);
    }

    // ==================== CATEGORY 5: APPEARANCE & TOOLS (MOVED FROM PERFORMANCE!) ====================
    private void buildAppearanceCategory(@NonNull DragonThemeManager.Palette p) {
        addDetailHeader(getString(R.string.dragon_settings_cat_appearance),
                getString(R.string.dragon_section_themes), p);

        // Live Color Swatch 2x2 Theme Grid
        LinearLayout themeCard = addCard(p);
        GridLayout grid = new GridLayout(requireContext());
        grid.setColumnCount(2);
        grid.setRowCount(2);
        grid.setUseDefaultMargins(false);
        grid.setLayoutParams(new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        addThemeSwatchTile(grid, DragonThemeManager.THEME_EMBER, getString(R.string.dragon_theme_ember), DragonThemeManager.EMBER, 0, 0);
        addThemeSwatchTile(grid, DragonThemeManager.THEME_AURORA, getString(R.string.dragon_theme_aurora), DragonThemeManager.AURORA, 0, 1);
        addThemeSwatchTile(grid, DragonThemeManager.THEME_JADE, getString(R.string.dragon_theme_jade), DragonThemeManager.JADE, 1, 0);
        addThemeSwatchTile(grid, DragonThemeManager.THEME_OLED, getString(R.string.dragon_theme_oled), DragonThemeManager.OLED, 1, 1);
        themeCard.addView(grid);

        // Language + Game Folder (.minecraft) + Share Logs
        LinearLayout toolsCard = addCard(p);
        String[] langNames = getResources().getStringArray(R.array.dragon_language_names);
        String[] langVals = getResources().getStringArray(R.array.dragon_language_values);
        String curLang = prefs().getString(LocaleUtils.PREF_DRAGON_LANGUAGE, "system");
        addPickerRow(toolsCard, getString(R.string.dragon_lang_title), curLang, langNames, langVals, val -> {
            boolean forceEn = "en".equals(val);
            prefs().edit()
                    .putString(LocaleUtils.PREF_DRAGON_LANGUAGE, val)
                    .putBoolean("force_english", forceEn)
                    .apply();
            LauncherPreferences.PREF_FORCE_ENGLISH = forceEn;
            Activity act = getActivity();
            if (act != null) {
                Toast.makeText(act, R.string.dragon_lang_restarted_toast, Toast.LENGTH_SHORT).show();
                act.recreate();
            }
        }, p);
        addCardDivider(toolsCard, p);

        addActionRow(toolsCard, R.drawable.ic_dragon_folder,
                getString(R.string.dragon_btn_open_mc_folder),
                BiDiUtils.ltr(Tools.DIR_GAME_NEW != null ? Tools.DIR_GAME_NEW : ".minecraft"),
                () -> {
                    Tools.switchDemo(Tools.isDemoProfile(requireContext()));
                    if (Tools.isDemoProfile(requireContext())) {
                        Toast.makeText(requireContext(), R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
                        return;
                    }
                    LauncherProfiles.load();
                    MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
                    File dir = Tools.getGameDirPath(prof);
                    openPath(requireContext(), dir, false);
                }, p);
        addCardDivider(toolsCard, p);

        addActionRow(toolsCard, R.drawable.ic_dragon_log,
                getString(R.string.dragon_btn_share_logs),
                BiDiUtils.ltr("latestlog.txt"),
                () -> shareLog(requireContext()), p);

        // Storage & Safe Cache Manager Card (async scan + 1-tap safe clean)
        LinearLayout storageCard = addCard(p);
        TextView stTitle = new TextView(requireContext());
        stTitle.setText(R.string.dragon_storage_card_title);
        stTitle.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f);
        stTitle.setTypeface(null, android.graphics.Typeface.BOLD);
        stTitle.setTextColor(p.textPrimary);
        stTitle.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        stTitle.setPadding(0, DragonUiUtils.dp(requireContext(), 4f), 0, 0);

        TextView stSummary = new TextView(requireContext());
        stSummary.setText(R.string.dragon_storage_scanning);
        stSummary.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
        stSummary.setTextColor(p.textSecondary);
        stSummary.setLineSpacing(0f, 1.2f);
        stSummary.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        DragonUiUtils.applyTabularNumbers(stSummary);
        LinearLayout.LayoutParams slp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        slp.topMargin = DragonUiUtils.dp(requireContext(), 4f);
        stSummary.setLayoutParams(slp);

        TextView stInstances = new TextView(requireContext());
        stInstances.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
        stInstances.setTextColor(p.accent);
        stInstances.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        DragonUiUtils.applyTabularNumbers(stInstances);
        LinearLayout.LayoutParams ilp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        ilp.topMargin = DragonUiUtils.dp(requireContext(), 2f);
        ilp.bottomMargin = DragonUiUtils.dp(requireContext(), 8f);
        stInstances.setLayoutParams(ilp);

        final Runnable scanAsync = () -> {
            if (!isAdded() || getContext() == null) return;
            final android.content.Context appCtx = requireContext().getApplicationContext();
            net.kdt.pojavlaunch.PojavApplication.sExecutorService.execute(() -> {
                DragonStorageCleaner.StorageReport r = DragonStorageCleaner.scan(appCtx);
                Tools.runOnUiThread(() -> {
                    if (!isAdded() || getContext() == null) return;
                    stSummary.setText(BiDiUtils.isolate(getString(
                            R.string.dragon_storage_summary_fmt,
                            BiDiUtils.ltr(DragonStorageCleaner.formatSize(r.getCleanableBytes())),
                            BiDiUtils.ltr(DragonStorageCleaner.formatSize(r.iconCacheBytes)),
                            BiDiUtils.ltr(DragonStorageCleaner.formatSize(r.shaderCacheBytes)),
                            BiDiUtils.ltr(DragonStorageCleaner.formatSize(r.logsBytes)),
                            BiDiUtils.ltr(DragonStorageCleaner.formatSize(r.oldApksBytes))
                    )));
                    stInstances.setText(BiDiUtils.isolate(getString(
                            R.string.dragon_storage_instances_fmt,
                            BiDiUtils.ltr(DragonStorageCleaner.formatSize(r.instancesTotalBytes))
                    )));
                });
            });
        };

        View cleanBtn = buildCompactActionButton(
                R.drawable.ic_dragon_clean,
                getString(R.string.dragon_storage_clean_btn),
                false,
                p.accent,
                () -> {
                    final android.content.Context appCtx = requireContext().getApplicationContext();
                    net.kdt.pojavlaunch.PojavApplication.sExecutorService.execute(() -> {
                        long freed = DragonStorageCleaner.cleanSafeCaches(appCtx);
                        Tools.runOnUiThread(() -> {
                            if (!isAdded() || getContext() == null) return;
                            Toast.makeText(requireContext(), BiDiUtils.isolate(getString(
                                    R.string.dragon_storage_cleaned_toast,
                                    BiDiUtils.ltr(DragonStorageCleaner.formatSize(freed)))),
                                    Toast.LENGTH_LONG).show();
                            scanAsync.run();
                        });
                    });
                }, p);
        LinearLayout.LayoutParams cblp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, DragonUiUtils.dp(requireContext(), 40f));
        cblp.bottomMargin = DragonUiUtils.dp(requireContext(), 4f);
        cleanBtn.setLayoutParams(cblp);

        storageCard.addView(stTitle);
        storageCard.addView(stSummary);
        storageCard.addView(stInstances);
        storageCard.addView(cleanBtn);
        scanAsync.run();
    }

    private void addThemeSwatchTile(GridLayout grid, String themeId, String displayName,
                                    DragonThemeManager.Palette preview, int row, int col) {
        boolean active = themeId.equals(DragonThemeManager.getThemeId());
        DragonThemeManager.Palette cur = DragonThemeManager.getPalette();

        LinearLayout tile = new LinearLayout(requireContext());
        tile.setOrientation(LinearLayout.VERTICAL);
        tile.setClickable(true);
        tile.setFocusable(true);
        int pad = DragonUiUtils.dp(requireContext(), 11f);
        tile.setPadding(pad, pad, pad, pad);
        tile.setBackground(DragonUiUtils.makeSelectableSurface(requireContext(), active, 12f));

        GridLayout.LayoutParams glp = new GridLayout.LayoutParams(
                GridLayout.spec(row, 1f),
                GridLayout.spec(col, 1f)
        );
        glp.width = 0;
        glp.height = GridLayout.LayoutParams.WRAP_CONTENT;
        int m = DragonUiUtils.dp(requireContext(), 4f);
        glp.setMargins(m, m, m, m);
        tile.setLayoutParams(glp);

        // Top row: Live 3-Circle Color Swatches + Active Badge
        LinearLayout top = new LinearLayout(requireContext());
        top.setOrientation(LinearLayout.HORIZONTAL);
        top.setGravity(Gravity.CENTER_VERTICAL);

        int dotPx = DragonUiUtils.dp(requireContext(), 14f);
        int dotGap = DragonUiUtils.dp(requireContext(), 5f);
        int[] swatchColors = new int[]{preview.surface0, preview.accent, preview.accentSecondary};
        for (int i = 0; i < swatchColors.length; i++) {
            View dot = new View(requireContext());
            LinearLayout.LayoutParams dlp = new LinearLayout.LayoutParams(dotPx, dotPx);
            if (i > 0) dlp.setMarginStart(dotGap);
            dot.setLayoutParams(dlp);
            dot.setBackground(DragonUiUtils.makeSwatchCircle(requireContext(), swatchColors[i], Color.argb(120, 255, 255, 255)));
            top.addView(dot);
        }

        View spacer = new View(requireContext());
        spacer.setLayoutParams(new LinearLayout.LayoutParams(0, 1, 1f));
        top.addView(spacer);

        if (active) {
            TextView badge = new TextView(requireContext());
            badge.setText(R.string.dragon_active_badge);
            badge.setTextSize(TypedValue.COMPLEX_UNIT_SP, 9.5f);
            badge.setTypeface(null, android.graphics.Typeface.BOLD);
            badge.setTextColor(cur.accent);
            badge.setPadding(DragonUiUtils.dp(requireContext(), 7f), DragonUiUtils.dp(requireContext(), 2f),
                    DragonUiUtils.dp(requireContext(), 7f), DragonUiUtils.dp(requireContext(), 2f));
            badge.setBackground(DragonUiUtils.makePillBadge(requireContext(), cur.accentContainer, Color.TRANSPARENT));
            top.addView(badge);
        }

        TextView titleTv = new TextView(requireContext());
        LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        tlp.topMargin = DragonUiUtils.dp(requireContext(), 8f);
        titleTv.setLayoutParams(tlp);
        titleTv.setText(BiDiUtils.isolate(displayName));
        titleTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        titleTv.setTypeface(null, android.graphics.Typeface.BOLD);
        titleTv.setTextColor(active ? cur.accent : cur.textPrimary);
        titleTv.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        tile.addView(top);
        tile.addView(titleTv);
        tile.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            DragonThemeManager.setTheme(themeId);
            Toast.makeText(requireContext(), R.string.dragon_theme_applied_toast, Toast.LENGTH_SHORT).show();
        });
        DragonUiUtils.applyPressScale(tile);
        grid.addView(tile);
    }

    // ==================== CATEGORY 6: MISCELLANEOUS ====================
    private void buildMiscCategory(@NonNull DragonThemeManager.Palette p) {
        addDetailHeader(getString(R.string.dragon_settings_cat_misc),
                getString(R.string.preference_misc_description), p);

        LinearLayout card = addCard(p);
        addSwitchRow(card, getString(R.string.mcl_setting_check_libraries),
                getString(R.string.mcl_setting_check_libraries_subtitle),
                LauncherPreferences.PREF_CHECK_LIBRARY_SHA,
                checked -> {
                    prefs().edit().putBoolean("checkLibraries", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        addSwitchRow(card, getString(R.string.preference_verify_manifest_title),
                getString(R.string.preference_verify_manifest_description),
                LauncherPreferences.PREF_VERIFY_MANIFEST,
                checked -> {
                    prefs().edit().putBoolean("verifyManifest", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        String[] dlNames = getResources().getStringArray(R.array.download_source_names);
        String[] dlVals = getResources().getStringArray(R.array.download_source_values);
        addPickerRow(card, getString(R.string.preference_download_source_title),
                LauncherPreferences.PREF_DOWNLOAD_SOURCE, dlNames, dlVals,
                val -> {
                    prefs().edit().putString("downloadSource", val).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        addSwitchRow(card, getString(R.string.arc_capes_title),
                getString(R.string.arc_capes_desc),
                LauncherPreferences.PREF_ARC_CAPES,
                checked -> {
                    prefs().edit().putBoolean("arc_capes", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        addSwitchRow(card, getString(R.string.preference_vulkan_driver_system_title),
                getString(R.string.preference_vulkan_driver_system_description),
                LauncherPreferences.PREF_ZINK_PREFER_SYSTEM_DRIVER,
                checked -> {
                    prefs().edit().putBoolean("zinkPreferSystemDriver", checked).apply();
                    syncPrefs();
                }, p);
        addCardDivider(card, p);

        // Re-verify game asset stamps (clears version_verified.stamp)
        addActionRow(card, R.drawable.ic_dragon_refresh,
                getString(R.string.dragon_reverify_assets_title),
                getString(R.string.dragon_reverify_assets_desc),
                () -> {
                    int cleared = MinecraftDownloader.clearAllAssetStamps();
                    prefs().edit().putBoolean("dragon_force_reverify_assets", true).apply();
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_reverify_assets_toast, cleared)),
                            Toast.LENGTH_LONG).show();
                }, p);
        addCardDivider(card, p);

        // Optional CurseForge Core API key editor
        String cfSummary = ApiConfig.isCurseForgeConfigured()
                ? getString(R.string.dragon_cf_key_configured)
                : getString(R.string.dragon_cf_key_not_configured);
        addActionRow(card, R.drawable.ic_dragon_mods,
                getString(R.string.dragon_cf_key_dialog_title),
                cfSummary,
                this::showCurseForgeKeyDialog, p);

        Activity act = getActivity();
        if (act instanceof LauncherActivity && !((LauncherActivity) act).checkForNotificationPermission()) {
            addCardDivider(card, p);
            addActionRow(card, R.drawable.ic_dragon_bolt,
                    getString(R.string.preference_ask_for_notification_title),
                    getString(R.string.preference_ask_for_notification_description),
                    () -> ((LauncherActivity) act).askForNotificationPermission(this::renderAll), p);
        }
    }

    // ==================== CATEGORY 7: ABOUT, DEVELOPER & GITHUB AUTO-UPDATER ====================
    private void buildAboutCategory(@NonNull DragonThemeManager.Palette p) {
        addDetailHeader(getString(R.string.dragon_settings_cat_about),
                getString(R.string.dragon_about_header_sub), p);

        // 1. Brand & Mission Card
        LinearLayout brandCard = addCard(p);
        LinearLayout brandRow = new LinearLayout(requireContext());
        brandRow.setOrientation(LinearLayout.HORIZONTAL);
        brandRow.setGravity(Gravity.CENTER_VERTICAL);
        brandRow.setPadding(0, DragonUiUtils.dp(requireContext(), 6f), 0, DragonUiUtils.dp(requireContext(), 6f));

        ImageView logo = new ImageView(requireContext());
        int logoPx = DragonUiUtils.dp(requireContext(), 44f);
        logo.setLayoutParams(new LinearLayout.LayoutParams(logoPx, logoPx));
        logo.setImageResource(R.drawable.dragon_logo);

        LinearLayout brandInfo = new LinearLayout(requireContext());
        brandInfo.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams blp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        blp.setMarginStart(DragonUiUtils.dp(requireContext(), 12f));
        brandInfo.setLayoutParams(blp);

        LinearLayout titleRow = new LinearLayout(requireContext());
        titleRow.setOrientation(LinearLayout.HORIZONTAL);
        titleRow.setGravity(Gravity.CENTER_VERTICAL);

        TextView appTitle = new TextView(requireContext());
        appTitle.setText(R.string.app_short_name);
        appTitle.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15.5f);
        appTitle.setTypeface(null, android.graphics.Typeface.BOLD);
        appTitle.setTextColor(p.textPrimary);

        TextView verPill = new TextView(requireContext());
        LinearLayout.LayoutParams vlp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        vlp.setMarginStart(DragonUiUtils.dp(requireContext(), 8f));
        verPill.setLayoutParams(vlp);
        verPill.setText(BiDiUtils.ltr("v" + BuildConfig.VERSION_NAME));
        verPill.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10.5f);
        verPill.setTypeface(null, android.graphics.Typeface.BOLD);
        verPill.setTextColor(p.accent);
        verPill.setPadding(DragonUiUtils.dp(requireContext(), 8f), DragonUiUtils.dp(requireContext(), 2f),
                DragonUiUtils.dp(requireContext(), 8f), DragonUiUtils.dp(requireContext(), 2f));
        verPill.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.TRANSPARENT));
        DragonUiUtils.applyTabularNumbers(verPill);

        titleRow.addView(appTitle);
        titleRow.addView(verPill);

        TextView mission = new TextView(requireContext());
        LinearLayout.LayoutParams mlp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        mlp.topMargin = DragonUiUtils.dp(requireContext(), 4f);
        mission.setLayoutParams(mlp);
        mission.setText(BiDiUtils.isolate(getString(R.string.dragon_about_mission)));
        mission.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        mission.setLineSpacing(0f, 1.2f);
        mission.setTextColor(p.textSecondary);
        mission.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        brandInfo.addView(titleRow);
        brandInfo.addView(mission);
        brandRow.addView(logo);
        brandRow.addView(brandInfo);
        brandCard.addView(brandRow);

        // 2. Real Developer Card (AHMAD DRAGON — NeuroCodeX + Direct Telegram + GitHub)
        LinearLayout devCard = addCard(p);
        TextView devLabel = new TextView(requireContext());
        devLabel.setText(R.string.dragon_about_dev_label);
        devLabel.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
        devLabel.setTypeface(null, android.graphics.Typeface.BOLD);
        devLabel.setTextColor(p.textSecondary);
        devLabel.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        devLabel.setPadding(0, DragonUiUtils.dp(requireContext(), 4f), 0, 0);

        TextView devName = new TextView(requireContext());
        devName.setText(BiDiUtils.ltr(DeveloperConfig.DEVELOPER_NAME));
        devName.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f);
        devName.setTypeface(null, android.graphics.Typeface.BOLD);
        devName.setTextColor(p.accent);
        devName.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        TextView devRole = new TextView(requireContext());
        devRole.setText(BiDiUtils.isolate(getString(R.string.dragon_about_dev_role, BiDiUtils.ltr(DeveloperConfig.TEAM_NAME))));
        devRole.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        devRole.setTextColor(p.textSecondary);
        devRole.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        devCard.addView(devLabel);
        devCard.addView(devName);
        devCard.addView(devRole);

        LinearLayout socialRow = new LinearLayout(requireContext());
        socialRow.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams srLp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        srLp.topMargin = DragonUiUtils.dp(requireContext(), 10f);
        srLp.bottomMargin = DragonUiUtils.dp(requireContext(), 4f);
        socialRow.setLayoutParams(srLp);

        View tgBtn = buildCompactActionButton(
                R.drawable.ic_dragon_telegram,
                getString(R.string.dragon_about_telegram_btn),
                true,
                Color.parseColor("#0EA5E9"),
                () -> openExternalUrl(DeveloperConfig.TELEGRAM_URL),
                p
        );
        LinearLayout.LayoutParams tgLp = new LinearLayout.LayoutParams(0, DragonUiUtils.dp(requireContext(), 42f), 1.15f);
        tgLp.setMarginEnd(DragonUiUtils.dp(requireContext(), 6f));
        tgBtn.setLayoutParams(tgLp);

        View ghBtn = buildCompactActionButton(
                R.drawable.ic_dragon_github,
                getString(R.string.dragon_about_github_btn),
                false,
                p.textPrimary,
                () -> openExternalUrl(DeveloperConfig.GITHUB_REPO_URL),
                p
        );
        LinearLayout.LayoutParams ghLp = new LinearLayout.LayoutParams(0, DragonUiUtils.dp(requireContext(), 42f), 0.85f);
        ghLp.setMarginStart(DragonUiUtils.dp(requireContext(), 6f));
        ghBtn.setLayoutParams(ghLp);

        socialRow.addView(tgBtn);
        socialRow.addView(ghBtn);
        devCard.addView(socialRow);

        // 3. GitHub Auto-Updater Card
        LinearLayout updateCard = addCard(p);
        TextView updTitle = new TextView(requireContext());
        updTitle.setText(R.string.dragon_update_card_title);
        updTitle.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f);
        updTitle.setTypeface(null, android.graphics.Typeface.BOLD);
        updTitle.setTextColor(p.textPrimary);
        updTitle.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        updTitle.setPadding(0, DragonUiUtils.dp(requireContext(), 4f), 0, 0);

        TextView updDesc = new TextView(requireContext());
        updDesc.setText(BiDiUtils.isolate(getString(R.string.dragon_update_card_desc, BiDiUtils.ltr(BuildConfig.VERSION_NAME))));
        updDesc.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        updDesc.setTextColor(p.textSecondary);
        updDesc.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        LinearLayout.LayoutParams udlp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        udlp.topMargin = DragonUiUtils.dp(requireContext(), 3f);
        udlp.bottomMargin = DragonUiUtils.dp(requireContext(), 10f);
        updDesc.setLayoutParams(udlp);

        View checkBtn = buildCompactActionButton(
                R.drawable.ic_dragon_update,
                getString(R.string.dragon_update_check_btn),
                true,
                p.accent,
                () -> DragonUpdater.checkAndPrompt(requireActivity()),
                p
        );
        LinearLayout.LayoutParams cblp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, DragonUiUtils.dp(requireContext(), 44f));
        cblp.bottomMargin = DragonUiUtils.dp(requireContext(), 4f);
        checkBtn.setLayoutParams(cblp);

        updateCard.addView(updTitle);
        updateCard.addView(updDesc);
        updateCard.addView(checkBtn);
        addCardDivider(updateCard, p);
        addSwitchRow(updateCard,
                getString(R.string.dragon_update_auto_check_title),
                getString(R.string.dragon_update_auto_check_desc),
                prefs().getBoolean(DragonUpdater.PREF_AUTO_CHECK_UPDATES, true),
                checked -> prefs().edit().putBoolean(DragonUpdater.PREF_AUTO_CHECK_UPDATES, checked).apply(),
                p);

        // 4. Device Diagnostics & Support Report Card
        LinearLayout diagCard = addCard(p);
        TextView diagTitle = new TextView(requireContext());
        diagTitle.setText(R.string.dragon_diag_card_title);
        diagTitle.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13.5f);
        diagTitle.setTypeface(null, android.graphics.Typeface.BOLD);
        diagTitle.setTextColor(p.textPrimary);
        diagTitle.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        diagTitle.setPadding(0, DragonUiUtils.dp(requireContext(), 4f), 0, 0);

        TextView diagSummary = new TextView(requireContext());
        diagSummary.setText(BiDiUtils.ltr(DragonDiagnostics.buildCompactSummary(requireContext())));
        diagSummary.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
        diagSummary.setTextColor(p.textSecondary);
        diagSummary.setLineSpacing(0f, 1.2f);
        diagSummary.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        DragonUiUtils.applyTabularNumbers(diagSummary);
        LinearLayout.LayoutParams dslp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        dslp.topMargin = DragonUiUtils.dp(requireContext(), 4f);
        dslp.bottomMargin = DragonUiUtils.dp(requireContext(), 8f);
        diagSummary.setLayoutParams(dslp);

        View copyDiagBtn = buildCompactActionButton(
                R.drawable.ic_dragon_copy,
                getString(R.string.dragon_diag_copy_btn),
                false,
                p.textPrimary,
                () -> DragonDiagnostics.copyReportToClipboard(requireContext()),
                p
        );
        LinearLayout.LayoutParams dblp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, DragonUiUtils.dp(requireContext(), 40f));
        dblp.bottomMargin = DragonUiUtils.dp(requireContext(), 4f);
        copyDiagBtn.setLayoutParams(dblp);

        diagCard.addView(diagTitle);
        diagCard.addView(diagSummary);
        diagCard.addView(copyDiagBtn);
    }

    private View buildCompactActionButton(@DrawableRes int iconRes, String label, boolean primaryFilled,
                                          int tintColor, Runnable onClick, DragonThemeManager.Palette p) {
        LinearLayout btn = new LinearLayout(requireContext());
        btn.setOrientation(LinearLayout.HORIZONTAL);
        btn.setGravity(Gravity.CENTER);
        btn.setClickable(true);
        btn.setFocusable(true);
        btn.setPadding(DragonUiUtils.dp(requireContext(), 12f), 0, DragonUiUtils.dp(requireContext(), 12f), 0);

        int fg;
        if (primaryFilled && tintColor == p.accent) {
            btn.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 11f));
            fg = p.onAccent;
        } else if (primaryFilled) {
            btn.setBackground(DragonUiUtils.makeRippleCard(
                    requireContext(),
                    Color.argb(40, Color.red(tintColor), Color.green(tintColor), Color.blue(tintColor)),
                    Color.argb(130, Color.red(tintColor), Color.green(tintColor), Color.blue(tintColor)),
                    11f));
            fg = tintColor;
        } else {
            btn.setBackground(DragonUiUtils.makeOutlinedButton(requireContext(), 11f));
            fg = p.textPrimary;
        }

        ImageView iv = new ImageView(requireContext());
        int px = DragonUiUtils.dp(requireContext(), 17f);
        iv.setLayoutParams(new LinearLayout.LayoutParams(px, px));
        iv.setImageResource(iconRes);
        iv.setImageTintList(ColorStateList.valueOf(fg));

        TextView tv = new TextView(requireContext());
        LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        tlp.setMarginStart(DragonUiUtils.dp(requireContext(), 7f));
        tv.setLayoutParams(tlp);
        tv.setText(BiDiUtils.isolate(label));
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f);
        tv.setTypeface(null, android.graphics.Typeface.BOLD);
        tv.setTextColor(fg);
        tv.setMaxLines(1);
        tv.setEllipsize(TextUtils.TruncateAt.END);

        btn.addView(iv);
        btn.addView(tv);
        btn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            onClick.run();
        });
        DragonUiUtils.applyPressScale(btn);
        return btn;
    }

    private void openExternalUrl(@NonNull String url) {
        try {
            Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            startActivity(intent);
        } catch (Throwable e) {
            Toast.makeText(requireContext(), BiDiUtils.ltr(url), Toast.LENGTH_LONG).show();
        }
    }

    private void showCurseForgeKeyDialog() {
        EditText input = new EditText(requireContext());
        input.setSingleLine(true);
        input.setText(ApiConfig.isCurseForgeConfigured() ? ApiConfig.getCurseForgeApiKey() : "");
        input.setHint("$2a$10$...");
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
                    renderAll();
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    private void showJvmArgsDialog() {
        EditText input = new EditText(requireContext());
        input.setSingleLine(true);
        input.setText(LauncherPreferences.PREF_CUSTOM_JAVA_ARGS);
        input.setHint("-XX:+UseG1GC ...");
        int pad = DragonUiUtils.dp(requireContext(), 16f);
        LinearLayout wrap = new LinearLayout(requireContext());
        wrap.setPadding(pad, pad / 2, pad, pad / 2);
        wrap.addView(input, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        new AlertDialog.Builder(requireContext())
                .setTitle(R.string.mcl_setting_title_javaargs)
                .setView(wrap)
                .setPositiveButton(android.R.string.ok, (d, w) -> {
                    prefs().edit().putString("javaArgs", input.getText().toString().trim()).apply();
                    syncPrefs();
                    renderAll();
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }

    // ==================== UNIFIED CARD & CONTROL BUILDERS ====================
    private void addDetailHeader(String title, String subtitle, DragonThemeManager.Palette p) {
        TextView t = new TextView(requireContext());
        t.setText(BiDiUtils.isolate(title));
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f);
        t.setTypeface(null, android.graphics.Typeface.BOLD);
        t.setTextColor(p.textPrimary);
        t.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        TextView s = new TextView(requireContext());
        s.setText(BiDiUtils.isolate(subtitle));
        s.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        s.setTextColor(p.textSecondary);
        s.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        LinearLayout.LayoutParams slp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        slp.topMargin = DragonUiUtils.dp(requireContext(), 2f);
        slp.bottomMargin = DragonUiUtils.dp(requireContext(), 10f);
        s.setLayoutParams(slp);

        mDetailContainer.addView(t);
        mDetailContainer.addView(s);
    }

    private LinearLayout addCard(DragonThemeManager.Palette p) {
        LinearLayout card = new LinearLayout(requireContext());
        card.setOrientation(LinearLayout.VERTICAL);
        int pad = DragonUiUtils.dp(requireContext(), 12f);
        card.setPadding(pad, DragonUiUtils.dp(requireContext(), 6f), pad, DragonUiUtils.dp(requireContext(), 6f));
        card.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.bottomMargin = DragonUiUtils.dp(requireContext(), 10f);
        card.setLayoutParams(lp);
        mDetailContainer.addView(card);
        return card;
    }

    private void addCardDivider(LinearLayout card, DragonThemeManager.Palette p) {
        View div = new View(requireContext());
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 1);
        lp.topMargin = DragonUiUtils.dp(requireContext(), 4f);
        lp.bottomMargin = DragonUiUtils.dp(requireContext(), 4f);
        div.setLayoutParams(lp);
        div.setBackgroundColor(p.hairlineSoft);
        card.addView(div);
    }

    private interface BooleanConsumer { void accept(boolean v); }
    private interface IntConsumer { void accept(int v); }
    private interface StringConsumer { void accept(String v); }

    private void addSwitchRow(LinearLayout card, String title, String desc, boolean initial,
                              BooleanConsumer onChange, DragonThemeManager.Palette p) {
        LinearLayout row = new LinearLayout(requireContext());
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setMinimumHeight(DragonUiUtils.dp(requireContext(), 48f));
        row.setPadding(0, DragonUiUtils.dp(requireContext(), 6f), 0, DragonUiUtils.dp(requireContext(), 6f));

        LinearLayout textCol = new LinearLayout(requireContext());
        textCol.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams colLp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        colLp.setMarginEnd(DragonUiUtils.dp(requireContext(), 10f));
        textCol.setLayoutParams(colLp);

        TextView t = new TextView(requireContext());
        t.setText(BiDiUtils.isolate(title));
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        t.setTypeface(null, android.graphics.Typeface.BOLD);
        t.setTextColor(p.textPrimary);
        t.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        TextView d = new TextView(requireContext());
        d.setText(BiDiUtils.isolate(desc));
        d.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
        d.setTextColor(p.textSecondary);
        d.setLineSpacing(0f, 1.15f);
        d.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        textCol.addView(t);
        if (desc != null && !desc.trim().isEmpty()) textCol.addView(d);

        SwitchCompat sw = new SwitchCompat(requireContext());
        sw.setChecked(initial);
        sw.setThumbTintList(new ColorStateList(
                new int[][]{new int[]{android.R.attr.state_checked}, new int[]{}},
                new int[]{p.accent, p.textSecondary}
        ));
        sw.setTrackTintList(new ColorStateList(
                new int[][]{new int[]{android.R.attr.state_checked}, new int[]{}},
                new int[]{p.accentContainer, p.surface2}
        ));
        sw.setOnCheckedChangeListener((btn, isChecked) -> {
            DragonUiUtils.hapticTap(btn);
            onChange.accept(isChecked);
        });

        row.setOnClickListener(v -> sw.toggle());
        row.addView(textCol);
        row.addView(sw);
        card.addView(row);
    }

    private void addSliderRow(LinearLayout card, String title, String desc,
                              int min, int max, int step, int current, String suffix,
                              IntConsumer onChange, DragonThemeManager.Palette p) {
        LinearLayout block = new LinearLayout(requireContext());
        block.setOrientation(LinearLayout.VERTICAL);
        block.setPadding(0, DragonUiUtils.dp(requireContext(), 6f), 0, DragonUiUtils.dp(requireContext(), 6f));

        LinearLayout head = new LinearLayout(requireContext());
        head.setOrientation(LinearLayout.HORIZONTAL);
        head.setGravity(Gravity.CENTER_VERTICAL);

        TextView t = new TextView(requireContext());
        t.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        t.setText(BiDiUtils.isolate(title));
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        t.setTypeface(null, android.graphics.Typeface.BOLD);
        t.setTextColor(p.textPrimary);
        t.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        TextView valPill = new TextView(requireContext());
        valPill.setText(BiDiUtils.ltr(current + suffix));
        valPill.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        valPill.setTypeface(null, android.graphics.Typeface.BOLD);
        valPill.setTextColor(p.accent);
        valPill.setPadding(DragonUiUtils.dp(requireContext(), 9f), DragonUiUtils.dp(requireContext(), 2f),
                DragonUiUtils.dp(requireContext(), 9f), DragonUiUtils.dp(requireContext(), 2f));
        valPill.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.TRANSPARENT));
        DragonUiUtils.applyTabularNumbers(valPill);

        head.addView(t);
        head.addView(valPill);
        block.addView(head);

        if (desc != null && !desc.trim().isEmpty()) {
            TextView d = new TextView(requireContext());
            d.setText(BiDiUtils.isolate(desc));
            d.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
            d.setTextColor(p.textSecondary);
            d.setLineSpacing(0f, 1.15f);
            d.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
            block.addView(d);
        }

        SeekBar bar = new SeekBar(requireContext());
        int totalSteps = Math.max(1, (max - min) / Math.max(1, step));
        bar.setMax(totalSteps);
        bar.setProgress(Math.max(0, Math.min(totalSteps, (current - min) / Math.max(1, step))));
        bar.setProgressTintList(ColorStateList.valueOf(p.accent));
        bar.setThumbTintList(ColorStateList.valueOf(p.accent));
        LinearLayout.LayoutParams blp = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        blp.topMargin = DragonUiUtils.dp(requireContext(), 4f);
        bar.setLayoutParams(blp);

        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar seekBar, int progress, boolean fromUser) {
                int v = Math.min(max, min + progress * step);
                valPill.setText(BiDiUtils.ltr(v + suffix));
                if (fromUser) onChange.accept(v);
            }

            @Override
            public void onStartTrackingTouch(SeekBar seekBar) {}

            @Override
            public void onStopTrackingTouch(SeekBar seekBar) {
                DragonUiUtils.hapticTap(seekBar);
            }
        });
        block.addView(bar);
        card.addView(block);
    }

    private void addPickerRow(LinearLayout card, String title, String currentVal,
                              String[] names, String[] values,
                              StringConsumer onSelected, DragonThemeManager.Palette p) {
        int currentIdx = 0;
        String currentLabel = names.length > 0 ? names[0] : "";
        for (int i = 0; i < values.length && i < names.length; i++) {
            if (values[i].equals(currentVal)) {
                currentIdx = i;
                currentLabel = names[i];
                break;
            }
        }
        final int checked = currentIdx;
        final String[] safeNames = new String[names.length];
        for (int i = 0; i < names.length; i++) {
            safeNames[i] = BiDiUtils.isolate(names[i]);
        }
        addActionRow(card, R.drawable.ic_dragon_sliders, title, currentLabel, () -> {
            new AlertDialog.Builder(requireContext())
                    .setTitle(BiDiUtils.isolate(title))
                    .setSingleChoiceItems(safeNames, checked, (dlg, which) -> {
                        if (which >= 0 && which < values.length) {
                            onSelected.accept(values[which]);
                            renderAll();
                        }
                        dlg.dismiss();
                    })
                    .setNegativeButton(android.R.string.cancel, null)
                    .show();
        }, p);
    }

    private void addActionRow(LinearLayout card, @DrawableRes int iconRes, String title, String subtitle,
                              Runnable onClick, DragonThemeManager.Palette p) {
        LinearLayout row = new LinearLayout(requireContext());
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setMinimumHeight(DragonUiUtils.dp(requireContext(), 48f));
        row.setPadding(DragonUiUtils.dp(requireContext(), 4f), DragonUiUtils.dp(requireContext(), 7f),
                DragonUiUtils.dp(requireContext(), 4f), DragonUiUtils.dp(requireContext(), 7f));
        row.setClickable(true);
        row.setFocusable(true);
        row.setBackground(DragonUiUtils.makeRippleCard(requireContext(), Color.TRANSPARENT, Color.TRANSPARENT, 10f));

        ImageView icon = new ImageView(requireContext());
        int px = DragonUiUtils.dp(requireContext(), 19f);
        icon.setLayoutParams(new LinearLayout.LayoutParams(px, px));
        icon.setImageResource(iconRes);
        icon.setImageTintList(ColorStateList.valueOf(p.accent));

        LinearLayout col = new LinearLayout(requireContext());
        col.setOrientation(LinearLayout.VERTICAL);
        LinearLayout.LayoutParams clp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        clp.setMarginStart(DragonUiUtils.dp(requireContext(), 10f));
        clp.setMarginEnd(DragonUiUtils.dp(requireContext(), 8f));
        col.setLayoutParams(clp);

        TextView t = new TextView(requireContext());
        t.setText(BiDiUtils.isolate(title));
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        t.setTypeface(null, android.graphics.Typeface.BOLD);
        t.setTextColor(p.textPrimary);
        t.setMaxLines(1);
        t.setEllipsize(TextUtils.TruncateAt.END);
        t.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        TextView s = new TextView(requireContext());
        s.setText(BiDiUtils.isolate(subtitle));
        s.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
        s.setTextColor(p.textSecondary);
        s.setMaxLines(2);
        s.setEllipsize(TextUtils.TruncateAt.END);
        s.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

        col.addView(t);
        if (subtitle != null && !subtitle.trim().isEmpty()) col.addView(s);

        ImageView chevron = new ImageView(requireContext());
        int chevPx = DragonUiUtils.dp(requireContext(), 16f);
        chevron.setLayoutParams(new LinearLayout.LayoutParams(chevPx, chevPx));
        chevron.setImageResource(R.drawable.ic_dragon_chevron_end);
        chevron.setImageTintList(ColorStateList.valueOf(p.textSecondary));

        row.addView(icon);
        row.addView(col);
        row.addView(chevron);
        row.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            onClick.run();
        });
        card.addView(row);
    }
}
