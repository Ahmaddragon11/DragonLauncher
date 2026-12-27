package net.kdt.pojavlaunch;

import static net.kdt.pojavlaunch.Architecture.archAsString;

import android.app.Activity;
import android.content.res.AssetManager;
import android.util.Log;

import com.ahmaddragon.dragonlauncher.DragonRuntimeDownloader;

import net.kdt.pojavlaunch.multirt.MultiRTUtils;
import net.kdt.pojavlaunch.multirt.Runtime;
import net.kdt.pojavlaunch.utils.MathUtils;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.IOException;
import java.util.Arrays;
import java.util.List;

/**
 * Resolves and ensures a real Android OpenJDK JRE (8, 17, 21, or 25) is installed
 * before launching Minecraft Java Edition. Checks bundled assets first, then
 * seamlessly downloads the exact architecture JRE via DragonRuntimeDownloader.
 */
public class NewJREUtil {
    private static boolean checkInternalRuntime(AssetManager assetManager, InternalRuntime internalRuntime) {
        String launcher_runtime_version;
        String installed_runtime_version = MultiRTUtils.readInternalRuntimeVersion(internalRuntime.name);
        try {
            launcher_runtime_version = Tools.read(assetManager.open(internalRuntime.path + "/version"));
        } catch (IOException exc) {
            return installed_runtime_version != null;
        }
        if (!launcher_runtime_version.equals(installed_runtime_version))
            return unpackInternalRuntime(assetManager, internalRuntime, launcher_runtime_version);
        else return true;
    }

    private static boolean unpackInternalRuntime(AssetManager assetManager, InternalRuntime internalRuntime, String version) {
        try {
            MultiRTUtils.installRuntimeNamedBinpack(
                    assetManager.open(internalRuntime.path + "/universal.tar.xz"),
                    assetManager.open(internalRuntime.path + "/bin-" + archAsString(Tools.DEVICE_ARCHITECTURE) + ".tar.xz"),
                    internalRuntime.name, version);
            MultiRTUtils.postPrepare(internalRuntime.name);
            return true;
        } catch (IOException e) {
            Log.e("NewJREAuto", "Internal JRE unpack failed", e);
            return false;
        }
    }

    private static InternalRuntime getInternalRuntime(Runtime runtime) {
        if (runtime == null || runtime.name == null) return null;
        for (InternalRuntime internalRuntime : InternalRuntime.values()) {
            if (internalRuntime.name.equals(runtime.name)) return internalRuntime;
        }
        return null;
    }

    private static InternalRuntime findBundledInternalRuntime(AssetManager assetManager, int targetVersion) {
        List<InternalRuntime> runtimeList = Arrays.asList(InternalRuntime.values());
        MathUtils.RankedValue<InternalRuntime> nearest =
                MathUtils.findNearestPositive(targetVersion, runtimeList, r -> r.majorVersion);
        if (nearest == null || nearest.value == null) return null;
        InternalRuntime candidate = nearest.value;
        // Verify this APK actually contains this bundled asset
        try {
            assetManager.open(candidate.path + "/version").close();
            return candidate;
        } catch (IOException e) {
            return null;
        }
    }

    /** @return true if a working compatible OpenJDK runtime is ready, false otherwise. */
    public static boolean installNewJreIfNeeded(Activity activity, JMinecraftVersionList.Version versionInfo) {
        int gameRequiredVersion = 8;
        if (versionInfo != null && versionInfo.javaVersion != null
                && !versionInfo.javaVersion.component.equalsIgnoreCase("jre-legacy")) {
            gameRequiredVersion = versionInfo.javaVersion.majorVersion;
        }

        LauncherProfiles.load();
        AssetManager assetManager = activity.getAssets();
        MinecraftProfile minecraftProfile = LauncherProfiles.getCurrentProfile();
        String profileRuntime = Tools.getSelectedRuntime(minecraftProfile);
        Runtime runtime = profileRuntime != null ? MultiRTUtils.read(profileRuntime) : null;

        // 1. Check if user's current selected runtime is already valid and compatible
        boolean selectedValid = runtime != null && runtime.versionString != null && (
                (gameRequiredVersion == 8 && runtime.javaVersion == 8) ||
                (gameRequiredVersion > 8 && runtime.javaVersion >= gameRequiredVersion)
        );
        if (selectedValid) {
            InternalRuntime internalRuntime = getInternalRuntime(runtime);
            if (internalRuntime != null) {
                return checkInternalRuntime(assetManager, internalRuntime);
            }
            return true;
        }

        // 2. Check if another already-installed runtime satisfies the version requirement
        String installedName = DragonRuntimeDownloader.findInstalledRuntimeName(gameRequiredVersion);
        if (installedName != null) {
            minecraftProfile.javaDir = Tools.LAUNCHERPROFILES_RTPREFIX + installedName;
            LauncherProfiles.write();
            return true;
        }

        // 3. Check if a compatible runtime is bundled inside this APK's assets
        InternalRuntime bundled = findBundledInternalRuntime(assetManager, gameRequiredVersion);
        if (bundled != null && (gameRequiredVersion > 8 || bundled.majorVersion == 8)) {
            if (checkInternalRuntime(assetManager, bundled)) {
                minecraftProfile.javaDir = Tools.LAUNCHERPROFILES_RTPREFIX + bundled.name;
                LauncherProfiles.write();
                return true;
            }
        }

        // 4. Automatically download and install the exact Android OpenJDK JRE for this CPU & MC version
        String downloadedRuntime = DragonRuntimeDownloader.downloadAndInstallSync(activity, gameRequiredVersion);
        if (downloadedRuntime != null) {
            minecraftProfile.javaDir = Tools.LAUNCHERPROFILES_RTPREFIX + downloadedRuntime;
            LauncherProfiles.write();
            return true;
        }

        showRuntimeFail(activity, gameRequiredVersion);
        return false;
    }

    private static void showRuntimeFail(Activity activity, int requiredMajor) {
        Tools.dialogOnUiThread(activity, activity.getString(R.string.global_error),
                activity.getString(R.string.multirt_nocompatiblert, requiredMajor));
    }

    private enum InternalRuntime {
        JRE_8(8, "Internal", "components/jre"),
        JRE_17(17, "Internal-17", "components/jre-new"),
        JRE_21(21, "Internal-21", "components/jre-21");
        public final int majorVersion;
        public final String name;
        public final String path;

        InternalRuntime(int majorVersion, String name, String path) {
            this.majorVersion = majorVersion;
            this.name = name;
            this.path = path;
        }
    }
}