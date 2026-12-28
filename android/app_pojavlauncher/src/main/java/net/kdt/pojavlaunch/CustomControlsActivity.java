package net.kdt.pojavlaunch;

import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.util.Log;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import androidx.annotation.DrawableRes;
import androidx.drawerlayout.widget.DrawerLayout;

import com.ahmaddragon.dragonlauncher.BiDiUtils;
import com.ahmaddragon.dragonlauncher.DragonControlsManager;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.ahmaddragon.dragonlauncher.DragonUiUtils;

import net.kdt.pojavlaunch.customcontrols.ControlData;
import net.kdt.pojavlaunch.customcontrols.ControlDrawerData;
import net.kdt.pojavlaunch.customcontrols.ControlJoystickData;
import net.kdt.pojavlaunch.customcontrols.ControlLayout;
import net.kdt.pojavlaunch.customcontrols.EditorExitable;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

public class CustomControlsActivity extends BaseActivity implements EditorExitable {
    private static final String TAG = "CustomControlsActivity";

    private DrawerLayout mDrawerLayout;
    private View mDrawerPanel;
    private LinearLayout mDrawerList;
    private ControlLayout mControlLayout;
    private View mPullDrawerButton;
    private View mHintPill;
    private boolean mControlsLoaded = false;

    @DrawableRes
    private static final int[] DRAWER_ICONS = new int[]{
            R.drawable.ic_dragon_plus,
            R.drawable.ic_dragon_drawer,
            R.drawable.ic_dragon_joystick,
            R.drawable.ic_dragon_folder,
            R.drawable.ic_dragon_save,
            R.drawable.ic_dragon_dpad,
            R.drawable.ic_dragon_share
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        DragonThemeManager.applyToWindow(this);
        DragonControlsManager.unpackPresets(this);

        setContentView(R.layout.activity_custom_controls);

        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        mControlLayout = findViewById(R.id.customctrl_controllayout);
        mDrawerLayout = findViewById(R.id.customctrl_drawerlayout);
        mDrawerPanel = findViewById(R.id.customctrl_drawer_panel);
        mDrawerList = findViewById(R.id.customctrl_navigation_list);
        mPullDrawerButton = findViewById(R.id.drawer_button);
        mHintPill = findViewById(R.id.customctrl_hint_pill);

        mDrawerLayout.setBackgroundColor(p.surface0);
        if (mDrawerPanel != null) {
            mDrawerPanel.setBackground(DragonUiUtils.makeSurfaceCard(this, p.surface1, p.hairline, 16f));
        }
        TextView drawerTitle = findViewById(R.id.customctrl_drawer_title);
        if (drawerTitle != null) drawerTitle.setTextColor(p.accent);
        View drawerDiv = findViewById(R.id.customctrl_drawer_divider);
        if (drawerDiv != null) drawerDiv.setBackgroundColor(p.hairlineSoft);

        TextView hintText = findViewById(R.id.customctrl_hint_text);
        View hintClose = findViewById(R.id.customctrl_hint_close);
        if (mHintPill != null) {
            mHintPill.setBackground(DragonUiUtils.makeSurfaceCard(this, Color.parseColor("#CC0A0F1A"),
                    Color.parseColor("#4D38BDF8"), 12f));
        }
        if (hintText != null) {
            hintText.setText(BiDiUtils.isolate(getString(R.string.hint_control_mapping)));
            hintText.setTextColor(Color.parseColor("#F8FAFC"));
        }
        if (hintClose != null && mHintPill != null) {
            hintClose.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                mHintPill.setVisibility(View.GONE);
            });
        }

        if (mPullDrawerButton != null) {
            mPullDrawerButton.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                mDrawerLayout.openDrawer(mDrawerPanel);
            });
        }
        mDrawerLayout.setDrawerLockMode(DrawerLayout.LOCK_MODE_LOCKED_CLOSED);

        populateDrawerMenu(p);

        mControlLayout.setModifiable(true);
        mControlLayout.setVisibility(View.VISIBLE);
        mControlLayout.setAlpha(1.0f);

        // Wait until ControlLayout has measured non-zero dimensions before evaluating dynamicX/Y
        scheduleLoadControls();
    }

    private void populateDrawerMenu(DragonThemeManager.Palette p) {
        if (mDrawerList == null) return;
        mDrawerList.removeAllViews();
        String[] labels = getResources().getStringArray(R.array.menu_customcontrol_customactivity);
        int gapPx = DragonUiUtils.dp(this, 6f);
        int hPad = DragonUiUtils.dp(this, 10f);
        int vPad = DragonUiUtils.dp(this, 8f);
        int iconPx = DragonUiUtils.dp(this, 18f);

        for (int i = 0; i < labels.length; i++) {
            final int position = i;
            LinearLayout row = new LinearLayout(this);
            row.setOrientation(LinearLayout.HORIZONTAL);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setClickable(true);
            row.setFocusable(true);
            row.setMinimumHeight(DragonUiUtils.dp(this, 40f));
            row.setPaddingRelative(hPad, vPad, hPad, vPad);
            row.setBackground(DragonUiUtils.makeRippleCard(this, p.surface2, p.hairlineSoft, 10f));

            LinearLayout.LayoutParams rlp = new LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT,
                    LinearLayout.LayoutParams.WRAP_CONTENT
            );
            if (i < labels.length - 1) rlp.bottomMargin = gapPx;
            row.setLayoutParams(rlp);

            ImageView icon = new ImageView(this);
            icon.setLayoutParams(new LinearLayout.LayoutParams(iconPx, iconPx));
            icon.setImageResource(i < DRAWER_ICONS.length ? DRAWER_ICONS[i] : R.drawable.ic_dragon_controls);
            icon.setImageTintList(ColorStateList.valueOf(p.accent));

            TextView tv = new TextView(this);
            LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
            tlp.setMarginStart(DragonUiUtils.dp(this, 10f));
            tv.setLayoutParams(tlp);
            tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12.5f);
            tv.setTypeface(null, android.graphics.Typeface.BOLD);
            tv.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
            tv.setText(BiDiUtils.isolate(labels[i]));
            tv.setTextColor(p.textPrimary);

            row.addView(icon);
            row.addView(tv);
            row.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                handleDrawerAction(position);
            });
            mDrawerList.addView(row);
        }
    }

    private void handleDrawerAction(int position) {
        switch (position) {
            case 0: mControlLayout.addControlButton(new ControlData("New")); break;
            case 1: mControlLayout.addDrawer(new ControlDrawerData()); break;
            case 2: mControlLayout.addJoystickButton(new ControlJoystickData()); break;
            case 3: mControlLayout.openLoadDialog(); break;
            case 4: mControlLayout.openSaveDialog(this); break;
            case 5: mControlLayout.openSetDefaultDialog(); break;
            case 6:
                try {
                    String safeName = (mControlLayout.mLayoutFileName != null && !mControlLayout.mLayoutFileName.trim().isEmpty())
                            ? mControlLayout.mLayoutFileName : DragonControlsManager.PRESET_DEFAULT;
                    Uri contentUri = DocumentsContract.buildDocumentUri(
                            getString(R.string.storageProviderAuthorities),
                            mControlLayout.saveToDirectory(safeName));

                    Intent shareIntent = new Intent(Intent.ACTION_SEND);
                    shareIntent.putExtra(Intent.EXTRA_STREAM, contentUri);
                    shareIntent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                    shareIntent.setType("application/json");
                    startActivity(Intent.createChooser(shareIntent, safeName));
                } catch (Exception e) {
                    Tools.showError(this, e);
                }
                break;
        }
        mDrawerLayout.closeDrawers();
    }

    private void scheduleLoadControls() {
        mControlLayout.post(() -> {
            if (isFinishing() || isDestroyed() || mControlsLoaded) return;
            if (mControlLayout.getWidth() <= 0 || mControlLayout.getHeight() <= 0) {
                mControlLayout.postDelayed(this::loadControlsNow, 80);
                return;
            }
            loadControlsNow();
        });
    }

    private void loadControlsNow() {
        if (isFinishing() || isDestroyed() || mControlsLoaded) return;
        mControlsLoaded = true;
        try {
            String validPath = DragonControlsManager.ensureValidLayoutFile(
                    this, LauncherPreferences.PREF_DEFAULTCTRL_PATH);
            mControlLayout.loadLayout(validPath);
            if (mControlLayout.getButtonChildren().isEmpty()) {
                mControlLayout.loadLayout(DragonControlsManager.createDefaultControlsLayout());
                mControlLayout.mLayoutFileName = DragonControlsManager.PRESET_DEFAULT;
            }
        } catch (Throwable th) {
            Log.w(TAG, "Failed loading control layout in editor; using default programmatic layout", th);
            mControlLayout.loadLayout(DragonControlsManager.createDefaultControlsLayout());
            mControlLayout.mLayoutFileName = DragonControlsManager.PRESET_DEFAULT;
        }
        mControlLayout.setVisibility(View.VISIBLE);
        mControlLayout.setAlpha(1.0f);
        mControlLayout.bringToFront();
        mControlLayout.refreshControlButtonPositions();

        // Keep top pull button and dismissible hint pill layered above control buttons
        if (mPullDrawerButton != null) mPullDrawerButton.bringToFront();
        if (mHintPill != null && mHintPill.getVisibility() == View.VISIBLE) mHintPill.bringToFront();
    }

    @Override
    public void onBackPressed() {
        mControlLayout.askToExit(this);
    }

    @Override
    public void exitEditor() {
        super.onBackPressed();
    }
}
