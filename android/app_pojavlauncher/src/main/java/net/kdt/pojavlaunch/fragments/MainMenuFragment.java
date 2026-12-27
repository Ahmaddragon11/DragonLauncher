package net.kdt.pojavlaunch.fragments;

import static net.kdt.pojavlaunch.Tools.openPath;
import static net.kdt.pojavlaunch.Tools.shareLog;

import android.content.Intent;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.ImageButton;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;

import com.ahmaddragon.dragonlauncher.DragonBoostPreferenceFragment;
import com.ahmaddragon.dragonlauncher.DragonControlsManager;
import com.ahmaddragon.dragonlauncher.DragonLowEndEngine;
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
import net.kdt.pojavlaunch.progresskeeper.ProgressKeeper;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;

public class MainMenuFragment extends Fragment {
    public static final String TAG = "MainMenuFragment";

    private mcVersionSpinner mVersionSpinner;
    private View mRootView;
    private View mHeroCard;
    private View mPerfCard;
    private View mDockBg;
    private Button mPlayButton;

    private TextView mRamBadge;
    private TextView mPerfActiveTag;
    private TextView mPerfTelemetry;
    private TextView mChipPotato, mChipPerformance, mChipBalanced, mChipCustom;
    private TextView mControlPresetSub;
    private TextView mJavaRuntimesSub;

    public MainMenuFragment() {
        super(R.layout.fragment_launcher);
    }

    @Override
    public void onViewCreated(@NonNull View view, @Nullable Bundle savedInstanceState) {
        mRootView = view;
        mHeroCard = view.findViewById(R.id.dragon_hero_card);
        mPerfCard = view.findViewById(R.id.dragon_perf_card);
        mDockBg = view.findViewById(R.id._background_display_view);

        mRamBadge = view.findViewById(R.id.dragon_ram_badge);
        mPerfActiveTag = view.findViewById(R.id.dragon_perf_active_tag);
        mPerfTelemetry = view.findViewById(R.id.dragon_perf_telemetry);
        mChipPotato = view.findViewById(R.id.chip_potato);
        mChipPerformance = view.findViewById(R.id.chip_performance);
        mChipBalanced = view.findViewById(R.id.chip_balanced);
        mChipCustom = view.findViewById(R.id.chip_custom);

        mControlPresetSub = view.findViewById(R.id.tile_control_presets_sub);
        mJavaRuntimesSub = view.findViewById(R.id.tile_java_runtimes_sub);

        View boostTile = view.findViewById(R.id.tile_dragon_boost);
        View presetsTile = view.findViewById(R.id.tile_control_presets);
        View customControlTile = view.findViewById(R.id.custom_control_button);
        View javaRuntimesTile = view.findViewById(R.id.tile_java_runtimes);
        View installJarTile = view.findViewById(R.id.install_jar_button);
        View openFilesTile = view.findViewById(R.id.open_files_button);

        ImageButton editProfileButton = view.findViewById(R.id.edit_profile_button);
        mPlayButton = view.findViewById(R.id.play_button);
        mVersionSpinner = view.findViewById(R.id.mc_version_spinner);

        mChipPotato.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.POTATO));
        mChipPerformance.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.PERFORMANCE));
        mChipBalanced.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.BALANCED));
        mChipCustom.setOnClickListener(v -> selectPerformanceProfile(DragonPerformanceProfile.CUSTOM));

        boostTile.setOnClickListener(v ->
                Tools.swapFragment(requireActivity(), DragonBoostPreferenceFragment.class, "DRAGON_BOOST", null));

        presetsTile.setOnClickListener(v ->
                DragonControlsManager.showPresetPickerDialog(requireActivity(), (presetId, layoutPath) ->
                        refreshDashboardState()));

        customControlTile.setOnClickListener(v ->
                startActivity(new Intent(requireContext(), CustomControlsActivity.class)));

        javaRuntimesTile.setOnClickListener(v ->
                DragonRuntimeDownloader.showQuickRuntimeDialog(requireActivity(), this::refreshDashboardState));

        installJarTile.setOnClickListener(v -> runInstallerWithConfirmation(false));
        installJarTile.setOnLongClickListener(v -> {
            runInstallerWithConfirmation(true);
            return true;
        });

        openFilesTile.setOnClickListener(v -> {
            Tools.switchDemo(Tools.isDemoProfile(v.getContext()));
            if (Tools.isDemoProfile(v.getContext())) {
                Toast.makeText(v.getContext(), R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
                return;
            }
            openPath(v.getContext(), getCurrentProfileDirectory(), false);
        });
        openFilesTile.setOnLongClickListener(v -> {
            shareLog(requireContext());
            return true;
        });

        // Long-press hero logo to open Gamepad Mapper
        mHeroCard.setOnLongClickListener(v -> {
            Tools.swapFragment(requireActivity(), GamepadMapperFragment.class, GamepadMapperFragment.TAG, null);
            return true;
        });

        editProfileButton.setOnClickListener(v -> mVersionSpinner.openProfileEditor(requireActivity()));
        mPlayButton.setOnClickListener(v -> ExtraCore.setValue(ExtraConstants.LAUNCH_GAME, true));

        refreshDashboardState();
    }

    private void selectPerformanceProfile(DragonPerformanceProfile profile) {
        if (getContext() == null) return;
        DragonLowEndEngine.applyProfile(requireContext(), profile);
        Toast.makeText(requireContext(),
                getString(R.string.dragon_profile_applied_toast, profile.getDisplayName(requireContext())),
                Toast.LENGTH_SHORT).show();
        refreshDashboardState();
    }

    private void refreshDashboardState() {
        if (getContext() == null || !isAdded()) return;

        DragonThemeManager.Palette palette = DragonThemeManager.getPalette();
        if (mRootView != null) mRootView.setBackgroundColor(palette.background);
        if (mDockBg != null) mDockBg.setBackgroundColor(palette.surface);
        if (mHeroCard != null) {
            mHeroCard.setBackground(DragonThemeManager.makeCardDrawable(
                    requireContext(), palette.surface, palette.stroke, 14f));
        }
        if (mPerfCard != null) {
            mPerfCard.setBackground(DragonThemeManager.makeCardDrawable(
                    requireContext(), palette.surface, palette.stroke, 14f));
        }
        if (mPlayButton != null) {
            mPlayButton.setBackground(DragonThemeManager.makePlayButtonDrawable(requireContext()));
        }

        DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(requireContext());
        mRamBadge.setText(getString(R.string.dragon_ram_badge_fmt, dev.availRamMb, dev.totalRamMb, dev.cpuCores));

        DragonPerformanceProfile active = DragonLowEndEngine.getCurrentProfile();
        mPerfActiveTag.setText(active.getDisplayName(requireContext()));

        int resPct = Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f);
        int rd = LauncherPreferences.DEFAULT_PREF != null
                ? LauncherPreferences.DEFAULT_PREF.getInt(DragonLowEndEngine.PREF_RENDER_DISTANCE, active.renderDistance)
                : active.renderDistance;
        int ram = LauncherPreferences.PREF_RAM_ALLOCATION;
        int gpuSaved = DragonLowEndEngine.estimateGpuSavingsPercent(resPct);
        mPerfTelemetry.setText(getString(R.string.dragon_perf_telemetry_fmt, resPct, rd, ram, gpuSaved));

        styleChip(mChipPotato, active == DragonPerformanceProfile.POTATO);
        styleChip(mChipPerformance, active == DragonPerformanceProfile.PERFORMANCE);
        styleChip(mChipBalanced, active == DragonPerformanceProfile.BALANCED);
        styleChip(mChipCustom, active == DragonPerformanceProfile.CUSTOM);

        mControlPresetSub.setText(DragonControlsManager.getPresetDisplayName(
                requireContext(), DragonControlsManager.getActivePresetId()));
        mJavaRuntimesSub.setText(DragonRuntimeDownloader.getInstalledSummary(requireContext()));
    }

    private void styleChip(TextView chip, boolean selected) {
        if (chip == null || getContext() == null) return;
        DragonThemeManager.Palette palette = DragonThemeManager.getPalette();
        chip.setBackground(DragonThemeManager.makeChipDrawable(requireContext(), selected));
        chip.setTextColor(selected ? palette.accent : palette.textSecondary);
    }

    private File getCurrentProfileDirectory() {
        String currentProfile = LauncherPreferences.DEFAULT_PREF.getString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, null);
        if (!Tools.isValidString(currentProfile)) return new File(Tools.DIR_GAME_NEW);
        LauncherProfiles.load();
        MinecraftProfile profileObject = LauncherProfiles.mainProfileJson.profiles.get(currentProfile);
        if (profileObject == null) return new File(Tools.DIR_GAME_NEW);
        return Tools.getGameDirPath(profileObject);
    }

    @Override
    public void onResume() {
        super.onResume();
        mVersionSpinner.reloadProfiles();
        refreshDashboardState();
    }

    private void runInstallerWithConfirmation(boolean isCustomArgs) {
        if (Tools.isLocalProfile(requireContext()) || Tools.isDemoProfile(requireContext())) {
            Toast.makeText(requireContext(), R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
            return;
        }

        if (ProgressKeeper.getTaskCount() == 0)
            Tools.installMod(requireActivity(), isCustomArgs);
        else
            Toast.makeText(requireContext(), R.string.tasks_ongoing, Toast.LENGTH_LONG).show();
    }
}
