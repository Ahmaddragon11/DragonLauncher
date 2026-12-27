package net.kdt.pojavlaunch.fragments;

import static net.kdt.pojavlaunch.Tools.openPath;
import static net.kdt.pojavlaunch.Tools.shareLog;

import android.content.Intent;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;

import com.ahmaddragon.dragonlauncher.DragonBoostPreferenceFragment;
import com.ahmaddragon.dragonlauncher.DragonControlsManager;
import com.ahmaddragon.dragonlauncher.DragonLowEndEngine;
import com.ahmaddragon.dragonlauncher.DragonModsFragment;
import com.ahmaddragon.dragonlauncher.DragonPerformanceProfile;
import com.ahmaddragon.dragonlauncher.DragonRuntimeDownloader;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.kdt.mcgui.mcVersionSpinner;

import net.kdt.pojavlaunch.CustomControlsActivity;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.extra.ExtraConstants;
import net.kdt.pojavlaunch.extra.ExtraCore;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.prefs.screens.LauncherPreferenceControlFragment;
import net.kdt.pojavlaunch.progresskeeper.ProgressKeeper;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;

public class MainMenuFragment extends Fragment {
    public static final String TAG = "MainMenuFragment";

    private static int sLastTab = 0;

    private View mRootView;
    private View mBottomNav;
    private View mHeroCard, mInstanceCard, mPerfCard, mBoostDeviceCard, mModsHeroCard;
    private Button mPlayButton;
    private mcVersionSpinner mVersionSpinner;

    private View mTabPlay, mTabMods, mTabControls, mTabBoost;
    private TextView mNavPlay, mNavMods, mNavControls, mNavBoost;

    private TextView mRamBadge, mPerfActiveTag, mPerfTelemetry, mBoostDeviceDetails, mJavaRuntimesSub;

    private View mChipPotato, mChipPerformance, mChipBalanced, mChipCustom;
    private TextView mChipPotatoTitle, mChipPerformanceTitle, mChipBalancedTitle, mChipCustomTitle;

    private View mCtrlCardDefault, mCtrlCardLite, mCtrlCardPvp, mCtrlCardJoystick;
    private TextView mCtrlTitleDefault, mCtrlTitleLite, mCtrlTitlePvp, mCtrlTitleJoystick;

    private TextView mThemeAurora, mThemeEmber, mThemeJade, mThemeOled;

    public MainMenuFragment() {
        super(R.layout.fragment_launcher);
    }

    @Override
    public void onViewCreated(@NonNull View view, @Nullable Bundle savedInstanceState) {
        mRootView = view;
        mBottomNav = view.findViewById(R.id.dragon_bottom_nav);

        mTabPlay = view.findViewById(R.id.tab_content_play);
        mTabMods = view.findViewById(R.id.tab_content_mods);
        mTabControls = view.findViewById(R.id.tab_content_controls);
        mTabBoost = view.findViewById(R.id.tab_content_boost);

        mNavPlay = view.findViewById(R.id.nav_tab_play);
        mNavMods = view.findViewById(R.id.nav_tab_mods);
        mNavControls = view.findViewById(R.id.nav_tab_controls);
        mNavBoost = view.findViewById(R.id.nav_tab_boost);

        mHeroCard = view.findViewById(R.id.dragon_hero_card);
        mInstanceCard = view.findViewById(R.id.dragon_instance_card);
        mPerfCard = view.findViewById(R.id.dragon_perf_card);
        mBoostDeviceCard = view.findViewById(R.id.boost_device_card);
        mModsHeroCard = view.findViewById(R.id.card_open_mods_manager);

        mRamBadge = view.findViewById(R.id.dragon_ram_badge);
        mPerfActiveTag = view.findViewById(R.id.dragon_perf_active_tag);
        mPerfTelemetry = view.findViewById(R.id.dragon_perf_telemetry);
        mBoostDeviceDetails = view.findViewById(R.id.boost_device_details);
        mJavaRuntimesSub = view.findViewById(R.id.tile_java_runtimes_sub);

        mChipPotato = view.findViewById(R.id.chip_potato);
        mChipPerformance = view.findViewById(R.id.chip_performance);
        mChipBalanced = view.findViewById(R.id.chip_balanced);
        mChipCustom = view.findViewById(R.id.chip_custom);
        mChipPotatoTitle = view.findViewById(R.id.chip_potato_title);
        mChipPerformanceTitle = view.findViewById(R.id.chip_performance_title);
        mChipBalancedTitle = view.findViewById(R.id.chip_balanced_title);
        mChipCustomTitle = view.findViewById(R.id.chip_custom_title);

        mCtrlCardDefault = view.findViewById(R.id.ctrl_card_default);
        mCtrlCardLite = view.findViewById(R.id.ctrl_card_lite);
        mCtrlCardPvp = view.findViewById(R.id.ctrl_card_pvp);
        mCtrlCardJoystick = view.findViewById(R.id.ctrl_card_joystick);
        mCtrlTitleDefault = view.findViewById(R.id.ctrl_card_default_title);
        mCtrlTitleLite = view.findViewById(R.id.ctrl_card_lite_title);
        mCtrlTitlePvp = view.findViewById(R.id.ctrl_card_pvp_title);
        mCtrlTitleJoystick = view.findViewById(R.id.ctrl_card_joystick_title);

        mThemeAurora = view.findViewById(R.id.theme_chip_aurora);
        mThemeEmber = view.findViewById(R.id.theme_chip_ember);
        mThemeJade = view.findViewById(R.id.theme_chip_jade);
        mThemeOled = view.findViewById(R.id.theme_chip_oled);

        mVersionSpinner = view.findViewById(R.id.mc_version_spinner);
        mPlayButton = view.findViewById(R.id.play_button);

        // Bottom 4-Tab Switching
        mNavPlay.setOnClickListener(v -> selectTab(0));
        mNavMods.setOnClickListener(v -> selectTab(1));
        mNavControls.setOnClickListener(v -> selectTab(2));
        mNavBoost.setOnClickListener(v -> selectTab(3));

        // Tab 1: Play
        view.findViewById(R.id.btn_new_version_home).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), ProfileTypeSelectFragment.class, ProfileTypeSelectFragment.TAG, null));
        view.findViewById(R.id.edit_profile_button).setOnClickListener(v ->
                mVersionSpinner.openProfileEditor(requireActivity()));

        mChipPotato.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.POTATO));
        mChipPerformance.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.PERFORMANCE));
        mChipBalanced.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.BALANCED));
        mChipCustom.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.CUSTOM));

        mPlayButton.setOnClickListener(v -> ExtraCore.setValue(ExtraConstants.LAUNCH_GAME, true));

        // Tab 2: Mods & Mod Loaders
        mModsHeroCard.setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), DragonModsFragment.class, DragonModsFragment.TAG, null));
        view.findViewById(R.id.btn_install_fabric).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), FabricInstallFragment.class, FabricInstallFragment.TAG, null));
        view.findViewById(R.id.btn_install_forge).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), ForgeInstallFragment.class, ForgeInstallFragment.TAG, null));
        view.findViewById(R.id.btn_install_optifine).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), OptiFineInstallFragment.class, OptiFineInstallFragment.TAG, null));
        view.findViewById(R.id.btn_install_quilt).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), QuiltInstallFragment.class, QuiltInstallFragment.TAG, null));
        view.findViewById(R.id.btn_browse_modpacks).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), SearchModFragment.class, SearchModFragment.TAG, null));

        View installJarBtn = view.findViewById(R.id.install_jar_button);
        installJarBtn.setOnClickListener(v -> runInstallerWithConfirmation(false));
        installJarBtn.setOnLongClickListener(v -> {
            runInstallerWithConfirmation(true);
            return true;
        });

        // Tab 3: Controls
        mCtrlCardDefault.setOnClickListener(v -> applyControlPreset(DragonControlsManager.PRESET_DEFAULT));
        mCtrlCardLite.setOnClickListener(v -> applyControlPreset(DragonControlsManager.PRESET_LITE));
        mCtrlCardPvp.setOnClickListener(v -> applyControlPreset(DragonControlsManager.PRESET_PVP));
        mCtrlCardJoystick.setOnClickListener(v -> applyControlPreset(DragonControlsManager.PRESET_JOYSTICK));

        view.findViewById(R.id.custom_control_button).setOnClickListener(v ->
                startActivity(new Intent(requireContext(), CustomControlsActivity.class)));
        view.findViewById(R.id.btn_ctrl_settings).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), LauncherPreferenceControlFragment.class, "CTRL_PREF", null));
        view.findViewById(R.id.btn_gamepad_mapper).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), GamepadMapperFragment.class, GamepadMapperFragment.TAG, null));

        // Tab 4: Boost & Tools
        view.findViewById(R.id.btn_autotune_device).setOnClickListener(v -> {
            DragonLowEndEngine.DeviceInfo info = DragonLowEndEngine.analyzeDevice(requireContext());
            DragonLowEndEngine.applyProfile(requireContext(), info.recommendedProfile);
            Toast.makeText(requireContext(),
                    getString(R.string.dragon_auto_tuned_toast, info.recommendedProfile.getDisplayName(requireContext())),
                    Toast.LENGTH_LONG).show();
            refreshDashboardState();
        });

        view.findViewById(R.id.tile_java_runtimes).setOnClickListener(v ->
                DragonRuntimeDownloader.showQuickRuntimeDialog(requireActivity(), this::refreshDashboardState));

        mThemeAurora.setOnClickListener(v -> applyThemeChoice(DragonThemeManager.THEME_AURORA));
        mThemeEmber.setOnClickListener(v -> applyThemeChoice(DragonThemeManager.THEME_EMBER));
        mThemeJade.setOnClickListener(v -> applyThemeChoice(DragonThemeManager.THEME_JADE));
        mThemeOled.setOnClickListener(v -> applyThemeChoice(DragonThemeManager.THEME_OLED));

        view.findViewById(R.id.tile_dragon_boost).setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), DragonBoostPreferenceFragment.class, "DRAGON_BOOST", null));

        view.findViewById(R.id.open_files_button).setOnClickListener(v -> {
            Tools.switchDemo(Tools.isDemoProfile(v.getContext()));
            if (Tools.isDemoProfile(v.getContext())) {
                Toast.makeText(v.getContext(), R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
                return;
            }
            openPath(v.getContext(), getCurrentProfileDirectory(), false);
        });

        view.findViewById(R.id.share_logs_button).setOnClickListener(v -> shareLog(requireContext()));

        selectTab(sLastTab);
        refreshDashboardState();
    }

    private void selectTab(int index) {
        sLastTab = index;
        mTabPlay.setVisibility(index == 0 ? View.VISIBLE : View.GONE);
        mTabMods.setVisibility(index == 1 ? View.VISIBLE : View.GONE);
        mTabControls.setVisibility(index == 2 ? View.VISIBLE : View.GONE);
        mTabBoost.setVisibility(index == 3 ? View.VISIBLE : View.GONE);
        styleBottomNav();
    }

    private void styleBottomNav() {
        if (getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        if (mBottomNav != null) mBottomNav.setBackgroundColor(p.surface);
        TextView[] navs = new TextView[]{mNavPlay, mNavMods, mNavControls, mNavBoost};
        for (int i = 0; i < navs.length; i++) {
            boolean selected = (i == sLastTab);
            navs[i].setBackground(DragonThemeManager.makeChipDrawable(requireContext(), selected));
            navs[i].setTextColor(selected ? p.accent : p.textSecondary);
        }
    }

    private void selectPerformanceProfile(DragonPerformanceProfile profile) {
        if (getContext() == null) return;
        DragonLowEndEngine.applyProfile(requireContext(), profile);
        Toast.makeText(requireContext(),
                getString(R.string.dragon_profile_applied_toast, profile.getDisplayName(requireContext())),
                Toast.LENGTH_SHORT).show();
        refreshDashboardState();
    }

    private void applyControlPreset(String presetId) {
        if (getContext() == null) return;
        DragonControlsManager.applyPreset(requireContext(), presetId);
        Toast.makeText(requireContext(),
                getString(R.string.dragon_ctrl_applied_toast, DragonControlsManager.getPresetDisplayName(requireContext(), presetId)),
                Toast.LENGTH_SHORT).show();
        refreshDashboardState();
    }

    private void applyThemeChoice(String themeId) {
        DragonThemeManager.setTheme(themeId);
        if (getActivity() != null) {
            DragonThemeManager.applyToWindow(getActivity());
        }
        Toast.makeText(requireContext(), R.string.dragon_theme_applied_toast, Toast.LENGTH_SHORT).show();
        refreshDashboardState();
    }

    private void refreshDashboardState() {
        if (getContext() == null || !isAdded()) return;

        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        if (mRootView != null) mRootView.setBackgroundColor(p.background);
        styleCard(mHeroCard, p);
        styleCard(mInstanceCard, p);
        styleCard(mPerfCard, p);
        styleCard(mBoostDeviceCard, p);
        styleCard(mModsHeroCard, p);

        if (mPlayButton != null) {
            mPlayButton.setBackground(DragonThemeManager.makePlayButtonDrawable(requireContext()));
        }
        styleBottomNav();

        DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(requireContext());
        mRamBadge.setText(getString(R.string.dragon_ram_badge_fmt, dev.availRamMb, dev.totalRamMb, dev.cpuCores));
        mBoostDeviceDetails.setText(getString(
                R.string.dragon_boost_device_summary_fmt,
                dev.totalRamMb, dev.availRamMb, dev.cpuCores,
                dev.recommendedProfile.getDisplayName(requireContext())
        ));

        DragonPerformanceProfile active = DragonLowEndEngine.getCurrentProfile();
        mPerfActiveTag.setText(active.getDisplayName(requireContext()));

        int resPct = Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f);
        int rd = LauncherPreferences.DEFAULT_PREF != null
                ? LauncherPreferences.DEFAULT_PREF.getInt(DragonLowEndEngine.PREF_RENDER_DISTANCE, active.renderDistance)
                : active.renderDistance;
        int ram = LauncherPreferences.PREF_RAM_ALLOCATION;
        int gpuSaved = DragonLowEndEngine.estimateGpuSavingsPercent(resPct);
        mPerfTelemetry.setText(getString(R.string.dragon_perf_telemetry_fmt, resPct, rd, ram, gpuSaved));

        styleSelectableCard(mChipPotato, mChipPotatoTitle, active == DragonPerformanceProfile.POTATO);
        styleSelectableCard(mChipPerformance, mChipPerformanceTitle, active == DragonPerformanceProfile.PERFORMANCE);
        styleSelectableCard(mChipBalanced, mChipBalancedTitle, active == DragonPerformanceProfile.BALANCED);
        styleSelectableCard(mChipCustom, mChipCustomTitle, active == DragonPerformanceProfile.CUSTOM);

        String activeCtrl = DragonControlsManager.getActivePresetId();
        styleSelectableCard(mCtrlCardDefault, mCtrlTitleDefault, DragonControlsManager.PRESET_DEFAULT.equals(activeCtrl));
        styleSelectableCard(mCtrlCardLite, mCtrlTitleLite, DragonControlsManager.PRESET_LITE.equals(activeCtrl));
        styleSelectableCard(mCtrlCardPvp, mCtrlTitlePvp, DragonControlsManager.PRESET_PVP.equals(activeCtrl));
        styleSelectableCard(mCtrlCardJoystick, mCtrlTitleJoystick, DragonControlsManager.PRESET_JOYSTICK.equals(activeCtrl));

        String activeTheme = DragonThemeManager.getThemeId();
        styleThemeChip(mThemeAurora, DragonThemeManager.THEME_AURORA.equals(activeTheme));
        styleThemeChip(mThemeEmber, DragonThemeManager.THEME_EMBER.equals(activeTheme));
        styleThemeChip(mThemeJade, DragonThemeManager.THEME_JADE.equals(activeTheme));
        styleThemeChip(mThemeOled, DragonThemeManager.THEME_OLED.equals(activeTheme));

        mJavaRuntimesSub.setText(DragonRuntimeDownloader.getInstalledSummary(requireContext()));
    }

    private void styleCard(View card, DragonThemeManager.Palette p) {
        if (card == null || getContext() == null) return;
        card.setBackground(DragonThemeManager.makeCardDrawable(requireContext(), p.surface, p.stroke, 14f));
    }

    private void styleSelectableCard(View card, TextView title, boolean selected) {
        if (card == null || getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        card.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), selected));
        if (title != null) title.setTextColor(selected ? p.accent : p.textPrimary);
    }

    private void styleThemeChip(TextView chip, boolean selected) {
        if (chip == null || getContext() == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        chip.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), selected));
        chip.setTextColor(selected ? p.accent : p.textSecondary);
    }

    private File getCurrentProfileDirectory() {
        LauncherProfiles.load();
        MinecraftProfile profileObject = LauncherProfiles.getCurrentProfile();
        return Tools.getGameDirPath(profileObject);
    }

    @Override
    public void onResume() {
        super.onResume();
        if (mVersionSpinner != null) mVersionSpinner.reloadProfiles();
        refreshDashboardState();
    }

    private void runInstallerWithConfirmation(boolean isCustomArgs) {
        if (Tools.isDemoProfile(requireContext())) {
            Toast.makeText(requireContext(), R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
            return;
        }
        if (ProgressKeeper.getTaskCount() == 0)
            Tools.installMod(requireActivity(), isCustomArgs);
        else
            Toast.makeText(requireContext(), R.string.tasks_ongoing, Toast.LENGTH_LONG).show();
    }
}
