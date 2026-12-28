package net.kdt.pojavlaunch.profiles;

import android.graphics.Color;
import android.graphics.drawable.Drawable;
import android.text.TextUtils;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.BaseAdapter;

import androidx.core.graphics.ColorUtils;

import com.ahmaddragon.dragonlauncher.BiDiUtils;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import fr.spse.extended_view.ExtendedTextView;

/**
 * Adapter for listing launcher profiles cleanly in a Spinner without dangling dashes or clipped text.
 */
public class ProfileAdapter extends BaseAdapter {
    private Map<String, MinecraftProfile> mProfiles;
    private final MinecraftProfile dummy = new MinecraftProfile();
    private List<String> mProfileList;
    private ProfileAdapterExtra[] mExtraEntires;

    public ProfileAdapter(ProfileAdapterExtra[] extraEntries) {
        reloadProfiles(extraEntries);
    }

    @Override
    public int getCount() {
        return mProfileList.size() + mExtraEntires.length;
    }

    @Override
    public Object getItem(int position) {
        int profileListSize = mProfileList.size();
        int extraPosition = position - profileListSize;
        if (position >= 0 && position < profileListSize) {
            String profileName = mProfileList.get(position);
            if (mProfiles.containsKey(profileName)) return profileName;
        } else if (extraPosition >= 0 && extraPosition < mExtraEntires.length) {
            return mExtraEntires[extraPosition];
        }
        return null;
    }

    public MinecraftProfile getProfileObject(String key) {
        if (key == null || mProfiles == null) return null;
        return mProfiles.get(key);
    }

    public int resolveProfileIndex(String name) {
        return mProfileList.indexOf(name);
    }

    @Override
    public long getItemId(int position) {
        return position;
    }

    @Override
    public void notifyDataSetChanged() {
        mProfiles = new HashMap<>(LauncherProfiles.mainProfileJson.profiles);
        mProfileList = new ArrayList<>(Arrays.asList(mProfiles.keySet().toArray(new String[0])));
        super.notifyDataSetChanged();
    }

    @Override
    public View getView(int position, View convertView, ViewGroup parent) {
        View v = convertView;
        if (v == null) {
            v = LayoutInflater.from(parent.getContext()).inflate(R.layout.item_version_profile_layout, parent, false);
        }
        setView(v, getItem(position), true);
        return v;
    }

    public void setViewProfile(View v, String nm, boolean displaySelection) {
        ExtendedTextView extendedTextView = (ExtendedTextView) v;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();

        MinecraftProfile minecraftProfile = mProfiles.get(nm);
        if (minecraftProfile == null) minecraftProfile = dummy;
        Drawable cachedIcon = ProfileIconCache.fetchIcon(v.getResources(), nm, minecraftProfile.icon);
        extendedTextView.setCompoundDrawablesRelative(cachedIcon, null, extendedTextView.getCompoundsDrawables()[2], null);
        extendedTextView.setMaxLines(1);
        extendedTextView.setEllipsize(TextUtils.TruncateAt.END);
        extendedTextView.setTextColor(p.textPrimary);

        String profileName = (Tools.isValidString(minecraftProfile.name) && !"New".equalsIgnoreCase(minecraftProfile.name))
                ? minecraftProfile.name.trim() : null;
        String versionName = minecraftProfile.lastVersionId != null ? minecraftProfile.lastVersionId.trim() : null;

        if (MinecraftProfile.LATEST_RELEASE.equalsIgnoreCase(versionName)) {
            versionName = v.getContext().getString(R.string.profiles_latest_release);
        } else if (MinecraftProfile.LATEST_SNAPSHOT.equalsIgnoreCase(versionName)) {
            versionName = v.getContext().getString(R.string.profiles_latest_snapshot);
        }

        // Clean single-line title: avoid repeating version if already part of the name, no dangling dashes
        String displayTitle;
        if (profileName != null && !profileName.isEmpty()) {
            if (!displaySelection) {
                // Main selector shows crisp 1-line name; loader/version live in clean chips below
                if (versionName != null && !versionName.isEmpty() && !profileName.contains(versionName)
                        && profileName.length() + versionName.length() <= 24) {
                    displayTitle = profileName + " " + BiDiUtils.ltr(versionName);
                } else {
                    displayTitle = BiDiUtils.isolate(profileName);
                }
            } else {
                if (versionName != null && !versionName.isEmpty() && !profileName.contains(versionName)) {
                    displayTitle = BiDiUtils.isolate(profileName) + " • " + BiDiUtils.ltr(versionName);
                } else {
                    displayTitle = BiDiUtils.isolate(profileName);
                }
            }
        } else if (versionName != null && !versionName.isEmpty()) {
            displayTitle = BiDiUtils.ltr(versionName);
        } else {
            displayTitle = v.getContext().getString(R.string.unnamed);
        }

        extendedTextView.setText(displayTitle);

        if (displaySelection) {
            String selectedProfile = LauncherPreferences.DEFAULT_PREF.getString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, "");
            boolean isSelected = selectedProfile.equals(nm);
            extendedTextView.setBackgroundColor(isSelected ? p.accentContainer : Color.TRANSPARENT);
            extendedTextView.setTextColor(isSelected ? p.accent : p.textPrimary);
        } else {
            extendedTextView.setBackgroundColor(Color.TRANSPARENT);
        }
    }

    public void setViewExtra(View v, ProfileAdapterExtra extra) {
        ExtendedTextView extendedTextView = (ExtendedTextView) v;
        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        extendedTextView.setCompoundDrawablesRelative(extra.icon, null, extendedTextView.getCompoundsDrawables()[2], null);
        extendedTextView.setText(extra.name);
        extendedTextView.setTextColor(p.accent);
        extendedTextView.setBackgroundColor(Color.TRANSPARENT);
    }

    public void setView(View v, Object object, boolean displaySelection) {
        if (object instanceof String) {
            setViewProfile(v, (String) object, displaySelection);
        } else if (object instanceof ProfileAdapterExtra) {
            setViewExtra(v, (ProfileAdapterExtra) object);
        }
    }

    public void reloadProfiles() {
        LauncherProfiles.load();
        mProfiles = new HashMap<>(LauncherProfiles.mainProfileJson.profiles);
        mProfileList = new ArrayList<>(Arrays.asList(mProfiles.keySet().toArray(new String[0])));
        notifyDataSetChanged();
    }

    public void reloadProfiles(ProfileAdapterExtra[] extraEntries) {
        if (extraEntries == null) mExtraEntires = new ProfileAdapterExtra[0];
        else mExtraEntires = extraEntries;
        this.reloadProfiles();
    }
}
