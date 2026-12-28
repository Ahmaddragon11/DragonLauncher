package com.ahmaddragon.dragonlauncher;

import android.app.ActivityManager;
import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Handler;
import android.os.Looper;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.TextView;

import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import java.util.Locale;

/**
 * Ultra-lightweight floating in-game Dragon HUD pill showing live Free RAM,
 * resolution scale, and active renderer using tabular numerals ("tnum") and
 * unified dark translucent HUD styling (#660B0F17 + 1dp hairline).
 * Updates every 2s to guarantee virtually zero CPU/GPU overhead on weak devices.
 */
public class DragonHudOverlay {
    private static final long POLL_INTERVAL_MS = 2000L;

    private final TextView mHudView;
    private final Handler mHandler = new Handler(Looper.getMainLooper());
    private final ActivityManager mActivityManager;
    private final ActivityManager.MemoryInfo mMemInfo = new ActivityManager.MemoryInfo();
    private boolean mRunning = false;

    private final Runnable mUpdateRunnable = new Runnable() {
        @Override
        public void run() {
            if (!mRunning) return;
            updateStats();
            mHandler.postDelayed(this, POLL_INTERVAL_MS);
        }
    };

    public DragonHudOverlay(Context context, FrameLayout parent, View.OnClickListener onClick) {
        mActivityManager = (ActivityManager) context.getSystemService(Context.ACTIVITY_SERVICE);

        float d = context.getResources().getDisplayMetrics().density;
        mHudView = new TextView(context);
        mHudView.setTextColor(Color.parseColor("#E2E8F0"));
        mHudView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10.5f);
        mHudView.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        DragonUiUtils.applyTabularNumbers(mHudView);
        mHudView.setPadding(Math.round(10 * d), Math.round(4 * d), Math.round(10 * d), Math.round(4 * d));
        mHudView.setSingleLine(true);
        mHudView.setLayoutDirection(View.LAYOUT_DIRECTION_LTR);
        mHudView.setElevation(12 * d);

        GradientDrawable bg = new GradientDrawable();
        bg.setShape(GradientDrawable.RECTANGLE);
        bg.setCornerRadius(999 * d);
        bg.setColor(Color.parseColor("#660B0F17"));
        bg.setStroke(Math.max(1, Math.round(1 * d)), Color.argb(64, 255, 255, 255));
        mHudView.setBackground(bg);

        if (onClick != null) {
            mHudView.setOnClickListener(onClick);
        }

        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT,
                FrameLayout.LayoutParams.WRAP_CONTENT
        );
        lp.gravity = Gravity.TOP | Gravity.CENTER_HORIZONTAL;
        lp.topMargin = Math.round(8 * d);
        parent.addView(mHudView, lp);

        boolean enabled = LauncherPreferences.DEFAULT_PREF != null
                && LauncherPreferences.DEFAULT_PREF.getBoolean(DragonLowEndEngine.PREF_SHOW_HUD, true);
        setVisible(enabled);
    }

    public boolean isVisible() {
        return mHudView.getVisibility() == View.VISIBLE;
    }

    public void setVisible(boolean visible) {
        mHudView.setVisibility(visible ? View.VISIBLE : View.GONE);
        if (visible) {
            start();
        } else {
            stop();
        }
    }

    public boolean toggle() {
        boolean next = !isVisible();
        setVisible(next);
        if (LauncherPreferences.DEFAULT_PREF != null) {
            LauncherPreferences.DEFAULT_PREF.edit()
                    .putBoolean(DragonLowEndEngine.PREF_SHOW_HUD, next)
                    .apply();
        }
        return next;
    }

    public void start() {
        if (mRunning || mHudView.getVisibility() != View.VISIBLE) return;
        mRunning = true;
        mHandler.removeCallbacks(mUpdateRunnable);
        mHandler.post(mUpdateRunnable);
    }

    public void stop() {
        mRunning = false;
        mHandler.removeCallbacks(mUpdateRunnable);
    }

    private void updateStats() {
        long freeMb = 0;
        if (mActivityManager != null) {
            mActivityManager.getMemoryInfo(mMemInfo);
            freeMb = mMemInfo.availMem / (1024L * 1024L);
        }
        int resPct = Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f);
        String rdr = Tools.LOCAL_RENDERER != null ? Tools.LOCAL_RENDERER : LauncherPreferences.PREF_RENDERER;
        String shortRdr;
        if ("opengles3_ltw".equals(rdr)) shortRdr = "LTW";
        else if ("vulkan_zink".equals(rdr)) shortRdr = "ZINK";
        else shortRdr = "GL4ES";

        if (freeMb > 0 && freeMb < 250) {
            mHudView.setTextColor(Color.parseColor("#F87171"));
        } else if (freeMb > 0 && freeMb < 450) {
            mHudView.setTextColor(Color.parseColor("#FBBF24"));
        } else {
            mHudView.setTextColor(Color.parseColor("#E2E8F0"));
        }

        mHudView.setText(String.format(Locale.US, "DRAGON • %dMB FREE • RES %d%% • %s", freeMb, resPct, shortRdr));
    }
}
