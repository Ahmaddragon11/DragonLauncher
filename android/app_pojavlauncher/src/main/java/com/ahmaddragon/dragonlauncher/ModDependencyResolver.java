package com.ahmaddragon.dragonlauncher;

import android.util.Log;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.io.File;
import java.io.IOException;
import java.net.URLEncoder;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;

/**
 * Recursive Automatic Dependency Resolver for DragonLauncher Mobile v4.0.
 *
 * - Supports Modrinth (dependency_type == "required") & CurseForge (relationType == 3)
 * - Resolves up to depth 3 with HashSet cycle detection
 * - Skips already-installed libraries in the target instance's isolated mods/ directory
 * - Reports human-readable installed dependency names via ProgressCallback
 * - Provides installMissingByModIds() for the Live Crash Doctor instant-fix flow!
 */
public final class ModDependencyResolver {
    private static final String TAG = "ModDependencyResolver";
    private static final int MAX_DEPTH = 3;

    private static final Map<String, String> MOD_ID_TO_SLUG = new HashMap<>();
    static {
        MOD_ID_TO_SLUG.put("fabric", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-api", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-api-base", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-lifecycle-events-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-networking-api-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-resource-loader-v0", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-rendering-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-key-binding-api-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-command-api-v2", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-screen-api-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-events-interaction-v0", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-entity-events-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-biome-api-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-item-api-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("fabric-data-attachment-api-v1", "fabric-api");
        MOD_ID_TO_SLUG.put("cloth-config", "cloth-config");
        MOD_ID_TO_SLUG.put("cloth-config2", "cloth-config");
        MOD_ID_TO_SLUG.put("architectury", "architectury-api");
        MOD_ID_TO_SLUG.put("architectury-api", "architectury-api");
        MOD_ID_TO_SLUG.put("yet_another_config_lib_v3", "yacl");
        MOD_ID_TO_SLUG.put("yet_another_config_lib", "yacl");
        MOD_ID_TO_SLUG.put("yacl", "yacl");
        MOD_ID_TO_SLUG.put("geckolib", "geckolib");
        MOD_ID_TO_SLUG.put("geckolib3", "geckolib");
        MOD_ID_TO_SLUG.put("cardinal-components-base", "cardinal-components-api");
        MOD_ID_TO_SLUG.put("cardinal-components-entity", "cardinal-components-api");
        MOD_ID_TO_SLUG.put("fabric-language-kotlin", "fabric-language-kotlin");
        MOD_ID_TO_SLUG.put("forgeconfigapiport", "forge-config-api-port");
        MOD_ID_TO_SLUG.put("indium", "indium");
        MOD_ID_TO_SLUG.put("sodium", "sodium");
        MOD_ID_TO_SLUG.put("lithium", "lithium");
        MOD_ID_TO_SLUG.put("ferritecore", "ferrite-core");
        MOD_ID_TO_SLUG.put("iris", "iris");
        MOD_ID_TO_SLUG.put("modmenu", "modmenu");
        MOD_ID_TO_SLUG.put("midnightlib", "midnightlib");
        MOD_ID_TO_SLUG.put("owo", "owo-lib");
        MOD_ID_TO_SLUG.put("owo-lib", "owo-lib");
        MOD_ID_TO_SLUG.put("trinkets", "trinkets");
        MOD_ID_TO_SLUG.put("curios", "curios");
        MOD_ID_TO_SLUG.put("entity_texture_features", "entitytexturefeatures");
        MOD_ID_TO_SLUG.put("creativecore", "creativecore");
        MOD_ID_TO_SLUG.put("collective", "collective");
        MOD_ID_TO_SLUG.put("balm", "balm");
        MOD_ID_TO_SLUG.put("bookshelf", "bookshelf-lib");
        MOD_ID_TO_SLUG.put("puzzle", "puzzle");
        MOD_ID_TO_SLUG.put("placeholder-api", "placeholder-api");
        MOD_ID_TO_SLUG.put("polymer-core", "polymer");
        MOD_ID_TO_SLUG.put("azurelib", "azurelib");
        MOD_ID_TO_SLUG.put("smartbrainlib", "smartbrainlib");
        MOD_ID_TO_SLUG.put("kotlinforforge", "kotlin-for-forge");
        MOD_ID_TO_SLUG.put("citadel", "citadel");
        MOD_ID_TO_SLUG.put("iceandfire", "ice-and-fire-dragons");
        MOD_ID_TO_SLUG.put("patchouli", "patchouli");
        MOD_ID_TO_SLUG.put("moonlight", "moonlight");
        MOD_ID_TO_SLUG.put("blueprint", "blueprint");
        MOD_ID_TO_SLUG.put("botarium", "botarium");
        MOD_ID_TO_SLUG.put("resourcefulconfig", "resourceful-config");
        MOD_ID_TO_SLUG.put("resourcefullib", "resourceful-lib");
        MOD_ID_TO_SLUG.put("fzzy_config", "fzzy-config");
        MOD_ID_TO_SLUG.put("konkrete", "konkrete");
        MOD_ID_TO_SLUG.put("melody", "melody");
        MOD_ID_TO_SLUG.put("qsl", "qsl");
        MOD_ID_TO_SLUG.put("quilted_fabric_api", "qsl");
        MOD_ID_TO_SLUG.put("fapi", "fabric-api");
    }

    public interface ProgressCallback {
        void onDependencyStatus(@NonNull String primaryName, int depsInstalled, @NonNull List<String> depNames);
    }

    public static final class ResolutionSummary {
        @NonNull public final String primaryFileName;
        @NonNull public final List<String> installedDependencyNames;

        public ResolutionSummary(@NonNull String primaryFileName, @NonNull List<String> installedDependencyNames) {
            this.primaryFileName = primaryFileName;
            this.installedDependencyNames = installedDependencyNames;
        }
    }

    private ModDependencyResolver() {}

    /**
     * Recursively resolves & installs required Modrinth dependencies (depth <= 3)
     * skipping any project/file already present in the instance's mods directory.
     */
    @NonNull
    public static ResolutionSummary installModrinthRecursive(
            @NonNull String primaryProjectId,
            @NonNull String primaryDisplayTitle,
            @Nullable JsonObject preselectedVersionObj,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File targetDir,
            boolean resolveDeps,
            @Nullable ProgressCallback callback
    ) throws IOException {
        if (!targetDir.exists()) targetDir.mkdirs();
        Set<String> visited = new HashSet<>();
        Set<String> existingFilesLower = snapshotLowerFilenames(targetDir);
        List<String> installedDeps = new ArrayList<>();

        visited.add(primaryProjectId.toLowerCase(Locale.US));
        JsonObject primaryVer = preselectedVersionObj != null
                ? preselectedVersionObj
                : ModStoreRepository.resolveModrinthBestVersion(primaryProjectId, mcVersion, loader);
        if (primaryVer == null) {
            throw new IOException("No compatible Modrinth file found");
        }

        String primaryFile = ModStoreRepository.downloadModrinthVersionFile(primaryVer, targetDir);
        existingFilesLower.add(primaryFile.toLowerCase(Locale.US));

        if (resolveDeps) {
            resolveModrinthDepsRecursive(primaryDisplayTitle, primaryVer, mcVersion, loader,
                    targetDir, 1, visited, existingFilesLower, installedDeps, callback);
        }
        return new ResolutionSummary(primaryFile, installedDeps);
    }

    private static void resolveModrinthDepsRecursive(
            @NonNull String primaryDisplayTitle,
            @NonNull JsonObject versionObj,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File modsDir,
            int depth,
            @NonNull Set<String> visited,
            @NonNull Set<String> existingFilesLower,
            @NonNull List<String> installedDeps,
            @Nullable ProgressCallback callback
    ) {
        if (depth > MAX_DEPTH) return;
        if (!versionObj.has("dependencies") || !versionObj.get("dependencies").isJsonArray()) return;

        JsonArray deps = versionObj.getAsJsonArray("dependencies");
        for (JsonElement el : deps) {
            if (!el.isJsonObject()) continue;
            JsonObject dep = el.getAsJsonObject();
            String depType = getStr(dep, "dependency_type", "");
            if (!"required".equalsIgnoreCase(depType)) continue;

            String depProjectId = getStr(dep, "project_id", "");
            if (depProjectId.isEmpty()) continue;
            String key = depProjectId.toLowerCase(Locale.US);
            if (visited.contains(key)) continue;
            visited.add(key);

            try {
                String friendlyTitle = fetchModrinthProjectTitle(depProjectId);
                String slugHint = friendlyTitle != null ? normalizeToken(friendlyTitle) : normalizeToken(depProjectId);
                if (isAlreadyInstalled(existingFilesLower, slugHint, depProjectId)) {
                    continue;
                }

                JsonObject depVer = ModStoreRepository.resolveModrinthBestVersion(depProjectId, mcVersion, loader);
                if (depVer == null) continue;

                String depFile = ModStoreRepository.downloadModrinthVersionFile(depVer, modsDir);
                existingFilesLower.add(depFile.toLowerCase(Locale.US));
                String display = (friendlyTitle != null && !friendlyTitle.isEmpty()) ? friendlyTitle : depFile;
                installedDeps.add(display);

                if (callback != null) {
                    callback.onDependencyStatus(primaryDisplayTitle, installedDeps.size(), new ArrayList<>(installedDeps));
                }

                resolveModrinthDepsRecursive(primaryDisplayTitle, depVer, mcVersion, loader,
                        modsDir, depth + 1, visited, existingFilesLower, installedDeps, callback);
            } catch (Throwable t) {
                Log.w(TAG, "Skipped Modrinth required dep " + depProjectId + " at depth " + depth, t);
            }
        }
    }

    /**
     * Recursively resolves & installs required CurseForge dependencies (relationType == 3, depth <= 3).
     */
    @NonNull
    public static ResolutionSummary installCurseForgeRecursive(
            int primaryModId,
            @NonNull String primaryDisplayTitle,
            @Nullable JsonObject preselectedFileObj,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File targetDir,
            boolean resolveDeps,
            @Nullable ProgressCallback callback
    ) throws IOException {
        String apiKey = ApiConfig.getCurseForgeApiKey();
        if (apiKey.isEmpty() || "DUMMY".equalsIgnoreCase(apiKey)) {
            throw new IOException("CurseForge API key not configured");
        }
        if (!targetDir.exists()) targetDir.mkdirs();

        Set<Integer> visited = new HashSet<>();
        Set<String> existingFilesLower = snapshotLowerFilenames(targetDir);
        List<String> installedDeps = new ArrayList<>();

        visited.add(primaryModId);
        JsonObject primaryFileObj = preselectedFileObj != null
                ? preselectedFileObj
                : ModStoreRepository.resolveCurseForgeBestFile(primaryModId, mcVersion, loader, apiKey);
        if (primaryFileObj == null) {
            throw new IOException("No compatible CurseForge file found");
        }

        String primaryFile = ModStoreRepository.downloadCurseForgeFileObj(primaryFileObj, primaryModId, targetDir, apiKey);
        existingFilesLower.add(primaryFile.toLowerCase(Locale.US));

        if (resolveDeps) {
            resolveCurseForgeDepsRecursive(primaryDisplayTitle, primaryFileObj, mcVersion, loader,
                    targetDir, apiKey, 1, visited, existingFilesLower, installedDeps, callback);
        }
        return new ResolutionSummary(primaryFile, installedDeps);
    }

    private static void resolveCurseForgeDepsRecursive(
            @NonNull String primaryDisplayTitle,
            @NonNull JsonObject fileObj,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File modsDir,
            @NonNull String apiKey,
            int depth,
            @NonNull Set<Integer> visited,
            @NonNull Set<String> existingFilesLower,
            @NonNull List<String> installedDeps,
            @Nullable ProgressCallback callback
    ) {
        if (depth > MAX_DEPTH) return;
        if (!fileObj.has("dependencies") || !fileObj.get("dependencies").isJsonArray()) return;

        JsonArray deps = fileObj.getAsJsonArray("dependencies");
        for (JsonElement el : deps) {
            if (!el.isJsonObject()) continue;
            JsonObject dep = el.getAsJsonObject();
            int relType = dep.has("relationType") ? dep.get("relationType").getAsInt() : 0;
            // CurseForge relationType 3 == RequiredDependency
            if (relType != 3) continue;

            int depModId = dep.has("modId") ? dep.get("modId").getAsInt() : 0;
            if (depModId <= 0 || visited.contains(depModId)) continue;
            visited.add(depModId);

            try {
                String friendlyTitle = fetchCurseForgeModTitle(depModId, apiKey);
                if (friendlyTitle != null && isAlreadyInstalled(existingFilesLower, normalizeToken(friendlyTitle), String.valueOf(depModId))) {
                    continue;
                }
                JsonObject depFileObj = ModStoreRepository.resolveCurseForgeBestFile(depModId, mcVersion, loader, apiKey);
                if (depFileObj == null) continue;

                String depFile = ModStoreRepository.downloadCurseForgeFileObj(depFileObj, depModId, modsDir, apiKey);
                existingFilesLower.add(depFile.toLowerCase(Locale.US));
                String display = (friendlyTitle != null && !friendlyTitle.isEmpty()) ? friendlyTitle : depFile;
                installedDeps.add(display);

                if (callback != null) {
                    callback.onDependencyStatus(primaryDisplayTitle, installedDeps.size(), new ArrayList<>(installedDeps));
                }

                resolveCurseForgeDepsRecursive(primaryDisplayTitle, depFileObj, mcVersion, loader,
                        modsDir, apiKey, depth + 1, visited, existingFilesLower, installedDeps, callback);
            } catch (Throwable t) {
                Log.w(TAG, "Skipped CurseForge required dep " + depModId + " at depth " + depth, t);
            }
        }
    }

    /**
     * Resolves & auto-installs missing mod IDs reported by Fabric/Quilt/Forge resolution failures
     * (used by Live Crash Doctor 1-tap "Auto-Install Missing Mods & Restart").
     */
    @NonNull
    public static List<String> installMissingByModIds(
            @NonNull List<String> missingModIds,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File modsDir
    ) {
        if (!modsDir.exists()) modsDir.mkdirs();
        Set<String> existing = snapshotLowerFilenames(modsDir);
        Set<String> triedSlugs = new HashSet<>();
        List<String> installed = new ArrayList<>();

        for (String rawId : missingModIds) {
            if (rawId == null || rawId.trim().isEmpty()) continue;
            String normalized = rawId.trim().toLowerCase(Locale.US);
            // Ignore minecraft/java/fabricloader itself
            if (Arrays.asList("minecraft", "java", "fabricloader", "quilt_loader", "forge", "neoforge").contains(normalized)) {
                continue;
            }
            String slug = MOD_ID_TO_SLUG.getOrDefault(normalized, normalized.replace('_', '-'));
            if (triedSlugs.contains(slug)) continue;
            triedSlugs.add(slug);

            if (isAlreadyInstalled(existing, normalizeToken(slug), normalized)) {
                continue;
            }

            // 1) Try direct project slug lookup on Modrinth
            try {
                JsonObject ver = ModStoreRepository.resolveModrinthBestVersion(slug, mcVersion, loader);
                if (ver != null) {
                    ResolutionSummary sum = installModrinthRecursive(slug, slug, ver, mcVersion, loader, modsDir, true, null);
                    existing.add(sum.primaryFileName.toLowerCase(Locale.US));
                    installed.add(slug);
                    installed.addAll(sum.installedDependencyNames);
                    continue;
                }
            } catch (Throwable ignored) {}

            // 2) Fallback: search Modrinth for the mod ID
            try {
                ModStoreRepository.SearchPage page = ModStoreRepository.search(
                        ModStoreRepository.SOURCE_MODRINTH,
                        ModStoreRepository.TYPE_MOD,
                        rawId,
                        "downloads",
                        mcVersion,
                        loader,
                        true,
                        0
                );
                if (!page.items.isEmpty()) {
                    ModStoreRepository.StoreModItem top = page.items.get(0);
                    ResolutionSummary sum = installModrinthRecursive(top.id, top.title, null, mcVersion, loader, modsDir, true, null);
                    existing.add(sum.primaryFileName.toLowerCase(Locale.US));
                    installed.add(top.title);
                    installed.addAll(sum.installedDependencyNames);
                }
            } catch (Throwable t) {
                Log.w(TAG, "Auto-install search failed for missing mod ID: " + rawId, t);
            }
        }
        return installed;
    }

    @Nullable
    public static String fetchModrinthProjectTitle(@NonNull String projectId) {
        try {
            String body = ModStoreRepository.httpGet(
                    "https://api.modrinth.com/v2/project/" + URLEncoder.encode(projectId, "UTF-8"), null);
            JsonObject obj = JsonParser.parseString(body).getAsJsonObject();
            return getStr(obj, "title", projectId);
        } catch (Throwable ignored) {
            return null;
        }
    }

    @Nullable
    private static String fetchCurseForgeModTitle(int modId, @NonNull String apiKey) {
        try {
            String body = ModStoreRepository.httpGet("https://api.curseforge.com/v1/mods/" + modId, apiKey);
            JsonObject root = JsonParser.parseString(body).getAsJsonObject();
            if (root.has("data") && root.get("data").isJsonObject()) {
                return getStr(root.getAsJsonObject("data"), "name", null);
            }
        } catch (Throwable ignored) {}
        return null;
    }

    @NonNull
    private static Set<String> snapshotLowerFilenames(@NonNull File dir) {
        Set<String> names = new HashSet<>();
        File[] files = dir.listFiles();
        if (files != null) {
            for (File f : files) {
                if (f.isFile()) names.add(f.getName().toLowerCase(Locale.US));
            }
        }
        return names;
    }

    private static boolean isAlreadyInstalled(@NonNull Set<String> existingLower, @NonNull String normSlug, @NonNull String rawId) {
        if (normSlug.length() < 3) return false;
        String normId = normalizeToken(rawId);
        for (String name : existingLower) {
            if (!name.endsWith(".jar")) continue;
            String normFile = normalizeToken(name);
            if (normFile.contains(normSlug) || (normId.length() >= 4 && normFile.contains(normId))) {
                return true;
            }
        }
        return false;
    }

    @NonNull
    private static String normalizeToken(@NonNull String raw) {
        return raw.toLowerCase(Locale.US).replaceAll("[^a-z0-9]", "");
    }

    @NonNull
    private static String getStr(@NonNull JsonObject obj, @NonNull String key, @Nullable String fallback) {
        if (obj.has(key) && !obj.get(key).isJsonNull()) {
            return obj.get(key).getAsString();
        }
        return fallback != null ? fallback : "";
    }
}
