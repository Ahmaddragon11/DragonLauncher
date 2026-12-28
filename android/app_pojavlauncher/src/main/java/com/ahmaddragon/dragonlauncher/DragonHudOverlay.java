package com.ahmaddragon.dragonlauncher;

import android.annotation.SuppressLint;
import android.app.ActivityManager;
import android.content.Context;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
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
 *  - Live Free RAM (MB)
 *  - Active Resolution Scale (%) & Renderer (GL4ES / LTW / ZINK)
 *
 * Styled with #B30B0F17 (70% dark blue-black), 1dp #4038BDF8 hairline border, and crisp 95% white
 * tabular numerals ("tnum") so it remains razor-sharp over bright Minecraft skies.
 * Positioned Top-Left away from Minecraft's top-right tutorial toast; supports dragging, tap to open
 * Quick Settings, and long-press to hide.
 */
public class DragonHudOverlay {
    private static final long POLL_INTERVAL_MS = 1000L;

    private final Context mContext;
    private final TextView mHudView;
    private final FrameLayout mParent;
    private final Handler mHandler = new Handler(Looper.getMainLooper());
    private final ActivityManager mActivityManager;
    private final ActivityManager.MemoryInfo mMemInfo = new ActivityManager.MemoryInfo();
    private boolean mRunning = false;

    private long mLastFrameCount = 0L;
    private long mLastSampleTimeMs = 0L;
    private int mCurrentFps = 0;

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

        float d = context.getResources().getDisplayMetrics().density;
        mHudView = new TextView(context);
        mHudView.setTextColor(Color.parseColor("#F2FFFFFF"));
        mHudView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 10.5f);
        mHudView.setTypeface(Typeface.MONOSPACE, Typeface.BOLD);
        DragonUiUtils.applyTabularNumbers(mHudView);
        mHudView.setPadding(Math.round(11 * d), Math.round(5 * d), Math.round(11 * d), Math.round(5 * d));
        mHudView.setSingleLine(true);
        mHudView.setLayoutDirection(View.LAYOUT_DIRECTION_LTR);
        mHudView.setElevation(18 * d);
        mHudView.setTranslationZ(18 * d);

        GradientDrawable bg = new GradientDrawable();
        bg.setShape(GradientDrawable.RECTANGLE);
        bg.setCornerRadius(999 * d);
        bg.setColor(Color.parseColor("#CC0A0F1A"));
        bg.setStroke(Math.max(1, Math.round(1 * d)), Color.parseColor("#4D38BDF8"));
        mHudView.setBackground(bg);

        // Support drag repositioning, tap for quick settings, and long-press to hide
        final int touchSlop = ViewConfiguration.get(context).getScaledTouchSlop();

        mHudView.setOnTouchListener(new View.OnTouchListener() {
            private float downRawX, downRawY, startX, startY;
            private boolean dragging = false;
            private boolean longPressed = false;
            private final Runnable pendingLongPress = () -> {
                if (!dragging) {
                    longPressed = true;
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
                        }
                        if (dragging) {
                            float maxX = Math.max(0f, mParent.getWidth() - v.getWidth());
                            float maxY = Math.max(0f, mParent.getHeight() - v.getHeight());
                            v.setX(Math.max(0f, Math.min(maxX, startX + dx)));
                            v.setY(Math.max(0f, Math.min(maxY, startY + dy)));
                        }
                        return true;
                    case MotionEvent.ACTION_UP:
                        mHandler.removeCallbacks(pendingLongPress);
                        if (!dragging && !longPressed && onClick != null) {
                            onClick.onClick(v);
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
        // Position Top-Left away from Minecraft's top-right tutorial toast and camera cutout
        lp.gravity = Gravity.TOP | Gravity.LEFT;
        lp.topMargin = Math.round(44 * d);
        lp.leftMargin = Math.round(18 * d) + Math.max(0, LauncherPreferences.PREF_NOTCH_SIZE);
        parent.addView(mHudView, lp);

        boolean enabled = LauncherPreferences.DEFAULT_PREF != null
                && LauncherPreferences.DEFAULT_PREF.getBoolean(DragonLowEndEngine.PREF_SHOW_HUD, true);
        setVisible(enabled);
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
        mHandler.removeCallbacks(mUpdateRunnable);
        mHandler.post(mUpdateRunnable);
    }

    public void stop() {
        mRunning = false;
        mHandler.removeCallbacks(mUpdateRunnable);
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

        if (freeMb > 0 && freeMb < 220) {
            mHudView.setTextColor(Color.parseColor("#FCA5A5"));
        } else {
            mHudView.setTextColor(Color.parseColor("#F8FAFC"));
        }

        mHudView.setText(String.format(
                Locale.US,
                "DRAGON • %d FPS • %dMB • RES %d%% • %s",
                mCurrentFps, freeMb, resPct, shortRdr
        ));
    }
}
