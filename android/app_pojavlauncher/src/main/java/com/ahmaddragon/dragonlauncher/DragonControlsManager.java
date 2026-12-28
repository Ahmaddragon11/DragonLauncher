package com.ahmaddragon.dragonlauncher;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.SharedPreferences;
import android.util.Log;
import android.widget.Toast;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import java.io.File;
import java.io.IOException;

/**
 * Manages DragonLauncher Mobile's custom built-in touch control presets
 * (Standard, Weak-Phone Lite, Fast PvP, Analog Joystick) with automatic schema refresh
 * for safe cutout margins and unclipped vector HUD buttons.
 */
public final class DragonControlsManager {
    private static final String TAG = "DragonControlsManager";
    public static final String PREF_CONTROL_PRESET = "dragon_control_preset";
    private static final String PREF_PRESET_SCHEMA_VER = "dragon_control_schema_ver";
    private static final int CURRENT_SCHEMA_VER = 2;

    public static final String PRESET_DEFAULT = "dragon_default";
    public static final String PRESET_LITE = "dragon_lite";
    public static final String PRESET_PVP = "dragon_pvp";
    public static final String PRESET_JOYSTICK = "dragon_joystick";

    private static final String[] ALL_PRESETS = new String[]{
            PRESET_DEFAULT,
            PRESET_LITE,
            PRESET_PVP,
            PRESET_JOYSTICK
    };

    private DragonControlsManager() {}

    /**
     * Unpacks all built-in Dragon control preset JSON layouts into the controls directory.
     * Automatically updates older v1 presets to v2 cutout-safe, unclipped HUD layouts once.
     */
    public static void unpackPresets(Context ctx) {
        if (Tools.CTRLMAP_PATH == null) return;
        File dir = new File(Tools.CTRLMAP_PATH);
        if (!dir.exists()) dir.mkdirs();

        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        boolean forceUpgrade = prefs == null || prefs.getInt(PREF_PRESET_SCHEMA_VER, 1) < CURRENT_SCHEMA_VER;

        for (String id : ALL_PRESETS) {
            String fileName = id + ".json";
            try {
                Tools.copyAssetFile(ctx, "dragon_controls/" + fileName, Tools.CTRLMAP_PATH, forceUpgrade);
            } catch (IOException e) {
                Log.w(TAG, "Could not unpack control preset " + fileName, e);
            }
        }
        if (forceUpgrade) {
            try {
                Tools.copyAssetFile(ctx, "default.json", Tools.CTRLMAP_PATH, true);
            } catch (IOException e) {
                Log.w(TAG, "Could not upgrade default.json control layout", e);
            }
            if (prefs != null) {
                prefs.edit().putInt(PREF_PRESET_SCHEMA_VER, CURRENT_SCHEMA_VER).apply();
            }
        }
    }

    public static String getPresetFilePath(String presetId) {
        return Tools.CTRLMAP_PATH + "/" + presetId + ".json";
    }

    public static String getActivePresetId() {
        if (LauncherPreferences.DEFAULT_PREF == null) return PRESET_DEFAULT;
        return LauncherPreferences.DEFAULT_PREF.getString(PREF_CONTROL_PRESET, PRESET_DEFAULT);
    }

    public static String getPresetDisplayName(Context ctx, String presetId) {
        if (PRESET_LITE.equals(presetId)) return ctx.getString(R.string.dragon_ctrl_lite);
        if (PRESET_PVP.equals(presetId)) return ctx.getString(R.string.dragon_ctrl_pvp);
        if (PRESET_JOYSTICK.equals(presetId)) return ctx.getString(R.string.dragon_ctrl_joystick);
        return ctx.getString(R.string.dragon_ctrl_default);
    }

    public static boolean applyPreset(Context ctx, String presetId) {
        unpackPresets(ctx);
        String targetPath = getPresetFilePath(presetId);
        File targetFile = new File(targetPath);
        if (!targetFile.exists()) {
            targetPath = Tools.CTRLDEF_FILE;
        }
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs != null) {
            prefs.edit()
                    .putString(PREF_CONTROL_PRESET, presetId)
                    .putString("defaultCtrl", targetPath)
                    .apply();
        }
        LauncherPreferences.PREF_DEFAULTCTRL_PATH = targetPath;
        return true;
    }

    public interface OnPresetSelectedListener {
        void onPresetSelected(String presetId, String layoutPath);
    }

    public static void showPresetPickerDialog(Activity activity, OnPresetSelectedListener listener) {
        String activeId = getActivePresetId();
        int checkedIndex = 0;
        String[] labels = new String[ALL_PRESETS.length];
        for (int i = 0; i < ALL_PRESETS.length; i++) {
            labels[i] = BiDiUtils.isolate(getPresetDisplayName(activity, ALL_PRESETS[i]));
            if (ALL_PRESETS[i].equals(activeId)) checkedIndex = i;
        }

        new AlertDialog.Builder(activity)
                .setTitle(R.string.dragon_ctrl_picker_title)
                .setSingleChoiceItems(labels, checkedIndex, (dialog, which) -> {
                    String chosen = ALL_PRESETS[which];
                    applyPreset(activity, chosen);
                    Toast.makeText(activity,
                            BiDiUtils.isolate(activity.getString(R.string.dragon_ctrl_applied_toast, labels[which])),
                            Toast.LENGTH_SHORT).show();
                    if (listener != null) {
                        listener.onPresetSelected(chosen, getPresetFilePath(chosen));
                    }
                    dialog.dismiss();
                })
                .setNegativeButton(android.R.string.cancel, null)
                .show();
    }
}
