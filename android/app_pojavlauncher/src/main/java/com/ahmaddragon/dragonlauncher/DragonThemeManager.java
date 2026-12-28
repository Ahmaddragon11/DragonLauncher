package com.ahmaddragon.dragonlauncher;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.view.View;
import android.view.Window;

import androidx.annotation.NonNull;
import androidx.core.view.WindowInsetsControllerCompat;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import java.util.concurrent.CopyOnWriteArrayList;

/**
 * Unified Design System & 4-Theme Manager for DragonLauncher Mobile.
 *
 * Implements strict Surface Hierarchy (Surface_0, Surface_1, Surface_2, Hairline 1dp 10-14%,
 * Accent_Primary, Accent_Container 15% + 1.5dp stroke, WCAG AA 95%/65%/45% text contrast)
 * and zero-latency live theme synchronization across all active screens.
 */
public final class DragonThemeManager {
    public static final String PREF_THEME = "dragon_theme";
    public static final String THEME_AURORA = "aurora";
    public static final String THEME_EMBER = "ember";
    public static final String THEME_JADE = "jade";
    public static final String THEME_OLED = "oled";

    public interface ThemeChangeListener {
        void onDragonThemeChanged(@NonNull Palette palette);
    }

    private static final CopyOnWriteArrayList<ThemeChangeListener> sListeners = new CopyOnWriteArrayList<>();

    private DragonThemeManager() {}

    public static void addThemeChangeListener(ThemeChangeListener listener) {
        if (listener != null && !sListeners.contains(listener)) {
            sListeners.add(listener);
        }
    }

    public static void removeThemeChangeListener(ThemeChangeListener listener) {
        if (listener != null) {
            sListeners.remove(listener);
        }
    }

    public static class Palette {
        public final String id;
        // Surface Hierarchy
        public final int surface0;      // Main background (pure #000000 in OLED)
        public final int surface1;      // Primary cards (+4-6% lighter than surface0)
        public final int surface2;      // Secondary buttons, inputs, dropdowns
        public final int railSurface;   // Navigation Rail background
        public final int hairline;      // 1dp hairline border (~12% white alpha)
        public final int hairlineSoft;  // Subtle divider (~8% white alpha)

        // Accents
        public final int accent;
        public final int accentContainer; // 15% accent fill
        public final int accentSecondary;
        public final int playStart;
        public final int playEnd;
        public final int onAccent;

        // WCAG AA Text Contrast
        public final int textPrimary;   // ~95% white
        public final int textSecondary; // ~65% cool gray
        public final int textMuted;     // ~45% muted

        // Compatibility aliases
        public final int background;
        public final int surface;
        public final int surfaceElevated;
        public final int stroke;

        public Palette(
                String id,
                int surface0,
                int surface1,
                int surface2,
                int railSurface,
                int hairline,
                int accent,
                int accentSecondary,
                int playStart,
                int playEnd,
                int onAccent,
                int textPrimary,
                int textSecondary,
                int textMuted
        ) {
            this.id = id;
            this.surface0 = surface0;
            this.surface1 = surface1;
            this.surface2 = surface2;
            this.railSurface = railSurface;
            this.hairline = hairline;
            this.hairlineSoft = Color.argb(20, 255, 255, 255);
            this.accent = accent;
            this.accentContainer = Color.argb(38, Color.red(accent), Color.green(accent), Color.blue(accent)); // ~15%
            this.accentSecondary = accentSecondary;
            this.playStart = playStart;
            this.playEnd = playEnd;
            this.onAccent = onAccent;
            this.textPrimary = textPrimary;
            this.textSecondary = textSecondary;
            this.textMuted = textMuted;

            // Aliases
            this.background = surface0;
            this.surface = surface1;
            this.surfaceElevated = surface2;
            this.stroke = hairline;
        }
    }

    public static final Palette AURORA = new Palette(
            THEME_AURORA,
            Color.parseColor("#070B14"),
            Color.parseColor("#0F1624"),
            Color.parseColor("#172236"),
            Color.parseColor("#0A101D"),
            Color.argb(34, 255, 255, 255),
            Color.parseColor("#22D3EE"),
            Color.parseColor("#F59E0B"),
            Color.parseColor("#06B6D4"),
            Color.parseColor("#10B981"),
            Color.parseColor("#04131C"),
            Color.argb(242, 248, 250, 252),
            Color.argb(170, 203, 213, 225),
            Color.argb(120, 148, 163, 184)
    );

    public static final Palette EMBER = new Palette(
            THEME_EMBER,
            Color.parseColor("#0D0908"),
            Color.parseColor("#18110F"),
            Color.parseColor("#241916"),
            Color.parseColor("#120C0A"),
            Color.argb(34, 255, 232, 214),
            Color.parseColor("#F97316"),
            Color.parseColor("#FBBF24"),
            Color.parseColor("#EA580C"),
            Color.parseColor("#F59E0B"),
            Color.parseColor("#1A0A02"),
            Color.argb(244, 255, 247, 237),
            Color.argb(170, 226, 208, 195),
            Color.argb(120, 178, 152, 138)
    );

    public static final Palette JADE = new Palette(
            THEME_JADE,
            Color.parseColor("#06100D"),
            Color.parseColor("#0D1C17"),
            Color.parseColor("#142A23"),
            Color.parseColor("#091511"),
            Color.argb(34, 210, 255, 238),
            Color.parseColor("#10B981"),
            Color.parseColor("#34D399"),
            Color.parseColor("#059669"),
            Color.parseColor("#14B8A6"),
            Color.parseColor("#031710"),
            Color.argb(244, 236, 253, 245),
            Color.argb(170, 180, 218, 204),
            Color.argb(120, 132, 174, 159)
    );

    public static final Palette OLED = new Palette(
            THEME_OLED,
            Color.parseColor("#000000"),
            Color.parseColor("#0B0E14"),
            Color.parseColor("#141923"),
            Color.parseColor("#05070B"),
            Color.argb(32, 255, 255, 255),
            Color.parseColor("#38BDF8"),
            Color.parseColor("#10B981"),
            Color.parseColor("#0284C7"),
            Color.parseColor("#059669"),
            Color.parseColor("#031018"),
            Color.argb(245, 255, 255, 255),
            Color.argb(170, 198, 208, 222),
            Color.argb(120, 138, 152, 172)
    );

    public static String getThemeId() {
        if (LauncherPreferences.DEFAULT_PREF == null) return THEME_AURORA;
        return LauncherPreferences.DEFAULT_PREF.getString(PREF_THEME, THEME_AURORA);
    }

    @NonNull
    public static Palette getPalette() {
        return getPaletteForId(getThemeId());
    }

    @NonNull
    public static Palette getPaletteForId(String id) {
        if (THEME_EMBER.equals(id)) return EMBER;
        if (THEME_JADE.equals(id)) return JADE;
        if (THEME_OLED.equals(id)) return OLED;
        return AURORA;
    }

    public static void setTheme(String themeId) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs != null) {
            prefs.edit().putString(PREF_THEME, themeId).apply();
        }
        Palette palette = getPaletteForId(themeId);
        for (ThemeChangeListener listener : sListeners) {
            listener.onDragonThemeChanged(palette);
        }
    }

    public static void applyToWindow(Activity activity) {
        if (activity == null) return;
        Window window = activity.getWindow();
        if (window != null) {
            window.setStatusBarColor(Color.TRANSPARENT);
            window.setNavigationBarColor(Color.TRANSPARENT);
            WindowInsetsControllerCompat controller =
                    new WindowInsetsControllerCompat(window, window.getDecorView());
            controller.setAppearanceLightStatusBars(false);
            controller.setAppearanceLightNavigationBars(false);
        }
    }

    public static GradientDrawable makeCardDrawable(Context ctx, int fillColor, int strokeColor, float radiusDp) {
        float density = ctx.getResources().getDisplayMetrics().density;
        GradientDrawable d = new GradientDrawable();
        d.setShape(GradientDrawable.RECTANGLE);
        d.setCornerRadius(radiusDp * density);
        d.setColor(fillColor);
        d.setStroke(Math.max(1, Math.round(1f * density)), strokeColor);
        return d;
    }

    public static Drawable makeChipDrawable(Context ctx, boolean selected) {
        return DragonUiUtils.makeSelectableSurface(ctx, selected, 12f);
    }

    public static Drawable makePlayButtonDrawable(Context ctx) {
        return DragonUiUtils.makeGradientPlayButton(ctx, 12f);
    }

    public static void applyBackground(View root) {
        if (root != null) {
            root.setBackgroundColor(getPalette().surface0);
        }
    }

    public static String getThemeDisplayName(Context ctx, String themeId) {
        if (THEME_EMBER.equals(themeId)) return ctx.getString(R.string.dragon_theme_ember);
        if (THEME_JADE.equals(themeId)) return ctx.getString(R.string.dragon_theme_jade);
        if (THEME_OLED.equals(themeId)) return ctx.getString(R.string.dragon_theme_oled);
        return ctx.getString(R.string.dragon_theme_aurora);
    }
}
