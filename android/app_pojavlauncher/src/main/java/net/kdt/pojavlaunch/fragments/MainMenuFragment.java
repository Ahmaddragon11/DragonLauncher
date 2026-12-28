package net.kdt.pojavlaunch.fragments;

import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.os.Bundle;
import android.view.View;
import android.widget.ImageView;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;

import com.ahmaddragon.dragonlauncher.BiDiUtils;
import com.ahmaddragon.dragonlauncher.DragonBootBoostPack;
import com.ahmaddragon.dragonlauncher.DragonControlsManager;
import com.ahmaddragon.dragonlauncher.DragonInstanceManager;
import com.ahmaddragon.dragonlauncher.DragonLowEndEngine;
import com.ahmaddragon.dragonlauncher.DragonModsFragment;
import com.ahmaddragon.dragonlauncher.DragonPerformanceProfile;
import com.ahmaddragon.dragonlauncher.DragonRuntimeDownloader;
import com.ahmaddragon.dragonlauncher.DragonSettingsFragment;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.ahmaddragon.dragonlauncher.DragonUiUtils;
import com.ahmaddragon.dragonlauncher.JreCompatibilityResolver;
import com.ahmaddragon.dragonlauncher.ModStoreRepository;
import com.kdt.mcgui.mcVersionSpinner;

import net.kdt.pojavlaunch.CustomControlsActivity;
import net.kdt.pojavlaunch.LauncherActivity;
import net.kdt.pojavlaunch.PojavApplication;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.extra.ExtraConstants;
import net.kdt.pojavlaunch.extra.ExtraCore;
import net.kdt.pojavlaunch.multirt.MultiRTUtils;
import net.kdt.pojavlaunch.multirt.Runtime;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.progresskeeper.ProgressKeeper;
import net.kdt.pojavlaunch.progresskeeper.TaskCountListener;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class MainMenuFragment extends Fragment
        implements DragonThemeManager.ThemeChangeListener, DragonLowEndEngine.ProfileChangeListener {
    public static final String TAG = "MainMenuFragment";
    private static final Pattern MC_VER_PATTERN = Pattern.compile("(1\\.\\d+(?:\\.\\d+)?)");

    private static int sLastTab = 0;

    private View mRootView;
    private View mTabPlay, mTabMods, mTabControls, mTabBoost;

    // Play Tab
    private View mInstanceCard, mInstanceSelectorBox, mPlayPerfCard, mLaunchCard;
    private View mBtnNewVersion, mBtnEditVersion;
    private TextView mTextNewVersion, mTextEditVersion;
    private ImageView mIconNewVersion, mIconEditVersion, mInstanceChevron;
    private TextView mBadgeTier, mBadgeLoader, mBadgeVer;
    private TextView mPerfActiveTag, mPlayPerfSummary, mBtnChangePerf;
    private TextView mLaunchSpecLoader, mLaunchSpecJre, mLaunchSpecGpu, mLaunchBrandSubtitle;
    private View mRamHealthBox, mRamHealthDot;
    private TextView mRamHealthText;
    private View mBtnBootBoostPack;
    private ImageView mIconBootBoostPack;
    private TextView mTextBootBoostPack;
    private View mPlayButton;
    private ImageView mPlayButtonIcon;
    private TextView mPlayButtonText;
    private ProgressBar mPlayProgress;
    private mcVersionSpinner mVersionSpinner;

    // Bento Mods Hub Tab
    private View mModsHeroCard, mBtnOpenContentStore, mBtnShortcutShaders, mBtnShortcutPacks, mCardInstallJar;
    private View mCardFabric, mCardForge, mCardOptiFine, mCardQuilt;
    private ImageView mIconOpenContentStore;
    private TextView mTextOpenContentStore, mBentoInstancePill;
    private TextView mBadgeModrinth, mBadgeCurseForge, mBadgeAutoDeps;
    private TextView mBadgeFabric, mBadgeForge, mBadgeOptiFine, mBadgeQuilt;
    private TextView mPillStateFabric, mPillStateForge, mPillStateOptiFine, mPillStateQuilt;
    private TextView mSubModsStore, mSubLoaderQuilt;

    // Controls Tab
    private View mCtrlCardDefault, mCtrlCardLite, mCtrlCardPvp, mCtrlCardJoystick;
    private TextView mCtrlTitleDefault, mCtrlTitleLite, mCtrlTitlePvp, mCtrlTitleJoystick;
    private TextView mCtrlDescDefault, mCtrlDescLite, mCtrlDescPvp, mCtrlDescJoystick;
    private TextView mCtrlBadgeDefault, mCtrlBadgeLite, mCtrlBadgePvp, mCtrlBadgeJoystick;
    private ImageView mCtrlIconDefault, mCtrlIconLite, mCtrlIconPvp, mCtrlIconJoystick;
    private View mCtrlActionsCard, mBtnOpenEditor;
    private ImageView mIconOpenEditor;
    private TextView mTextOpenEditor, mBtnCtrlSettings, mBtnGamepadMapper;

    // Performance Tab
    private View mChipPotato, mChipPerformance, mChipBalanced, mChipCustom;
    private TextView mChipPotatoTitle, mChipPerformanceTitle, mChipBalancedTitle, mChipCustomTitle;
    private TextView mChipPotatoSub, mChipPerformanceSub, mChipBalancedSub, mChipCustomSub;
    private TextView mChipPotatoBadge, mChipPerformanceBadge, mChipBalancedBadge, mChipCustomBadge;
    private ImageView mChipPotatoIcon, mChipPerformanceIcon, mChipBalancedIcon, mChipCustomIcon;
    private View mPerfTelemetryBar, mCardAutoTune, mCardJre;
    private TextView mPerfTelemetry, mBoostDeviceDetails, mTitleJreCard;
    private View mJrePill8, mJrePill17, mJrePill21, mJrePill25;
    private View mJreDot8, mJreDot17, mJreDot21, mJreDot25;
    private TextView mJreText8, mJreText17, mJreText21, mJreText25;

    // Async cached snapshots to eliminate UI thread disk stalls
    private volatile boolean mHasJre8, mHasJre17, mHasJre21, mHasJre25;
    private volatile JreCompatibilityResolver.ResolutionResult mLastJreResolution;
    private volatile DragonLowEndEngine.DeviceInfo mCachedDeviceInfo;
    private volatile int mCachedModsCount, mCachedShadersCount;
    private volatile String mCachedCountsVerId = "";

    private final TaskCountListener mPlayTaskListener = taskCount -> Tools.runOnUiThread(() -> {
        if (!isAdded() || mPlayButtonText == null) return;
        boolean busy = taskCount > 0;
        mPlayButtonText.setText(busy ? R.string.dragon_btn_play_busy : R.string.dragon_btn_play_main);
        if (mPlayButtonIcon != null) {
            mPlayButtonIcon.setVisibility(busy ? View.GONE : View.VISIBLE);
        }
        if (mPlayProgress != null) {
            mPlayProgress.setVisibility(busy ? View.VISIBLE : View.GONE);
        }
    });

    public MainMenuFragment() {
        super(R.layout.fragment_launcher);
    }

    @Override
    public void onViewCreated(@NonNull View view, @Nullable Bundle savedInstanceState) {
        mRootView = view;
        bindAllViews(view);
        applyStaticBiDiStrings();
        setupListeners();
        DragonThemeManager.addThemeChangeListener(this);
        DragonLowEndEngine.addProfileChangeListener(this);
        ProgressKeeper.addTaskCountListener(mPlayTaskListener);

        if (getContext() != null) {
            DragonLowEndEngine.ensureProfileConsistency(requireContext());
        }
        selectTab(sLastTab);
        applyTheme(DragonThemeManager.getPalette());
        refreshQuickUiState();
        refreshAsyncData();
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        DragonThemeManager.removeThemeChangeListener(this);
        DragonLowEndEngine.removeProfileChangeListener(this);
        ProgressKeeper.removeTaskCountListener(mPlayTaskListener);
    }

    @Override
    public void onDragonThemeChanged(@NonNull DragonThemeManager.Palette palette) {
        if (!isAdded() || getActivity() == null) return;
        getActivity().runOnUiThread(() -> {
            applyTheme(palette);
            refreshQuickUiState();
        });
    }

    @Override
    public void onPerformanceProfileChanged(@NonNull DragonPerformanceProfile profile) {
        if (!isAdded() || getActivity() == null) return;
        getActivity().runOnUiThread(this::refreshQuickUiState);
    }

    private void bindAllViews(@NonNull View v) {
        mTabPlay = v.findViewById(R.id.tab_content_play);
        mTabMods = v.findViewById(R.id.tab_content_mods);
        mTabControls = v.findViewById(R.id.tab_content_controls);
        mTabBoost = v.findViewById(R.id.tab_content_boost);

        // Play
        mInstanceCard = v.findViewById(R.id.dragon_instance_card);
        mInstanceSelectorBox = v.findViewById(R.id.dragon_instance_selector_box);
        mPlayPerfCard = v.findViewById(R.id.dragon_play_perf_card);
        mLaunchCard = v.findViewById(R.id.dragon_launch_card);
        mVersionSpinner = v.findViewById(R.id.mc_version_spinner);
        mInstanceChevron = v.findViewById(R.id.dragon_instance_chevron);
        mBadgeTier = v.findViewById(R.id.dragon_instance_badge_tier);
        mBadgeLoader = v.findViewById(R.id.dragon_instance_badge_loader);
        mBadgeVer = v.findViewById(R.id.dragon_instance_badge_ver);
        mBtnNewVersion = v.findViewById(R.id.btn_new_version_home);
        mBtnEditVersion = v.findViewById(R.id.edit_profile_button);
        mTextNewVersion = v.findViewById(R.id.text_new_version_home);
        mTextEditVersion = v.findViewById(R.id.text_edit_profile_home);
        mIconNewVersion = v.findViewById(R.id.icon_new_version_home);
        mIconEditVersion = v.findViewById(R.id.icon_edit_profile_home);
        mPerfActiveTag = v.findViewById(R.id.dragon_perf_active_tag);
        mPlayPerfSummary = v.findViewById(R.id.dragon_play_perf_summary);
        mBtnChangePerf = v.findViewById(R.id.btn_change_perf_mode);
        mLaunchSpecLoader = v.findViewById(R.id.launch_spec_loader);
        mLaunchSpecJre = v.findViewById(R.id.launch_spec_jre);
        mLaunchSpecGpu = v.findViewById(R.id.launch_spec_gpu);
        mLaunchBrandSubtitle = v.findViewById(R.id.launch_brand_subtitle);
        mRamHealthBox = v.findViewById(R.id.dragon_ram_health_box);
        mRamHealthDot = v.findViewById(R.id.dragon_ram_health_dot);
        mRamHealthText = v.findViewById(R.id.dragon_ram_health_text);
        mBtnBootBoostPack = v.findViewById(R.id.btn_boot_boost_pack);
        mIconBootBoostPack = v.findViewById(R.id.icon_boot_boost_pack);
        mTextBootBoostPack = v.findViewById(R.id.text_boot_boost_pack);
        mPlayButton = v.findViewById(R.id.play_button);
        mPlayButtonIcon = v.findViewById(R.id.play_button_icon);
        mPlayButtonText = v.findViewById(R.id.play_button_text);
        mPlayProgress = v.findViewById(R.id.play_button_progress);

        // Bento Mods Hub
        mModsHeroCard = v.findViewById(R.id.card_open_mods_manager);
        mBtnOpenContentStore = v.findViewById(R.id.btn_open_content_store);
        mIconOpenContentStore = v.findViewById(R.id.icon_open_content_store);
        mTextOpenContentStore = v.findViewById(R.id.text_open_content_store);
        mBentoInstancePill = v.findViewById(R.id.bento_active_instance_pill);
        mBtnShortcutShaders = v.findViewById(R.id.btn_shortcut_shaders);
        mBtnShortcutPacks = v.findViewById(R.id.btn_shortcut_packs);
        mCardInstallJar = v.findViewById(R.id.install_jar_button);
        mCardFabric = v.findViewById(R.id.btn_install_fabric);
        mCardForge = v.findViewById(R.id.btn_install_forge);
        mCardOptiFine = v.findViewById(R.id.btn_install_optifine);
        mCardQuilt = v.findViewById(R.id.btn_install_quilt);
        mBadgeModrinth = v.findViewById(R.id.badge_mods_modrinth);
        mBadgeCurseForge = v.findViewById(R.id.badge_mods_curseforge);
        mBadgeAutoDeps = v.findViewById(R.id.badge_mods_autodeps);
        mBadgeFabric = v.findViewById(R.id.badge_loader_fabric);
        mBadgeForge = v.findViewById(R.id.badge_loader_forge);
        mBadgeOptiFine = v.findViewById(R.id.badge_loader_optifine);
        mBadgeQuilt = v.findViewById(R.id.badge_loader_quilt);
        mPillStateFabric = v.findViewById(R.id.pill_state_fabric);
        mPillStateForge = v.findViewById(R.id.pill_state_forge);
        mPillStateOptiFine = v.findViewById(R.id.pill_state_optifine);
        mPillStateQuilt = v.findViewById(R.id.pill_state_quilt);
        mSubModsStore = v.findViewById(R.id.sub_mods_hub_store);
        mSubLoaderQuilt = v.findViewById(R.id.sub_loader_quilt);

        // Controls
        mCtrlCardDefault = v.findViewById(R.id.ctrl_card_default);
        mCtrlCardLite = v.findViewById(R.id.ctrl_card_lite);
        mCtrlCardPvp = v.findViewById(R.id.ctrl_card_pvp);
        mCtrlCardJoystick = v.findViewById(R.id.ctrl_card_joystick);
        mCtrlTitleDefault = v.findViewById(R.id.ctrl_card_default_title);
        mCtrlTitleLite = v.findViewById(R.id.ctrl_card_lite_title);
        mCtrlTitlePvp = v.findViewById(R.id.ctrl_card_pvp_title);
        mCtrlTitleJoystick = v.findViewById(R.id.ctrl_card_joystick_title);
        mCtrlDescDefault = v.findViewById(R.id.ctrl_card_default_desc);
        mCtrlDescLite = v.findViewById(R.id.ctrl_card_lite_desc);
        mCtrlDescPvp = v.findViewById(R.id.ctrl_card_pvp_desc);
        mCtrlDescJoystick = v.findViewById(R.id.ctrl_card_joystick_desc);
        mCtrlBadgeDefault = v.findViewById(R.id.ctrl_badge_default);
        mCtrlBadgeLite = v.findViewById(R.id.ctrl_badge_lite);
        mCtrlBadgePvp = v.findViewById(R.id.ctrl_badge_pvp);
        mCtrlBadgeJoystick = v.findViewById(R.id.ctrl_badge_joystick);
        mCtrlIconDefault = v.findViewById(R.id.ctrl_icon_default);
        mCtrlIconLite = v.findViewById(R.id.ctrl_icon_lite);
        mCtrlIconPvp = v.findViewById(R.id.ctrl_icon_pvp);
        mCtrlIconJoystick = v.findViewById(R.id.ctrl_icon_joystick);
        mCtrlActionsCard = v.findViewById(R.id.controls_actions_card);
        mBtnOpenEditor = v.findViewById(R.id.custom_control_button);
        mIconOpenEditor = v.findViewById(R.id.icon_open_editor);
        mTextOpenEditor = v.findViewById(R.id.text_open_editor);
        mBtnCtrlSettings = v.findViewById(R.id.btn_ctrl_settings);
        mBtnGamepadMapper = v.findViewById(R.id.btn_gamepad_mapper);

        // Performance
        mChipPotato = v.findViewById(R.id.chip_potato);
        mChipPerformance = v.findViewById(R.id.chip_performance);
        mChipBalanced = v.findViewById(R.id.chip_balanced);
        mChipCustom = v.findViewById(R.id.chip_custom);
        mChipPotatoTitle = v.findViewById(R.id.chip_potato_title);
        mChipPerformanceTitle = v.findViewById(R.id.chip_performance_title);
        mChipBalancedTitle = v.findViewById(R.id.chip_balanced_title);
        mChipCustomTitle = v.findViewById(R.id.chip_custom_title);
        mChipPotatoSub = v.findViewById(R.id.chip_potato_sub);
        mChipPerformanceSub = v.findViewById(R.id.chip_performance_sub);
        mChipBalancedSub = v.findViewById(R.id.chip_balanced_sub);
        mChipCustomSub = v.findViewById(R.id.chip_custom_sub);
        mChipPotatoBadge = v.findViewById(R.id.chip_potato_badge);
        mChipPerformanceBadge = v.findViewById(R.id.chip_performance_badge);
        mChipBalancedBadge = v.findViewById(R.id.chip_balanced_badge);
        mChipCustomBadge = v.findViewById(R.id.chip_custom_badge);
        mChipPotatoIcon = v.findViewById(R.id.chip_potato_icon);
        mChipPerformanceIcon = v.findViewById(R.id.chip_performance_icon);
        mChipBalancedIcon = v.findViewById(R.id.chip_balanced_icon);
        mChipCustomIcon = v.findViewById(R.id.chip_custom_icon);
        mPerfTelemetryBar = v.findViewById(R.id.dragon_perf_telemetry_bar);
        mPerfTelemetry = v.findViewById(R.id.dragon_perf_telemetry);
        mCardAutoTune = v.findViewById(R.id.btn_autotune_device);
        mBoostDeviceDetails = v.findViewById(R.id.boost_device_details);
        mCardJre = v.findViewById(R.id.tile_java_runtimes);
        mTitleJreCard = v.findViewById(R.id.title_jre_card);
        mJrePill8 = v.findViewById(R.id.jre_pill_8);
        mJrePill17 = v.findViewById(R.id.jre_pill_17);
        mJrePill21 = v.findViewById(R.id.jre_pill_21);
        mJrePill25 = v.findViewById(R.id.jre_pill_25);
        mJreDot8 = v.findViewById(R.id.jre_dot_8);
        mJreDot17 = v.findViewById(R.id.jre_dot_17);
        mJreDot21 = v.findViewById(R.id.jre_dot_21);
        mJreDot25 = v.findViewById(R.id.jre_dot_25);
        mJreText8 = v.findViewById(R.id.jre_text_8);
        mJreText17 = v.findViewById(R.id.jre_text_17);
        mJreText21 = v.findViewById(R.id.jre_text_21);
        mJreText25 = v.findViewById(R.id.jre_text_25);

        // Tabular numbers on all live numeric displays
        DragonUiUtils.applyTabularNumbers(mPlayPerfSummary);
        DragonUiUtils.applyTabularNumbers(mPerfTelemetry);
        DragonUiUtils.applyTabularNumbers(mLaunchSpecGpu);
        DragonUiUtils.applyTabularNumbers(mLaunchSpecJre);
        DragonUiUtils.applyTabularNumbers(mRamHealthText);
        DragonUiUtils.applyTabularNumbers(mBadgeVer);
        DragonUiUtils.applyTabularNumbers(mBoostDeviceDetails);
        DragonUiUtils.applyTabularNumbers(mBentoInstancePill);
    }

    private void applyStaticBiDiStrings() {
        // Strict BiDi isolation + Western digits for every mixed Arabic/English string
        mChipPotatoSub.setText(BiDiUtils.isolate(getString(R.string.dragon_profile_potato_short)));
        mChipPerformanceSub.setText(BiDiUtils.isolate(getString(R.string.dragon_profile_perf_short)));
        mChipBalancedSub.setText(BiDiUtils.isolate(getString(R.string.dragon_profile_bal_short)));
        mChipCustomSub.setText(BiDiUtils.isolate(getString(R.string.dragon_profile_custom_short)));

        mSubModsStore.setText(BiDiUtils.isolate(getString(R.string.dragon_hub_subtitle)));
        mSubLoaderQuilt.setText(BiDiUtils.isolate(getString(R.string.dragon_loader_quilt_bento)));
        if (mCardInstallJar instanceof TextView) {
            ((TextView) mCardInstallJar).setText(BiDiUtils.isolate(getString(R.string.dragon_hub_shortcut_jar)));
        }

        mCtrlTitlePvp.setText(BiDiUtils.isolate(getString(R.string.dragon_ctrl_pvp)));
        mCtrlTitleJoystick.setText(BiDiUtils.isolate(getString(R.string.dragon_ctrl_joystick)));
        mCtrlDescDefault.setText(BiDiUtils.isolate(getString(R.string.dragon_ctrl_default_desc)));
        mCtrlDescLite.setText(BiDiUtils.isolate(getString(R.string.dragon_ctrl_lite_desc)));
        mCtrlDescPvp.setText(BiDiUtils.isolate(getString(R.string.dragon_ctrl_pvp_desc)));
        mCtrlDescJoystick.setText(BiDiUtils.isolate(getString(R.string.dragon_ctrl_joystick_desc)));
        mBtnGamepadMapper.setText(BiDiUtils.isolate(getString(R.string.dragon_btn_gamepad)));
        mTitleJreCard.setText(BiDiUtils.isolate(getString(R.string.dragon_jre_card_title)));
        mTextBootBoostPack.setText(BiDiUtils.isolate(getString(R.string.dragon_boot_pack_btn)));

        mJreText8.setText(BiDiUtils.ltr("JRE 8"));
        mJreText17.setText(BiDiUtils.ltr("JRE 17"));
        mJreText21.setText(BiDiUtils.ltr("JRE 21"));
        mJreText25.setText(BiDiUtils.ltr("JRE 25"));
    }

    private void setupListeners() {
        mVersionSpinner.setExternalChevron(mInstanceChevron);
        mVersionSpinner.setOnProfileChangedListener(key -> {
            refreshInstanceMetadata();
            refreshAsyncData();
        });
        mInstanceSelectorBox.setOnClickListener(v -> mVersionSpinner.performClick());

        mBtnNewVersion.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), ProfileTypeSelectFragment.class, ProfileTypeSelectFragment.TAG, null);
        });
        mBtnEditVersion.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mVersionSpinner.openProfileEditor(requireActivity());
        });
        mBtnChangePerf.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            if (getActivity() instanceof LauncherActivity) {
                ((LauncherActivity) getActivity()).selectRailTab(3);
            } else {
                selectTab(3);
            }
        });
        mLaunchSpecJre.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            DragonRuntimeDownloader.showQuickRuntimeDialog(requireActivity(), this::refreshAsyncData);
        });
        mBtnBootBoostPack.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            DragonBootBoostPack.installForActiveProfile(requireActivity(), null);
        });

        mPlayButton.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            // Auto-match JRE right before launch so mismatched runtimes are switched automatically
            MinecraftProfile prof = getCurrentProfileSafe();
            if (prof != null) {
                JreCompatibilityResolver.ResolutionResult res =
                        JreCompatibilityResolver.resolveAndAutoSwitch(prof, prof.lastVersionId, true);
                mLastJreResolution = res;
                if (res.autoSwitched) {
                    Toast.makeText(requireContext(),
                            BiDiUtils.isolate(getString(R.string.dragon_jre_selected_toast, BiDiUtils.ltr(res.getDisplayLabel()))),
                            Toast.LENGTH_SHORT).show();
                }
            }
            ExtraCore.setValue(ExtraConstants.LAUNCH_GAME, true);
        });

        // Bento Mods Hub
        mModsHeroCard.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            openContentStore(ModStoreRepository.TYPE_MOD);
        });
        mBtnOpenContentStore.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            openContentStore(ModStoreRepository.TYPE_MOD);
        });
        mBtnShortcutShaders.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            openContentStore(ModStoreRepository.TYPE_SHADER);
        });
        mBtnShortcutPacks.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            openContentStore(ModStoreRepository.TYPE_RESOURCEPACK);
        });
        mCardFabric.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), FabricInstallFragment.class, FabricInstallFragment.TAG, null);
        });
        mCardForge.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), ForgeInstallFragment.class, ForgeInstallFragment.TAG, null);
        });
        mCardOptiFine.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), OptiFineInstallFragment.class, OptiFineInstallFragment.TAG, null);
        });
        mCardQuilt.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), QuiltInstallFragment.class, QuiltInstallFragment.TAG, null);
        });
        mCardInstallJar.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            runInstallerWithConfirmation(false);
        });
        mCardInstallJar.setOnLongClickListener(v -> {
            runInstallerWithConfirmation(true);
            return true;
        });

        // Controls
        mCtrlCardDefault.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            applyControlPreset(DragonControlsManager.PRESET_DEFAULT);
        });
        mCtrlCardLite.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            applyControlPreset(DragonControlsManager.PRESET_LITE);
        });
        mCtrlCardPvp.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            applyControlPreset(DragonControlsManager.PRESET_PVP);
        });
        mCtrlCardJoystick.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            applyControlPreset(DragonControlsManager.PRESET_JOYSTICK);
        });
        mBtnOpenEditor.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            startActivity(new Intent(requireContext(), CustomControlsActivity.class));
        });
        mBtnCtrlSettings.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Bundle args = new Bundle();
            args.putInt(DragonSettingsFragment.ARG_INITIAL_CATEGORY, DragonSettingsFragment.CAT_CONTROLS);
            Tools.swapFragment(requireActivity(), DragonSettingsFragment.class, LauncherActivity.SETTING_FRAGMENT_TAG, args);
        });
        mBtnGamepadMapper.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), GamepadMapperFragment.class, GamepadMapperFragment.TAG, null);
        });

        // Performance
        mChipPotato.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            selectPerformanceProfile(DragonPerformanceProfile.POTATO);
        });
        mChipPerformance.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            selectPerformanceProfile(DragonPerformanceProfile.PERFORMANCE);
        });
        mChipBalanced.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            selectPerformanceProfile(DragonPerformanceProfile.BALANCED);
        });
        mChipCustom.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            selectPerformanceProfile(DragonPerformanceProfile.CUSTOM);
        });
        mCardAutoTune.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            DragonLowEndEngine.DeviceInfo info = mCachedDeviceInfo != null
                    ? mCachedDeviceInfo : DragonLowEndEngine.analyzeDevice(requireContext());
            DragonLowEndEngine.applyProfile(requireContext(), info.recommendedProfile);
            Toast.makeText(requireContext(),
                    getString(R.string.dragon_auto_tuned_toast, info.recommendedProfile.getDisplayName(requireContext())),
                    Toast.LENGTH_SHORT).show();
            refreshQuickUiState();
        });
        mCardJre.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            DragonRuntimeDownloader.showQuickRuntimeDialog(requireActivity(), this::refreshAsyncData);
        });

        // Tactile press-scale micro-interactions
        DragonUiUtils.applyPressScale(mPlayButton);
        DragonUiUtils.applyPressScale(mBtnNewVersion);
        DragonUiUtils.applyPressScale(mBtnEditVersion);
        DragonUiUtils.applyPressScale(mBtnChangePerf);
        DragonUiUtils.applyPressScale(mBtnBootBoostPack);
        DragonUiUtils.applyPressScale(mBtnOpenContentStore);
        DragonUiUtils.applyPressScale(mBtnShortcutShaders);
        DragonUiUtils.applyPressScale(mBtnShortcutPacks);
        DragonUiUtils.applyPressScale(mCardInstallJar);
        DragonUiUtils.applyPressScale(mBtnOpenEditor);
        DragonUiUtils.applyPressScale(mBtnCtrlSettings);
        DragonUiUtils.applyPressScale(mBtnGamepadMapper);
        DragonUiUtils.applyPressScale(mCardAutoTune);
        DragonUiUtils.applyPressScale(mCardJre);
    }

    private void openContentStore(@NonNull String initialType) {
        Bundle args = new Bundle();
        args.putString(DragonModsFragment.ARG_INITIAL_TYPE, initialType);
        Tools.swapFragment(requireActivity(), DragonModsFragment.class, DragonModsFragment.TAG, args);
    }

    public void selectTab(int index) {
        sLastTab = Math.max(0, Math.min(3, index));
        if (mTabPlay != null) mTabPlay.setVisibility(sLastTab == 0 ? View.VISIBLE : View.GONE);
        if (mTabMods != null) mTabMods.setVisibility(sLastTab == 1 ? View.VISIBLE : View.GONE);
        if (mTabControls != null) mTabControls.setVisibility(sLastTab == 2 ? View.VISIBLE : View.GONE);
        if (mTabBoost != null) mTabBoost.setVisibility(sLastTab == 3 ? View.VISIBLE : View.GONE);
        if (getActivity() instanceof LauncherActivity) {
            ((LauncherActivity) getActivity()).notifyMainTabChanged(sLastTab);
        }
    }

    private void selectPerformanceProfile(DragonPerformanceProfile profile) {
        if (getContext() == null) return;
        DragonLowEndEngine.applyProfile(requireContext(), profile);
        Toast.makeText(requireContext(),
                getString(R.string.dragon_profile_applied_toast, profile.getDisplayName(requireContext())),
                Toast.LENGTH_SHORT).show();
        refreshQuickUiState();
    }

    private void applyControlPreset(String presetId) {
        if (getContext() == null) return;
        DragonControlsManager.applyPreset(requireContext(), presetId);
        Toast.makeText(requireContext(),
                getString(R.string.dragon_ctrl_applied_toast, DragonControlsManager.getPresetDisplayName(requireContext(), presetId)),
                Toast.LENGTH_SHORT).show();
        refreshQuickUiState();
    }

    private void applyTheme(@NonNull DragonThemeManager.Palette p) {
        if (getContext() == null || !isAdded()) return;
        if (mRootView != null) mRootView.setBackgroundColor(p.surface0);

        // Play Pane
        mInstanceCard.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        mInstanceSelectorBox.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 11f));
        mPlayPerfCard.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        mLaunchCard.setBackground(DragonUiUtils.makeLaunchCardBackdrop(requireContext(), 14f));
        mLaunchBrandSubtitle.setTextColor(p.accent);

        mBtnNewVersion.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 11f));
        mTextNewVersion.setTextColor(p.accent);
        mIconNewVersion.setImageTintList(ColorStateList.valueOf(p.accent));

        // Outlined button with clear 1dp border + subtle tint matching "+ New Instance"
        mBtnEditVersion.setBackground(DragonUiUtils.makeOutlinedButton(requireContext(), 11f));
        mTextEditVersion.setTextColor(p.textPrimary);
        mIconEditVersion.setImageTintList(ColorStateList.valueOf(p.textPrimary));

        mBtnChangePerf.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 10f));
        mBtnChangePerf.setTextColor(p.accent);

        mBadgeTier.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.TRANSPARENT));
        mBadgeTier.setTextColor(p.accent);
        mBadgeLoader.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));
        mBadgeVer.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));

        mPerfActiveTag.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer,
                Color.argb(120, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent))));
        mPerfActiveTag.setTextColor(p.accent);

        mLaunchSpecLoader.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairlineSoft, 9f));
        mLaunchSpecJre.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairlineSoft, 9f));
        mLaunchSpecGpu.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairlineSoft, 9f));
        mRamHealthBox.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface2, p.hairlineSoft, 9f));

        mBtnBootBoostPack.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 9f));
        mIconBootBoostPack.setImageTintList(ColorStateList.valueOf(p.accent));
        mTextBootBoostPack.setTextColor(p.accent);

        mPlayButton.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 12f));
        mPlayButtonText.setTextColor(p.onAccent);
        mPlayButtonIcon.setImageTintList(ColorStateList.valueOf(p.onAccent));

        // Bento Mods Hub
        mModsHeroCard.setBackground(DragonUiUtils.makeLaunchCardBackdrop(requireContext(), 14f));
        mBtnOpenContentStore.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 11f));
        mTextOpenContentStore.setTextColor(p.onAccent);
        mIconOpenContentStore.setImageTintList(ColorStateList.valueOf(p.onAccent));

        mBtnShortcutShaders.setBackground(DragonUiUtils.makeTonalButton(requireContext(), 9f));
        ((TextView) mBtnShortcutShaders).setTextColor(p.accent);
        mBtnShortcutPacks.setBackground(DragonUiUtils.makeOutlinedButton(requireContext(), 9f));
        ((TextView) mBtnShortcutPacks).setTextColor(p.textPrimary);
        mCardInstallJar.setBackground(DragonUiUtils.makeOutlinedButton(requireContext(), 9f));
        ((TextView) mCardInstallJar).setTextColor(Color.parseColor("#10B981"));

        mBentoInstancePill.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer,
                Color.argb(110, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent))));
        mBentoInstancePill.setTextColor(p.accent);

        mCardFabric.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface1, p.hairline, 14f));
        mCardForge.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface1, p.hairline, 14f));
        mCardOptiFine.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface1, p.hairline, 14f));
        mCardQuilt.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface1, p.hairline, 14f));

        mBadgeModrinth.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 16, 185, 129), Color.TRANSPARENT));
        mBadgeCurseForge.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 249, 115, 22), Color.TRANSPARENT));
        mBadgeAutoDeps.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.TRANSPARENT));
        mBadgeAutoDeps.setTextColor(p.accent);
        mBadgeFabric.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 16, 185, 129), Color.TRANSPARENT));
        mBadgeForge.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 245, 158, 11), Color.TRANSPARENT));
        mBadgeOptiFine.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 34, 211, 238), Color.TRANSPARENT));
        mBadgeQuilt.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 168, 85, 247), Color.TRANSPARENT));

        // Controls — 3 Balanced Buttons (Primary Gradient + 2 Identical Outlined Buttons!)
        mCtrlActionsCard.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        mBtnOpenEditor.setBackground(DragonUiUtils.makeGradientPlayButton(requireContext(), 11f));
        mTextOpenEditor.setTextColor(p.onAccent);
        mIconOpenEditor.setImageTintList(ColorStateList.valueOf(p.onAccent));

        mBtnCtrlSettings.setBackground(DragonUiUtils.makeOutlinedButton(requireContext(), 11f));
        mBtnCtrlSettings.setTextColor(p.textPrimary);
        mBtnGamepadMapper.setBackground(DragonUiUtils.makeOutlinedButton(requireContext(), 11f));
        mBtnGamepadMapper.setTextColor(p.textPrimary);

        // Performance
        mPerfTelemetryBar.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 12f));
        mPerfTelemetry.setTextColor(p.accent);
        mCardAutoTune.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface1, p.hairline, 14f));
        mCardJre.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface1, p.hairline, 14f));
    }

    private void refreshQuickUiState() {
        if (getContext() == null || !isAdded()) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();

        DragonPerformanceProfile active = DragonLowEndEngine.getCurrentProfile();
        String activeName = active.getDisplayName(requireContext());
        mPerfActiveTag.setText(activeName);

        int resPct = LauncherPreferences.DEFAULT_PREF != null
                ? LauncherPreferences.DEFAULT_PREF.getInt("resolutionRatio", Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f))
                : Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f);
        int rd = LauncherPreferences.DEFAULT_PREF != null
                ? LauncherPreferences.DEFAULT_PREF.getInt(DragonLowEndEngine.PREF_RENDER_DISTANCE, active.renderDistance)
                : active.renderDistance;
        int ram = LauncherPreferences.DEFAULT_PREF != null
                ? LauncherPreferences.DEFAULT_PREF.getInt("allocation", LauncherPreferences.PREF_RAM_ALLOCATION)
                : LauncherPreferences.PREF_RAM_ALLOCATION;
        int gpuSaved = DragonLowEndEngine.estimateGpuSavingsPercent(resPct);

        mPlayPerfSummary.setText(BiDiUtils.isolate(String.format(Locale.US,
                getString(R.string.dragon_perf_summary_short_fmt),
                BiDiUtils.formatPercent(resPct),
                rd,
                BiDiUtils.formatMb(ram)
        )));

        mPerfTelemetry.setText(BiDiUtils.isolate(String.format(Locale.US,
                getString(R.string.dragon_perf_telemetry_fmt),
                BiDiUtils.formatPercent(resPct),
                rd,
                BiDiUtils.formatMb(ram),
                BiDiUtils.formatGpuSavings(gpuSaved)
        )));

        mLaunchSpecGpu.setText(BiDiUtils.isolate(getString(
                R.string.dragon_launch_gpu_fmt,
                BiDiUtils.formatGpuSavings(gpuSaved)
        )));

        // Live RAM Health Indicator (Green: Safe | Orange: High | Red: OOM Crash Risk)
        int health = DragonLowEndEngine.evaluateRamHealth(requireContext(), ram);
        int dotColor;
        int labelRes;
        if (health == 2) {
            dotColor = Color.parseColor("#EF4444");
            labelRes = R.string.dragon_ram_health_risk;
        } else if (health == 1) {
            dotColor = Color.parseColor("#F59E0B");
            labelRes = R.string.dragon_ram_health_high;
        } else {
            dotColor = Color.parseColor("#10B981");
            labelRes = R.string.dragon_ram_health_safe;
        }
        mRamHealthDot.setBackground(DragonUiUtils.makeSwatchCircle(requireContext(), dotColor, Color.TRANSPARENT));
        mRamHealthText.setText(BiDiUtils.isolate(getString(labelRes, BiDiUtils.formatMb(ram))));
        mRamHealthText.setTextColor(dotColor);

        stylePerfModeCard(mChipPotato, mChipPotatoTitle, mChipPotatoIcon, mChipPotatoBadge, active == DragonPerformanceProfile.POTATO, p);
        stylePerfModeCard(mChipPerformance, mChipPerformanceTitle, mChipPerformanceIcon, mChipPerformanceBadge, active == DragonPerformanceProfile.PERFORMANCE, p);
        stylePerfModeCard(mChipBalanced, mChipBalancedTitle, mChipBalancedIcon, mChipBalancedBadge, active == DragonPerformanceProfile.BALANCED, p);
        stylePerfModeCard(mChipCustom, mChipCustomTitle, mChipCustomIcon, mChipCustomBadge, active == DragonPerformanceProfile.CUSTOM, p);

        String activeCtrl = DragonControlsManager.getActivePresetId();
        styleCtrlCard(mCtrlCardDefault, mCtrlTitleDefault, mCtrlIconDefault, mCtrlBadgeDefault, DragonControlsManager.PRESET_DEFAULT.equals(activeCtrl), p);
        styleCtrlCard(mCtrlCardLite, mCtrlTitleLite, mCtrlIconLite, mCtrlBadgeLite, DragonControlsManager.PRESET_LITE.equals(activeCtrl), p);
        styleCtrlCard(mCtrlCardPvp, mCtrlTitlePvp, mCtrlIconPvp, mCtrlBadgePvp, DragonControlsManager.PRESET_PVP.equals(activeCtrl), p);
        styleCtrlCard(mCtrlCardJoystick, mCtrlTitleJoystick, mCtrlIconJoystick, mCtrlBadgeJoystick, DragonControlsManager.PRESET_JOYSTICK.equals(activeCtrl), p);

        refreshInstanceMetadata();
        renderJrePills(p);
    }

    @Nullable
    private MinecraftProfile getCurrentProfileSafe() {
        if (LauncherProfiles.mainProfileJson != null && LauncherProfiles.mainProfileJson.profiles != null) {
            String key = LauncherPreferences.DEFAULT_PREF != null
                    ? LauncherPreferences.DEFAULT_PREF.getString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, "")
                    : "";
            return LauncherProfiles.mainProfileJson.profiles.get(key);
        }
        return null;
    }

    private void refreshInstanceMetadata() {
        if (!isAdded() || getContext() == null) return;
        MinecraftProfile prof = getCurrentProfileSafe();
        String verId = (prof != null && prof.lastVersionId != null) ? prof.lastVersionId : "";
        String lower = verId.toLowerCase(Locale.US);
        String loader;
        if (lower.contains("fabric")) loader = "Fabric";
        else if (lower.contains("quilt")) loader = "Quilt";
        else if (lower.contains("neoforge")) loader = "NeoForge";
        else if (lower.contains("forge")) loader = "Forge";
        else if (lower.contains("optifine")) loader = "OptiFine";
        else loader = "Vanilla";

        Matcher matcher = MC_VER_PATTERN.matcher(verId);
        String mcVer = matcher.find() ? matcher.group(1) : (verId.isEmpty() ? "1.16.5" : verId);

        DragonPerformanceProfile active = DragonLowEndEngine.getCurrentProfile();
        String tierTag = active == DragonPerformanceProfile.POTATO ? "Low-End Ultra"
                : (active == DragonPerformanceProfile.PERFORMANCE ? "Low-End Fast" : active.getDisplayName(requireContext()));

        mBadgeTier.setText(BiDiUtils.isolate(tierTag));
        mBadgeLoader.setText(BiDiUtils.ltr(loader));
        mBadgeVer.setText(BiDiUtils.ltr(mcVer));

        long playedSec = com.ahmaddragon.dragonlauncher.DragonPlaytimeTracker.getTotalSeconds(prof);
        String loaderSpec = loader + " " + mcVer;
        if (playedSec >= 60L) {
            loaderSpec += " • " + com.ahmaddragon.dragonlauncher.DragonPlaytimeTracker.formatPlaytime(playedSec);
        }
        mLaunchSpecLoader.setText(BiDiUtils.isolate(getString(R.string.dragon_launch_loader_fmt, BiDiUtils.ltr(loaderSpec))));

        // Show 1-click Boot Boost Pack CTA for Fabric/Forge/Quilt instances
        if (mBtnBootBoostPack != null) {
            mBtnBootBoostPack.setVisibility(DragonBootBoostPack.isSupportedLoader(verId) ? View.VISIBLE : View.GONE);
        }

        // Update Bento Hub instance pill and loader state pills immediately
        int modsCount = verId.equals(mCachedCountsVerId) ? mCachedModsCount : 0;
        int shadersCount = verId.equals(mCachedCountsVerId) ? mCachedShadersCount : 0;
        renderBentoInstanceInfo(loader, mcVer, modsCount, shadersCount, DragonThemeManager.getPalette());
        renderResolvedJreLabel(verId);
    }

    private void renderBentoInstanceInfo(@NonNull String loader, @NonNull String mcVer,
                                         int modsCount, int shadersCount,
                                         @NonNull DragonThemeManager.Palette p) {
        if (!isAdded() || getContext() == null) return;
        if (mBentoInstancePill != null) {
            mBentoInstancePill.setText(BiDiUtils.isolate(String.format(Locale.US,
                    getString(R.string.dragon_hub_counts_fmt),
                    BiDiUtils.ltr(loader),
                    BiDiUtils.ltr(mcVer),
                    modsCount,
                    shadersCount
            )));
        }
        String lower = loader.toLowerCase(Locale.US);
        styleLoaderPill(mPillStateFabric, "fabric".equals(lower), Color.parseColor("#10B981"), p);
        styleLoaderPill(mPillStateForge, "forge".equals(lower) || "neoforge".equals(lower), Color.parseColor("#F59E0B"), p);
        styleLoaderPill(mPillStateOptiFine, "optifine".equals(lower), Color.parseColor("#22D3EE"), p);
        styleLoaderPill(mPillStateQuilt, "quilt".equals(lower), Color.parseColor("#A855F7"), p);
    }

    private void styleLoaderPill(@Nullable TextView pill, boolean active, int brandColor,
                                 @NonNull DragonThemeManager.Palette p) {
        if (pill == null || getContext() == null) return;
        if (active) {
            pill.setText(R.string.dragon_hub_active_pill);
            pill.setTextColor(Color.parseColor("#04131C"));
            pill.setBackground(DragonUiUtils.makePillBadge(requireContext(), brandColor, Color.TRANSPARENT));
        } else {
            pill.setText(R.string.dragon_hub_install_pill);
            pill.setTextColor(brandColor);
            pill.setBackground(DragonUiUtils.makePillBadge(requireContext(),
                    Color.argb(30, Color.red(brandColor), Color.green(brandColor), Color.blue(brandColor)),
                    Color.argb(95, Color.red(brandColor), Color.green(brandColor), Color.blue(brandColor))));
        }
    }

    private void renderResolvedJreLabel(@NonNull String verId) {
        if (!isAdded() || getContext() == null || mLaunchSpecJre == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        JreCompatibilityResolver.ResolutionResult res = mLastJreResolution;
        int req = JreCompatibilityResolver.requiredJavaForMcVersion(verId);
        if (res != null && res.requiredJavaMajor == req) {
            if (res.compatibleInstalled) {
                mLaunchSpecJre.setText(BiDiUtils.isolate(getString(
                        R.string.dragon_launch_jre_fmt,
                        BiDiUtils.ltr(res.getDisplayLabel())
                )));
                mLaunchSpecJre.setTextColor(p.textPrimary);
            } else {
                mLaunchSpecJre.setText(BiDiUtils.isolate(getString(
                        R.string.dragon_launch_jre_missing_fmt,
                        BiDiUtils.ltr("JRE " + req)
                )));
                mLaunchSpecJre.setTextColor(Color.parseColor("#F59E0B"));
            }
        } else {
            mLaunchSpecJre.setText(BiDiUtils.isolate(getString(
                    R.string.dragon_launch_jre_fmt,
                    BiDiUtils.ltr("JRE " + req)
            )));
            mLaunchSpecJre.setTextColor(p.textPrimary);
        }
    }

    private void refreshAsyncData() {
        if (getContext() == null) return;
        final android.content.Context appCtx = getContext().getApplicationContext();
        PojavApplication.sExecutorService.execute(() -> {
            DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(appCtx);
            mCachedDeviceInfo = dev;

            boolean j8 = false, j17 = false, j21 = false, j25 = false;
            try {
                List<Runtime> runtimes = MultiRTUtils.getRuntimes();
                for (Runtime rt : runtimes) {
                    if (rt.versionString == null) continue;
                    if (rt.javaVersion == 8) j8 = true;
                    else if (rt.javaVersion == 17) j17 = true;
                    else if (rt.javaVersion == 21) j21 = true;
                    else if (rt.javaVersion >= 25) j25 = true;
                }
            } catch (Throwable ignored) {}

            // Auto-resolve compatible JRE & isolated content counts without blocking UI thread
            MinecraftProfile prof = getCurrentProfileSafe();
            String verId = (prof != null && prof.lastVersionId != null) ? prof.lastVersionId : "";
            JreCompatibilityResolver.ResolutionResult jreRes =
                    JreCompatibilityResolver.resolveAndAutoSwitch(prof, verId, true);

            int modsCount = 0;
            int shadersCount = 0;
            if (prof != null) {
                File modsDir = DragonInstanceManager.getContentDir(prof, ModStoreRepository.TYPE_MOD);
                File shadersDir = DragonInstanceManager.getContentDir(prof, ModStoreRepository.TYPE_SHADER);
                modsCount = DragonInstanceManager.countModsInDir(modsDir);
                shadersCount = DragonInstanceManager.countPacksInDir(shadersDir);
            }

            mHasJre8 = j8;
            mHasJre17 = j17;
            mHasJre21 = j21;
            mHasJre25 = j25;
            mLastJreResolution = jreRes;
            mCachedModsCount = modsCount;
            mCachedShadersCount = shadersCount;
            mCachedCountsVerId = verId;

            final String loaderDisplay = DragonInstanceManager.detectLoaderDisplay(verId);
            final String mcVerDisplay = DragonInstanceManager.detectMcVersion(verId);
            final int finalMods = modsCount;
            final int finalShaders = shadersCount;

            Tools.runOnUiThread(() -> {
                if (!isAdded() || getContext() == null) return;
                DragonThemeManager.Palette palette = DragonThemeManager.getPalette();
                mBoostDeviceDetails.setText(BiDiUtils.isolate(String.format(Locale.US,
                        getString(R.string.dragon_autotune_rec_fmt),
                        BiDiUtils.formatMb(dev.totalRamMb),
                        dev.cpuCores,
                        dev.recommendedProfile.getDisplayName(requireContext())
                )));
                renderBentoInstanceInfo(loaderDisplay, mcVerDisplay, finalMods, finalShaders, palette);
                renderResolvedJreLabel(verId);
                renderJrePills(palette);
            });
        });
    }

    private void renderJrePills(@NonNull DragonThemeManager.Palette p) {
        if (getContext() == null) return;
        styleJrePill(mJrePill8, mJreDot8, mJreText8, mHasJre8, p);
        styleJrePill(mJrePill17, mJreDot17, mJreText17, mHasJre17, p);
        styleJrePill(mJrePill21, mJreDot21, mJreText21, mHasJre21, p);
        styleJrePill(mJrePill25, mJreDot25, mJreText25, mHasJre25, p);
    }

    private void styleJrePill(View pill, View dot, TextView text, boolean installed, DragonThemeManager.Palette p) {
        if (pill == null || getContext() == null) return;
        int emerald = Color.parseColor("#10B981");
        if (installed) {
            pill.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(34, 16, 185, 129), Color.argb(120, 16, 185, 129)));
            dot.setBackground(DragonUiUtils.makeSwatchCircle(requireContext(), emerald, Color.TRANSPARENT));
            text.setTextColor(p.textPrimary);
        } else {
            pill.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.surface2, p.hairline));
            dot.setBackground(DragonUiUtils.makeSwatchCircle(requireContext(), p.textMuted, Color.TRANSPARENT));
            text.setTextColor(p.textSecondary);
        }
    }

    private void stylePerfModeCard(View card, TextView title, ImageView icon, TextView badge, boolean selected, DragonThemeManager.Palette p) {
        if (card == null || getContext() == null) return;
        card.setBackground(DragonUiUtils.makeSelectableSurface(requireContext(), selected, 14f));
        title.setTextColor(selected ? p.accent : p.textPrimary);
        icon.setImageTintList(ColorStateList.valueOf(selected ? p.accent : p.textSecondary));
        badge.setVisibility(selected ? View.VISIBLE : View.GONE);
        if (selected) {
            badge.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.TRANSPARENT));
            badge.setTextColor(p.accent);
        }
    }

    private void styleCtrlCard(View card, TextView title, ImageView icon, TextView badge, boolean selected, DragonThemeManager.Palette p) {
        if (card == null || getContext() == null) return;
        card.setBackground(DragonUiUtils.makeSelectableSurface(requireContext(), selected, 14f));
        title.setTextColor(selected ? p.accent : p.textPrimary);
        icon.setImageTintList(ColorStateList.valueOf(selected ? p.accent : p.textSecondary));
        badge.setVisibility(selected ? View.VISIBLE : View.GONE);
        if (selected) {
            badge.setBackground(DragonUiUtils.makePillBadge(requireContext(), p.accentContainer, Color.TRANSPARENT));
            badge.setTextColor(p.accent);
        }
    }

    @Override
    public void onResume() {
        super.onResume();
        if (getContext() != null) {
            DragonLowEndEngine.ensureProfileConsistency(requireContext());
        }
        if (mVersionSpinner != null) mVersionSpinner.reloadProfiles();
        applyTheme(DragonThemeManager.getPalette());
        refreshQuickUiState();
        refreshAsyncData();
    }

    private void runInstallerWithConfirmation(boolean isCustomArgs) {
        if (Tools.isDemoProfile(requireContext())) {
            Toast.makeText(requireContext(), R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
            return;
        }
        if (ProgressKeeper.getTaskCount() == 0) {
            Tools.installMod(requireActivity(), isCustomArgs);
        } else {
            Toast.makeText(requireContext(), R.string.tasks_ongoing, Toast.LENGTH_LONG).show();
        }
    }
}
