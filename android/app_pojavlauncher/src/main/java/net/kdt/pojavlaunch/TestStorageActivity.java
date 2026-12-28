package net.kdt.pojavlaunch;

import android.Manifest;
import android.animation.AnimatorSet;
import android.animation.ObjectAnimator;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.view.Window;
import android.view.WindowInsetsController;
import android.view.animation.DecelerateInterpolator;
import android.view.animation.OvershootInterpolator;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.core.app.ActivityCompat;
import androidx.core.content.ContextCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import com.ahmaddragon.dragonlauncher.DragonInstanceManager;
import com.ahmaddragon.dragonlauncher.DragonLowEndEngine;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;

import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.tasks.AsyncAssetManager;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;

/**
 * Entry Activity with DragonLauncher's ultra-lightweight hardware-accelerated
 * Gaming Splash Screen (~1200ms, zero Lottie/video, zero white flash).
 * Initializes storage, preferences, per-instance isolation, and assets concurrently.
 */
public class TestStorageActivity extends Activity {
    private static final int REQUEST_STORAGE_REQUEST_CODE = 1;
    private static final long MIN_SPLASH_MS = 1200L;

    private final Handler mHandler = new Handler(Looper.getMainLooper());
    private volatile boolean mInitDone = false;
    private volatile boolean mAnimDone = false;
    private volatile boolean mNavigated = false;
    private volatile boolean mStorageMissing = false;

    @Override
    protected void onCreate(@Nullable Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        applyDarkImmersiveWindow();
        setContentView(R.layout.activity_dragon_splash);
        startSplashAnimation();

        if (Build.VERSION.SDK_INT >= 23 && Build.VERSION.SDK_INT < 29 && !isStorageAllowed(this)) {
            requestStoragePermission();
        } else {
            beginAsyncInit();
        }
    }

    private void applyDarkImmersiveWindow() {
        Window window = getWindow();
        WindowCompat.setDecorFitsSystemWindows(window, false);
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        window.getDecorView().setBackgroundColor(p.surface0);
        window.setStatusBarColor(Color.TRANSPARENT);
        window.setNavigationBarColor(Color.TRANSPARENT);

        WindowInsetsControllerCompat ctrl = WindowCompat.getInsetsController(window, window.getDecorView());
        if (ctrl != null) {
            ctrl.setSystemBarsBehavior(WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            ctrl.hide(WindowInsetsCompat.Type.systemBars());
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            WindowInsetsController wic = window.getInsetsController();
            if (wic != null) wic.hide(WindowInsetsCompat.Type.systemBars());
        }
    }

    private void startSplashAnimation() {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        View root = findViewById(R.id.splash_root);
        View glow = findViewById(R.id.splash_glow);
        View ring = findViewById(R.id.splash_ring);
        View logo = findViewById(R.id.splash_logo);
        TextView title = findViewById(R.id.splash_title);
        TextView subtitle = findViewById(R.id.splash_subtitle);
        View barFill = findViewById(R.id.splash_bar_fill);

        root.setBackgroundColor(p.surface0);
        subtitle.setTextColor(p.accent);
        barFill.setBackgroundColor(p.accent);

        GradientDrawable glowBg = new GradientDrawable();
        glowBg.setShape(GradientDrawable.OVAL);
        glowBg.setGradientType(GradientDrawable.RADIAL_GRADIENT);
        glowBg.setGradientRadius(260f);
        glowBg.setColors(new int[]{
                Color.argb(95, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)),
                Color.TRANSPARENT
        });
        glow.setBackground(glowBg);

        GradientDrawable ringBg = new GradientDrawable();
        ringBg.setShape(GradientDrawable.OVAL);
        ringBg.setColor(Color.TRANSPARENT);
        ringBg.setStroke(4, Color.argb(170, Color.red(p.accent), Color.green(p.accent), Color.blue(p.accent)));
        ring.setBackground(ringBg);

        // Hardware layers for buttery 60fps even on 2GB RAM phones
        logo.setLayerType(View.LAYER_TYPE_HARDWARE, null);
        ring.setLayerType(View.LAYER_TYPE_HARDWARE, null);
        glow.setLayerType(View.LAYER_TYPE_HARDWARE, null);
        barFill.setLayerType(View.LAYER_TYPE_HARDWARE, null);

        // 1) Logo Overshoot Bounce (0.65 -> 1.04 -> 1.0)
        AnimatorSet logoSet = new AnimatorSet();
        ObjectAnimator sx = ObjectAnimator.ofFloat(logo, View.SCALE_X, 0.65f, 1.04f, 1.0f);
        ObjectAnimator sy = ObjectAnimator.ofFloat(logo, View.SCALE_Y, 0.65f, 1.04f, 1.0f);
        ObjectAnimator alpha = ObjectAnimator.ofFloat(logo, View.ALPHA, 0f, 1f);
        sx.setDuration(680L);
        sy.setDuration(680L);
        alpha.setDuration(380L);
        logoSet.setInterpolator(new OvershootInterpolator(1.2f));
        logoSet.playTogether(sx, sy, alpha);
        logoSet.start();

        // 2) Radial Glow & Expanding Light Ring
        glow.animate().alpha(1f).setDuration(550L).setInterpolator(new DecelerateInterpolator()).start();
        ring.setScaleX(0.8f);
        ring.setScaleY(0.8f);
        ring.animate()
                .alpha(0.9f).scaleX(1.1f).scaleY(1.1f)
                .setDuration(220L)
                .withEndAction(() -> ring.animate()
                        .alpha(0f).scaleX(2.15f).scaleY(2.15f)
                        .setDuration(680L)
                        .setInterpolator(new DecelerateInterpolator())
                        .start())
                .start();

        // 3) Title & Subtitle slide up 14dp with fade
        float shiftPx = 14f * getResources().getDisplayMetrics().density;
        title.setTranslationY(shiftPx);
        subtitle.setTranslationY(shiftPx);
        title.animate().alpha(1f).translationY(0f).setStartDelay(220L).setDuration(420L)
                .setInterpolator(new DecelerateInterpolator()).start();
        subtitle.animate().alpha(1f).translationY(0f).setStartDelay(320L).setDuration(420L)
                .setInterpolator(new DecelerateInterpolator()).start();

        // 4) Thin 2.5dp Glowing Progress Bar
        barFill.setPivotX(0f);
        barFill.animate().scaleX(1f).setStartDelay(120L).setDuration(MIN_SPLASH_MS - 120L)
                .setInterpolator(new DecelerateInterpolator()).start();

        mHandler.postDelayed(() -> {
            mAnimDone = true;
            tryNavigate();
        }, MIN_SPLASH_MS);
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, @NonNull String[] permissions, @NonNull int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQUEST_STORAGE_REQUEST_CODE) {
            if (grantResults.length > 0 && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                beginAsyncInit();
            } else {
                Toast.makeText(this, R.string.toast_permission_denied, Toast.LENGTH_LONG).show();
                requestStoragePermission();
            }
        }
    }

    public static boolean isStorageAllowed(Context context) {
        int result1 = ContextCompat.checkSelfPermission(context, Manifest.permission.WRITE_EXTERNAL_STORAGE);
        int result2 = ContextCompat.checkSelfPermission(context, Manifest.permission.READ_EXTERNAL_STORAGE);
        return result1 == PackageManager.PERMISSION_GRANTED && result2 == PackageManager.PERMISSION_GRANTED;
    }

    private void requestStoragePermission() {
        ActivityCompat.requestPermissions(this, new String[]{
                Manifest.permission.WRITE_EXTERNAL_STORAGE, Manifest.permission.READ_EXTERNAL_STORAGE}, REQUEST_STORAGE_REQUEST_CODE);
    }

    private void beginAsyncInit() {
        PojavApplication.sExecutorService.execute(() -> {
            if (!Tools.checkStorageRoot(this)) {
                mStorageMissing = true;
                mInitDone = true;
                mHandler.post(this::tryNavigate);
                return;
            }
            LauncherPreferences.loadPreferences(this);
            DragonLowEndEngine.ensureProfileConsistency(this);
            AsyncAssetManager.unpackSingleFilesSync(this);
            AsyncAssetManager.unpackComponents(this);
            LauncherProfiles.load();
            DragonInstanceManager.ensureAllInstancesIsolated();
            mInitDone = true;
            mHandler.post(this::tryNavigate);
        });
    }

    private void tryNavigate() {
        if (mNavigated || !mInitDone || !mAnimDone || isFinishing() || isDestroyed()) return;
        mNavigated = true;

        Intent target = mStorageMissing
                ? new Intent(this, MissingStorageActivity.class)
                : new Intent(this, LauncherActivity.class);
        startActivity(target);
        overridePendingTransition(android.R.anim.fade_in, android.R.anim.fade_out);
        finish();
    }

    @Override
    protected void onDestroy() {
        mHandler.removeCallbacksAndMessages(null);
        super.onDestroy();
    }
}
