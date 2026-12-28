package net.kdt.pojavlaunch.lifecycle;

import static net.kdt.pojavlaunch.MainActivity.INTENT_MINECRAFT_VERSION;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;

import com.ahmaddragon.dragonlauncher.DragonLowEndEngine;

import net.kdt.pojavlaunch.MainActivity;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.progresskeeper.ProgressKeeper;
import net.kdt.pojavlaunch.tasks.AsyncMinecraftDownloader;
import net.kdt.pojavlaunch.utils.NotificationUtils;

public class ContextAwareDoneListener implements AsyncMinecraftDownloader.DoneListener, ContextExecutorTask {
    private final String mErrorString;
    private final String mNormalizedVersionid;

    public ContextAwareDoneListener(Context baseContext, String versionId) {
        this.mErrorString = baseContext.getString(R.string.mc_download_failed);
        this.mNormalizedVersionid = versionId;
    }

    private Intent createGameStartIntent(Context context) {
        // Ensure latest profile & preference values are flushed across :launcher -> :game boundary
        DragonLowEndEngine.ensureProfileConsistency(context);
        Intent mainIntent = new Intent(context, MainActivity.class);
        mainIntent.putExtra(INTENT_MINECRAFT_VERSION, mNormalizedVersionid);
        mainIntent.putExtra(MainActivity.EXTRA_SCALE_FACTOR, LauncherPreferences.PREF_SCALE_FACTOR);
        mainIntent.putExtra(MainActivity.EXTRA_RAM_ALLOCATION, LauncherPreferences.PREF_RAM_ALLOCATION);
        mainIntent.putExtra(MainActivity.EXTRA_RENDERER, LauncherPreferences.PREF_RENDERER);
        mainIntent.putExtra(MainActivity.EXTRA_CTRL_PATH, LauncherPreferences.PREF_DEFAULTCTRL_PATH);
        mainIntent.putExtra(MainActivity.EXTRA_PERF_PROFILE, DragonLowEndEngine.getCurrentProfile().id);
        mainIntent.addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP);
        return mainIntent;
    }

    @Override
    public void onDownloadDone() {
        ProgressKeeper.waitUntilDone(() -> ContextExecutor.execute(this));
    }

    @Override
    public void onDownloadFailed(Throwable throwable) {
        Tools.showErrorRemote(mErrorString, throwable);
    }

    @Override
    public void executeWithActivity(Activity activity) {
        try {
            // Pre-Launch Memory Purge: release launcher caches & run GC before handing RAM to :game JVM
            DragonLowEndEngine.purgeLauncherMemoryBeforeLaunch(activity);
            Intent gameStartIntent = createGameStartIntent(activity);
            activity.startActivity(gameStartIntent);
            activity.finish();
            android.os.Process.killProcess(android.os.Process.myPid());
        } catch (Throwable e) {
            Tools.showError(activity.getBaseContext(), e);
        }
    }

    @Override
    public void executeWithApplication(Context context) {
        Intent gameStartIntent = createGameStartIntent(context);
        NotificationUtils.sendBasicNotification(context,
                R.string.notif_download_finished,
                R.string.notif_download_finished_desc,
                gameStartIntent,
                NotificationUtils.PENDINGINTENT_CODE_GAME_START,
                NotificationUtils.NOTIFICATION_ID_GAME_START
        );
    }
}
