package com.ahmaddragon.dragonlauncher;

import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.preference.PreferenceManager;

/**
 * Receives ACTION_MY_PACKAGE_REPLACED after an in-app GitHub APK update finishes installing
 * and flags the next launcher resume to display a clean post-update confirmation / restart notice.
 */
public class DragonPackageReplacedReceiver extends BroadcastReceiver {
    public static final String PREF_JUST_UPDATED_VERSION = "dragon_just_updated_version";

    @Override
    public void onReceive(Context context, Intent intent) {
        if (context == null || intent == null) return;
        if (!Intent.ACTION_MY_PACKAGE_REPLACED.equals(intent.getAction())) return;
        try {
            SharedPreferences prefs = PreferenceManager.getDefaultSharedPreferences(context.getApplicationContext());
            prefs.edit()
                    .putString(PREF_JUST_UPDATED_VERSION, net.kdt.pojavlaunch.BuildConfig.VERSION_NAME)
                    .apply();
            DragonStorageCleaner.purgeOldUpdateApks(context.getApplicationContext(), null);
        } catch (Throwable ignored) {}
    }
}
