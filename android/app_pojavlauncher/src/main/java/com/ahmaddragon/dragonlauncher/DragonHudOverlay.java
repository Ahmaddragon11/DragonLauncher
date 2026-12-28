package com.ahmaddragon.dragonlauncher;

import android.annotation.SuppressLint;
import android.app.ActivityManager;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.BatteryManager;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.widget.FrameLayout;
import android.widget.TextView;
import android.widget.Toast;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import org.lwjgl.glfw.CallbackBridge;

import java.util.Locale;

/**
 * High-contrast, ultra-lightweight in-game Dragon HUD pill displaying:
 *  - Live OpenGL FPS (sampled directly from native eglSwapBuffers counter)
 *  - Live Free RAM (MB) with low-RAM alert tint (< 220 MB)
 *  - Active Resolution Scale (%) & Renderer (GL4ES / LTW / ZINK)
 *  - Battery % + Thermal Temp warning (amber >= 40°C, red >= 43°C)
 *
 * Persists dragged position and compact/full mode across launches.
 * Gestures: Tap = Quick Settings | Double-Tap = Toggle Compact/Full | Drag = Move | Long-Press = Hide.
 */
public class DragonHudOverlay {
    private static final long POLL_INTERVAL_MS = 1000L;
    private static final long BATTERY_SAMPLE_INTERVAL_MS = 20_000L;
    private static final String PREF_HUD_POS_X_PCT = "dragon_hud_pos_x_pct";
    private static final String PREF_HUD_POS_Y_PCT = "dragon_hud_pos_y_pct";
    private static final String PREF_HUD_COMPACT = "dragon_hud_compact";

    private final Context mContext;
    private final TextView mHudView;
    private final FrameLayout mParent;
    private final Handler mHandler = new Handler(Looper.getMainLooper());
    private final ActivityManager mActivityManager;
    private final ActivityManager.MemoryInfo mMemInfo = new ActivityManager.MemoryInfo();
    private final GradientDrawable mBgDrawable;
    private boolean mRunning = false;
    private boolean mCompactMode;

    private long mLastFrameCount = 0L;
    private long mLastSampleTimeMs = 0L;
    private int mCurrentFps = 0;

    private long mLastBatterySampleMs = 0L;
    private int mBatteryPct = -1;
    private float mBatteryTempC = 0f;

    private final Runnable mUpdateRunnable = new Runnable() {
        @Override
        public void run() {
            if (!mRunning) return;
            updateStats();
            mHandler.postDelayed(this, POLL_INTERVAL_MS);
        }
    };

    @SuppressLint("ClickableViewAccessibility")
    public DragonHudOverlay(Context context, FrameLayout parent, View.OnClickListener onClick) {
        mContext = context;
        mParent = parent;
        mActivityManager = (ActivityManager) context.getSystemService(Context.ACTIVITY_SERVICE);
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        mCompactMode = prefs != null && prefs.getBoolean(PREF_HUD_COMPACT, false);

        float d = context.getResources().getDisplayMetrics().density;
        mHudView = new TextView(context);
        mHudView.setTextColor(Color.parseColor("#F8FAFC"));
        mHudView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10.5f);
        mHudView.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        DragonUiUtils.applyTabularNumbers(mHudView);
        mHudView.setPadding(Math.round(11 * d), Math.round(5 * d), Math.round(11 * d), Math.round(5 * d));
        mHudView.setSingleLine(true);
        mHudView.setLayoutDirection(View.LAYOUT_DIRECTION_LTR);
        mHudView.setElevation(18 * d);
        mHudView.setTranslationZ(18 * d);

        mBgDrawable = new GradientDrawable();
        mBgDrawable.setShape(GradientDrawable.RECTANGLE);
        mBgDrawable.setCornerRadius(999 * d);
        mBgDrawable.setColor(Color.parseColor("#CC0A0F1A"));
        mBgDrawable.setStroke(Math.max(1, Math.round(1 * d)), Color.parseColor("#4D38BDF8"));
        mHudView.setBackground(mBgDrawable);

        final int touchSlop = ViewConfiguration.get(context).getScaledTouchSlop();
        final long doubleTapTimeout = ViewConfiguration.getDoubleTapTimeout();

        mHudView.setOnTouchListener(new View.OnTouchListener() {
            private float downRawX, downRawY, startX, startY;
            private boolean dragging = false;
            private boolean longPressed = false;
            private long lastTapUpMs = 0L;
            private final Runnable pendingSingleTap = () -> {
                if (!dragging && !longPressed && onClick != null) {
                    onClick.onClick(mHudView);
                }
            };
            private final Runnable pendingLongPress = () -> {
                if (!dragging) {
                    longPressed = true;
                    mHandler.removeCallbacks(pendingSingleTap);
                    DragonUiUtils.hapticTap(mHudView);
                    setVisible(false);
                    if (LauncherPreferences.DEFAULT_PREF != null) {
                        LauncherPreferences.DEFAULT_PREF.edit()
                                .putBoolean(DragonLowEndEngine.PREF_SHOW_HUD, false)
                                .apply();
                    }
                    Toast.makeText(mContext, R.string.dragon_hud_off, Toast.LENGTH_SHORT).show();
                }
            };

            @Override
            public boolean onTouch(View v, MotionEvent event) {
                switch (event.getActionMasked()) {
                    case MotionEvent.ACTION_DOWN:
                        downRawX = event.getRawX();
                        downRawY = event.getRawY();
                        startX = v.getX();
                        startY = v.getY();
                        dragging = false;
                        longPressed = false;
                        mHandler.removeCallbacks(pendingLongPress);
                        mHandler.postDelayed(pendingLongPress, 650L);
                        return true;
                    case MotionEvent.ACTION_MOVE:
                        float dx = event.getRawX() - downRawX;
                        float dy = event.getRawY() - downRawY;
                        if (!dragging && (Math.abs(dx) > touchSlop || Math.abs(dy) > touchSlop)) {
                            dragging = true;
                            mHandler.removeCallbacks(pendingLongPress);
                            mHandler.removeCallbacks(pendingSingleTap);
                        }
                        if (dragging) {
                            float maxX = Math.max(0f, mParent.getWidth() - v.getWidth());
                            float maxY = Math.max(0f, mParent.getHeight() - v.getHeight());
                            float nx = Math.max(0f, Math.min(maxX, startX + dx));
                            float ny = Math.max(0f, Math.min(maxY, startY + dy));
                            v.setX(nx);
                            v.setY(ny);
                        }
                        return true;
                    case MotionEvent.ACTION_UP:
                        mHandler.removeCallbacks(pendingLongPress);
                        if (dragging) {
                            persistPosition(v);
                        } else if (!longPressed) {
                            long now = SystemClock.elapsedRealtime();
                            if (now - lastTapUpMs <= doubleTapTimeout) {
                                mHandler.removeCallbacks(pendingSingleTap);
                                lastTapUpMs = 0L;
                                toggleCompactMode();
                            } else {
                                lastTapUpMs = now;
                                mHandler.postDelayed(pendingSingleTap, doubleTapTimeout);
                            }
                        }
                        return true;
                    case MotionEvent.ACTION_CANCEL:
                        mHandler.removeCallbacks(pendingLongPress);
                        return true;
                }
                return false;
            }
        });

        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.WRAP_CONTENT,
                FrameLayout.LayoutParams.WRAP_CONTENT
        );
        lp.gravity = Gravity.TOP | Gravity.LEFT;
        lp.topMargin = Math.round(44 * d);
        lp.leftMargin = Math.round(18 * d) + Math.max(0, LauncherPreferences.PREF_NOTCH_SIZE);
        parent.addView(mHudView, lp);

        // Restore saved drag position once parent & view are laid out
        mHudView.post(this::restoreSavedPosition);

        boolean enabled = prefs == null || prefs.getBoolean(DragonLowEndEngine.PREF_SHOW_HUD, true);
        setVisible(enabled);
    }

    private void persistPosition(View v) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        float maxX = Math.max(1f, mParent.getWidth() - v.getWidth());
        float maxY = Math.max(1f, mParent.getHeight() - v.getHeight());
        prefs.edit()
                .putFloat(PREF_HUD_POS_X_PCT, Math.max(0f, Math.min(1f, v.getX() / maxX)))
                .putFloat(PREF_HUD_POS_Y_PCT, Math.max(0f, Math.min(1f, v.getY() / maxY)))
                .apply();
    }

    private void restoreSavedPosition() {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null || !prefs.contains(PREF_HUD_POS_X_PCT) || !prefs.contains(PREF_HUD_POS_Y_PCT)) {
            return;
        }
        int pw = mParent.getWidth();
        int ph = mParent.getHeight();
        if (pw <= 0 || ph <= 0) return;
        float maxX = Math.max(0f, pw - mHudView.getWidth());
        float maxY = Math.max(0f, ph - mHudView.getHeight());
        float px = Math.max(0f, Math.min(1f, prefs.getFloat(PREF_HUD_POS_X_PCT, 0f)));
        float py = Math.max(0f, Math.min(1f, prefs.getFloat(PREF_HUD_POS_Y_PCT, 0f)));
        mHudView.setX(px * maxX);
        mHudView.setY(py * maxY);
    }

    private void toggleCompactMode() {
        mCompactMode = !mCompactMode;
        DragonUiUtils.hapticTap(mHudView);
        if (LauncherPreferences.DEFAULT_PREF != null) {
            LauncherPreferences.DEFAULT_PREF.edit().putBoolean(PREF_HUD_COMPACT, mCompactMode).apply();
        }
        updateStats();
    }

    public void bringToFront() {
        if (mHudView != null) {
            mHudView.bringToFront();
        }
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
        mLastFrameCount = CallbackBridge.getRenderedFrameCount();
        mLastSampleTimeMs = SystemClock.elapsedRealtime();
        mLastBatterySampleMs = 0L;
        mHandler.removeCallbacks(mUpdateRunnable);
        mHandler.post(mUpdateRunnable);
    }

    public void stop() {
        mRunning = false;
        mHandler.removeCallbacks(mUpdateRunnable);
    }

    private void sampleBatteryIfDue(long nowMs) {
        if (mLastBatterySampleMs > 0L && nowMs - mLastBatterySampleMs < BATTERY_SAMPLE_INTERVAL_MS) {
            return;
        }
        mLastBatterySampleMs = nowMs;
        try {
            Intent batt = mContext.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
            if (batt != null) {
                int level = batt.getIntExtra(BatteryManager.EXTRA_LEVEL, -1);
                int scale = batt.getIntExtra(BatteryManager.EXTRA_SCALE, 100);
                if (level >= 0 && scale > 0) {
                    mBatteryPct = Math.round((level * 100f) / scale);
                }
                int tempTenths = batt.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, 0);
                if (tempTenths > 0) {
                    mBatteryTempC = tempTenths / 10f;
                }
            }
        } catch (Throwable ignored) {}
    }

    private void updateStats() {
        long nowMs = SystemClock.elapsedRealtime();
        long currentFrames = CallbackBridge.getRenderedFrameCount();
        if (mLastSampleTimeMs > 0L && nowMs > mLastSampleTimeMs && currentFrames >= mLastFrameCount) {
            long deltaFrames = currentFrames - mLastFrameCount;
            long deltaMs = nowMs - mLastSampleTimeMs;
            mCurrentFps = (int) Math.min(999L, Math.round((deltaFrames * 1000.0) / deltaMs));
        }
        mLastFrameCount = currentFrames;
        mLastSampleTimeMs = nowMs;
        sampleBatteryIfDue(nowMs);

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

        boolean lowRam = freeMb > 0 && freeMb < 220;
        boolean hot = mBatteryTempC >= 43f;
        boolean warm = mBatteryTempC >= 40f;

        if (lowRam || hot) {
            mHudView.setTextColor(Color.parseColor("#FCA5A5"));
            mBgDrawable.setStroke(Math.max(1, Math.round(mContext.getResources().getDisplayMetrics().density)),
                    Color.parseColor("#80EF4444"));
        } else if (warm) {
            mHudView.setTextColor(Color.parseColor("#FDE68A"));
            mBgDrawable.setStroke(Math.max(1, Math.round(mContext.getResources().getDisplayMetrics().density)),
                    Color.parseColor("#80F59E0B"));
        } else {
            mHudView.setTextColor(Color.parseColor("#F8FAFC"));
            mBgDrawable.setStroke(Math.max(1, Math.round(mContext.getResources().getDisplayMetrics().density)),
                    Color.parseColor("#4D38BDF8"));
        }

        if (mCompactMode) {
            if (hot || warm) {
                mHudView.setText(String.format(Locale.US, "%d FPS • %dMB • %.0f°C",
                        mCurrentFps, freeMb, mBatteryTempC));
            } else {
                mHudView.setText(String.format(Locale.US, "%d FPS • %dMB", mCurrentFps, freeMb));
            }
        } else {
            String battPart = "";
            if (mBatteryPct >= 0) {
                if (hot || warm) {
                    battPart = String.format(Locale.US, " • %d%% %.0f°C", mBatteryPct, mBatteryTempC);
                } else {
                    battPart = String.format(Locale.US, " • %d%%", mBatteryPct);
                }
            }
            mHudView.setText(String.format(
                    Locale.US,
                    "DRAGON • %d FPS • %dMB • RES %d%% • %s%s",
                    mCurrentFps, freeMb, resPct, shortRdr, battPart
            ));
        }
    }
}
