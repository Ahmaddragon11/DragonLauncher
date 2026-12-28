package com.ahmaddragon.dragonlauncher;

import android.content.SharedPreferences;
import android.os.Bundle;
import android.widget.Toast;

import androidx.preference.ListPreference;
import androidx.preference.Preference;
import androidx.preference.SwitchPreferenceCompat;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.prefs.CustomSeekBarPreference;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.prefs.screens.LauncherPreferenceFragment;

/**
 * Dedicated "Dragon Boost (Low-End Devices)" settings fragment inside Settings.
 */
public class DragonBoostPreferenceFragment extends LauncherPreferenceFragment {

    @Override
    public void onCreatePreferences(Bundle b, String str) {
        addPreferencesFromResource(R.xml.pref_dragon_boost);
        bindAll();
    }

    private void bindAll() {
        Preference deviceInfoPref = findPreference("dragon_device_summary");
        if (deviceInfoPref != null && getContext() != null) {
            DragonLowEndEngine.DeviceInfo info = DragonLowEndEngine.analyzeDevice(getContext());
            deviceInfoPref.setSummary(getString(
                    R.string.dragon_boost_device_summary_fmt,
                    info.totalRamMb,
                    info.availRamMb,
                    info.cpuCores,
                    info.recommendedProfile.getDisplayName(getContext())
            ));
        }

        ListPreference profilePref = findPreference(DragonLowEndEngine.PREF_PROFILE);
        if (profilePref != null) {
            profilePref.setValue(DragonLowEndEngine.getCurrentProfile().id);
            profilePref.setOnPreferenceChangeListener((pref, newVal) -> {
                if (getContext() != null && newVal instanceof String) {
                    DragonPerformanceProfile chosen = DragonPerformanceProfile.fromId((String) newVal);
                    DragonLowEndEngine.applyProfile(getContext(), chosen);
                    refreshSeekbars();
                    Toast.makeText(getContext(),
                            getString(R.string.dragon_profile_applied_toast, chosen.getDisplayName(getContext())),
                            Toast.LENGTH_SHORT).show();
                }
                return true;
            });
        }

        ListPreference themePref = findPreference(DragonThemeManager.PREF_THEME);
        if (themePref != null) {
            themePref.setValue(DragonThemeManager.getThemeId());
            themePref.setOnPreferenceChangeListener((pref, newVal) -> {
                if (newVal instanceof String) {
                    DragonThemeManager.setTheme((String) newVal);
                    if (getActivity() != null) {
                        DragonThemeManager.applyToWindow(getActivity());
                        if (getView() != null) {
                            DragonThemeManager.applyBackground(getView());
                        }
                        Toast.makeText(getActivity(), R.string.dragon_theme_applied_toast, Toast.LENGTH_SHORT).show();
                    }
                }
                return true;
            });
        }

        Preference controlPresetPref = findPreference("dragon_control_preset_picker");
        if (controlPresetPref != null && getActivity() != null) {
            controlPresetPref.setSummary(
                    DragonControlsManager.getPresetDisplayName(getActivity(), DragonControlsManager.getActivePresetId()));
            controlPresetPref.setOnPreferenceClickListener(pref -> {
                if (getActivity() != null) {
                    DragonControlsManager.showPresetPickerDialog(getActivity(), (id, path) ->
                            controlPresetPref.setSummary(DragonControlsManager.getPresetDisplayName(getActivity(), id)));
                }
                return true;
            });
        }

        Preference runtimeMgrPref = findPreference("dragon_quick_jre_manager");
        if (runtimeMgrPref != null && getActivity() != null) {
            runtimeMgrPref.setSummary(DragonRuntimeDownloader.getInstalledSummary(getActivity()));
            runtimeMgrPref.setOnPreferenceClickListener(pref -> {
                if (getActivity() != null) {
                    DragonRuntimeDownloader.showQuickRuntimeDialog(getActivity(), () ->
                            runtimeMgrPref.setSummary(DragonRuntimeDownloader.getInstalledSummary(getActivity())));
                }
                return true;
            });
        }

        Preference autoTunePref = findPreference("dragon_auto_tune_now");
        if (autoTunePref != null && getContext() != null) {
            autoTunePref.setOnPreferenceClickListener(pref -> {
                DragonLowEndEngine.DeviceInfo info = DragonLowEndEngine.analyzeDevice(getContext());
                DragonLowEndEngine.applyProfile(getContext(), info.recommendedProfile);
                if (profilePref != null) profilePref.setValue(info.recommendedProfile.id);
                refreshSeekbars();
                Toast.makeText(getContext(),
                        getString(R.string.dragon_auto_tuned_toast, info.recommendedProfile.getDisplayName(getContext())),
                        Toast.LENGTH_LONG).show();
                return true;
            });
        }

        refreshSeekbars();
    }

    private void refreshSeekbars() {
        CustomSeekBarPreference resSeek = findPreference("resolutionRatio");
        if (resSeek != null) {
            resSeek.setSuffix(" %");
            int res = Math.max(25, Math.min(100, Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f)));
            resSeek.setValue(res);
        }

        CustomSeekBarPreference rdSeek = findPreference(DragonLowEndEngine.PREF_RENDER_DISTANCE);
        if (rdSeek != null && LauncherPreferences.DEFAULT_PREF != null) {
            rdSeek.setSuffix(" ch");
            int rd = LauncherPreferences.DEFAULT_PREF.getInt(
                    DragonLowEndEngine.PREF_RENDER_DISTANCE,
                    DragonLowEndEngine.getCurrentProfile().renderDistance);
            rdSeek.setValue(Math.max(2, Math.min(12, rd)));
        }

        SwitchPreferenceCompat patchSwitch = findPreference(DragonLowEndEngine.PREF_AUTO_PATCH_OPTIONS);
        if (patchSwitch != null && LauncherPreferences.DEFAULT_PREF != null) {
            patchSwitch.setChecked(LauncherPreferences.DEFAULT_PREF.getBoolean(DragonLowEndEngine.PREF_AUTO_PATCH_OPTIONS, true));
        }
        SwitchPreferenceCompat mipmapSwitch = findPreference(DragonLowEndEngine.PREF_GL_DISABLE_MIPMAP);
        if (mipmapSwitch != null && LauncherPreferences.DEFAULT_PREF != null) {
            mipmapSwitch.setChecked(LauncherPreferences.DEFAULT_PREF.getBoolean(DragonLowEndEngine.PREF_GL_DISABLE_MIPMAP, true));
        }
        SwitchPreferenceCompat texSwitch = findPreference(DragonLowEndEngine.PREF_GL_SKIP_TEX_COPIES);
        if (texSwitch != null && LauncherPreferences.DEFAULT_PREF != null) {
            texSwitch.setChecked(LauncherPreferences.DEFAULT_PREF.getBoolean(DragonLowEndEngine.PREF_GL_SKIP_TEX_COPIES, true));
        }
        SwitchPreferenceCompat serialSwitch = findPreference(DragonLowEndEngine.PREF_USE_SERIAL_GC);
        if (serialSwitch != null && LauncherPreferences.DEFAULT_PREF != null) {
            serialSwitch.setChecked(LauncherPreferences.DEFAULT_PREF.getBoolean(DragonLowEndEngine.PREF_USE_SERIAL_GC, false));
        }
        ListPreference shrinkPref = findPreference(DragonLowEndEngine.PREF_GL_SHRINK);
        if (shrinkPref != null && LauncherPreferences.DEFAULT_PREF != null) {
            shrinkPref.setValue(LauncherPreferences.DEFAULT_PREF.getString(DragonLowEndEngine.PREF_GL_SHRINK, "0"));
        }
    }

    @Override
    public void onSharedPreferenceChanged(SharedPreferences p, String s) {
        super.onSharedPreferenceChanged(p, s);
    }
}
