package com.ahmaddragon.dragonlauncher;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.SharedPreferences;
import android.util.Log;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import net.kdt.pojavlaunch.LwjglGlfwKeycode;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.customcontrols.ControlData;
import net.kdt.pojavlaunch.customcontrols.CustomControls;
import net.kdt.pojavlaunch.customcontrols.LayoutConverter;
import net.kdt.pojavlaunch.customcontrols.LayoutSanitizer;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import java.io.File;
import java.io.IOException;
import java.util.ArrayList;

/**
 * Manages DragonLauncher Mobile's custom built-in touch control presets
 * (Standard, Weak-Phone Lite, Fast PvP, Analog Joystick) with automatic schema refresh,
 * JSON validation, and programmatic fallback generation so controls never disappear.
 */
public final class DragonControlsManager {
    private static final String TAG = "DragonControlsManager";
    public static final String PREF_CONTROL_PRESET = "dragon_control_preset";
    private static final String PREF_PRESET_SCHEMA_VER = "dragon_control_schema_ver";
    private static final int CURRENT_SCHEMA_VER = 3;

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

    private static final int BG_DARK = 0x660B0F17;
    private static final int STROKE_SOFT = 0x45FFFFFF;
    private static final int STROKE_PRI = 0x99F87171;
    private static final int STROKE_SEC = 0x9938BDF8;

    private DragonControlsManager() {}

    /**
     * Unpacks all built-in Dragon control preset JSON layouts into the controls directory.
     * Automatically updates older presets to v3 cutout-safe, unclipped HUD layouts once.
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

    /**
     * Validates that the target control layout JSON exists, parses cleanly, matches schema v8,
     * has non-null lists, valid scale, and contains at least one button. If missing, empty, or
     * corrupted, regenerates and saves a complete default landscape layout and returns its path.
     */
    @NonNull
    public static String ensureValidLayoutFile(@NonNull Context ctx, @Nullable String candidatePath) {
        unpackPresets(ctx);
        String targetPath = candidatePath;
        if (targetPath == null || targetPath.trim().isEmpty()) {
            targetPath = getPresetFilePath(getActivePresetId());
        }

        if (isLayoutFileValid(targetPath)) {
            return targetPath;
        }

        // Try active Dragon preset before regenerating programmatically
        String presetPath = getPresetFilePath(getActivePresetId());
        if (!presetPath.equals(targetPath) && isLayoutFileValid(presetPath)) {
            saveActiveControlPath(presetPath);
            return presetPath;
        }

        String defaultPresetPath = getPresetFilePath(PRESET_DEFAULT);
        if (!defaultPresetPath.equals(targetPath) && isLayoutFileValid(defaultPresetPath)) {
            saveActiveControlPath(defaultPresetPath);
            return defaultPresetPath;
        }

        // Programmatic fallback guaranteed to be valid v8 with full landscape controls
        File fallbackDir = Tools.CTRLMAP_PATH != null ? new File(Tools.CTRLMAP_PATH) : new File(ctx.getFilesDir(), "controlmap");
        if (!fallbackDir.exists()) fallbackDir.mkdirs();
        File fallbackFile = new File(fallbackDir, PRESET_DEFAULT + ".json");
        try {
            CustomControls generated = createDefaultControlsLayout();
            generated.save(fallbackFile.getAbsolutePath());
            saveActiveControlPath(fallbackFile.getAbsolutePath());
            Log.i(TAG, "Regenerated valid fallback control layout at " + fallbackFile.getAbsolutePath());
            return fallbackFile.getAbsolutePath();
        } catch (Throwable t) {
            Log.w(TAG, "Failed writing fallback control layout", t);
            return targetPath;
        }
    }

    private static boolean isLayoutFileValid(@Nullable String path) {
        if (path == null || path.trim().isEmpty()) return false;
        File f = new File(path);
        if (!f.isFile() || f.length() < 16) return false;
        try {
            CustomControls layout = LayoutConverter.loadAndConvertIfNecessary(path);
            if (layout == null) return false;
            LayoutSanitizer.sanitizeLayout(layout);
            int totalItems = (layout.mControlDataList != null ? layout.mControlDataList.size() : 0)
                    + (layout.mDrawerDataList != null ? layout.mDrawerDataList.size() : 0)
                    + (layout.mJoystickDataList != null ? layout.mJoystickDataList.size() : 0);
            return layout.version == 8 && layout.scaledAt > 0f && totalItems > 0;
        } catch (Throwable t) {
            Log.w(TAG, "Control layout validation failed for " + path, t);
            return false;
        }
    }

    /**
     * Generates a complete, landscape-ready v8 CustomControls layout in memory with
     * movement (WASD + Jump + Sneak + Sprint), actions (PRI/SEC/INV/Q/F), and utility
     * controls (MENU/KB/MOUSE/CHAT/F3/F5/TAB) respecting safe cutout margins.
     */
    @NonNull
    public static CustomControls createDefaultControlsLayout() {
        CustomControls controls = new CustomControls(new ArrayList<>(), new ArrayList<>(), new ArrayList<>());
        controls.version = 8;
        controls.scaledAt = 100f;

        // Top utility bar (safe cutout start)
        controls.mControlDataList.add(makeBtn("MENU", ControlData.SPECIALBTN_MENU,
                "${safe_edge}", "px(8)", 38f, 32f, false, false, true, true, STROKE_SOFT, 28f));
        controls.mControlDataList.add(makeBtn("KB", ControlData.SPECIALBTN_KEYBOARD,
                "${safe_edge} + px(48)", "px(8)", 38f, 32f, false, false, true, true, STROKE_SOFT, 28f));
        controls.mControlDataList.add(makeBtn("CHAT", LwjglGlfwKeycode.GLFW_KEY_T,
                "${safe_edge} + px(96)", "px(8)", 48f, 32f, false, false, true, false, STROKE_SOFT, 28f));
        controls.mControlDataList.add(makeBtn("F3", LwjglGlfwKeycode.GLFW_KEY_F3,
                "${safe_edge} + px(154)", "px(8)", 38f, 32f, false, false, true, false, STROKE_SOFT, 28f));
        controls.mControlDataList.add(makeBtn("F5", LwjglGlfwKeycode.GLFW_KEY_F5,
                "${safe_edge} + px(202)", "px(8)", 38f, 32f, false, false, true, false, STROKE_SOFT, 28f));
        controls.mControlDataList.add(makeBtn("TAB", LwjglGlfwKeycode.GLFW_KEY_TAB,
                "${safe_edge} + px(250)", "px(8)", 44f, 32f, false, false, true, false, STROKE_SOFT, 28f));

        // Top end controls
        controls.mControlDataList.add(makeBtn("MOUSE", ControlData.SPECIALBTN_VIRTUALMOUSE,
                "${right} - ${safe_edge}", "px(8)", 38f, 32f, false, false, true, true, STROKE_SOFT, 28f));
        controls.mControlDataList.add(makeBtn("GUI", ControlData.SPECIALBTN_TOGGLECTRL,
                "${right} - ${safe_edge} - px(48)", "px(8)", 42f, 32f, false, false, true, true, STROKE_SOFT, 28f));

        // Left thumb movement cluster (D-pad + Sneak + Sprint + Inventory)
        controls.mControlDataList.add(makeBtn("▲", LwjglGlfwKeycode.GLFW_KEY_W,
                "${safe_edge} + px(56)", "${bottom} - px(124)", 50f, 50f, false, true, true, false, STROKE_SOFT, 24f));
        controls.mControlDataList.add(makeBtn("◀", LwjglGlfwKeycode.GLFW_KEY_A,
                "${safe_edge}", "${bottom} - px(68)", 50f, 50f, false, true, true, false, STROKE_SOFT, 24f));
        controls.mControlDataList.add(makeBtn("◇", LwjglGlfwKeycode.GLFW_KEY_LEFT_SHIFT,
                "${safe_edge} + px(56)", "${bottom} - px(68)", 50f, 50f, true, false, true, false, STROKE_SOFT, 32f));
        controls.mControlDataList.add(makeBtn("▶", LwjglGlfwKeycode.GLFW_KEY_D,
                "${safe_edge} + px(112)", "${bottom} - px(68)", 50f, 50f, false, true, true, false, STROKE_SOFT, 24f));
        controls.mControlDataList.add(makeBtn("▼", LwjglGlfwKeycode.GLFW_KEY_S,
                "${safe_edge} + px(56)", "${bottom} - px(12)", 50f, 50f, false, true, true, false, STROKE_SOFT, 24f));
        controls.mControlDataList.add(makeBtn("RUN", LwjglGlfwKeycode.GLFW_KEY_LEFT_CONTROL,
                "${safe_edge}", "${bottom} - px(124)", 50f, 44f, true, false, true, false, STROKE_SOFT, 24f));
        controls.mControlDataList.add(makeBtn("INV", LwjglGlfwKeycode.GLFW_KEY_E,
                "${safe_edge} + px(112)", "${bottom} - px(124)", 50f, 44f, false, false, true, true, STROKE_SOFT, 24f));

        // Right thumb action cluster (Jump + SEC + PRI + Drop Q + Offhand F)
        controls.mControlDataList.add(makeBtn("JUMP", LwjglGlfwKeycode.GLFW_KEY_SPACE,
                "${right} - ${safe_edge}", "${bottom} - px(14)", 60f, 60f, false, false, true, false, STROKE_SOFT, 50f));
        controls.mControlDataList.add(makeBtn("SEC", ControlData.SPECIALBTN_MOUSESEC,
                "${right} - ${safe_edge}", "${bottom} - px(84)", 56f, 56f, false, false, true, true, STROKE_SEC, 50f));
        controls.mControlDataList.add(makeBtn("PRI", ControlData.SPECIALBTN_MOUSEPRI,
                "${right} - ${safe_edge} - px(66)", "${bottom} - px(68)", 56f, 56f, false, false, true, true, STROKE_PRI, 50f));
        controls.mControlDataList.add(makeBtn("Q", LwjglGlfwKeycode.GLFW_KEY_Q,
                "${right} - ${safe_edge} - px(66)", "${bottom} - px(14)", 44f, 44f, false, false, true, false, STROKE_SOFT, 24f));
        controls.mControlDataList.add(makeBtn("F", LwjglGlfwKeycode.GLFW_KEY_F,
                "${right} - ${safe_edge} - px(120)", "${bottom} - px(14)", 44f, 44f, false, false, true, false, STROKE_SOFT, 24f));

        return controls;
    }

    private static ControlData makeBtn(
            String name,
            int keycode,
            String dynamicX,
            String dynamicY,
            float widthDp,
            float heightDp,
            boolean isToggle,
            boolean isSwipeable,
            boolean displayInGame,
            boolean displayInMenu,
            int strokeColor,
            float cornerRadius
    ) {
        return new ControlData(
                name,
                new int[]{keycode},
                dynamicX,
                dynamicY,
                widthDp,
                heightDp,
                isToggle,
                0.85f,
                BG_DARK,
                strokeColor,
                1.4f,
                cornerRadius,
                displayInGame,
                displayInMenu,
                isSwipeable,
                false
        );
    }

    private static void saveActiveControlPath(@NonNull String path) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs != null) {
            prefs.edit().putString("defaultCtrl", path).apply();
        }
        LauncherPreferences.PREF_DEFAULTCTRL_PATH = path;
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
        targetPath = ensureValidLayoutFile(ctx, targetPath);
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
