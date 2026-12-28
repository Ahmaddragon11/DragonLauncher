package net.kdt.pojavlaunch;

import static net.kdt.pojavlaunch.Tools.currentDisplayMetrics;
import static net.kdt.pojavlaunch.Tools.dialogForceClose;
import static net.kdt.pojavlaunch.prefs.LauncherPreferences.PREF_ENABLE_GYRO;
import static net.kdt.pojavlaunch.prefs.LauncherPreferences.PREF_SUSTAINED_PERFORMANCE;
import static net.kdt.pojavlaunch.prefs.LauncherPreferences.PREF_USE_ALTERNATE_SURFACE;
import static net.kdt.pojavlaunch.prefs.LauncherPreferences.PREF_VIRTUAL_MOUSE_START;
import static org.lwjgl.glfw.CallbackBridge.sendKeyPress;
import static org.lwjgl.glfw.CallbackBridge.windowHeight;
import static org.lwjgl.glfw.CallbackBridge.windowWidth;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.ServiceConnection;
import android.content.res.ColorStateList;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.drawable.ColorDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.SystemClock;
import android.util.Log;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.ListView;
import android.widget.ProgressBar;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.Keep;
import androidx.annotation.NonNull;
import androidx.annotation.RequiresApi;
import androidx.core.content.ContextCompat;
import androidx.drawerlayout.widget.DrawerLayout;

import com.ahmaddragon.dragonlauncher.BiDiUtils;
import com.ahmaddragon.dragonlauncher.DragonControlsManager;
import com.ahmaddragon.dragonlauncher.DragonHudOverlay;
import com.ahmaddragon.dragonlauncher.DragonLaunchProgress;
import com.ahmaddragon.dragonlauncher.DragonLowEndEngine;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.ahmaddragon.dragonlauncher.DragonUiUtils;
import com.kdt.LoggerView;

import net.kdt.pojavlaunch.customcontrols.ControlButtonMenuListener;
import net.kdt.pojavlaunch.customcontrols.ControlData;
import net.kdt.pojavlaunch.customcontrols.ControlDrawerData;
import net.kdt.pojavlaunch.customcontrols.ControlJoystickData;
import net.kdt.pojavlaunch.customcontrols.ControlLayout;
import net.kdt.pojavlaunch.customcontrols.CustomControls;
import net.kdt.pojavlaunch.customcontrols.EditorExitable;
import net.kdt.pojavlaunch.customcontrols.keyboard.LwjglCharSender;
import net.kdt.pojavlaunch.customcontrols.keyboard.TouchCharInput;
import net.kdt.pojavlaunch.customcontrols.mouse.GyroControl;
import net.kdt.pojavlaunch.customcontrols.mouse.HotbarView;
import net.kdt.pojavlaunch.customcontrols.mouse.Touchpad;
import net.kdt.pojavlaunch.lifecycle.ContextExecutor;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.prefs.QuickSettingSideDialog;
import net.kdt.pojavlaunch.services.GameService;
import net.kdt.pojavlaunch.utils.JREUtils;
import net.kdt.pojavlaunch.utils.MCOptionUtils;
import net.kdt.pojavlaunch.value.MinecraftAccount;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import org.lwjgl.glfw.CallbackBridge;

import java.io.File;
import java.io.IOException;
import java.util.Locale;

public class MainActivity extends BaseActivity implements ControlButtonMenuListener, EditorExitable, ServiceConnection, DragonLaunchProgress.Listener {
    public static volatile ClipboardManager GLOBAL_CLIPBOARD;
    public static final String INTENT_MINECRAFT_VERSION = "intent_version";
    public static final String EXTRA_SCALE_FACTOR = "dragon_extra_scale_factor";
    public static final String EXTRA_RAM_ALLOCATION = "dragon_extra_ram_mb";
    public static final String EXTRA_RENDERER = "dragon_extra_renderer";
    public static final String EXTRA_CTRL_PATH = "dragon_extra_ctrl_path";
    public static final String EXTRA_PERF_PROFILE = "dragon_extra_perf_profile";

    volatile public static boolean isInputStackCall;

    public static TouchCharInput touchCharInput;
    private MinecraftGLSurface minecraftGLView;
    private static Touchpad touchpad;
    private LoggerView loggerView;
    private DrawerLayout drawerLayout;
    private ListView navDrawer;
    private View mDrawerPullButton;
    private GyroControl mGyroControl = null;
    private ControlLayout mControlLayout;
    private HotbarView mHotbarView;

    // Live Boot Telemetry Splash Overlay (eliminates silent black-screen wait)
    private View mBootOverlay;
    private View mBootCard;
    private TextView mBootVersionText;
    private TextView mBootStageText;
    private TextView mBootTimerText;
    private TextView mBootRamText;
    private TextView mBootLogLineText;
    private TextView mBootLogBtn;
    private TextView mBootHideBtn;
    private TextView mBootCancelBtn;
    private ProgressBar mBootProgressBar;
    private String mBootVersionRaw = "";
    private long mBootStartMs;
    private boolean mBootDismissed = false;
    private boolean mModErrorShown = false;
    private volatile long mLogTailOffset = 0L;
    private volatile boolean mStopLogTail = false;
    private Thread mLogTailThread;
    private final Handler mBootHandler = new Handler(Looper.getMainLooper());
    private final Runnable mBootTimerTick = new Runnable() {
        @Override
        public void run() {
            if (mBootDismissed || mModErrorShown || mBootTimerText == null) return;
            long sec = Math.max(0L, (SystemClock.elapsedRealtime() - mBootStartMs) / 1000L);
            mBootTimerText.setText(String.format(Locale.US, "%ds", sec));
            if (mBootRamText != null) {
                DragonLowEndEngine.DeviceInfo dev = DragonLowEndEngine.analyzeDevice(MainActivity.this);
                int resPct = Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f);
                mBootRamText.setText(BiDiUtils.isolate(getString(
                        R.string.dragon_boot_ram_fmt,
                        BiDiUtils.formatMemoryRatio(dev.availRamMb, dev.totalRamMb),
                        BiDiUtils.formatPercent(resPct)
                )));
            }
            // Instant dismiss the exact millisecond OpenGL renders frame #1 on SurfaceView/TextureView!
            if (CallbackBridge.getRenderedFrameCount() > 0L || CallbackBridge.isGrabbing()) {
                if (mBootProgressBar != null) mBootProgressBar.setProgress(100);
                dismissBootOverlay();
                return;
            }
            mBootHandler.postDelayed(this, 500L);
        }
    };

    MinecraftProfile minecraftProfile;

    private ArrayAdapter<String> gameActionArrayAdapter;
    private AdapterView.OnItemClickListener gameActionClickListener;
    public ArrayAdapter<String> ingameControlsEditorArrayAdapter;
    public AdapterView.OnItemClickListener ingameControlsEditorListener;
    private GameService.LocalBinder mServiceBinder;

    private QuickSettingSideDialog mQuickSettingSideDialog;
    private DragonHudOverlay mDragonHud;

    private void applyCrossProcessLaunchExtras() {
        Intent intent = getIntent();
        if (intent == null) return;
        // Re-read preferences fresh in :game process, then overlay exact values from :launcher Intent
        LauncherPreferences.loadPreferences(getApplicationContext());
        if (intent.hasExtra(EXTRA_SCALE_FACTOR)) {
            float scale = intent.getFloatExtra(EXTRA_SCALE_FACTOR, LauncherPreferences.PREF_SCALE_FACTOR);
            if (scale >= 0.25f && scale <= 1.0f) {
                LauncherPreferences.PREF_SCALE_FACTOR = scale;
            }
        }
        if (intent.hasExtra(EXTRA_RAM_ALLOCATION)) {
            int ram = intent.getIntExtra(EXTRA_RAM_ALLOCATION, LauncherPreferences.PREF_RAM_ALLOCATION);
            if (ram >= 256) {
                LauncherPreferences.PREF_RAM_ALLOCATION = ram;
            }
        }
        String rdr = intent.getStringExtra(EXTRA_RENDERER);
        if (rdr != null && !rdr.isEmpty()) {
            LauncherPreferences.PREF_RENDERER = rdr;
        }
        String ctrlPath = intent.getStringExtra(EXTRA_CTRL_PATH);
        if (ctrlPath != null && !ctrlPath.isEmpty()) {
            LauncherPreferences.PREF_DEFAULTCTRL_PATH = ctrlPath;
        }
    }

    @Override
    public void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        applyCrossProcessLaunchExtras();
        DragonControlsManager.unpackPresets(this);
        minecraftProfile = LauncherProfiles.getCurrentProfile();
        MCOptionUtils.load(Tools.getGameDirPath(minecraftProfile).getAbsolutePath());

        Intent gameServiceIntent = new Intent(this, GameService.class);
        ContextCompat.startForegroundService(this, gameServiceIntent);
        initLayout(R.layout.activity_basemain);
        CallbackBridge.addGrabListener(touchpad);
        CallbackBridge.addGrabListener(minecraftGLView);

        mGyroControl = new GyroControl(this);

        if (PREF_USE_ALTERNATE_SURFACE) getWindow().setBackgroundDrawable(null);
        else getWindow().setBackgroundDrawable(new ColorDrawable(Color.BLACK));

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
            getWindow().setSustainedPerformanceMode(PREF_SUSTAINED_PERFORMANCE);
        }

        ingameControlsEditorArrayAdapter = new ArrayAdapter<>(this,
                android.R.layout.simple_list_item_1, getResources().getStringArray(R.array.menu_customcontrol));
        ingameControlsEditorListener = (parent, view, position, id) -> {
            switch (position) {
                case 0: mControlLayout.addControlButton(new ControlData("New")); break;
                case 1: mControlLayout.addDrawer(new ControlDrawerData()); break;
                case 2: mControlLayout.addJoystickButton(new ControlJoystickData()); break;
                case 3: mControlLayout.openLoadDialog(); break;
                case 4: mControlLayout.openSaveDialog(this); break;
                case 5: mControlLayout.openSetDefaultDialog(); break;
                case 6: mControlLayout.openExitDialog(this); break;
            }
        };

        MCOptionUtils.MCOptionListener optionListener = MCOptionUtils::getMcScale;
        MCOptionUtils.addMCOptionListener(optionListener);
        mControlLayout.setModifiable(false);

        ContextExecutor.setActivity(this);
        bindService(gameServiceIntent, this, 0);
    }

    protected void initLayout(int resId) {
        setContentView(resId);
        bindValues();
        setupBootOverlay();
        mControlLayout.setMenuListener(this);

        android.widget.FrameLayout contentFrame = findViewById(R.id.content_frame);
        if (contentFrame != null) {
            mDragonHud = new DragonHudOverlay(this, contentFrame, v -> openQuickSettings());
        }

        mDrawerPullButton.setOnClickListener(v -> onClickedMenu());
        drawerLayout.setDrawerLockMode(DrawerLayout.LOCK_MODE_LOCKED_CLOSED);

        try {
            File latestLogFile = new File(Tools.DIR_GAME_HOME, "latestlog.txt");
            if (!latestLogFile.exists() && !latestLogFile.createNewFile()) {
                throw new IOException("Failed to create a new log file");
            }
            Logger.begin(latestLogFile.getAbsolutePath());
            GLOBAL_CLIPBOARD = (ClipboardManager) getSystemService(CLIPBOARD_SERVICE);
            touchCharInput.setCharacterSender(new LwjglCharSender());

            if (minecraftProfile.pojavRendererName != null) {
                Log.i("RdrDebug", "__P_renderer=" + minecraftProfile.pojavRendererName);
                Tools.LOCAL_RENDERER = minecraftProfile.pojavRendererName;
            }

            String version = getIntent().getStringExtra(INTENT_MINECRAFT_VERSION);
            version = version == null ? minecraftProfile.lastVersionId : version;
            mBootVersionRaw = version != null ? version : "";
            setTitle("DragonLauncher • Minecraft " + version);
            if (mBootVersionText != null) {
                mBootVersionText.setText(BiDiUtils.ltr("Minecraft " + version));
            }

            JMinecraftVersionList.Version mVersionInfo = Tools.getVersionInfo(version);
            isInputStackCall = mVersionInfo.arguments != null;
            CallbackBridge.nativeSetUseInputStackQueue(isInputStackCall);

            Tools.getDisplayMetrics(this);
            windowWidth = Tools.getDisplayFriendlyRes(currentDisplayMetrics.widthPixels, LauncherPreferences.PREF_SCALE_FACTOR);
            windowHeight = Tools.getDisplayFriendlyRes(currentDisplayMetrics.heightPixels, LauncherPreferences.PREF_SCALE_FACTOR);

            gameActionArrayAdapter = new ArrayAdapter<>(this,
                    android.R.layout.simple_list_item_1, getResources().getStringArray(R.array.menu_ingame));
            gameActionClickListener = (parent, view, position, id) -> {
                switch (position) {
                    case 0: dialogForceClose(MainActivity.this); break;
                    case 1: openLogOutput(); break;
                    case 2: dialogSendCustomKey(); break;
                    case 3: openQuickSettings(); break;
                    case 4: openCustomControls(); break;
                    case 5: switchControlPresetInGame(); break;
                    case 6: toggleDragonHud(); break;
                    case 7: quickTrimMemoryInGame(); break;
                }
                drawerLayout.closeDrawers();
            };
            navDrawer.setAdapter(gameActionArrayAdapter);
            navDrawer.setOnItemClickListener(gameActionClickListener);
            drawerLayout.closeDrawers();

            final String finalVersion = version;
            minecraftGLView.setSurfaceReadyListener(() -> {
                try {
                    if (PREF_VIRTUAL_MOUSE_START) {
                        touchpad.post(() -> touchpad.switchState());
                    }
                    runCraft(finalVersion, mVersionInfo);
                } catch (Throwable e) {
                    Tools.showErrorRemote(e);
                }
            });
        } catch (Throwable e) {
            Tools.showError(this, e, true);
        }
    }

    private void setupBootOverlay() {
        if (mBootOverlay == null) return;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        mBootOverlay.setBackgroundColor(p.surface0);
        if (mBootCard != null) {
            mBootCard.setBackground(DragonUiUtils.makeSurfaceCard(this, p.surface1, p.hairline, 16f));
        }
        if (mBootVersionText != null) mBootVersionText.setTextColor(p.accent);
        if (mBootProgressBar != null) {
            mBootProgressBar.setProgressTintList(ColorStateList.valueOf(p.accent));
        }
        if (mBootTimerText != null) {
            mBootTimerText.setBackground(DragonUiUtils.makePillBadge(this,
                    Color.parseColor("#CC0A0F1A"),
                    Color.parseColor("#4D38BDF8")));
            mBootTimerText.setTextColor(Color.parseColor("#F8FAFC"));
            DragonUiUtils.applyTabularNumbers(mBootTimerText);
        }
        if (mBootRamText != null) {
            DragonUiUtils.applyTabularNumbers(mBootRamText);
        }
        if (mBootLogBtn != null) {
            mBootLogBtn.setBackground(DragonUiUtils.makeTonalButton(this, 10f));
            mBootLogBtn.setTextColor(p.accent);
            mBootLogBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                openLogOutput();
            });
        }
        if (mBootHideBtn != null) {
            mBootHideBtn.setBackground(DragonUiUtils.makeRippleCard(this, p.surface2, p.hairline, 10f));
            mBootHideBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                dismissBootOverlay();
            });
        }
        if (mBootCancelBtn != null) {
            mBootCancelBtn.setBackground(DragonUiUtils.makeRippleCard(
                    this, Color.argb(32, 239, 68, 68), Color.argb(120, 239, 68, 68), 10f));
            mBootCancelBtn.setOnClickListener(v -> {
                DragonUiUtils.hapticTap(v);
                dialogForceClose(MainActivity.this);
            });
        }

        mBootDismissed = false;
        mModErrorShown = false;
        mBootStartMs = SystemClock.elapsedRealtime();
        DragonLaunchProgress.setListener(this);
        mBootHandler.removeCallbacks(mBootTimerTick);
        mBootHandler.post(mBootTimerTick);
        startLogTailer();
    }

    private void startLogTailer() {
        stopLogTailer();
        mStopLogTail = false;
        mLogTailOffset = 0L;
        mLogTailThread = new Thread(() -> {
            File logFile = new File(Tools.DIR_GAME_HOME, "latestlog.txt");
            byte[] buf = new byte[4096];
            while (!mStopLogTail && !mBootDismissed && !mModErrorShown) {
                try {
                    if (logFile.isFile() && logFile.length() > mLogTailOffset) {
                        try (java.io.RandomAccessFile raf = new java.io.RandomAccessFile(logFile, "r")) {
                            long len = raf.length();
                            if (len < mLogTailOffset) mLogTailOffset = 0L;
                            raf.seek(mLogTailOffset);
                            int read;
                            while ((read = raf.read(buf)) > 0 && !mStopLogTail) {
                                String chunk = new String(buf, 0, read, java.nio.charset.StandardCharsets.UTF_8);
                                mLogTailOffset += read;
                                DragonLaunchProgress.inspectLogChunk(chunk);
                            }
                        }
                    }
                    Thread.sleep(400L);
                } catch (InterruptedException ie) {
                    break;
                } catch (Throwable ignored) {
                    try {
                        Thread.sleep(400L);
                    } catch (InterruptedException ie) {
                        break;
                    }
                }
            }
        }, "DragonLogTailer");
        mLogTailThread.setDaemon(true);
        mLogTailThread.start();
    }

    private void stopLogTailer() {
        mStopLogTail = true;
        if (mLogTailThread != null) {
            mLogTailThread.interrupt();
            mLogTailThread = null;
        }
    }

    @Override
    public void onModResolutionError(@NonNull java.util.List<String> missingModIds, @NonNull String rawSnippet) {
        runOnUiThread(() -> {
            if (mModErrorShown || isFinishing() || isDestroyed()) return;
            mModErrorShown = true;
            mBootHandler.removeCallbacks(mBootTimerTick);
            stopLogTailer();

            String missingLabel = missingModIds.isEmpty()
                    ? "Fabric API / Required Library"
                    : String.join("، ", missingModIds);

            AlertDialog.Builder b = new AlertDialog.Builder(this)
                    .setTitle(R.string.dragon_crash_missing_deps_title)
                    .setMessage(BiDiUtils.isolate(getString(R.string.dragon_crash_missing_deps_desc, BiDiUtils.ltr(missingLabel))))
                    .setCancelable(false)
                    .setNegativeButton(R.string.dragon_boot_cancel_btn, (d, w) -> {
                        dialogForceClose(MainActivity.this);
                    })
                    .setNeutralButton(R.string.dragon_boot_view_log_btn, (d, w) -> openLogOutput())
                    .setPositiveButton(R.string.dragon_crash_install_deps_restart_btn, (d, w) -> {
                        Toast.makeText(this, BiDiUtils.isolate(getString(
                                R.string.dragon_crash_installing_deps_now, BiDiUtils.ltr(missingLabel))),
                                Toast.LENGTH_LONG).show();
                        final java.util.List<String> targets = new java.util.ArrayList<>(missingModIds);
                        if (targets.isEmpty()) targets.add("fabric-api");
                        PojavApplication.sExecutorService.execute(() -> {
                            String mcVer = com.ahmaddragon.dragonlauncher.DragonInstanceManager.detectMcVersion(mBootVersionRaw);
                            String loader = com.ahmaddragon.dragonlauncher.DragonInstanceManager.detectLoader(mBootVersionRaw);
                            if ("vanilla".equals(loader)) loader = "fabric";
                            net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile prof =
                                    minecraftProfile != null ? minecraftProfile : LauncherProfiles.getCurrentProfile();
                            if (prof == null) return;
                            File modsDir = com.ahmaddragon.dragonlauncher.DragonInstanceManager.getContentDir(
                                    prof, com.ahmaddragon.dragonlauncher.ModStoreRepository.TYPE_MOD);
                            java.util.List<String> installed = com.ahmaddragon.dragonlauncher.ModDependencyResolver
                                    .installMissingByModIds(targets, mcVer, loader, modsDir);
                            runOnUiThread(() -> {
                                if (isDestroyed()) return;
                                Toast.makeText(MainActivity.this, BiDiUtils.isolate(getString(
                                        R.string.dragon_crash_deps_fixed_restarting, installed.size())),
                                        Toast.LENGTH_LONG).show();
                                Intent launcher = new Intent(MainActivity.this, LauncherActivity.class);
                                launcher.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TASK);
                                startActivity(launcher);
                                finish();
                                mBootHandler.postDelayed(() -> android.os.Process.killProcess(android.os.Process.myPid()), 450L);
                            });
                        });
                    });
            b.show();
        });
    }

    @Override
    public void onLaunchStageChanged(int stage, int jreMajor, String latestLogLine) {
        runOnUiThread(() -> {
            if (mBootDismissed || mModErrorShown || isDestroyed()) return;
            if (jreMajor > 0 && mBootVersionText != null) {
                mBootVersionText.setText(BiDiUtils.ltr("Minecraft " + mBootVersionRaw + " • JRE " + jreMajor));
            }
            if (latestLogLine != null && !latestLogLine.isEmpty() && mBootLogLineText != null) {
                mBootLogLineText.setText(latestLogLine);
            }
            switch (stage) {
                case DragonLaunchProgress.STAGE_INIT:
                    if (mBootProgressBar != null) mBootProgressBar.setProgress(15);
                    if (mBootStageText != null) mBootStageText.setText(BiDiUtils.isolate(getString(R.string.dragon_boot_stage_init)));
                    break;
                case DragonLaunchProgress.STAGE_JRE:
                    if (mBootProgressBar != null) mBootProgressBar.setProgress(35);
                    if (mBootStageText != null) {
                        String jreLabel = jreMajor > 0 ? ("JRE " + jreMajor) : "OpenJDK";
                        mBootStageText.setText(BiDiUtils.isolate(getString(R.string.dragon_boot_stage_jre_fmt, BiDiUtils.ltr(jreLabel))));
                    }
                    break;
                case DragonLaunchProgress.STAGE_GL:
                    if (mBootProgressBar != null) mBootProgressBar.setProgress(55);
                    if (mBootStageText != null) mBootStageText.setText(BiDiUtils.isolate(getString(R.string.dragon_boot_stage_gl)));
                    break;
                case DragonLaunchProgress.STAGE_MC:
                    if (mBootProgressBar != null) mBootProgressBar.setProgress(75);
                    if (mBootStageText != null) mBootStageText.setText(BiDiUtils.isolate(getString(R.string.dragon_boot_stage_mc)));
                    break;
                case DragonLaunchProgress.STAGE_ASSETS:
                    if (mBootProgressBar != null) mBootProgressBar.setProgress(92);
                    if (mBootStageText != null) mBootStageText.setText(BiDiUtils.isolate(getString(R.string.dragon_boot_stage_assets)));
                    break;
                case DragonLaunchProgress.STAGE_READY:
                    if (mBootProgressBar != null) mBootProgressBar.setProgress(100);
                    mBootHandler.postDelayed(this::dismissBootOverlay, 300L);
                    break;
            }
        });
    }

    private void dismissBootOverlay() {
        if (mBootDismissed) return;
        mBootDismissed = true;
        mBootHandler.removeCallbacks(mBootTimerTick);
        stopLogTailer();
        DragonLaunchProgress.clearListener();
        if (mBootOverlay != null && mBootOverlay.getVisibility() == View.VISIBLE) {
            mBootOverlay.animate()
                    .alpha(0f)
                    .setDuration(220L)
                    .withEndAction(() -> {
                        if (mBootOverlay != null) mBootOverlay.setVisibility(View.GONE);
                        if (mControlLayout != null) {
                            mControlLayout.setVisibility(View.VISIBLE);
                            mControlLayout.setAlpha(1f);
                            mControlLayout.bringToFront();
                            mControlLayout.ensureControlsVisible();
                        }
                        if (mDragonHud != null) mDragonHud.bringToFront();
                    })
                    .start();
        }
    }

    private void switchControlPresetInGame() {
        DragonControlsManager.showPresetPickerDialog(this, (presetId, layoutPath) -> {
            try {
                mControlLayout.loadLayout(DragonControlsManager.ensureValidLayoutFile(this, layoutPath));
                mControlLayout.ensureControlsVisible();
                mControlLayout.bringToFront();
                if (mDragonHud != null) mDragonHud.bringToFront();
                mDrawerPullButton.setVisibility(mControlLayout.hasMenuButton() ? View.GONE : View.VISIBLE);
            } catch (IOException e) {
                Tools.showError(this, e);
            }
        });
    }

    private void toggleDragonHud() {
        if (mDragonHud != null) {
            boolean shown = mDragonHud.toggle();
            Toast.makeText(this, shown ? R.string.dragon_hud_on : R.string.dragon_hud_off, Toast.LENGTH_SHORT).show();
        }
    }

    private void quickTrimMemoryInGame() {
        DragonLowEndEngine.requestManualRamTrim();
        Toast.makeText(this, BiDiUtils.isolate(getString(R.string.dragon_ram_cleaned_toast,
                DragonLowEndEngine.getRamSummary(this))), Toast.LENGTH_SHORT).show();
    }

    private void loadControls() {
        DragonControlsManager.unpackPresets(this);
        try {
            String path = (minecraftProfile != null && minecraftProfile.controlFile != null && !minecraftProfile.controlFile.trim().isEmpty())
                    ? Tools.CTRLMAP_PATH + "/" + minecraftProfile.controlFile.trim()
                    : LauncherPreferences.PREF_DEFAULTCTRL_PATH;
            String validPath = DragonControlsManager.ensureValidLayoutFile(this, path);
            mControlLayout.loadLayout(validPath);
            if (mControlLayout.getButtonChildren().isEmpty()) {
                mControlLayout.loadLayout(DragonControlsManager.createDefaultControlsLayout());
            }
        } catch (Throwable th) {
            Log.w("MainActivity", "Control load failed, using programmatic default layout", th);
            mControlLayout.loadLayout(DragonControlsManager.createDefaultControlsLayout());
        }
        mControlLayout.setVisibility(View.VISIBLE);
        mControlLayout.setAlpha(1.0f);
        mControlLayout.bringToFront();
        mDrawerPullButton.setVisibility(mControlLayout.hasMenuButton() ? View.GONE : View.VISIBLE);
        // Deterministic visibility (never toggleControlVisible which can flip OFF on re-attach!)
        mControlLayout.ensureControlsVisible();
        if (mDragonHud != null) mDragonHud.bringToFront();
    }

    @Override
    public void onAttachedToWindow() {
        super.onAttachedToWindow();
        LauncherPreferences.computeNotchSize(this);
        mControlLayout.post(() -> {
            if (mControlLayout.getWidth() > 0 && mControlLayout.getHeight() > 0) {
                Tools.getDisplayMetrics(this);
                loadControls();
            } else {
                mControlLayout.postDelayed(() -> {
                    Tools.getDisplayMetrics(this);
                    loadControls();
                }, 120L);
            }
        });
    }

    private void bindValues() {
        mControlLayout = findViewById(R.id.main_control_layout);
        minecraftGLView = findViewById(R.id.main_game_render_view);
        touchpad = findViewById(R.id.main_touchpad);
        drawerLayout = findViewById(R.id.main_drawer_options);
        navDrawer = findViewById(R.id.main_navigation_view);
        loggerView = findViewById(R.id.mainLoggerView);
        touchCharInput = findViewById(R.id.mainTouchCharInput);
        mDrawerPullButton = findViewById(R.id.drawer_button);
        mHotbarView = findViewById(R.id.hotbar_view);

        mBootOverlay = findViewById(R.id.dragon_boot_overlay);
        mBootCard = findViewById(R.id.dragon_boot_card);
        mBootVersionText = findViewById(R.id.dragon_boot_version);
        mBootStageText = findViewById(R.id.dragon_boot_stage);
        mBootTimerText = findViewById(R.id.dragon_boot_timer);
        mBootRamText = findViewById(R.id.dragon_boot_ram);
        mBootLogLineText = findViewById(R.id.dragon_boot_log_line);
        mBootLogBtn = findViewById(R.id.dragon_boot_log_btn);
        mBootHideBtn = findViewById(R.id.dragon_boot_hide_btn);
        mBootCancelBtn = findViewById(R.id.dragon_boot_cancel_btn);
        mBootProgressBar = findViewById(R.id.dragon_boot_progress);
    }

    @Override
    public void onResume() {
        super.onResume();
        if (PREF_ENABLE_GYRO) mGyroControl.enable();
        if (mDragonHud != null) mDragonHud.start();
        com.ahmaddragon.dragonlauncher.DragonPlaytimeTracker.startSession(minecraftProfile);
        CallbackBridge.nativeSetWindowAttrib(LwjglGlfwKeycode.GLFW_HOVERED, 1);
    }

    @Override
    protected void onPause() {
        com.ahmaddragon.dragonlauncher.DragonPlaytimeTracker.stopSession();
        mGyroControl.disable();
        if (mDragonHud != null) mDragonHud.stop();
        if (CallbackBridge.isGrabbing()) {
            sendKeyPress(LwjglGlfwKeycode.GLFW_KEY_ESCAPE);
        }
        if (mQuickSettingSideDialog != null) {
            mQuickSettingSideDialog.cancel();
        }
        CallbackBridge.nativeSetWindowAttrib(LwjglGlfwKeycode.GLFW_HOVERED, 0);
        super.onPause();
    }

    @Override
    protected void onStart() {
        super.onStart();
        CallbackBridge.nativeSetWindowAttrib(LwjglGlfwKeycode.GLFW_VISIBLE, 1);
    }

    @Override
    protected void onStop() {
        CallbackBridge.nativeSetWindowAttrib(LwjglGlfwKeycode.GLFW_VISIBLE, 0);
        super.onStop();
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        mBootHandler.removeCallbacks(mBootTimerTick);
        stopLogTailer();
        DragonLaunchProgress.clearListener();
        if (mDragonHud != null) mDragonHud.stop();
        CallbackBridge.removeGrabListener(touchpad);
        CallbackBridge.removeGrabListener(minecraftGLView);
        ContextExecutor.clearActivity();
    }

    @Override
    public void onConfigurationChanged(@NonNull Configuration newConfig) {
        super.onConfigurationChanged(newConfig);

        if (mGyroControl != null) mGyroControl.updateOrientation();
        mControlLayout.requestLayout();
        mControlLayout.post(() -> {
            minecraftGLView.refreshSize();
            Tools.updateWindowSize(this);
            mControlLayout.refreshControlButtonPositions();
        });
    }

    @Override
    protected void onPostResume() {
        super.onPostResume();
        if (minecraftGLView != null) {
            Tools.MAIN_HANDLER.postDelayed(() -> minecraftGLView.refreshSize(), 500);
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);

        if (requestCode == 1 && resultCode == Activity.RESULT_OK) {
            if (!Tools.checkStorageRoot(this)) return;
            LauncherPreferences.loadPreferences(getApplicationContext());
            try {
                mControlLayout.loadLayout(LauncherPreferences.PREF_DEFAULTCTRL_PATH);
                mControlLayout.ensureControlsVisible();
            } catch (IOException e) {
                e.printStackTrace();
            }
        }
    }

    private void runCraft(String versionId, JMinecraftVersionList.Version version) throws Throwable {
        if (Tools.LOCAL_RENDERER == null) {
            Tools.LOCAL_RENDERER = LauncherPreferences.PREF_RENDERER;
        }
        if (!Tools.checkRendererCompatible(this, Tools.LOCAL_RENDERER)) {
            Tools.RenderersList renderersList = Tools.getCompatibleRenderers(this);
            String firstCompatibleRenderer = renderersList.rendererIds.get(0);
            Log.w("runCraft", "Incompatible renderer " + Tools.LOCAL_RENDERER + " will be replaced with " + firstCompatibleRenderer);
            Tools.LOCAL_RENDERER = firstCompatibleRenderer;
            Tools.releaseRenderersCache();
        }
        MinecraftAccount minecraftAccount = PojavProfile.getCurrentProfileContent(this, null);
        Logger.appendToLog("--------- Starting game with DragonLauncher Engine!");
        Tools.printLauncherInfo(versionId, Tools.isValidString(minecraftProfile.javaArgs) ? minecraftProfile.javaArgs : LauncherPreferences.PREF_CUSTOM_JAVA_ARGS);
        JREUtils.redirectAndPrintJRELog();
        LauncherProfiles.load();
        int requiredJavaVersion = com.ahmaddragon.dragonlauncher.JreCompatibilityResolver
                .resolveRequiredJavaMajor(versionId, version);
        DragonLaunchProgress.notifyJreMajor(requiredJavaVersion);
        Tools.launchMinecraft(this, minecraftAccount, minecraftProfile, versionId, requiredJavaVersion);
        Tools.runOnUiThread(() -> {
            if (mServiceBinder != null) mServiceBinder.isActive = false;
        });
    }

    private void dialogSendCustomKey() {
        AlertDialog.Builder dialog = new AlertDialog.Builder(this);
        dialog.setTitle(R.string.control_customkey);
        dialog.setItems(EfficientAndroidLWJGLKeycode.generateKeyName(), (dInterface, position) -> EfficientAndroidLWJGLKeycode.execKeyIndex(position));
        dialog.show();
    }

    boolean isInEditor;

    private void openCustomControls() {
        if (ingameControlsEditorListener == null || ingameControlsEditorArrayAdapter == null) return;

        mControlLayout.setModifiable(true);
        navDrawer.setAdapter(ingameControlsEditorArrayAdapter);
        navDrawer.setOnItemClickListener(ingameControlsEditorListener);
        mDrawerPullButton.setVisibility(View.VISIBLE);
        isInEditor = true;
    }

    private void openLogOutput() {
        loggerView.setVisibility(View.VISIBLE);
    }

    private void openQuickSettings() {
        if (mQuickSettingSideDialog == null) {
            mQuickSettingSideDialog = new QuickSettingSideDialog(this, mControlLayout) {
                @Override
                public void onResolutionChanged() {
                    minecraftGLView.refreshSize();
                    mHotbarView.onResolutionChanged();
                }

                @Override
                public void onGyroStateChanged() {
                    mGyroControl.updateOrientation();
                    if (PREF_ENABLE_GYRO) {
                        mGyroControl.enable();
                    } else {
                        mGyroControl.disable();
                    }
                }
            };
        }
        mQuickSettingSideDialog.appear(true);
    }

    public static void toggleMouse(Context ctx) {
        if (CallbackBridge.isGrabbing()) return;

        Toast.makeText(ctx, touchpad.switchState()
                        ? R.string.control_mouseon : R.string.control_mouseoff,
                Toast.LENGTH_SHORT).show();
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (isInEditor) {
            if (event.getKeyCode() == KeyEvent.KEYCODE_BACK) {
                if (event.getAction() == KeyEvent.ACTION_DOWN) mControlLayout.askToExit(this);
                return true;
            }
            return super.dispatchKeyEvent(event);
        }
        boolean handleEvent;
        if (!(handleEvent = minecraftGLView.processKeyEvent(event))) {
            if (event.getKeyCode() == KeyEvent.KEYCODE_BACK && !touchCharInput.isEnabled()) {
                if (event.getAction() != KeyEvent.ACTION_UP) return true;
                sendKeyPress(LwjglGlfwKeycode.GLFW_KEY_ESCAPE);
                return true;
            }
        }
        return handleEvent;
    }

    public static void switchKeyboardState() {
        if (touchCharInput != null) touchCharInput.switchKeyboardState();
    }

    @Keep
    public static void openLink(String link) {
        Context ctx = touchpad.getContext();
        ((Activity) ctx).runOnUiThread(() -> {
            try {
                if (link.startsWith("file:")) {
                    int truncLength = 5;
                    if (link.startsWith("file://")) truncLength = 7;
                    String path = link.substring(truncLength);
                    Tools.openPath(ctx, new File(path), false);
                } else {
                    Intent intent = new Intent(Intent.ACTION_VIEW);
                    intent.setDataAndType(Uri.parse(link), "*/*");
                    ctx.startActivity(intent);
                }
            } catch (Throwable th) {
                Tools.showError(ctx, th);
            }
        });
    }

    @SuppressWarnings("unused")
    public static void openPath(String path) {
        Context ctx = touchpad.getContext();
        ((Activity) ctx).runOnUiThread(() -> {
            try {
                Tools.openPath(ctx, new File(path), false);
            } catch (Throwable th) {
                Tools.showError(ctx, th);
            }
        });
    }

    @Keep
    public static void querySystemClipboard() {
        Tools.runOnUiThread(() -> {
            ClipData clipData = GLOBAL_CLIPBOARD.getPrimaryClip();
            if (clipData == null) {
                AWTInputBridge.nativeClipboardReceived(null, null);
                return;
            }
            ClipData.Item firstClipItem = clipData.getItemAt(0);
            CharSequence clipItemText = firstClipItem.getText();
            if (clipItemText == null) {
                AWTInputBridge.nativeClipboardReceived(null, null);
                return;
            }
            AWTInputBridge.nativeClipboardReceived(clipItemText.toString(), "plain");
        });
    }

    @Keep
    public static void putClipboardData(String data, String mimeType) {
        Tools.runOnUiThread(() -> {
            ClipData clipData = null;
            switch (mimeType) {
                case "text/plain":
                    clipData = ClipData.newPlainText("AWT Paste", data);
                    break;
                case "text/html":
                    clipData = ClipData.newHtmlText("AWT Paste", data, data);
                    break;
            }
            if (clipData != null) GLOBAL_CLIPBOARD.setPrimaryClip(clipData);
        });
    }

    @Override
    public void onClickedMenu() {
        drawerLayout.openDrawer(navDrawer);
        navDrawer.requestLayout();
    }

    @Override
    public void exitEditor() {
        try {
            mControlLayout.loadLayout((CustomControls) null);
            mControlLayout.setModifiable(false);
            mControlLayout.loadLayout(
                    minecraftProfile.controlFile == null
                            ? LauncherPreferences.PREF_DEFAULTCTRL_PATH
                            : Tools.CTRLMAP_PATH + "/" + minecraftProfile.controlFile);
            mDrawerPullButton.setVisibility(mControlLayout.hasMenuButton() ? View.GONE : View.VISIBLE);
        } catch (IOException e) {
            Tools.showError(this, e);
        }

        navDrawer.setAdapter(gameActionArrayAdapter);
        navDrawer.setOnItemClickListener(gameActionClickListener);
        isInEditor = false;
    }

    @Override
    public void onServiceConnected(ComponentName name, IBinder service) {
        GameService.LocalBinder localBinder = (GameService.LocalBinder) service;
        mServiceBinder = localBinder;
        if (localBinder.isActive) {
            dismissBootOverlay();
        }
        minecraftGLView.start(localBinder.isActive, touchpad);
        localBinder.isActive = true;
    }

    @Override
    public void onServiceDisconnected(ComponentName name) {}

    @RequiresApi(api = Build.VERSION_CODES.O)
    private boolean checkCaptureDispatchConditions(MotionEvent event) {
        int eventSource = event.getSource();
        return (eventSource & InputDevice.SOURCE_MOUSE_RELATIVE) != 0 ||
                (eventSource & InputDevice.SOURCE_MOUSE) != 0;
    }

    @Override
    public boolean dispatchTrackballEvent(MotionEvent ev) {
        if (Tools.isAndroid8OrHigher() && checkCaptureDispatchConditions(ev)) {
            return minecraftGLView.dispatchCapturedPointerEvent(ev);
        } else {
            return super.dispatchTrackballEvent(ev);
        }
    }
}
