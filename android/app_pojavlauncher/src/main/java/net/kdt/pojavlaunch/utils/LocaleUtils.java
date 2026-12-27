package net.kdt.pojavlaunch.utils;

import static net.kdt.pojavlaunch.prefs.LauncherPreferences.DEFAULT_PREF;
import static net.kdt.pojavlaunch.prefs.LauncherPreferences.PREF_FORCE_ENGLISH;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.res.Configuration;
import android.content.res.Resources;
import android.os.Build;
import android.os.LocaleList;

import androidx.preference.PreferenceManager;

import java.util.Locale;

public class LocaleUtils extends ContextWrapper {
    public static final String PREF_DRAGON_LANGUAGE = "dragon_language";

    public LocaleUtils(Context base) {
        super(base);
    }

    public static ContextWrapper setLocale(Context context) {
        if (DEFAULT_PREF == null) {
            DEFAULT_PREF = PreferenceManager.getDefaultSharedPreferences(context);
            PREF_FORCE_ENGLISH = DEFAULT_PREF.getBoolean("force_english", false);
        }

        String lang = DEFAULT_PREF.getString(PREF_DRAGON_LANGUAGE, "system");
        Locale targetLocale = null;
        if (PREF_FORCE_ENGLISH || "en".equals(lang)) {
            targetLocale = Locale.ENGLISH;
        } else if ("ar".equals(lang)) {
            targetLocale = new Locale("ar");
        }

        if (targetLocale != null) {
            Resources resources = context.getResources();
            Configuration configuration = new Configuration(resources.getConfiguration());

            configuration.setLocale(targetLocale);
            configuration.setLayoutDirection(targetLocale);
            Locale.setDefault(targetLocale);
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N) {
                LocaleList localeList = new LocaleList(targetLocale);
                LocaleList.setDefault(localeList);
                configuration.setLocales(localeList);
            }

            resources.updateConfiguration(configuration, resources.getDisplayMetrics());
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.N_MR1) {
                context = context.createConfigurationContext(configuration);
            }
        }

        return new LocaleUtils(context);
    }
}
