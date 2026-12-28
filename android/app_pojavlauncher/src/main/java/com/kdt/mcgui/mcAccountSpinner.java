package com.kdt.mcgui;

import android.animation.ObjectAnimator;
import android.annotation.SuppressLint;
import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Drawable;
import android.net.Uri;
import android.util.AttributeSet;
import android.util.Log;
import android.view.LayoutInflater;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.ImageView;
import android.widget.Toast;

import androidx.annotation.Keep;
import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.widget.AppCompatSpinner;
import androidx.core.content.res.ResourcesCompat;
import androidx.core.graphics.drawable.DrawableCompat;

import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.ahmaddragon.dragonlauncher.DragonUiUtils;

import net.kdt.pojavlaunch.PojavProfile;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.authenticator.listener.DoneListener;
import net.kdt.pojavlaunch.authenticator.listener.ErrorListener;
import net.kdt.pojavlaunch.authenticator.listener.ProgressListener;
import net.kdt.pojavlaunch.authenticator.microsoft.MicrosoftBackgroundLogin;
import net.kdt.pojavlaunch.authenticator.microsoft.PresentedException;
import net.kdt.pojavlaunch.extra.ExtraConstants;
import net.kdt.pojavlaunch.extra.ExtraCore;
import net.kdt.pojavlaunch.extra.ExtraListener;
import net.kdt.pojavlaunch.value.MinecraftAccount;

import java.io.File;
import java.io.IOException;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;

import fr.spse.extended_view.ExtendedTextView;

public class mcAccountSpinner extends AppCompatSpinner implements AdapterView.OnItemSelectedListener {
    public mcAccountSpinner(@NonNull Context context) {
        this(context, null);
    }

    public mcAccountSpinner(@NonNull Context context, @Nullable AttributeSet attrs) {
        super(context, attrs);
        init();
    }

    private final List<String> mAccountList = new ArrayList<>(2);
    private MinecraftAccount mSelectecAccount = null;

    private BitmapDrawable mHeadDrawable;
    private ObjectAnimator mLoginBarAnimator;
    private float mLoginBarWidth = 0f;
    private boolean mShowLoginProgress = false;

    private final Paint mLoginBarPaint = new Paint(Paint.ANTI_ALIAS_FLAG);

    private static final int MAX_LOGIN_STEP = 5;
    private int mLoginStep = 0;

    private final ProgressListener mProgressListener = step -> {
        mLoginStep = step;
        mShowLoginProgress = step > 0 && step < MAX_LOGIN_STEP;
        float targetWidth = (getWidth() / (float) MAX_LOGIN_STEP) * mLoginStep;
        if (mLoginBarAnimator != null) {
            mLoginBarAnimator.cancel();
            mLoginBarAnimator.setFloatValues(mLoginBarWidth, targetWidth);
        } else {
            mLoginBarAnimator = ObjectAnimator.ofFloat(this, "LoginBarWidth", mLoginBarWidth, targetWidth);
        }
        mLoginBarAnimator.start();
    };

    private final DoneListener mDoneListener = account -> {
        mShowLoginProgress = false;
        mLoginBarWidth = 0f;
        Toast.makeText(getContext(), R.string.main_login_done, Toast.LENGTH_SHORT).show();

        for (String mcAccountName : mAccountList) {
            if (mcAccountName.equals(account.username)) {
                invalidate();
                return;
            }
        }

        mSelectecAccount = account;
        invalidate();
        mAccountList.add(account.username);
        reloadAccounts(false, mAccountList.size() - 1);
    };

    private final ErrorListener mErrorListener = errorMessage -> {
        mShowLoginProgress = false;
        mLoginBarPaint.setColor(Color.RED);
        Context context = getContext();
        if (errorMessage instanceof PresentedException) {
            PresentedException exception = (PresentedException) errorMessage;
            Throwable cause = exception.getCause();
            if (cause == null) {
                Tools.dialog(context, context.getString(R.string.global_error), exception.toString(context));
            } else {
                Tools.showError(context, exception.toString(context), exception.getCause());
            }
        } else {
            Tools.showError(getContext(), errorMessage);
        }
        invalidate();
    };

    private final ExtraListener<Uri> mMicrosoftLoginListener = (key, value) -> {
        mShowLoginProgress = true;
        mLoginBarPaint.setColor(DragonThemeManager.getPalette().accent);
        new MicrosoftBackgroundLogin(false, value.getQueryParameter("code")).performLogin(
                mProgressListener, mDoneListener, mErrorListener);
        return false;
    };

    private final ExtraListener<String[]> mMojangLoginListener = (key, value) -> {
        if (value[1].isEmpty()) { // Offline / Local account
            MinecraftAccount account = new MinecraftAccount();
            account.username = value[0];
            account.profileId = java.util.UUID.nameUUIDFromBytes(
                    ("OfflinePlayer:" + account.username).getBytes(java.nio.charset.StandardCharsets.UTF_8)
            ).toString();
            try {
                account.save();
            } catch (IOException e) {
                Log.e("McAccountSpinner", "Failed to save the account : " + e);
            }

            mDoneListener.onLoginDone(account);
        }
        return false;
    };

    @SuppressLint("ClickableViewAccessibility")
    private void init() {
        applyDragonStyling();
        mLoginBarPaint.setStrokeWidth(DragonUiUtils.dpF(getContext(), 2f));

        reloadAccounts(true, 0);
        setOnItemSelectedListener(this);

        ExtraCore.addExtraListener(ExtraConstants.MOJANG_LOGIN_TODO, mMojangLoginListener);
        ExtraCore.addExtraListener(ExtraConstants.MICROSOFT_LOGIN_TODO, mMicrosoftLoginListener);
    }

    public void applyDragonStyling() {
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        setBackground(null);
        setPopupBackgroundDrawable(DragonUiUtils.makeSurfaceCard(getContext(), p.surface1, p.hairline, 12f));
        mLoginBarPaint.setColor(p.accent);
        if (getAdapter() instanceof AccountAdapter) {
            ((AccountAdapter) getAdapter()).notifyDataSetChanged();
        }
        invalidate();
    }

    @Override
    public final void onItemSelected(AdapterView<?> parent, View view, int position, long id) {
        if (position == 0) {
            if (mAccountList.size() > 1) {
                ExtraCore.setValue(ExtraConstants.SELECT_AUTH_METHOD, true);
            }
            return;
        }

        pickAccount(position);
        if (mSelectecAccount != null) {
            performLogin(mSelectecAccount);
        }
    }

    @Override
    public final void onNothingSelected(AdapterView<?> parent) {}

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        // Only draw a subtle progress line while Microsoft authentication is actively running.
        // Never draw the old permanent broken cyan line under the Account Pill.
        if (mShowLoginProgress && mLoginBarWidth > 0f) {
            float bottom = getHeight() - mLoginBarPaint.getStrokeWidth() / 2f;
            canvas.drawLine(0, bottom, mLoginBarWidth, bottom, mLoginBarPaint);
        }
    }

    public void removeCurrentAccount() {
        removeAccount(getSelectedItemPosition());
    }

    private void removeAccount(int position) {
        if (position == 0 || position >= mAccountList.size()) return;
        File accountFile = new File(Tools.DIR_ACCOUNT_NEW, mAccountList.get(position) + ".json");
        if (accountFile.exists()) accountFile.delete();
        mAccountList.remove(position);

        reloadAccounts(false, 0);
    }

    @Keep
    public void setLoginBarWidth(float value) {
        mLoginBarWidth = value;
        invalidate();
    }

    public boolean isAccountOnline() {
        return mSelectecAccount != null && !mSelectecAccount.accessToken.equals("0");
    }

    public MinecraftAccount getSelectedAccount() {
        return mSelectecAccount;
    }

    public int getLoginState() {
        return mLoginStep;
    }

    public boolean isLoginDone() {
        return mLoginStep >= MAX_LOGIN_STEP;
    }

    @SuppressLint("ClickableViewAccessibility")
    private void setNoAccountBehavior() {
        if (mAccountList.size() != 1) {
            setOnTouchListener(null);
            return;
        }

        setOnTouchListener((v, event) -> {
            if (event.getAction() != MotionEvent.ACTION_UP) return false;
            ExtraCore.setValue(ExtraConstants.SELECT_AUTH_METHOD, true);
            return true;
        });
    }

    private void reloadAccounts(boolean fromFiles, int overridePosition) {
        if (fromFiles) {
            mAccountList.clear();
            mAccountList.add(getContext().getString(R.string.main_add_account));
            File accountFolder = new File(Tools.DIR_ACCOUNT_NEW);
            if (accountFolder.exists()) {
                String[] files = accountFolder.list();
                if (files != null) {
                    for (String fileName : files) {
                        if (fileName != null && fileName.endsWith(".json") && fileName.length() > 5) {
                            mAccountList.add(fileName.substring(0, fileName.length() - 5));
                        }
                    }
                }
            }
        }

        String[] accountArray = mAccountList.toArray(new String[0]);
        AccountAdapter accountAdapter = new AccountAdapter(getContext(), R.layout.item_minecraft_account, accountArray);
        accountAdapter.setDropDownViewResource(R.layout.item_minecraft_account);
        setAdapter(accountAdapter);

        pickAccount(overridePosition == 0 ? -1 : overridePosition);
        if (mSelectecAccount != null) {
            performLogin(mSelectecAccount);
        }

        setNoAccountBehavior();
    }

    private void performLogin(MinecraftAccount minecraftAccount) {
        if (minecraftAccount.isLocal()) return;

        mLoginBarPaint.setColor(DragonThemeManager.getPalette().accent);
        if (minecraftAccount.isMicrosoft) {
            if (System.currentTimeMillis() > minecraftAccount.expiresAt) {
                mShowLoginProgress = true;
                new MicrosoftBackgroundLogin(true, minecraftAccount.msaRefreshToken)
                        .performLogin(mProgressListener, mDoneListener, mErrorListener);
            }
        }
    }

    private void pickAccount(int position) {
        MinecraftAccount selectedAccount;
        if (position != -1 && position < mAccountList.size()) {
            PojavProfile.setCurrentProfile(getContext(), mAccountList.get(position));
            selectedAccount = PojavProfile.getCurrentProfileContent(getContext(), mAccountList.get(position));

            if (selectedAccount == null) {
                removeCurrentAccount();
                pickAccount(-1);
                setSelection(0);
                return;
            }
            setSelection(position);
        } else {
            selectedAccount = PojavProfile.getCurrentProfileContent(getContext(), null);
            int spinnerPosition = selectedAccount == null
                    ? (mAccountList.size() <= 1 ? 0 : 1)
                    : mAccountList.indexOf(selectedAccount.username);
            if (spinnerPosition < 0) spinnerPosition = mAccountList.size() > 1 ? 1 : 0;
            setSelection(spinnerPosition, false);
        }

        mSelectecAccount = selectedAccount;
        setImageFromSelectedAccount();
    }

    private void setImageFromSelectedAccount() {
        BitmapDrawable oldBitmapDrawable = mHeadDrawable;

        if (mSelectecAccount != null) {
            View layout = getSelectedView();
            if (layout != null) {
                ExtendedTextView view = layout.findViewById(R.id.account_item);
                if (view != null) {
                    Bitmap bitmap = mSelectecAccount.getSkinFace();
                    Drawable chevron = makeTintedChevron();
                    Drawable startDrawable;
                    if (bitmap != null) {
                        mHeadDrawable = new BitmapDrawable(getResources(), makeRoundedAvatarBitmap(bitmap));
                        startDrawable = mHeadDrawable;
                    } else {
                        mHeadDrawable = null;
                        startDrawable = makeDefaultAvatarDrawable();
                    }
                    view.setCompoundDrawablesRelative(startDrawable, null, chevron, null);
                    view.postProcessDrawables();
                }
            }
        }

        if (oldBitmapDrawable != null && oldBitmapDrawable.getBitmap() != null && !oldBitmapDrawable.getBitmap().isRecycled()) {
            oldBitmapDrawable.getBitmap().recycle();
        }
    }

    private Bitmap makeRoundedAvatarBitmap(@NonNull Bitmap src) {
        int size = DragonUiUtils.dp(getContext(), 22f);
        Bitmap out = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888);
        Canvas c = new Canvas(out);
        Paint p = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.FILTER_BITMAP_FLAG);
        android.graphics.RectF rect = new android.graphics.RectF(0, 0, size, size);
        float radius = DragonUiUtils.dpF(getContext(), 6f);
        android.graphics.Path clip = new android.graphics.Path();
        clip.addRoundRect(rect, radius, radius, android.graphics.Path.Direction.CW);
        c.clipPath(clip);
        c.drawBitmap(src, null, rect, p);
        return out;
    }

    private Drawable makeDefaultAvatarDrawable() {
        Drawable d = ResourcesCompat.getDrawable(getResources(), R.drawable.ic_dragon_avatar, null);
        if (d == null) return null;
        int size = DragonUiUtils.dp(getContext(), 22f);
        d = d.mutate();
        d.setBounds(0, 0, size, size);
        return d;
    }

    private Drawable makeTintedChevron() {
        Drawable d = ResourcesCompat.getDrawable(getResources(), R.drawable.ic_dragon_chevron_down, null);
        if (d == null) return null;
        Drawable wrapped = DrawableCompat.wrap(d.mutate());
        DrawableCompat.setTint(wrapped, DragonThemeManager.getPalette().textSecondary);
        int size = DragonUiUtils.dp(getContext(), 14f);
        wrapped.setBounds(0, 0, size, size);
        return wrapped;
    }

    private class AccountAdapter extends ArrayAdapter<String> {
        private final HashMap<String, Drawable> mImageCache = new HashMap<>();

        public AccountAdapter(@NonNull Context context, int resource, @NonNull String[] objects) {
            super(context, resource, objects);
        }

        @Override
        public View getDropDownView(int position, @Nullable View convertView, @NonNull ViewGroup parent) {
            if (convertView == null) {
                convertView = LayoutInflater.from(parent.getContext()).inflate(R.layout.item_minecraft_account, parent, false);
            }

            DragonThemeManager.Palette p = DragonThemeManager.getPalette();
            convertView.setBackgroundColor(Color.TRANSPARENT);

            ExtendedTextView textview = convertView.findViewById(R.id.account_item);
            ImageView deleteButton = convertView.findViewById(R.id.delete_account_button);
            textview.setText(super.getItem(position));
            textview.setTextColor(position == 0 ? p.accent : p.textPrimary);

            if (position == 0) {
                Drawable addIcon = ResourcesCompat.getDrawable(parent.getResources(), R.drawable.ic_dragon_plus, null);
                if (addIcon != null) {
                    addIcon = DrawableCompat.wrap(addIcon.mutate());
                    DrawableCompat.setTint(addIcon, p.accent);
                }
                textview.setCompoundDrawablesRelative(addIcon, null, null, null);
                deleteButton.setVisibility(View.GONE);
            } else {
                String username = super.getItem(position);
                Drawable accountHead = mImageCache.get(username);
                if (accountHead == null) {
                    Bitmap face = MinecraftAccount.getSkinFace(username);
                    if (face != null) {
                        accountHead = new BitmapDrawable(parent.getResources(), makeRoundedAvatarBitmap(face));
                    } else {
                        accountHead = makeDefaultAvatarDrawable();
                    }
                    if (accountHead != null) {
                        mImageCache.put(username, accountHead);
                    }
                }
                textview.setCompoundDrawablesRelative(accountHead, null, null, null);
                deleteButton.setVisibility(View.VISIBLE);
                deleteButton.setOnClickListener(v -> showDeleteDialog(getContext(), position));
            }
            textview.postProcessDrawables();
            return convertView;
        }

        @NonNull
        @Override
        public View getView(int position, View convertView, @NonNull ViewGroup parent) {
            View view = getDropDownView(position, convertView, parent);
            view.findViewById(R.id.delete_account_button).setVisibility(View.GONE);
            ExtendedTextView textview = view.findViewById(R.id.account_item);
            if (textview != null) {
                Drawable[] current = textview.getCompoundDrawablesRelative();
                Drawable avatar = current[0] != null ? current[0] : (position == 0 ? null : makeDefaultAvatarDrawable());
                textview.setCompoundDrawablesRelative(avatar, null, makeTintedChevron(), null);
                textview.postProcessDrawables();
            }
            return view;
        }

        private void showDeleteDialog(Context context, int position) {
            new AlertDialog.Builder(context)
                    .setMessage(R.string.warning_remove_account)
                    .setPositiveButton(android.R.string.cancel, null)
                    .setNeutralButton(R.string.global_delete, (dialog, which) -> {
                        onDetachedFromWindow();
                        removeAccount(position);
                    })
                    .show();
        }
    }
}
