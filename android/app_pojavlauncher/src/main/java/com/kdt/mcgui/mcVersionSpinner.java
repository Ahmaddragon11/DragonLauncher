package com.kdt.mcgui;

import static net.kdt.pojavlaunch.fragments.ProfileEditorFragment.DELETED_PROFILE;

import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.drawable.ColorDrawable;
import android.text.TextUtils;
import android.util.AttributeSet;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.widget.ImageView;
import android.widget.ListView;
import android.widget.PopupWindow;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.core.content.res.ResourcesCompat;
import androidx.fragment.app.FragmentActivity;

import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.ahmaddragon.dragonlauncher.DragonUiUtils;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.extra.ExtraConstants;
import net.kdt.pojavlaunch.extra.ExtraCore;
import net.kdt.pojavlaunch.fragments.ProfileEditorFragment;
import net.kdt.pojavlaunch.fragments.ProfileTypeSelectFragment;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.profiles.ProfileAdapter;
import net.kdt.pojavlaunch.profiles.ProfileAdapterExtra;

import fr.spse.extended_view.ExtendedTextView;

/**
 * Custom Instance Spinner with themed PopupWindow, single-line ellipsized text,
 * external rotating chevron sync (0° <-> 180°), and selection callback.
 */
public class mcVersionSpinner extends ExtendedTextView {
    private static final int VERSION_SPINNER_PROFILE_CREATE = 0;

    public interface OnProfileChangedListener {
        void onProfileChanged(String profileKey);
    }

    private ListView mListView = null;
    private PopupWindow mPopupWindow = null;
    private int mSelectedIndex;
    private ImageView mExternalChevron;
    private OnProfileChangedListener mOnProfileChangedListener;

    private final ProfileAdapter mProfileAdapter = new ProfileAdapter(new ProfileAdapterExtra[]{
            new ProfileAdapterExtra(VERSION_SPINNER_PROFILE_CREATE,
                    R.string.create_profile,
                    ResourcesCompat.getDrawable(getResources(), R.drawable.ic_dragon_plus, null)),
    });

    public mcVersionSpinner(@NonNull Context context) {
        super(context);
        init();
    }

    public mcVersionSpinner(@NonNull Context context, @Nullable AttributeSet attrs) {
        super(context, attrs);
        init();
    }

    public mcVersionSpinner(@NonNull Context context, @Nullable AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
        init();
    }

    public void setExternalChevron(@Nullable ImageView chevron) {
        mExternalChevron = chevron;
    }

    public void setOnProfileChangedListener(@Nullable OnProfileChangedListener listener) {
        mOnProfileChangedListener = listener;
    }

    public void setProfileSelection(int position) {
        setSelection(position);
        Object item = mProfileAdapter.getItem(position);
        if (item != null) {
            String key = item.toString();
            LauncherPreferences.DEFAULT_PREF.edit()
                    .putString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, key)
                    .apply();
            if (mOnProfileChangedListener != null) {
                mOnProfileChangedListener.onProfileChanged(key);
            }
        }
    }

    public void setSelection(int position) {
        if (mListView != null) mListView.setSelection(position);
        mProfileAdapter.setView(this, mProfileAdapter.getItem(position), false);
        mSelectedIndex = position;
    }

    public void openProfileEditor(FragmentActivity fragmentActivity) {
        Object currentSelection = mProfileAdapter.getItem(mSelectedIndex);
        if (currentSelection instanceof ProfileAdapterExtra) {
            performExtraAction((ProfileAdapterExtra) currentSelection);
        } else {
            Tools.swapFragment(fragmentActivity, ProfileEditorFragment.class, ProfileEditorFragment.TAG, null);
        }
    }

    public void reloadProfiles() {
        mProfileAdapter.reloadProfiles();
        String current = LauncherPreferences.DEFAULT_PREF.getString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, "");
        int idx = mProfileAdapter.resolveProfileIndex(current);
        setProfileSelection(Math.max(0, idx));
    }

    private void animateChevron(boolean open) {
        if (mExternalChevron != null) {
            mExternalChevron.animate()
                    .rotation(open ? 180f : 0f)
                    .setDuration(150)
                    .start();
        }
    }

    private void init() {
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
        setTypeface(null, android.graphics.Typeface.BOLD);
        setMaxLines(1);
        setEllipsize(TextUtils.TruncateAt.END);
        setGravity(Gravity.CENTER_VERTICAL | Gravity.START);
        setTextAlignment(View.TEXT_ALIGNMENT_VIEW_START);
        int padStart = DragonUiUtils.dp(getContext(), 4f);
        int padEnd = DragonUiUtils.dp(getContext(), 4f);
        setPaddingRelative(padStart, 0, padEnd, 0);
        setCompoundDrawablePadding(DragonUiUtils.dp(getContext(), 10f));

        int profileIndex;
        String extraValue = (String) ExtraCore.consumeValue(ExtraConstants.REFRESH_VERSION_SPINNER);
        if (extraValue != null) {
            profileIndex = extraValue.equals(DELETED_PROFILE) ? 0
                    : getProfileAdapter().resolveProfileIndex(extraValue);
        } else {
            profileIndex = mProfileAdapter.resolveProfileIndex(
                    LauncherPreferences.DEFAULT_PREF.getString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, ""));
        }

        setProfileSelection(Math.max(0, profileIndex));

        setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            if (mPopupWindow == null) getPopupWindow();
            if (mPopupWindow.isShowing()) {
                mPopupWindow.dismiss();
                return;
            }
            DragonThemeManager.Palette p = DragonThemeManager.getPalette();
            mListView.setBackground(DragonUiUtils.makeSurfaceCard(getContext(), p.surface1, p.hairline, 12f));
            mProfileAdapter.notifyDataSetChanged();
            int targetWidth = Math.max(getWidth(), DragonUiUtils.dp(getContext(), 280f));
            mPopupWindow.setWidth(targetWidth);
            mPopupWindow.showAsDropDown(mcVersionSpinner.this, 0, DragonUiUtils.dp(getContext(), 4f));
            animateChevron(true);
            post(() -> mListView.setSelection(mSelectedIndex));
        });
    }

    private void performExtraAction(ProfileAdapterExtra extra) {
        if (extra.id == VERSION_SPINNER_PROFILE_CREATE && getContext() instanceof FragmentActivity) {
            Tools.swapFragment((FragmentActivity) getContext(), ProfileTypeSelectFragment.class,
                    ProfileTypeSelectFragment.TAG, null);
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    private void getPopupWindow() {
        mListView = (ListView) inflate(getContext(), R.layout.spinner_mc_version, null);
        mListView.setAdapter(mProfileAdapter);
        mListView.setDivider(new ColorDrawable(DragonThemeManager.getPalette().hairlineSoft));
        mListView.setDividerHeight(1);
        mListView.setOnItemClickListener((parent, view, position, id) -> {
            Object item = mProfileAdapter.getItem(position);
            if (item instanceof String) {
                hidePopup();
                setProfileSelection(position);
            } else if (item instanceof ProfileAdapterExtra) {
                hidePopup();
                performExtraAction((ProfileAdapterExtra) item);
            }
        });

        int maxHeight = DragonUiUtils.dp(getContext(), 210f);
        mPopupWindow = new PopupWindow(mListView, Math.max(getWidth(), DragonUiUtils.dp(getContext(), 280f)), maxHeight);
        mPopupWindow.setElevation(DragonUiUtils.dpF(getContext(), 6f));
        mPopupWindow.setOutsideTouchable(true);
        mPopupWindow.setFocusable(true);
        mPopupWindow.setBackgroundDrawable(new ColorDrawable(android.graphics.Color.TRANSPARENT));
        mPopupWindow.setOnDismissListener(() -> animateChevron(false));
        mPopupWindow.setTouchInterceptor((v, event) -> {
            if (event.getAction() == MotionEvent.ACTION_OUTSIDE) {
                mPopupWindow.dismiss();
                return true;
            }
            return false;
        });
    }

    private void hidePopup() {
        if (mPopupWindow != null && mPopupWindow.isShowing()) {
            mPopupWindow.dismiss();
        }
    }

    public ProfileAdapter getProfileAdapter() {
        return mProfileAdapter;
    }
}
