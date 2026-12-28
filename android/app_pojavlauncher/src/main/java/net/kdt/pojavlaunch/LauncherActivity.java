package net.kdt.pojavlaunch;

import android.Manifest;
import android.app.NotificationManager;
import android.content.Context;
import android.content.pm.PackageManager;
import android.content.res.ColorStateList;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.View;
import android.widget.ImageButton;
import android.widget.ImageView;
import android.widget.TextView;
import android.widget.Toast;

import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AlertDialog;
import androidx.core.app.ActivityCompat;
import androidx.core.content.ContextCompat;
import androidx.fragment.app.Fragment;
import androidx.fragment.app.FragmentContainerView;
import androidx.fragment.app.FragmentManager;

import com.ahmaddragon.dragonlauncher.BiDiUtils;
import com.ahmaddragon.dragonlauncher.DragonLowEndEngine;
import com.ahmaddragon.dragonlauncher.DragonModsFragment;
import com.ahmaddragon.dragonlauncher.DragonSettingsFragment;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.ahmaddragon.dragonlauncher.DragonUiUtils;
import com.kdt.mcgui.ProgressLayout;
import com.kdt.mcgui.mcAccountSpinner;

import net.kdt.pojavlaunch.contracts.OpenDocumentWithExtension;
import net.kdt.pojavlaunch.extra.ExtraConstants;
import net.kdt.pojavlaunch.extra.ExtraCore;
import net.kdt.pojavlaunch.extra.ExtraListener;
import net.kdt.pojavlaunch.fragments.MainMenuFragment;
import net.kdt.pojavlaunch.fragments.MicrosoftLoginFragment;
import net.kdt.pojavlaunch.fragments.SelectAuthFragment;
import net.kdt.pojavlaunch.lifecycle.ContextAwareDoneListener;
import net.kdt.pojavlaunch.lifecycle.ContextExecutor;
import net.kdt.pojavlaunch.modloaders.modpacks.ModloaderInstallTracker;
import net.kdt.pojavlaunch.modloaders.modpacks.imagecache.IconCacheJanitor;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.progresskeeper.ProgressKeeper;
import net.kdt.pojavlaunch.progresskeeper.TaskCountListener;
import net.kdt.pojavlaunch.services.ProgressServiceKeeper;
import net.kdt.pojavlaunch.tasks.AsyncMinecraftDownloader;
import net.kdt.pojavlaunch.tasks.AsyncVersionList;
import net.kdt.pojavlaunch.tasks.MinecraftDownloader;
import net.kdt.pojavlaunch.utils.DateUtils;
import net.kdt.pojavlaunch.utils.NotificationUtils;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.lang.ref.WeakReference;
import java.text.ParseException;

public class LauncherActivity extends BaseActivity implements DragonThemeManager.ThemeChangeListener {
    public static final String SETTING_FRAGMENT_TAG = "SETTINGS_FRAGMENT";

    public final ActivityResultLauncher<Object> modInstallerLauncher =
            registerForActivityResult(new OpenDocumentWithExtension("jar"), (data) -> {
                if (data != null) Tools.launchModInstaller(this, data);
            });

    private View mRootView;
    private View mNavRail;
    private View mRailDivider;
    private View mSlimHeader;
    private View mHeaderDivider;
    private View mAccountPill;
    private mcAccountSpinner mAccountSpinner;
    private TextView mTelemetryPill;
    private View mHeaderBackBtn;
    private ImageView mHeaderBackIcon;
    private TextView mHeaderBackText;

    private View mRailItemPlay, mRailItemMods, mRailItemControls, mRailItemBoost;
    private View mRailPillPlay, mRailPillMods, mRailPillControls, mRailPillBoost;
    private ImageView mRailIconPlay, mRailIconMods, mRailIconControls, mRailIconBoost;
    private TextView mRailLabelPlay, mRailLabelMods, mRailLabelControls, mRailLabelBoost;

    private FragmentContainerView mFragmentView;
    private ImageButton mSettingsButton;
    private ProgressLayout mProgressLayout;
    private ProgressServiceKeeper mProgressServiceKeeper;
    private ModloaderInstallTracker mInstallTracker;
    private NotificationManager mNotificationManager;

    private int mActiveRailTab = 0;
    private boolean mInSettings = false;
    private final Handler mTelemetryHandler = new Handler(Looper.getMainLooper());
    private final Runnable mTelemetryUpdater = new Runnable() {
        @Override
        public void run() {
            refreshTelemetryAsync();
            mTelemetryHandler.postDelayed(this, 3500L);
        }
    };

    private final FragmentManager.FragmentLifecycleCallbacks mFragmentCallbackListener = new FragmentManager.FragmentLifecycleCallbacks() {
        @Override
        public void onFragmentResumed(@NonNull FragmentManager fm, @NonNull Fragment f) {
            syncShellForFragment(f);
        }
    };

    private final ExtraListener<String> mBackPreferenceListener = (key, value) -> {
        if ("true".equals(value)) onBackPressed();
        return false;
    };

    private final ExtraListener<Boolean> mSelectAuthMethod = (key, value) -> {
        Fragment fragment = getSupportFragmentManager().findFragmentById(mFragmentView.getId());
        if (!(fragment instanceof MainMenuFragment)) return false;
        Tools.swapFragment(this, SelectAuthFragment.class, SelectAuthFragment.TAG, null);
        return false;
    };

    private final View.OnClickListener mSettingButtonListener = v -> {
        DragonUiUtils.hapticTap(v);
        Fragment current = getSupportFragmentManager().findFragmentById(mFragmentView.getId());
        if (current instanceof DragonSettingsFragment) {
            Tools.backToMainMenu(this);
        } else {
            Tools.swapFragment(this, DragonSettingsFragment.class, SETTING_FRAGMENT_TAG, null);
        }
    };

    private final ExtraListener<Boolean> mLaunchGameListener = (key, value) -> {
        if (mProgressLayout.hasProcesses()) {
            Toast.makeText(this, R.string.tasks_ongoing, Toast.LENGTH_LONG).show();
            return false;
        }

        LauncherProfiles.load();
        MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
        if (prof.lastVersionId == null || "Unknown".equals(prof.lastVersionId)) {
            Toast.makeText(this, R.string.error_no_version, Toast.LENGTH_LONG).show();
            return false;
        }

        if (mAccountSpinner.getSelectedAccount() == null) {
            Toast.makeText(this, R.string.no_saved_accounts, Toast.LENGTH_LONG).show();
            ExtraCore.setValue(ExtraConstants.SELECT_AUTH_METHOD, true);
            return false;
        }
        String normalizedVersionId = AsyncMinecraftDownloader.normalizeVersionId(prof.lastVersionId);
        JMinecraftVersionList.Version mcVersion = AsyncMinecraftDownloader.getListedVersion(normalizedVersionId);

        if (mAccountSpinner.getSelectedAccount().isDemo()) {
            boolean isOlderThan13 = true;
            if (mcVersion != null) {
                try {
                    isOlderThan13 = DateUtils.dateBefore(DateUtils.parseReleaseDate(mcVersion.releaseTime), 2012, 6, 22);
                } catch (ParseException ignored) {}
            }
            if (isOlderThan13) {
                Toast.makeText(this, R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
                return false;
            }
        }

        new MinecraftDownloader().start(
                this,
                mcVersion,
                normalizedVersionId,
                new ContextAwareDoneListener(this, normalizedVersionId)
        );
        return false;
    };

    private final TaskCountListener mDoubleLaunchPreventionListener = taskCount -> {
        if (taskCount > 0) {
            Tools.runOnUiThread(() -> {
                if (mNotificationManager != null) {
                    mNotificationManager.cancel(NotificationUtils.NOTIFICATION_ID_GAME_START);
                }
            });
        }
    };

    private ActivityResultLauncher<String> mRequestNotificationPermissionLauncher;
    private WeakReference<Runnable> mRequestNotificationPermissionRunnable;

    @Override
    protected boolean shouldIgnoreNotch() {
        return false;
    }

    @Override
    public boolean setFullscreen() {
        return true;
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        DragonLowEndEngine.ensureInitialAutoTune(this);
        DragonLowEndEngine.ensureProfileConsistency(this);
        DragonThemeManager.applyToWindow(this);
        setContentView(R.layout.activity_pojav_launcher);

        bindViews();
        applyDragonWindowInsets(mRootView);
        setupNavigationRail();

        FragmentManager fragmentManager = getSupportFragmentManager();
        if (fragmentManager.getBackStackEntryCount() < 1) {
            fragmentManager.beginTransaction()
                    .setReorderingAllowed(true)
                    .addToBackStack("ROOT")
                    .add(R.id.container_fragment, MainMenuFragment.class, null, "ROOT")
                    .commit();
        }

        PojavApplication.sExecutorService.execute(IconCacheJanitor::runJanitor);
        mRequestNotificationPermissionLauncher = registerForActivityResult(
                new ActivityResultContracts.RequestPermission(),
                isAllowed -> {
                    if (!isAllowed) handleNoNotificationPermission();
                    else {
                        Runnable runnable = Tools.getWeakReference(mRequestNotificationPermissionRunnable);
                        if (runnable != null) runnable.run();
                    }
                }
        );

        getWindow().setBackgroundDrawable(null);
        checkNotificationPermission();
        mNotificationManager = (NotificationManager) getSystemService(Context.NOTIFICATION_SERVICE);
        ProgressKeeper.addTaskCountListener(mDoubleLaunchPreventionListener);
        ProgressKeeper.addTaskCountListener((mProgressServiceKeeper = new ProgressServiceKeeper(this)));

        mSettingsButton.setOnClickListener(mSettingButtonListener);
        DragonUiUtils.applyPressScale(mSettingsButton);

        ProgressKeeper.addTaskCountListener(mProgressLayout);
        ExtraCore.addExtraListener(ExtraConstants.BACK_PREFERENCE, mBackPreferenceListener);
        ExtraCore.addExtraListener(ExtraConstants.SELECT_AUTH_METHOD, mSelectAuthMethod);
        ExtraCore.addExtraListener(ExtraConstants.LAUNCH_GAME, mLaunchGameListener);

        new AsyncVersionList().getVersionList(versions -> ExtraCore.setValue(ExtraConstants.RELEASE_TABLE, versions), false);

        mInstallTracker = new ModloaderInstallTracker(this);

        mProgressLayout.observe(ProgressLayout.DOWNLOAD_MINECRAFT);
        mProgressLayout.observe(ProgressLayout.UNPACK_RUNTIME);
        mProgressLayout.observe(ProgressLayout.INSTALL_MODPACK);
        mProgressLayout.observe(ProgressLayout.AUTHENTICATE_MICROSOFT);
        mProgressLayout.observe(ProgressLayout.DOWNLOAD_VERSION_LIST);

        DragonThemeManager.addThemeChangeListener(this);
        applyThemeToShell(DragonThemeManager.getPalette());
        refreshTelemetryAsync();
    }

    private void setupNavigationRail() {
        mRailItemPlay.setOnClickListener(v -> onRailTabClicked(0, v));
        mRailItemMods.setOnClickListener(v -> onRailTabClicked(1, v));
        mRailItemControls.setOnClickListener(v -> onRailTabClicked(2, v));
        mRailItemBoost.setOnClickListener(v -> onRailTabClicked(3, v));

        DragonUiUtils.applyPressScale(mRailItemPlay);
        DragonUiUtils.applyPressScale(mRailItemMods);
        DragonUiUtils.applyPressScale(mRailItemControls);
        DragonUiUtils.applyPressScale(mRailItemBoost);

        mHeaderBackBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            onBackPressed();
        });
        DragonUiUtils.applyPressScale(mHeaderBackBtn);
        DragonUiUtils.applyTabularNumbers(mTelemetryPill);
        if (mTelemetryPill != null) {
            mTelemetryPill.setClickable(true);
            mTelemetryPill.setFocusable(true);
            mTelemetryPill.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                selectRailTab(3);
            });
            DragonUiUtils.applyPressScale(mTelemetryPill);
        }
        com.ahmaddragon.dragonlauncher.DragonUpdater.checkSilentlyOnStartup(this);
    }

    public void selectRailTab(int index) {
        mActiveRailTab = Math.max(0, Math.min(3, index));
        mInSettings = false;
        Fragment current = getSupportFragmentManager().findFragmentById(mFragmentView.getId());
        if (!(current instanceof MainMenuFragment)) {
            Tools.backToMainMenu(this);
            mFragmentView.post(() -> {
                Fragment root = getSupportFragmentManager().findFragmentById(mFragmentView.getId());
                if (root instanceof MainMenuFragment) {
                    ((MainMenuFragment) root).selectTab(mActiveRailTab);
                }
            });
        } else {
            ((MainMenuFragment) current).selectTab(mActiveRailTab);
        }
        updateRailVisuals(DragonThemeManager.getPalette());
    }

    private void onRailTabClicked(int index, View view) {
        DragonUiUtils.hapticTap(view);
        selectRailTab(index);
    }

    public void notifyMainTabChanged(int index) {
        mActiveRailTab = Math.max(0, Math.min(3, index));
        mInSettings = false;
        updateRailVisuals(DragonThemeManager.getPalette());
    }

    private void syncShellForFragment(@NonNull Fragment f) {
        boolean isRoot = (f instanceof MainMenuFragment);
        boolean hideSlimHeader = (f instanceof DragonModsFragment
                || f instanceof DragonSettingsFragment
                || f instanceof net.kdt.pojavlaunch.fragments.FabriclikeInstallFragment);
        mInSettings = (f instanceof DragonSettingsFragment);

        if (mSlimHeader != null) {
            mSlimHeader.setVisibility(hideSlimHeader ? View.GONE : View.VISIBLE);
        }
        if (mHeaderDivider != null) {
            mHeaderDivider.setVisibility(hideSlimHeader ? View.GONE : View.VISIBLE);
        }

        if (!hideSlimHeader) {
            if (mAccountPill != null) mAccountPill.setVisibility(isRoot ? View.VISIBLE : View.GONE);
            if (mHeaderBackBtn != null) mHeaderBackBtn.setVisibility(isRoot ? View.GONE : View.VISIBLE);
            if (mTelemetryPill != null) mTelemetryPill.setVisibility(View.VISIBLE);
            if (mHeaderBackText != null) {
                mHeaderBackText.setText(R.string.dragon_back_label);
            }
        }
        updateRailVisuals(DragonThemeManager.getPalette());
    }

    private void updateRailVisuals(@NonNull DragonThemeManager.Palette p) {
        View[] pills = new View[]{mRailPillPlay, mRailPillMods, mRailPillControls, mRailPillBoost};
        ImageView[] icons = new ImageView[]{mRailIconPlay, mRailIconMods, mRailIconControls, mRailIconBoost};
        TextView[] labels = new TextView[]{mRailLabelPlay, mRailLabelMods, mRailLabelControls, mRailLabelBoost};

        for (int i = 0; i < pills.length; i++) {
            boolean selected = !mInSettings && (i == mActiveRailTab);
            if (pills[i] != null) {
                pills[i].setBackground(selected ? DragonUiUtils.makeActiveRailPill(this) : null);
            }
            if (icons[i] != null) {
                icons[i].setImageTintList(ColorStateList.valueOf(selected ? p.accent : p.textSecondary));
            }
            if (labels[i] != null) {
                labels[i].setTextColor(selected ? p.textPrimary : p.textSecondary);
                labels[i].setTypeface(null, selected ? android.graphics.Typeface.BOLD : android.graphics.Typeface.NORMAL);
            }
        }

        if (mSettingsButton != null) {
            mSettingsButton.setBackground(mInSettings
                    ? DragonUiUtils.makeActiveRailPill(this)
                    : DragonUiUtils.makeRippleCard(this, android.graphics.Color.TRANSPARENT, android.graphics.Color.TRANSPARENT, 999f));
            mSettingsButton.setImageTintList(ColorStateList.valueOf(mInSettings ? p.accent : p.textSecondary));
        }
    }

    private void applyThemeToShell(@NonNull DragonThemeManager.Palette p) {
        DragonThemeManager.applyToWindow(this);
        if (mRootView != null) mRootView.setBackgroundColor(p.surface0);
        if (mNavRail != null) mNavRail.setBackgroundColor(p.railSurface);
        if (mRailDivider != null) mRailDivider.setBackgroundColor(p.hairlineSoft);
        if (mSlimHeader != null) mSlimHeader.setBackgroundColor(p.surface0);
        if (mHeaderDivider != null) mHeaderDivider.setBackgroundColor(p.hairlineSoft);
        if (mAccountPill != null) {
            mAccountPill.setBackground(DragonUiUtils.makePillBadge(this, p.surface2, p.hairline));
        }
        if (mAccountSpinner != null) {
            mAccountSpinner.applyDragonStyling();
        }
        if (mTelemetryPill != null) {
            mTelemetryPill.setBackground(DragonUiUtils.makePillBadge(this,
                    android.graphics.Color.parseColor("#CC0A0F1A"),
                    android.graphics.Color.parseColor("#4D38BDF8")));
            mTelemetryPill.setTextColor(android.graphics.Color.parseColor("#F8FAFC"));
        }
        if (mHeaderBackBtn != null) {
            mHeaderBackBtn.setBackground(DragonUiUtils.makeRippleCard(this, p.surface2, p.hairline, 999f));
        }
        if (mHeaderBackIcon != null) {
            mHeaderBackIcon.setImageTintList(ColorStateList.valueOf(p.accent));
        }
        if (mHeaderBackText != null) {
            mHeaderBackText.setTextColor(p.textPrimary);
        }
        updateRailVisuals(p);
    }

    @Override
    public void onDragonThemeChanged(@NonNull DragonThemeManager.Palette palette) {
        runOnUiThread(() -> applyThemeToShell(palette));
    }

    private void refreshTelemetryAsync() {
        PojavApplication.sExecutorService.execute(() -> {
            DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(getApplicationContext());
            String ratio = BiDiUtils.formatMemoryRatio(dev.availRamMb, dev.totalRamMb);
            String formatted = BiDiUtils.isolate(getString(R.string.dragon_ram_badge_fmt, ratio, dev.cpuCores));
            runOnUiThread(() -> {
                if (mTelemetryPill != null && !isDestroyed()) {
                    mTelemetryPill.setText(formatted);
                }
            });
        });
    }

    @Override
    protected void onResume() {
        super.onResume();
        DragonLowEndEngine.ensureProfileConsistency(this);
        applyThemeToShell(DragonThemeManager.getPalette());
        ContextExecutor.setActivity(this);
        mInstallTracker.attach();
        mTelemetryHandler.removeCallbacks(mTelemetryUpdater);
        mTelemetryHandler.post(mTelemetryUpdater);
        com.ahmaddragon.dragonlauncher.DragonUpdater.checkPostUpdateNotice(this);
    }

    @Override
    protected void onPause() {
        super.onPause();
        mTelemetryHandler.removeCallbacks(mTelemetryUpdater);
        ContextExecutor.clearActivity();
        mInstallTracker.detach();
    }

    @Override
    protected void onStart() {
        super.onStart();
        getSupportFragmentManager().registerFragmentLifecycleCallbacks(mFragmentCallbackListener, true);
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        mTelemetryHandler.removeCallbacks(mTelemetryUpdater);
        DragonThemeManager.removeThemeChangeListener(this);
        mProgressLayout.cleanUpObservers();
        ProgressKeeper.removeTaskCountListener(mProgressLayout);
        ProgressKeeper.removeTaskCountListener(mProgressServiceKeeper);
        ExtraCore.removeExtraListenerFromValue(ExtraConstants.BACK_PREFERENCE, mBackPreferenceListener);
        ExtraCore.removeExtraListenerFromValue(ExtraConstants.SELECT_AUTH_METHOD, mSelectAuthMethod);
        ExtraCore.removeExtraListenerFromValue(ExtraConstants.LAUNCH_GAME, mLaunchGameListener);

        getSupportFragmentManager().unregisterFragmentLifecycleCallbacks(mFragmentCallbackListener);
    }

    @Override
    public void onBackPressed() {
        MicrosoftLoginFragment fragment = (MicrosoftLoginFragment) getVisibleFragment(MicrosoftLoginFragment.TAG);
        if (fragment != null) {
            if (fragment.canGoBack()) {
                fragment.goBack();
                return;
            }
        }

        if (getVisibleFragment("ROOT") != null) {
            finish();
        }

        super.onBackPressed();
    }

    @Override
    public void onAttachedToWindow() {
        LauncherPreferences.computeNotchSize(this);
    }

    @SuppressWarnings("SameParameterValue")
    private Fragment getVisibleFragment(String tag) {
        Fragment fragment = getSupportFragmentManager().findFragmentByTag(tag);
        if (fragment != null && fragment.isVisible()) {
            return fragment;
        }
        return null;
    }

    private void checkNotificationPermission() {
        if (LauncherPreferences.PREF_SKIP_NOTIFICATION_PERMISSION_CHECK ||
                checkForNotificationPermission()) {
            return;
        }

        if (ActivityCompat.shouldShowRequestPermissionRationale(
                this,
                Manifest.permission.POST_NOTIFICATIONS)) {
            showNotificationPermissionReasoning();
            return;
        }
        askForNotificationPermission(null);
    }

    private void showNotificationPermissionReasoning() {
        new AlertDialog.Builder(this)
                .setTitle(R.string.notification_permission_dialog_title)
                .setMessage(R.string.notification_permission_dialog_text)
                .setPositiveButton(android.R.string.ok, (d, w) -> askForNotificationPermission(null))
                .setNegativeButton(android.R.string.cancel, (d, w) -> handleNoNotificationPermission())
                .show();
    }

    private void handleNoNotificationPermission() {
        LauncherPreferences.PREF_SKIP_NOTIFICATION_PERMISSION_CHECK = true;
        LauncherPreferences.DEFAULT_PREF.edit()
                .putBoolean(LauncherPreferences.PREF_KEY_SKIP_NOTIFICATION_CHECK, true)
                .apply();
        Toast.makeText(this, R.string.notification_permission_toast, Toast.LENGTH_LONG).show();
    }

    public boolean checkForNotificationPermission() {
        return Build.VERSION.SDK_INT < 33 || ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_DENIED;
    }

    public void askForNotificationPermission(Runnable onSuccessRunnable) {
        if (Build.VERSION.SDK_INT < 33) return;
        if (onSuccessRunnable != null) {
            mRequestNotificationPermissionRunnable = new WeakReference<>(onSuccessRunnable);
        }
        mRequestNotificationPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS);
    }

    private void bindViews() {
        mRootView = findViewById(R.id.dragon_root_launcher);
        mNavRail = findViewById(R.id.dragon_nav_rail);
        mRailDivider = findViewById(R.id.dragon_rail_divider);
        mSlimHeader = findViewById(R.id.dragon_slim_header);
        mHeaderDivider = findViewById(R.id.top_accent_line);
        mAccountPill = findViewById(R.id.dragon_account_pill);
        mAccountSpinner = findViewById(R.id.account_spinner);
        mTelemetryPill = findViewById(R.id.dragon_header_telemetry);
        mHeaderBackBtn = findViewById(R.id.dragon_header_back_btn);
        mHeaderBackIcon = findViewById(R.id.dragon_header_back_icon);
        mHeaderBackText = findViewById(R.id.dragon_header_back_text);

        mRailItemPlay = findViewById(R.id.rail_item_play);
        mRailItemMods = findViewById(R.id.rail_item_mods);
        mRailItemControls = findViewById(R.id.rail_item_controls);
        mRailItemBoost = findViewById(R.id.rail_item_boost);

        mRailPillPlay = findViewById(R.id.rail_pill_play);
        mRailPillMods = findViewById(R.id.rail_pill_mods);
        mRailPillControls = findViewById(R.id.rail_pill_controls);
        mRailPillBoost = findViewById(R.id.rail_pill_boost);

        mRailIconPlay = findViewById(R.id.rail_icon_play);
        mRailIconMods = findViewById(R.id.rail_icon_mods);
        mRailIconControls = findViewById(R.id.rail_icon_controls);
        mRailIconBoost = findViewById(R.id.rail_icon_boost);

        mRailLabelPlay = findViewById(R.id.rail_label_play);
        mRailLabelMods = findViewById(R.id.rail_label_mods);
        mRailLabelControls = findViewById(R.id.rail_label_controls);
        mRailLabelBoost = findViewById(R.id.rail_label_boost);

        mFragmentView = findViewById(R.id.container_fragment);
        mSettingsButton = findViewById(R.id.setting_button);
        mProgressLayout = findViewById(R.id.progress_layout);
    }
}
