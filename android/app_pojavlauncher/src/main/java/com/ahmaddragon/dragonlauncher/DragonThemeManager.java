package com.ahmaddragon.dragonlauncher;

import android.app.Activity;
import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.view.View;
import android.view.Window;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

/**
 * Lightweight 4-theme manager matching DragonLauncher Desktop's visual identity
 * with zero heavy blur/shadow passes for optimal performance on weak phones.
 */
public final class DragonThemeManager {
    public static final String PREF_THEME = "dragon_theme";
    public static final String THEME_AURORA = "aurora";
    public static final String THEME_EMBER = "ember";
    public static final String THEME_JADE = "jade";
    public static final String THEME_OLED = "oled";

    private DragonThemeManager() {}

    public static class Palette {
        public final String id;
        public final int background;
        public final int surface;
        public final int surfaceElevated;
        public final int stroke;
        public final int accent;
        public final int accentSecondary;
        public final int playStart;
        public final int playEnd;
        public final int textPrimary;
        public final int textSecondary;

        public Palette(String id, int background, int surface, int surfaceElevated, int stroke,
                       int accent, int accentSecondary, int playStart, int playEnd,
                       int textPrimary, int textSecondary) {
            this.id = id;
            this.background = background;
            this.surface = surface;
            this.surfaceElevated = surfaceElevated;
            this.stroke = stroke;
            this.accent = accent;
            this.accentSecondary = accentSecondary;
            this.playStart = playStart;
            this.playEnd = playEnd;
            this.textPrimary = textPrimary;
            this.textSecondary = textSecondary;
        }
    }

    private static final Palette AURORA = new Palette(
            THEME_AURORA,
            Color.parseColor("#070B14"),
            Color.parseColor("#0F172A"),
            Color.parseColor("#16223A"),
            Color.parseColor("#243554"),
            Color.parseColor("#22D3EE"),
            Color.parseColor("#F59E0B"),
            Color.parseColor("#06B6D4"),
            Color.parseColor("#10B981"),
            Color.parseColor("#F8FAFC"),
            Color.parseColor("#94A3B8")
    );

    private static final Palette EMBER = new Palette(
            THEME_EMBER,
            Color.parseColor("#0C0807"),
            Color.parseColor("#1A1210"),
            Color.parseColor("#261A16"),
            Color.parseColor("#442B22"),
            Color.parseColor("#F97316"),
            Color.parseColor("#FBBF24"),
            Color.parseColor("#EA580C"),
            Color.parseColor("#F59E0B"),
            Color.parseColor("#FFF7ED"),
            Color.parseColor("#CBD5E1")
    );

    private static final Palette JADE = new Palette(
            THEME_JADE,
            Color.parseColor("#05100D"),
            Color.parseColor("#0C1E19"),
            Color.parseColor("#132D26"),
            Color.parseColor("#1F473C"),
            Color.parseColor("#10B981"),
            Color.parseColor("#34D399"),
            Color.parseColor("#059669"),
            Color.parseColor("#14B8A6"),
            Color.parseColor("#ECFDF5"),
            Color.parseColor("#94B8AE")
    );

    private static final Palette OLED = new Palette(
            THEME_OLED,
            Color.parseColor("#000000"),
            Color.parseColor("#080B10"),
            Color.parseColor("#101622"),
            Color.parseColor("#1E293B"),
            Color.parseColor("#22D3EE"),
            Color.parseColor("#10B981"),
            Color.parseColor("#0891B2"),
            Color.parseColor("#059669"),
            Color.parseColor("#FFFFFF"),
            Color.parseColor("#8A99B0")
    );

    public static String getThemeId() {
        if (LauncherPreferences.DEFAULT_PREF == null) return THEME_AURORA;
        return LauncherPreferences.DEFAULT_PREF.getString(PREF_THEME, THEME_AURORA);
    }

    public static Palette getPalette() {
        String id = getThemeId();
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
    }

    public static void applyToWindow(Activity activity) {
        if (activity == null) return;
        Palette p = getPalette();
        Window window = activity.getWindow();
        if (window != null) {
            window.setStatusBarColor(p.surface);
            window.setNavigationBarColor(p.background);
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

    public static GradientDrawable makeChipDrawable(Context ctx, boolean selected) {
        Palette p = getPalette();
        float density = ctx.getResources().getDisplayMetrics().density;
        GradientDrawable d = new GradientDrawable();
        d.setShape(GradientDrawable.RECTANGLE);
        d.setCornerRadius(10f * density);
        if (selected) {
            int tintedFill = Color.argb(48, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent));
            d.setColor(tintedFill);
            d.setStroke(Math.max(2, Math.round(1.5f * density)), p.accent);
        } else {
            d.setColor(p.surfaceElevated);
            d.setStroke(Math.max(1, Math.round(1f * density)), p.stroke);
        }
        return d;
    }

    public static GradientDrawable makePlayButtonDrawable(Context ctx) {
        Palette p = getPalette();
        float density = ctx.getResources().getDisplayMetrics().density;
        GradientDrawable d = new GradientDrawable(
                GradientDrawable.Orientation.LEFT_RIGHT,
                new int[]{p.playStart, p.playEnd}
        );
        d.setShape(GradientDrawable.RECTANGLE);
        d.setCornerRadius(14f * density);
        d.setStroke(Math.max(1, Math.round(1f * density)), Color.argb(90, 255, 255, 255));
        return d;
    }

    public static void applyBackground(View root) {
        if (root != null) {
            root.setBackgroundColor(getPalette().background);
        }
    }

    public static String getThemeDisplayName(Context ctx, String themeId) {
        if (THEME_EMBER.equals(themeId)) return ctx.getString(R.string.dragon_theme_ember);
        if (THEME_JADE.equals(themeId)) return ctx.getString(R.string.dragon_theme_jade);
        if (THEME_OLED.equals(themeId)) return ctx.getString(R.string.dragon_theme_oled);
        return ctx.getString(R.string.dragon_theme_aurora);
    }
}
