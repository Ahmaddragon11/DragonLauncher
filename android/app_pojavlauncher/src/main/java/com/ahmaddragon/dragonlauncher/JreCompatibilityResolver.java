package com.ahmaddragon.dragonlauncher;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import net.kdt.pojavlaunch.JMinecraftVersionList;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.multirt.MultiRTUtils;
import net.kdt.pojavlaunch.multirt.Runtime;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Automatic Minecraft <-> OpenJDK JRE compatibility matcher.
 *
 * Prevents launching modern modded profiles (e.g. Fabric 1.20.1) on JRE 8 by
 * resolving the exact semantic Minecraft version:
 *  - <= 1.16.5        -> JRE 8
 *  - 1.17 – 1.20.4    -> JRE 17
 *  - >= 1.20.5        -> JRE 21
 */
public final class JreCompatibilityResolver {
    private static final Pattern MC_SEMVER_PATTERN = Pattern.compile("(?:^|[^0-9])(1\\.(\\d+)(?:\\.(\\d+))?)(?:[^0-9]|$)");

    private JreCompatibilityResolver() {}

    public static final class ResolutionResult {
        public final int requiredJavaMajor;
        @Nullable public final String selectedRuntimeName;
        public final int selectedJavaMajor;
        public final boolean compatibleInstalled;
        public final boolean autoSwitched;

        public ResolutionResult(int requiredJavaMajor, @Nullable String selectedRuntimeName,
                                int selectedJavaMajor, boolean compatibleInstalled, boolean autoSwitched) {
            this.requiredJavaMajor = requiredJavaMajor;
            this.selectedRuntimeName = selectedRuntimeName;
            this.selectedJavaMajor = selectedJavaMajor;
            this.compatibleInstalled = compatibleInstalled;
            this.autoSwitched = autoSwitched;
        }

        @NonNull
        public String getDisplayLabel() {
            if (compatibleInstalled && selectedJavaMajor > 0) {
                return String.format(Locale.US, "JRE %d", selectedJavaMajor);
            }
            return String.format(Locale.US, "JRE %d", requiredJavaMajor);
        }
    }

    /**
     * Determines the mandatory minimum OpenJDK major version for a given Minecraft version string.
     */
    public static int requiredJavaForMcVersion(@Nullable String versionString) {
        if (versionString == null || versionString.trim().isEmpty()) return 8;
        String v = versionString.trim();
        Matcher m = MC_SEMVER_PATTERN.matcher(v);
        String bestMatch = null;
        int bestMinor = -1;
        int bestPatch = 0;
        while (m.find()) {
            try {
                int minor = Integer.parseInt(m.group(2));
                int patch = (m.group(3) != null) ? Integer.parseInt(m.group(3)) : 0;
                // Avoid confusing Fabric loader versions like 0.15.11 (which start with 0., already excluded by 1.)
                // Prefer actual MC minor versions (1..30)
                if (minor >= 1 && minor <= 40) {
                    bestMatch = m.group(1);
                    bestMinor = minor;
                    bestPatch = patch;
                }
            } catch (NumberFormatException ignored) {}
        }
        if (bestMatch == null || bestMinor < 0) return 8;

        if (bestMinor <= 16) return 8;
        if (bestMinor < 20) return 17;
        if (bestMinor == 20) {
            return bestPatch >= 5 ? 21 : 17;
        }
        return 21;
    }

    /**
     * Resolves required Java major version inspecting both Version metadata AND semantic MC version IDs
     * (crucial for Fabric/Quilt/Forge JSONs where javaVersion is inherited rather than declared at top level).
     */
    public static int resolveRequiredJavaMajor(@Nullable String versionId,
                                               @Nullable JMinecraftVersionList.Version versionInfo) {
        int byId = requiredJavaForMcVersion(versionId);
        int byInherits = (versionInfo != null) ? requiredJavaForMcVersion(versionInfo.inheritsFrom) : 8;
        int byMetaId = (versionInfo != null) ? requiredJavaForMcVersion(versionInfo.id) : 8;
        int semanticRequired = Math.max(byId, Math.max(byInherits, byMetaId));

        int metaJava = 8;
        if (versionInfo != null && versionInfo.javaVersion != null
                && versionInfo.javaVersion.majorVersion > 0
                && !"jre-legacy".equalsIgnoreCase(versionInfo.javaVersion.component)) {
            metaJava = versionInfo.javaVersion.majorVersion;
        }

        // For <= 1.16.5 require JRE 8 strictly; for 1.17+ use the higher of metadata and semantic requirement
        if (semanticRequired <= 8 && metaJava <= 8) return 8;
        return Math.max(semanticRequired, metaJava);
    }

    public static boolean isRuntimeCompatible(int runtimeMajor, int requiredMajor) {
        if (runtimeMajor <= 0) return false;
        if (requiredMajor <= 8) {
            return runtimeMajor == 8;
        }
        if (requiredMajor == 17) {
            // MC 1.17–1.20.4 runs cleanly on JRE 17 (prefer exact 17, allow 21 if 17 unavailable)
            return runtimeMajor >= 17;
        }
        return runtimeMajor >= requiredMajor;
    }

    /**
     * Checks the current runtime for the active profile and automatically switches to an installed
     * compatible OpenJDK JRE if mismatched (e.g., auto-switches Fabric 1.20.1 from JRE 8 to JRE 17).
     */
    @NonNull
    public static ResolutionResult resolveAndAutoSwitch(@Nullable MinecraftProfile profile,
                                                        @Nullable String versionId,
                                                        boolean persistSwitch) {
        int requiredMajor = requiredJavaForMcVersion(versionId);
        if (profile != null && versionId == null) {
            requiredMajor = requiredJavaForMcVersion(profile.lastVersionId);
        }

        String currentRtName = profile != null
                ? Tools.getSelectedRuntime(profile)
                : LauncherPreferences.PREF_DEFAULT_RUNTIME;
        Runtime currentRt = (currentRtName != null && !currentRtName.isEmpty())
                ? MultiRTUtils.read(currentRtName)
                : null;

        if (currentRt != null && currentRt.versionString != null
                && isRuntimeCompatible(currentRt.javaVersion, requiredMajor)) {
            // Prefer exact JRE 17 over 21 when JRE 17 is installed for 1.17-1.20.4
            if (requiredMajor == 17 && currentRt.javaVersion != 17) {
                String exact17 = DragonRuntimeDownloader.findInstalledRuntimeName(17);
                if (exact17 != null) {
                    applyRuntimeSwitch(profile, exact17, persistSwitch);
                    return new ResolutionResult(requiredMajor, exact17, 17, true, true);
                }
            }
            return new ResolutionResult(requiredMajor, currentRt.name, currentRt.javaVersion, true, false);
        }

        // Try finding an installed compatible JRE (exact match first)
        String installed = DragonRuntimeDownloader.findInstalledRuntimeName(requiredMajor);
        if (installed != null) {
            Runtime found = MultiRTUtils.read(installed);
            int major = (found != null && found.javaVersion > 0) ? found.javaVersion : requiredMajor;
            applyRuntimeSwitch(profile, installed, persistSwitch);
            return new ResolutionResult(requiredMajor, installed, major, true, true);
        }

        // Fallback: scan all installed runtimes for any compatible major (e.g. JRE 21 for MC 1.20.1)
        if (requiredMajor > 8) {
            try {
                List<Runtime> all = MultiRTUtils.getRuntimes();
                for (Runtime rt : all) {
                    if (rt.versionString != null && isRuntimeCompatible(rt.javaVersion, requiredMajor)) {
                        applyRuntimeSwitch(profile, rt.name, persistSwitch);
                        return new ResolutionResult(requiredMajor, rt.name, rt.javaVersion, true, true);
                    }
                }
            } catch (Throwable ignored) {}
        }

        return new ResolutionResult(requiredMajor, currentRtName,
                currentRt != null ? currentRt.javaVersion : 0, false, false);
    }

    private static void applyRuntimeSwitch(@Nullable MinecraftProfile profile,
                                           @NonNull String runtimeName,
                                           boolean persistSwitch) {
        if (!persistSwitch) return;
        try {
            if (profile != null) {
                profile.javaDir = Tools.LAUNCHERPROFILES_RTPREFIX + runtimeName;
                LauncherProfiles.write();
            }
        } catch (Throwable ignored) {}
    }
}
