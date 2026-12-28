package com.ahmaddragon.dragonlauncher;

import android.annotation.SuppressLint;
import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.os.Build;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.View;
import android.view.animation.DecelerateInterpolator;
import android.widget.TextView;

import androidx.annotation.ColorInt;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

/**
 * Lightweight UI & Micro-interaction toolkit for DragonLauncher Mobile.
 *
 * Engineered for 2GB RAM discipline: zero RenderScript/blur/shadow passes, pure
 * GradientDrawable + RippleDrawable hardware-friendly surfaces, 80ms press scale,
 * tabular numerals (tnum), and crisp keyboard-tap haptics.
 */
public final class DragonUiUtils {
    private static final DecelerateInterpolator PRESS_INTERPOLATOR = new DecelerateInterpolator();

    private DragonUiUtils() {}

    public static int dp(@NonNull Context ctx, float dpValue) {
        return Math.round(dpValue * ctx.getResources().getDisplayMetrics().density);
    }

    public static float dpF(@NonNull Context ctx, float dpValue) {
        return dpValue * ctx.getResources().getDisplayMetrics().density;
    }

    /**
     * Enables tabular numerals ("tnum") so dynamic numbers (RAM, %, downloads, HUD)
     * never jitter horizontally when values change.
     */
    public static void applyTabularNumbers(@Nullable TextView tv) {
        if (tv == null) return;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            tv.setFontFeatureSettings("tnum");
        }
    }

    /**
     * Triggers a light, crisp haptic tick when switching modes or pressing Play.
     */
    public static void hapticTap(@Nullable View v) {
        if (v == null) return;
        try {
            v.performHapticFeedback(
                    HapticFeedbackConstants.KEYBOARD_TAP,
                    HapticFeedbackConstants.FLAG_IGNORE_GLOBAL_SETTING
            );
        } catch (Throwable ignored) {}
    }

    /**
     * Attaches a subtle 0.97f scale-down micro-interaction (80ms) to primary buttons/cards
     * without interfering with existing OnClickListener callbacks.
     */
    @SuppressLint("ClickableViewAccessibility")
    public static void applyPressScale(@Nullable View view) {
        if (view == null) return;
        view.setOnTouchListener((v, event) -> {
            switch (event.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    v.animate()
                            .scaleX(0.97f)
                            .scaleY(0.97f)
                            .setDuration(80)
                            .setInterpolator(PRESS_INTERPOLATOR)
                            .start();
                    break;
                case MotionEvent.ACTION_UP:
                case MotionEvent.ACTION_CANCEL:
                    v.animate()
                            .scaleX(1f)
                            .scaleY(1f)
                            .setDuration(90)
                            .setInterpolator(PRESS_INTERPOLATOR)
                            .start();
                    break;
            }
            return false;
        });
    }

    public static Drawable makeSurfaceCard(@NonNull Context ctx, @ColorInt int fillColor, @ColorInt int strokeColor, float radiusDp) {
        GradientDrawable shape = new GradientDrawable();
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, radiusDp));
        shape.setColor(fillColor);
        shape.setStroke(Math.max(1, dp(ctx, 1f)), strokeColor);
        return shape;
    }

    public static Drawable makeRippleCard(@NonNull Context ctx, @ColorInt int fillColor, @ColorInt int strokeColor, float radiusDp) {
        GradientDrawable content = (GradientDrawable) makeSurfaceCard(ctx, fillColor, strokeColor, radiusDp);
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        int rippleColor = Color.argb(46, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent));
        return wrapRipple(ctx, content, rippleColor, radiusDp);
    }

    public static Drawable makeSelectableSurface(@NonNull Context ctx, boolean selected, float radiusDp) {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        GradientDrawable shape = new GradientDrawable();
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, radiusDp));
        if (selected) {
            shape.setColor(p.accentContainer);
            shape.setStroke(Math.max(2, dp(ctx, 1.5f)), p.accent);
        } else {
            shape.setColor(p.surface2);
            shape.setStroke(Math.max(1, dp(ctx, 1f)), p.hairline);
        }
        int rippleColor = Color.argb(52, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent));
        return wrapRipple(ctx, shape, rippleColor, radiusDp);
    }

    public static Drawable makeTonalButton(@NonNull Context ctx, float radiusDp) {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        GradientDrawable shape = new GradientDrawable();
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, radiusDp));
        shape.setColor(p.accentContainer);
        shape.setStroke(Math.max(1, dp(ctx, 1.2f)), Color.argb(140, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)));
        int rippleColor = Color.argb(64, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent));
        return wrapRipple(ctx, shape, rippleColor, radiusDp);
    }

    public static Drawable makeOutlinedButton(@NonNull Context ctx, float radiusDp) {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        GradientDrawable shape = new GradientDrawable();
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, radiusDp));
        shape.setColor(Color.TRANSPARENT);
        shape.setStroke(Math.max(1, dp(ctx, 1.2f)), p.hairline);
        int rippleColor = Color.argb(40, 255, 255, 255);
        return wrapRipple(ctx, shape, rippleColor, radiusDp);
    }

    public static Drawable makeGradientPlayButton(@NonNull Context ctx, float radiusDp) {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        GradientDrawable shape = new GradientDrawable(
                GradientDrawable.Orientation.LEFT_RIGHT,
                new int[]{p.playStart, p.playEnd}
        );
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, radiusDp));
        shape.setStroke(Math.max(1, dp(ctx, 1f)), Color.argb(72, 255, 255, 255));
        return wrapRipple(ctx, shape, Color.argb(64, 255, 255, 255), radiusDp);
    }

    public static Drawable makeLaunchCardBackdrop(@NonNull Context ctx, float radiusDp) {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        int topTint = Color.argb(
                44,
                Color.red(p.accent),
                Color.green(p.accent),
                Color.blue(p.accent)
        );
        int blendedTop = blendOver(topTint, p.surface1);
        GradientDrawable shape = new GradientDrawable(
                GradientDrawable.Orientation.TL_BR,
                new int[]{blendedTop, p.surface1}
        );
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, radiusDp));
        shape.setStroke(Math.max(1, dp(ctx, 1f)), Color.argb(64, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)));
        return shape;
    }

    public static Drawable makePillBadge(@NonNull Context ctx, @ColorInt int fillColor, @ColorInt int strokeColor) {
        GradientDrawable shape = new GradientDrawable();
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, 999f));
        shape.setColor(fillColor);
        if (strokeColor != Color.TRANSPARENT) {
            shape.setStroke(Math.max(1, dp(ctx, 1f)), strokeColor);
        }
        return shape;
    }

    public static Drawable makeActiveRailPill(@NonNull Context ctx) {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        GradientDrawable shape = new GradientDrawable();
        shape.setShape(GradientDrawable.RECTANGLE);
        shape.setCornerRadius(dpF(ctx, 999f));
        shape.setColor(p.accentContainer);
        shape.setStroke(Math.max(1, dp(ctx, 1.2f)), Color.argb(130, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)));
        return shape;
    }

    public static Drawable makeSwatchCircle(@NonNull Context ctx, @ColorInt int fillColor, @ColorInt int borderColor) {
        GradientDrawable d = new GradientDrawable();
        d.setShape(GradientDrawable.OVAL);
        d.setColor(fillColor);
        d.setStroke(Math.max(1, dp(ctx, 1f)), borderColor);
        return d;
    }

    private static Drawable wrapRipple(@NonNull Context ctx, @NonNull Drawable content, @ColorInt int rippleColor, float radiusDp) {
        GradientDrawable mask = new GradientDrawable();
        mask.setShape(GradientDrawable.RECTANGLE);
        mask.setCornerRadius(dpF(ctx, radiusDp));
        mask.setColor(Color.WHITE);
        return new RippleDrawable(ColorStateList.valueOf(rippleColor), content, mask);
    }

    private static int blendOver(@ColorInt int fg, @ColorInt int bg) {
        float a = Color.alpha(fg) / 255f;
        int r = Math.round(Color.red(fg) * a + Color.red(bg) * (1f - a));
        int g = Math.round(Color.green(fg) * a + Color.green(bg) * (1f - a));
        int b = Math.round(Color.blue(fg) * a + Color.blue(bg) * (1f - a));
        return Color.rgb(r, g, b);
    }
}
