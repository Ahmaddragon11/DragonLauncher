package net.kdt.pojavlaunch;

import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.net.Uri;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ListView;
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

import java.io.IOException;

public class CustomControlsActivity extends BaseActivity implements EditorExitable {
    private DrawerLayout mDrawerLayout;
    private View mDrawerPanel;
    private ListView mDrawerNavigationView;
    private ControlLayout mControlLayout;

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
        mDrawerNavigationView = findViewById(R.id.customctrl_navigation_view);
        View pullDrawerButton = findViewById(R.id.drawer_button);

        mDrawerLayout.setBackgroundColor(p.surface0);
        if (mDrawerPanel != null) {
            mDrawerPanel.setBackground(DragonUiUtils.makeSurfaceCard(this, p.surface1, p.hairline, 16f));
        }
        TextView drawerTitle = findViewById(R.id.customctrl_drawer_title);
        if (drawerTitle != null) drawerTitle.setTextColor(p.accent);
        View drawerDiv = findViewById(R.id.customctrl_drawer_divider);
        if (drawerDiv != null) drawerDiv.setBackgroundColor(p.hairlineSoft);

        View hintPill = findViewById(R.id.customctrl_hint_pill);
        TextView hintText = findViewById(R.id.customctrl_hint_text);
        View hintClose = findViewById(R.id.customctrl_hint_close);
        if (hintPill != null) {
            hintPill.setBackground(DragonUiUtils.makeSurfaceCard(this, Color.argb(220, 15, 23, 42), p.hairline, 12f));
        }
        if (hintText != null) {
            hintText.setText(BiDiUtils.isolate(getString(R.string.hint_control_mapping)));
            hintText.setTextColor(p.textPrimary);
        }
        if (hintClose != null && hintPill != null) {
            hintClose.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                hintPill.setVisibility(View.GONE);
            });
        }

        pullDrawerButton.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            mDrawerLayout.openDrawer(mDrawerPanel);
        });
        mDrawerLayout.setDrawerLockMode(DrawerLayout.LOCK_MODE_LOCKED_CLOSED);

        String[] labels = getResources().getStringArray(R.array.menu_customcontrol_customactivity);
        mDrawerNavigationView.setAdapter(new DragonEditorMenuAdapter(labels, p));
        mDrawerNavigationView.setOnItemClickListener((parent, view, position, id) -> {
            DragonUiUtils.hapticTap(view);
            switch (position) {
                case 0: mControlLayout.addControlButton(new ControlData("New")); break;
                case 1: mControlLayout.addDrawer(new ControlDrawerData()); break;
                case 2: mControlLayout.addJoystickButton(new ControlJoystickData()); break;
                case 3: mControlLayout.openLoadDialog(); break;
                case 4: mControlLayout.openSaveDialog(this); break;
                case 5: mControlLayout.openSetDefaultDialog(); break;
                case 6:
                    try {
                        Uri contentUri = DocumentsContract.buildDocumentUri(
                                getString(R.string.storageProviderAuthorities),
                                mControlLayout.saveToDirectory(mControlLayout.mLayoutFileName));

                        Intent shareIntent = new Intent(Intent.ACTION_SEND);
                        shareIntent.putExtra(Intent.EXTRA_STREAM, contentUri);
                        shareIntent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
                        shareIntent.setType("application/json");
                        startActivity(Intent.createChooser(shareIntent, mControlLayout.mLayoutFileName));
                    } catch (Exception e) {
                        Tools.showError(this, e);
                    }
                    break;
            }
            mDrawerLayout.closeDrawers();
        });

        mControlLayout.setModifiable(true);
        try {
            mControlLayout.loadLayout(LauncherPreferences.PREF_DEFAULTCTRL_PATH);
        } catch (IOException e) {
            Tools.showError(this, e);
        }
    }

    @Override
    public void onBackPressed() {
        mControlLayout.askToExit(this);
    }

    @Override
    public void exitEditor() {
        super.onBackPressed();
    }

    private class DragonEditorMenuAdapter extends BaseAdapter {
        private final String[] mLabels;
        private final DragonThemeManager.Palette mPalette;

        DragonEditorMenuAdapter(String[] labels, DragonThemeManager.Palette palette) {
            this.mLabels = labels;
            this.mPalette = palette;
        }

        @Override
        public int getCount() {
            return mLabels.length;
        }

        @Override
        public Object getItem(int position) {
            return mLabels[position];
        }

        @Override
        public long getItemId(int position) {
            return position;
        }

        @Override
        public View getView(int position, View convertView, ViewGroup parent) {
            LinearLayout row;
            ImageView icon;
            TextView tv;
            if (convertView instanceof LinearLayout && convertView.getTag() instanceof View[]) {
                row = (LinearLayout) convertView;
                View[] refs = (View[]) convertView.getTag();
                icon = (ImageView) refs[0];
                tv = (TextView) refs[1];
            } else {
                row = new LinearLayout(CustomControlsActivity.this);
                row.setOrientation(LinearLayout.HORIZONTAL);
                row.setGravity(Gravity.CENTER_VERTICAL);
                row.setMinimumHeight(DragonUiUtils.dp(CustomControlsActivity.this, 42f));
                int hPad = DragonUiUtils.dp(CustomControlsActivity.this, 10f);
                int vPad = DragonUiUtils.dp(CustomControlsActivity.this, 8f);
                row.setPaddingRelative(hPad, vPad, hPad, vPad);
                row.setBackground(DragonUiUtils.makeRippleCard(CustomControlsActivity.this,
                        mPalette.surface2, mPalette.hairlineSoft, 10f));

                icon = new ImageView(CustomControlsActivity.this);
                int px = DragonUiUtils.dp(CustomControlsActivity.this, 18f);
                icon.setLayoutParams(new LinearLayout.LayoutParams(px, px));

                tv = new TextView(CustomControlsActivity.this);
                LinearLayout.LayoutParams tlp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
                tlp.setMarginStart(DragonUiUtils.dp(CustomControlsActivity.this, 10f));
                tv.setLayoutParams(tlp);
                tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12.5f);
                tv.setTypeface(null, android.graphics.Typeface.BOLD);
                tv.setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);

                row.addView(icon);
                row.addView(tv);
                row.setTag(new View[]{icon, tv});
            }

            int iconRes = position < DRAWER_ICONS.length ? DRAWER_ICONS[position] : R.drawable.ic_dragon_controls;
            icon.setImageResource(iconRes);
            icon.setImageTintList(ColorStateList.valueOf(mPalette.accent));
            tv.setText(BiDiUtils.isolate(mLabels[position]));
            tv.setTextColor(mPalette.textPrimary);
            return row;
        }
    }
}
