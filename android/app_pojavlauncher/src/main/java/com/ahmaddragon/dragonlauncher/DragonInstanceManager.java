package com.ahmaddragon.dragonlauncher;

import android.content.Context;
import android.os.Build;
import android.system.Os;
import android.util.Log;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.UUID;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Manages Per-Instance Isolation for DragonLauncher Mobile v4.0.
 *
 * Every profile automatically receives an isolated gameDir under:
 *   <DIR_GAME_HOME>/instances/<instance_id>/
 * containing its own mods/, shaderpacks/, resourcepacks/, saves/, and config/.
 *
 * Also handles:
 *  - Optional shared worlds (saves symlinked to .minecraft/saves when enabled)
 *  - Optional non-destructive import of legacy mods from .minecraft/mods/
 *  - Fast content counts (mods, shaders, resourcepacks) and shader loader detection
 */
public final class DragonInstanceManager {
    private static final String TAG = "DragonInstanceManager";
    private static final Pattern MC_VER_PATTERN = Pattern.compile("(1\\.\\d+(?:\\.\\d+)?)");

    public static final String DIR_INSTANCES = "instances";
    public static final String SUBDIR_MODS = "mods";
    public static final String SUBDIR_SHADERS = "shaderpacks";
    public static final String SUBDIR_RESOURCEPACKS = "resourcepacks";
    public static final String SUBDIR_SAVES = "saves";
    public static final String SUBDIR_CONFIG = "config";

    private DragonInstanceManager() {}

    public static final class InstanceSummary {
        @NonNull public final String key;
        @NonNull public final MinecraftProfile profile;
        @NonNull public final String displayName;
        @NonNull public final String versionId;
        @NonNull public final String mcVersion;
        @NonNull public final String loader; // "fabric", "forge", "quilt", "neoforge", "optifine", "vanilla"
        @NonNull public final File gameDir;
        public final int modsCount;
        public final int shadersCount;
        public final int resourcePacksCount;

        public InstanceSummary(@NonNull String key, @NonNull MinecraftProfile profile,
                               @NonNull String displayName, @NonNull String versionId,
                               @NonNull String mcVersion, @NonNull String loader,
                               @NonNull File gameDir, int modsCount,
                               int shadersCount, int resourcePacksCount) {
            this.key = key;
            this.profile = profile;
            this.displayName = displayName;
            this.versionId = versionId;
            this.mcVersion = mcVersion;
            this.loader = loader;
            this.gameDir = gameDir;
            this.modsCount = modsCount;
            this.shadersCount = shadersCount;
            this.resourcePacksCount = resourcePacksCount;
        }
    }

    /**
     * Ensures every profile in launcher_profiles.json has an isolated gameDir and subdirectories.
     * Returns true if launcher_profiles.json was modified and should be saved.
     */
    public static boolean ensureAllInstancesIsolated() {
        if (Tools.DIR_GAME_HOME == null
                || LauncherProfiles.mainProfileJson == null
                || LauncherProfiles.mainProfileJson.profiles == null) {
            return false;
        }
        boolean modified = false;
        for (Map.Entry<String, MinecraftProfile> entry : LauncherProfiles.mainProfileJson.profiles.entrySet()) {
            if (ensureProfileIsolated(entry.getKey(), entry.getValue())) {
                modified = true;
            }
        }
        return modified;
    }

    /**
     * Isolates a single profile if it still points to the shared default .minecraft folder.
     * Preserves custom explicit paths (such as modpack custom_instances/ folders).
     */
    public static boolean ensureProfileIsolated(@NonNull String profileKey, @Nullable MinecraftProfile profile) {
        if (profile == null || Tools.DIR_GAME_HOME == null) return false;
        boolean modified = false;

        String rawDir = profile.gameDir != null ? profile.gameDir.trim() : "";
        boolean pointsToSharedRoot = rawDir.isEmpty()
                || ".".equals(rawDir)
                || "./".equals(rawDir)
                || ".minecraft".equals(rawDir)
                || "./.minecraft".equals(rawDir);

        if (pointsToSharedRoot) {
            String instId = sanitizeInstanceId(
                    (profile.instanceId != null && !profile.instanceId.trim().isEmpty())
                            ? profile.instanceId
                            : buildDeterministicId(profileKey, profile.name)
            );
            profile.instanceId = instId;
            profile.gameDir = "./" + DIR_INSTANCES + "/" + instId;
            modified = true;
        } else if (profile.instanceId == null || profile.instanceId.trim().isEmpty()) {
            profile.instanceId = sanitizeInstanceId(buildDeterministicId(profileKey, profile.name));
            modified = true;
        }

        File resolvedDir = resolveInstanceDir(profile);
        ensureInstanceSubdirs(resolvedDir, profile.shareSaves);
        return modified;
    }

    @NonNull
    public static File resolveInstanceDir(@NonNull MinecraftProfile profile) {
        if (Tools.DIR_GAME_HOME == null) {
            return new File(".");
        }
        if (profile.gameDir != null && !profile.gameDir.trim().isEmpty()) {
            String gd = profile.gameDir.trim();
            if (gd.startsWith(Tools.LAUNCHERPROFILES_RTPREFIX)) {
                return new File(gd.replace(Tools.LAUNCHERPROFILES_RTPREFIX, Tools.DIR_GAME_HOME + "/"));
            }
            File direct = new File(gd);
            if (direct.isAbsolute()) return direct;
            return new File(Tools.DIR_GAME_HOME, gd);
        }
        String instId = sanitizeInstanceId(
                (profile.instanceId != null && !profile.instanceId.trim().isEmpty())
                        ? profile.instanceId
                        : "default_instance"
        );
        return new File(Tools.DIR_GAME_HOME, DIR_INSTANCES + "/" + instId);
    }

    public static void ensureInstanceSubdirs(@NonNull File instanceDir, boolean shareSaves) {
        try {
            if (!instanceDir.exists()) instanceDir.mkdirs();
            String[] dirs = new String[]{SUBDIR_MODS, SUBDIR_SHADERS, SUBDIR_RESOURCEPACKS, SUBDIR_CONFIG};
            for (String sub : dirs) {
                File f = new File(instanceDir, sub);
                if (!f.exists()) f.mkdirs();
            }
            applySharedSavesSetting(instanceDir, shareSaves);
        } catch (Throwable t) {
            Log.w(TAG, "Failed preparing instance dirs for " + instanceDir.getAbsolutePath(), t);
        }
    }

    public static void applySharedSavesSetting(@NonNull File instanceDir, boolean shareSaves) {
        File savesDir = new File(instanceDir, SUBDIR_SAVES);
        if (!shareSaves || Tools.DIR_GAME_NEW == null) {
            if (isSymlink(savesDir)) {
                savesDir.delete();
            }
            if (!savesDir.exists()) savesDir.mkdirs();
            return;
        }
        File sharedRootSaves = new File(Tools.DIR_GAME_NEW, SUBDIR_SAVES);
        if (!sharedRootSaves.exists()) sharedRootSaves.mkdirs();
        if (isSymlink(savesDir)) return;
        if (savesDir.exists()) {
            File[] existing = savesDir.listFiles();
            if (existing != null && existing.length > 0) {
                // Never delete non-empty local saves; keep local folder intact to prevent data loss.
                return;
            }
            savesDir.delete();
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
            try {
                Os.symlink(sharedRootSaves.getAbsolutePath(), savesDir.getAbsolutePath());
                return;
            } catch (Throwable t) {
                Log.w(TAG, "Symlink unavailable on this filesystem, keeping local saves dir", t);
            }
        }
        if (!savesDir.exists()) savesDir.mkdirs();
    }

    private static boolean isSymlink(@NonNull File file) {
        try {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
                return !file.getCanonicalPath().equals(file.getAbsolutePath());
            }
        } catch (IOException ignored) {}
        return false;
    }

    /**
     * Generates a fresh isolated instance folder path for duplicated/new profiles.
     */
    @NonNull
    public static String createNewIsolatedGameDir(@NonNull String profileKey, @Nullable String name) {
        String id = sanitizeInstanceId(buildDeterministicId(profileKey, name));
        if (Tools.DIR_GAME_HOME != null) {
            ensureInstanceSubdirs(new File(Tools.DIR_GAME_HOME, DIR_INSTANCES + "/" + id), false);
        }
        return "./" + DIR_INSTANCES + "/" + id;
    }

    @NonNull
    public static File getContentDir(@NonNull MinecraftProfile profile, @NonNull String contentType) {
        File gameDir = resolveInstanceDir(profile);
        String sub;
        if (ModStoreRepository.TYPE_SHADER.equals(contentType)) sub = SUBDIR_SHADERS;
        else if (ModStoreRepository.TYPE_RESOURCEPACK.equals(contentType)) sub = SUBDIR_RESOURCEPACKS;
        else sub = SUBDIR_MODS;
        File dir = new File(gameDir, sub);
        if (!dir.exists()) dir.mkdirs();
        return dir;
    }

    public static int countLegacyMods() {
        if (Tools.DIR_GAME_NEW == null) return 0;
        return countModsInDir(new File(Tools.DIR_GAME_NEW, SUBDIR_MODS));
    }

    /**
     * Non-destructively copies legacy .jar/.jar.disabled mods from .minecraft/mods into the target instance.
     * Skips files that already exist with the same name.
     */
    public static int importLegacyMods(@NonNull MinecraftProfile targetProfile) {
        if (Tools.DIR_GAME_NEW == null) return 0;
        File legacyModsDir = new File(Tools.DIR_GAME_NEW, SUBDIR_MODS);
        if (!legacyModsDir.isDirectory()) return 0;
        File[] files = legacyModsDir.listFiles();
        if (files == null || files.length == 0) return 0;

        File destModsDir = getContentDir(targetProfile, ModStoreRepository.TYPE_MOD);
        int copied = 0;
        for (File src : files) {
            if (!src.isFile()) continue;
            String lower = src.getName().toLowerCase(Locale.US);
            if (!lower.endsWith(".jar") && !lower.endsWith(".jar.disabled")) continue;
            File dst = new File(destModsDir, src.getName());
            if (dst.exists()) continue;
            if (copyFileSafe(src, dst)) copied++;
        }
        return copied;
    }

    public static int countModsInDir(@Nullable File dir) {
        return countMatchingFiles(dir, ".jar");
    }

    public static int countPacksInDir(@Nullable File dir) {
        return countMatchingFiles(dir, ".zip");
    }

    private static int countMatchingFiles(@Nullable File dir, @NonNull String baseExt) {
        if (dir == null || !dir.isDirectory()) return 0;
        File[] files = dir.listFiles();
        if (files == null) return 0;
        int count = 0;
        String disabledExt = baseExt + ".disabled";
        for (File f : files) {
            if (!f.isFile()) continue;
            String n = f.getName().toLowerCase(Locale.US);
            if (n.endsWith(baseExt) || n.endsWith(disabledExt)) count++;
        }
        return count;
    }

    /**
     * Checks whether the target instance can load shaderpacks (OptiFine, Iris, or Oculus installed).
     */
    public static boolean hasShaderLoader(@NonNull MinecraftProfile profile) {
        String verId = profile.lastVersionId != null ? profile.lastVersionId.toLowerCase(Locale.US) : "";
        if (verId.contains("optifine")) return true;
        File modsDir = getContentDir(profile, ModStoreRepository.TYPE_MOD);
        File[] files = modsDir.listFiles();
        if (files == null) return false;
        for (File f : files) {
            if (!f.isFile()) continue;
            String n = f.getName().toLowerCase(Locale.US);
            if (n.endsWith(".jar") && (n.contains("iris") || n.contains("oculus") || n.contains("optifine"))) {
                return true;
            }
        }
        return false;
    }

    @NonNull
    public static String detectLoader(@Nullable String versionId) {
        if (versionId == null) return "vanilla";
        String lower = versionId.toLowerCase(Locale.US);
        if (lower.contains("fabric")) return "fabric";
        if (lower.contains("quilt")) return "quilt";
        if (lower.contains("neoforge")) return "neoforge";
        if (lower.contains("forge")) return "forge";
        if (lower.contains("optifine")) return "optifine";
        return "vanilla";
    }

    @NonNull
    public static String detectLoaderDisplay(@Nullable String versionId) {
        String l = detectLoader(versionId);
        switch (l) {
            case "fabric": return "Fabric";
            case "quilt": return "Quilt";
            case "neoforge": return "NeoForge";
            case "forge": return "Forge";
            case "optifine": return "OptiFine";
            default: return "Vanilla";
        }
    }

    @NonNull
    public static String detectMcVersion(@Nullable String versionId) {
        if (versionId == null || versionId.trim().isEmpty()) return "1.16.5";
        Matcher m = MC_VER_PATTERN.matcher(versionId);
        return m.find() ? m.group(1) : versionId;
    }

    @NonNull
    public static List<InstanceSummary> listInstanceSummaries() {
        LauncherProfiles.load();
        if (LauncherProfiles.mainProfileJson == null || LauncherProfiles.mainProfileJson.profiles == null) {
            return Collections.emptyList();
        }
        List<InstanceSummary> list = new ArrayList<>();
        for (Map.Entry<String, MinecraftProfile> entry : LauncherProfiles.mainProfileJson.profiles.entrySet()) {
            String key = entry.getKey();
            MinecraftProfile p = entry.getValue();
            if (p == null) continue;
            File gameDir = resolveInstanceDir(p);
            String verId = p.lastVersionId != null ? p.lastVersionId : "1.16.5";
            String name = (p.name != null && !p.name.trim().isEmpty()) ? p.name.trim() : verId;
            list.add(new InstanceSummary(
                    key,
                    p,
                    name,
                    verId,
                    detectMcVersion(verId),
                    detectLoader(verId),
                    gameDir,
                    countModsInDir(new File(gameDir, SUBDIR_MODS)),
                    countPacksInDir(new File(gameDir, SUBDIR_SHADERS)),
                    countPacksInDir(new File(gameDir, SUBDIR_RESOURCEPACKS))
            ));
        }
        String currentKey = LauncherPreferences.DEFAULT_PREF != null
                ? LauncherPreferences.DEFAULT_PREF.getString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, "")
                : "";
        Collections.sort(list, (a, b) -> {
            if (a.key.equals(currentKey)) return -1;
            if (b.key.equals(currentKey)) return 1;
            return a.displayName.compareToIgnoreCase(b.displayName);
        });
        return list;
    }

    @NonNull
    public static String getCurrentProfileKey() {
        if (LauncherPreferences.DEFAULT_PREF == null) return "";
        return LauncherPreferences.DEFAULT_PREF.getString(LauncherPreferences.PREF_KEY_CURRENT_PROFILE, "");
    }

    @NonNull
    private static String buildDeterministicId(@Nullable String profileKey, @Nullable String name) {
        String keyPart = (profileKey != null && !profileKey.isEmpty())
                ? profileKey.replace("-", "").substring(0, Math.min(8, profileKey.replace("-", "").length()))
                : UUID.randomUUID().toString().replace("-", "").substring(0, 8);
        String nameSlug = "";
        if (name != null) {
            nameSlug = name.toLowerCase(Locale.US)
                    .replaceAll("[^a-z0-9]+", "_")
                    .replaceAll("^_+|_+$", "");
            if (nameSlug.length() > 24) nameSlug = nameSlug.substring(0, 24);
        }
        return nameSlug.isEmpty() ? ("inst_" + keyPart) : (nameSlug + "_" + keyPart);
    }

    @NonNull
    public static String sanitizeInstanceId(@NonNull String raw) {
        String clean = raw.toLowerCase(Locale.US)
                .replaceAll("[^a-z0-9_\\-]", "_")
                .replaceAll("_+", "_")
                .replaceAll("^_+|_+$", "");
        return clean.isEmpty() ? "default_instance" : clean;
    }

    private static boolean copyFileSafe(@NonNull File src, @NonNull File dst) {
        try (InputStream in = new FileInputStream(src);
             OutputStream out = new FileOutputStream(dst)) {
            byte[] buf = new byte[16384];
            int n;
            while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
            return true;
        } catch (IOException e) {
            Log.w(TAG, "Failed copying legacy mod " + src.getName(), e);
            return false;
        }
    }
}
