package net.kdt.pojavlaunch;

import android.content.*;
import android.graphics.Color;
import android.os.*;
import android.view.View;
import android.view.Window;
import android.view.WindowManager;

import androidx.appcompat.app.*;
import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import net.kdt.pojavlaunch.utils.*;

import static net.kdt.pojavlaunch.prefs.LauncherPreferences.PREF_IGNORE_NOTCH;

public abstract class BaseActivity extends AppCompatActivity {

    @Override
    protected void attachBaseContext(Context newBase) {
        super.attachBaseContext(LocaleUtils.setLocale(newBase));
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        LocaleUtils.setLocale(this);
        configureEdgeToEdgeAndCutout();
        applyImmersiveFullscreen();
        Tools.updateWindowSize(this);
    }

    /**
     * Enables true edge-to-edge rendering with shortEdges display cutout support so
     * landscape phones utilize the full display without black cutout/navigation bars.
     */
    protected void configureEdgeToEdgeAndCutout() {
        Window window = getWindow();
        if (window == null) return;
        WindowCompat.setDecorFitsSystemWindows(window, false);
        window.setStatusBarColor(Color.TRANSPARENT);
        window.setNavigationBarColor(Color.TRANSPARENT);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.setNavigationBarContrastEnforced(false);
            window.setStatusBarContrastEnforced(false);
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            WindowManager.LayoutParams lp = window.getAttributes();
            lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            window.setAttributes(lp);
        }
    }

    /**
     * Applies true transient immersive fullscreen via WindowInsetsControllerCompat:
     * hides both status bar and black Android side navigation bar (~20% wider landscape area)
     * while allowing temporary reveal via edge swipe.
     */
    protected void applyImmersiveFullscreen() {
        Window window = getWindow();
        if (window == null) return;
        if (setFullscreen()) {
            WindowInsetsControllerCompat controller = WindowCompat.getInsetsController(window, window.getDecorView());
            if (controller != null) {
                controller.setSystemBarsBehavior(WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                controller.hide(WindowInsetsCompat.Type.statusBars() | WindowInsetsCompat.Type.navigationBars());
            }
            Tools.setFullscreen(this, true);
        } else {
            Tools.setFullscreen(this, false);
        }
    }

    /**
     * Applies smart camera-side-only displayCutout padding via WindowInsetsCompat so
     * no button or text hides under the camera punch-hole without wasting space on the
     * opposite side where the Android navigation bar is hidden in immersive mode.
     */
    protected void applyDragonWindowInsets(View rootView) {
        if (rootView == null) return;
        final int baseLeft = rootView.getPaddingLeft();
        final int baseTop = rootView.getPaddingTop();
        final int baseRight = rootView.getPaddingRight();
        final int baseBottom = rootView.getPaddingBottom();

        ViewCompat.setOnApplyWindowInsetsListener(rootView, (v, windowInsets) -> {
            Insets cutout = windowInsets.getInsets(WindowInsetsCompat.Type.displayCutout());
            int padLeft = cutout.left;
            int padTop = cutout.top;
            int padRight = cutout.right;
            int padBottom = cutout.bottom;

            if (!setFullscreen()) {
                Insets bars = windowInsets.getInsets(WindowInsetsCompat.Type.systemBars());
                padLeft = Math.max(padLeft, bars.left);
                padTop = Math.max(padTop, bars.top);
                padRight = Math.max(padRight, bars.right);
                padBottom = Math.max(padBottom, bars.bottom);
            }

            v.setPadding(
                    baseLeft + padLeft,
                    baseTop + padTop,
                    baseRight + padRight,
                    baseBottom + padBottom
            );
            return windowInsets;
        });
        ViewCompat.requestApplyInsets(rootView);
    }

    /** @return Whether the activity should be set as a fullscreen one */
    public boolean setFullscreen(){
        return true;
    }

    @Override
    public void startActivity(Intent i) {
        super.startActivity(i);
    }

    @Override
    protected void onResume() {
        super.onResume();
        Tools.checkStorageInteractive(this);
        applyImmersiveFullscreen();
    }

    @Override
    protected void onPostResume() {
        super.onPostResume();
        configureEdgeToEdgeAndCutout();
        applyImmersiveFullscreen();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            applyImmersiveFullscreen();
        }
    }

    /** @return Whether or not the notch should be ignored */
    protected boolean shouldIgnoreNotch(){
        return PREF_IGNORE_NOTCH;
    }
}
