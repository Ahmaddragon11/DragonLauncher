package com.ahmaddragon.dragonlauncher;

import android.util.Log;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Objects;
import java.util.Set;

/**
 * Dual-Store Mods Repository unifying Modrinth API v2 and CurseForge Core API v1
 * with true offset/index pagination, version/loader filtering, FPS shader exclusion,
 * and automatic required-dependency resolution (e.g. Fabric API).
 */
public final class ModStoreRepository {
    private static final String TAG = "ModStoreRepository";

    public static final String SOURCE_ALL = "all";
    public static final String SOURCE_MODRINTH = "modrinth";
    public static final String SOURCE_CURSEFORGE = "curseforge";

    public static final String BADGE_MR = "MR";
    public static final String BADGE_CF = "CF";

    public static final int PAGE_SIZE = 20;

    private static final String MODRINTH_API = "https://api.modrinth.com/v2";
    private static final String CURSEFORGE_API = "https://api.curseforge.com/v1";
    private static final int CF_GAME_MINECRAFT = 432;
    private static final int CF_CLASS_MODS = 6;
    private static final int CF_CLASS_MODPACKS = 4471;

    private static final List<String> PRIORITY_FPS_SLUGS = Arrays.asList(
            "sodium",
            "lithium",
            "ferrite-core",
            "ferritecore",
            "entityculling",
            "immediatelyfast",
            "modernfix",
            "lazydfu",
            "dynamic-fps",
            "clumps",
            "starlight",
            "krypton",
            "noisium",
            "embeddium"
    );

    private static final String[] SHADER_EXCLUDED_KEYWORDS = new String[]{
            "iris", "shader", "oculus", "optifine", "complementary", "bsl", "sildur", "distant horizons", "dh-"
    };

    private ModStoreRepository() {}

    public static final class StoreModItem {
        @NonNull public final String id;
        @NonNull public final String slug;
        @NonNull public final String source; // BADGE_MR or BADGE_CF
        @NonNull public final String title;
        @NonNull public final String description;
        @Nullable public final String iconUrl;
        public final long downloads;
        public final int curseForgeId;

        public StoreModItem(@NonNull String id, @NonNull String slug, @NonNull String source,
                            @NonNull String title, @NonNull String description,
                            @Nullable String iconUrl, long downloads, int curseForgeId) {
            this.id = id;
            this.slug = slug;
            this.source = source;
            this.title = title;
            this.description = description;
            this.iconUrl = iconUrl;
            this.downloads = downloads;
            this.curseForgeId = curseForgeId;
        }

        @NonNull
        public String uniqueKey() {
            return source + ":" + id;
        }

        @Override
        public boolean equals(Object o) {
            if (this == o) return true;
            if (!(o instanceof StoreModItem)) return false;
            StoreModItem other = (StoreModItem) o;
            return downloads == other.downloads
                    && curseForgeId == other.curseForgeId
                    && id.equals(other.id)
                    && source.equals(other.source)
                    && title.equals(other.title);
        }

        @Override
        public int hashCode() {
            return Objects.hash(id, source, title, downloads);
        }
    }

    public static final class SearchPage {
        @NonNull public final List<StoreModItem> items;
        public final int totalHits;
        public final boolean hasMore;
        public final boolean curseForgeKeyMissing;

        public SearchPage(@NonNull List<StoreModItem> items, int totalHits, boolean hasMore, boolean curseForgeKeyMissing) {
            this.items = items;
            this.totalHits = totalHits;
            this.hasMore = hasMore;
            this.curseForgeKeyMissing = curseForgeKeyMissing;
        }
    }

    public static final class InstallResult {
        @NonNull public final String primaryFileName;
        public final int dependenciesInstalled;

        public InstallResult(@NonNull String primaryFileName, int dependenciesInstalled) {
            this.primaryFileName = primaryFileName;
            this.dependenciesInstalled = dependenciesInstalled;
        }
    }

    public static SearchPage search(
            @NonNull String source,
            @NonNull String query,
            @NonNull String filterMode, // "fps" or "popular"
            @NonNull String mcVersion,
            @NonNull String loader,
            boolean filterByVersion,
            int pageIndex
    ) throws IOException {
        String effectiveMc = filterByVersion ? mcVersion : "";
        String effectiveLoader = filterByVersion ? loader : "";

        if (SOURCE_MODRINTH.equals(source)) {
            return searchModrinth(query, filterMode, effectiveMc, effectiveLoader, pageIndex * PAGE_SIZE, PAGE_SIZE);
        }
        if (SOURCE_CURSEFORGE.equals(source)) {
            if (!ApiConfig.isCurseForgeConfigured()) {
                return new SearchPage(Collections.emptyList(), 0, false, true);
            }
            return searchCurseForge(query, filterMode, effectiveMc, effectiveLoader, pageIndex * PAGE_SIZE, PAGE_SIZE, CF_CLASS_MODS);
        }

        // Combined SOURCE_ALL: fetch Modrinth + CurseForge (when configured) and interleave cleanly
        int half = ApiConfig.isCurseForgeConfigured() ? (PAGE_SIZE / 2) : PAGE_SIZE;
        SearchPage mrPage = searchModrinth(query, filterMode, effectiveMc, effectiveLoader, pageIndex * half, half);
        if (!ApiConfig.isCurseForgeConfigured()) {
            return mrPage;
        }

        SearchPage cfPage = null;
        try {
            cfPage = searchCurseForge(query, filterMode, effectiveMc, effectiveLoader, pageIndex * half, half, CF_CLASS_MODS);
        } catch (IOException e) {
            Log.w(TAG, "CurseForge search fallback in ALL mode", e);
        }
        if (cfPage == null || cfPage.items.isEmpty()) {
            return mrPage;
        }

        List<StoreModItem> merged = new ArrayList<>(mrPage.items.size() + cfPage.items.size());
        Set<String> seenSlugs = new HashSet<>();
        int max = Math.max(mrPage.items.size(), cfPage.items.size());
        for (int i = 0; i < max; i++) {
            if (i < mrPage.items.size()) {
                StoreModItem item = mrPage.items.get(i);
                seenSlugs.add(item.slug.toLowerCase(Locale.US));
                merged.add(item);
            }
            if (i < cfPage.items.size()) {
                StoreModItem item = cfPage.items.get(i);
                if (!seenSlugs.contains(item.slug.toLowerCase(Locale.US))) {
                    seenSlugs.add(item.slug.toLowerCase(Locale.US));
                    merged.add(item);
                }
            }
        }
        int totalHits = mrPage.totalHits + cfPage.totalHits;
        boolean hasMore = mrPage.hasMore || cfPage.hasMore;
        return new SearchPage(merged, totalHits, hasMore, false);
    }

    // ==================== MODRINTH PROVIDER ====================
    private static SearchPage searchModrinth(
            @NonNull String query,
            @NonNull String filterMode,
            @NonNull String mcVersion,
            @NonNull String loader,
            int offset,
            int limit
    ) throws IOException {
        boolean isFpsFilter = "fps".equals(filterMode) && query.isEmpty();
        int fetchLimit = isFpsFilter ? Math.max(limit, 30) : limit;

        StringBuilder facets = new StringBuilder("[[\"project_type:mod\"]");
        if (!loader.isEmpty()) {
            facets.append(",[\"categories:").append(loader).append("\"]");
        }
        if (!mcVersion.isEmpty()) {
            facets.append(",[\"versions:").append(mcVersion).append("\"]");
        }
        if (isFpsFilter) {
            facets.append(",[\"categories:optimization\"]");
        }
        facets.append("]");

        String urlStr = MODRINTH_API + "/search?limit=" + fetchLimit
                + "&offset=" + offset
                + "&index=downloads"
                + "&query=" + URLEncoder.encode(query, "UTF-8")
                + "&facets=" + URLEncoder.encode(facets.toString(), "UTF-8");

        String body = httpGet(urlStr, null);
        JsonObject root = JsonParser.parseString(body).getAsJsonObject();
        int totalHits = root.has("total_hits") ? root.get("total_hits").getAsInt() : 0;
        JsonArray hits = root.getAsJsonArray("hits");

        List<StoreModItem> items = new ArrayList<>();
        if (hits != null) {
            for (JsonElement el : hits) {
                JsonObject obj = el.getAsJsonObject();
                String projectId = getStr(obj, "project_id", "");
                String slug = getStr(obj, "slug", projectId);
                String title = getStr(obj, "title", slug);
                String desc = getStr(obj, "description", "");
                String icon = getStr(obj, "icon_url", "");
                long downloads = obj.has("downloads") && !obj.get("downloads").isJsonNull()
                        ? obj.get("downloads").getAsLong() : 0L;

                if (isFpsFilter && isShaderOrVisualMod(slug, title, desc)) {
                    continue;
                }
                items.add(new StoreModItem(projectId, slug, BADGE_MR, title, desc, icon, downloads, 0));
            }
        }

        if (isFpsFilter && offset == 0) {
            Collections.sort(items, (a, b) -> {
                int pa = priorityFpsRank(a.slug);
                int pb = priorityFpsRank(b.slug);
                if (pa != pb) return Integer.compare(pa, pb);
                return Long.compare(b.downloads, a.downloads);
            });
        }

        boolean hasMore = (offset + fetchLimit) < totalHits && hits != null && hits.size() > 0;
        return new SearchPage(items, totalHits, hasMore, false);
    }

    // ==================== CURSEFORGE CORE API v1 PROVIDER ====================
    private static SearchPage searchCurseForge(
            @NonNull String query,
            @NonNull String filterMode,
            @NonNull String mcVersion,
            @NonNull String loader,
            int index,
            int pageSize,
            int classId
    ) throws IOException {
        String apiKey = ApiConfig.getCurseForgeApiKey();
        if (apiKey.isEmpty() || "DUMMY".equalsIgnoreCase(apiKey)) {
            return new SearchPage(Collections.emptyList(), 0, false, true);
        }

        boolean isFpsFilter = "fps".equals(filterMode) && query.isEmpty();
        StringBuilder url = new StringBuilder(CURSEFORGE_API)
                .append("/mods/search?gameId=").append(CF_GAME_MINECRAFT)
                .append("&classId=").append(classId)
                .append("&pageSize=").append(pageSize)
                .append("&index=").append(index)
                .append("&sortField=2&sortOrder=desc");

        if (!query.isEmpty()) {
            url.append("&searchFilter=").append(URLEncoder.encode(query, "UTF-8"));
        } else if (isFpsFilter) {
            // CurseForge Performance / Optimization categoryId = 6814 (or fallback keyword)
            url.append("&categoryId=6814");
        }
        if (!mcVersion.isEmpty()) {
            url.append("&gameVersion=").append(URLEncoder.encode(mcVersion, "UTF-8"));
        }
        int loaderType = mapCurseForgeLoaderType(loader);
        if (loaderType > 0) {
            url.append("&modLoaderType=").append(loaderType);
        }

        String body = httpGet(url.toString(), apiKey);
        JsonObject root = JsonParser.parseString(body).getAsJsonObject();
        int totalCount = 0;
        if (root.has("pagination") && root.get("pagination").isJsonObject()) {
            JsonObject pg = root.getAsJsonObject("pagination");
            if (pg.has("totalCount") && !pg.get("totalCount").isJsonNull()) {
                totalCount = pg.get("totalCount").getAsInt();
            }
        }

        JsonArray data = root.getAsJsonArray("data");
        List<StoreModItem> items = new ArrayList<>();
        if (data != null) {
            for (JsonElement el : data) {
                JsonObject obj = el.getAsJsonObject();
                int cfId = obj.has("id") ? obj.get("id").getAsInt() : 0;
                String slug = getStr(obj, "slug", String.valueOf(cfId));
                String title = getStr(obj, "name", slug);
                String desc = getStr(obj, "summary", "");
                String icon = "";
                if (obj.has("logo") && obj.get("logo").isJsonObject()) {
                    JsonObject logo = obj.getAsJsonObject("logo");
                    icon = getStr(logo, "thumbnailUrl", getStr(logo, "url", ""));
                }
                long downloads = obj.has("downloadCount") && !obj.get("downloadCount").isJsonNull()
                        ? obj.get("downloadCount").getAsLong() : 0L;

                if (isFpsFilter && isShaderOrVisualMod(slug, title, desc)) {
                    continue;
                }
                items.add(new StoreModItem(String.valueOf(cfId), slug, BADGE_CF, title, desc, icon, downloads, cfId));
            }
        }

        boolean hasMore = (index + pageSize) < Math.min(totalCount, 10000) && data != null && data.size() > 0;
        return new SearchPage(items, totalCount, hasMore, false);
    }

    // ==================== INSTALLER WITH AUTOMATIC DEPENDENCIES ====================
    @NonNull
    public static InstallResult installMod(
            @NonNull StoreModItem item,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File modsDir
    ) throws IOException {
        if (!modsDir.exists()) modsDir.mkdirs();
        if (BADGE_CF.equals(item.source)) {
            return installCurseForgeMod(item.curseForgeId, mcVersion, loader, modsDir, new HashSet<>());
        }
        return installModrinthMod(item.id, mcVersion, loader, modsDir, new HashSet<>());
    }

    private static InstallResult installModrinthMod(
            @NonNull String projectId,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File modsDir,
            @NonNull Set<String> visited
    ) throws IOException {
        visited.add(projectId);
        JsonObject chosen = resolveModrinthBestVersion(projectId, mcVersion, loader);
        if (chosen == null) {
            throw new IOException("No compatible Modrinth file found");
        }

        String primaryName = downloadModrinthVersionFile(chosen, modsDir);
        int depsInstalled = 0;

        // Auto-install required dependencies (e.g., Fabric API, Cloth Config, Architectury)
        if (chosen.has("dependencies") && chosen.get("dependencies").isJsonArray()) {
            JsonArray deps = chosen.getAsJsonArray("dependencies");
            for (JsonElement el : deps) {
                if (!el.isJsonObject()) continue;
                JsonObject dep = el.getAsJsonObject();
                String depType = getStr(dep, "dependency_type", "");
                if (!"required".equalsIgnoreCase(depType)) continue;

                String depProjectId = getStr(dep, "project_id", "");
                if (depProjectId.isEmpty() || visited.contains(depProjectId)) continue;
                visited.add(depProjectId);
                try {
                    JsonObject depVer = resolveModrinthBestVersion(depProjectId, mcVersion, loader);
                    if (depVer != null) {
                        downloadModrinthVersionFile(depVer, modsDir);
                        depsInstalled++;
                    }
                } catch (Throwable t) {
                    Log.w(TAG, "Optional/required dep install skipped for " + depProjectId, t);
                }
            }
        }
        return new InstallResult(primaryName, depsInstalled);
    }

    @Nullable
    private static JsonObject resolveModrinthBestVersion(@NonNull String projectId,
                                                         @NonNull String mcVersion,
                                                         @NonNull String loader) throws IOException {
        StringBuilder url = new StringBuilder(MODRINTH_API)
                .append("/project/").append(URLEncoder.encode(projectId, "UTF-8")).append("/version?");
        boolean hasParam = false;
        if (!loader.isEmpty()) {
            url.append("loaders=").append(URLEncoder.encode("[\"" + loader + "\"]", "UTF-8"));
            hasParam = true;
        }
        if (!mcVersion.isEmpty()) {
            if (hasParam) url.append("&");
            url.append("game_versions=").append(URLEncoder.encode("[\"" + mcVersion + "\"]", "UTF-8"));
        }

        JsonArray versions = JsonParser.parseString(httpGet(url.toString(), null)).getAsJsonArray();
        if (versions.size() == 0 && !loader.isEmpty()) {
            // Fallback: match loader without strict MC patch version
            String fallbackUrl = MODRINTH_API + "/project/" + URLEncoder.encode(projectId, "UTF-8")
                    + "/version?loaders=" + URLEncoder.encode("[\"" + loader + "\"]", "UTF-8");
            versions = JsonParser.parseString(httpGet(fallbackUrl, null)).getAsJsonArray();
        }
        if (versions.size() == 0) {
            String anyUrl = MODRINTH_API + "/project/" + URLEncoder.encode(projectId, "UTF-8") + "/version";
            versions = JsonParser.parseString(httpGet(anyUrl, null)).getAsJsonArray();
        }
        if (versions.size() == 0) return null;
        return versions.get(0).getAsJsonObject();
    }

    @NonNull
    private static String downloadModrinthVersionFile(@NonNull JsonObject versionObj, @NonNull File modsDir) throws IOException {
        JsonArray files = versionObj.getAsJsonArray("files");
        if (files == null || files.size() == 0) throw new IOException("Version has no downloadable files");
        JsonObject target = files.get(0).getAsJsonObject();
        for (JsonElement el : files) {
            JsonObject f = el.getAsJsonObject();
            if (f.has("primary") && f.get("primary").getAsBoolean()) {
                target = f;
                break;
            }
        }
        String fileUrl = getStr(target, "url", "");
        String fileName = getStr(target, "filename", "mod.jar");
        File dest = new File(modsDir, fileName);
        if (!dest.exists() || dest.length() == 0) {
            httpDownload(fileUrl, dest, null);
        }
        return fileName;
    }

    private static InstallResult installCurseForgeMod(
            int modId,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File modsDir,
            @NonNull Set<Integer> visited
    ) throws IOException {
        String apiKey = ApiConfig.getCurseForgeApiKey();
        if (apiKey.isEmpty() || "DUMMY".equalsIgnoreCase(apiKey)) {
            throw new IOException("CurseForge API key not configured");
        }
        visited.add(modId);

        JsonObject fileObj = resolveCurseForgeBestFile(modId, mcVersion, loader, apiKey);
        if (fileObj == null) {
            throw new IOException("No compatible CurseForge file found");
        }

        String dlUrl = getStr(fileObj, "downloadUrl", "");
        String fileName = getStr(fileObj, "fileName", "cf-mod-" + modId + ".jar");
        if (dlUrl.isEmpty()) {
            // Standard CurseForge edge CDN fallback when author disables direct API downloadUrl
            int fileId = fileObj.has("id") ? fileObj.get("id").getAsInt() : 0;
            if (fileId > 0) {
                int p1 = fileId / 1000;
                int p2 = fileId % 1000;
                dlUrl = "https://edge.forgecdn.net/files/" + p1 + "/" + p2 + "/" + URLEncoder.encode(fileName, "UTF-8");
            }
        }
        if (dlUrl.isEmpty()) {
            throw new IOException("CurseForge file download is restricted by author");
        }

        File dest = new File(modsDir, fileName);
        if (!dest.exists() || dest.length() == 0) {
            httpDownload(dlUrl, dest, apiKey);
        }

        int depsInstalled = 0;
        if (fileObj.has("dependencies") && fileObj.get("dependencies").isJsonArray()) {
            JsonArray deps = fileObj.getAsJsonArray("dependencies");
            for (JsonElement el : deps) {
                if (!el.isJsonObject()) continue;
                JsonObject dep = el.getAsJsonObject();
                int relType = dep.has("relationType") ? dep.get("relationType").getAsInt() : 0;
                // CurseForge relationType 3 == RequiredDependency
                if (relType != 3) continue;
                int depModId = dep.has("modId") ? dep.get("modId").getAsInt() : 0;
                if (depModId <= 0 || visited.contains(depModId)) continue;
                try {
                    installCurseForgeMod(depModId, mcVersion, loader, modsDir, visited);
                    depsInstalled++;
                } catch (Throwable t) {
                    Log.w(TAG, "Skipped CF dep " + depModId, t);
                }
            }
        }

        return new InstallResult(fileName, depsInstalled);
    }

    @Nullable
    private static JsonObject resolveCurseForgeBestFile(int modId, @NonNull String mcVersion,
                                                        @NonNull String loader, @NonNull String apiKey) throws IOException {
        StringBuilder url = new StringBuilder(CURSEFORGE_API)
                .append("/mods/").append(modId).append("/files?pageSize=10");
        if (!mcVersion.isEmpty()) {
            url.append("&gameVersion=").append(URLEncoder.encode(mcVersion, "UTF-8"));
        }
        int loaderType = mapCurseForgeLoaderType(loader);
        if (loaderType > 0) {
            url.append("&modLoaderType=").append(loaderType);
        }

        JsonObject root = JsonParser.parseString(httpGet(url.toString(), apiKey)).getAsJsonObject();
        JsonArray files = root.getAsJsonArray("data");
        if ((files == null || files.size() == 0) && !mcVersion.isEmpty()) {
            String fallbackUrl = CURSEFORGE_API + "/mods/" + modId + "/files?pageSize=10"
                    + (loaderType > 0 ? "&modLoaderType=" + loaderType : "");
            root = JsonParser.parseString(httpGet(fallbackUrl, apiKey)).getAsJsonObject();
            files = root.getAsJsonArray("data");
        }
        if (files == null || files.size() == 0) return null;
        return files.get(0).getAsJsonObject();
    }

    private static int mapCurseForgeLoaderType(@NonNull String loader) {
        if ("forge".equalsIgnoreCase(loader)) return 1;
        if ("fabric".equalsIgnoreCase(loader)) return 4;
        if ("quilt".equalsIgnoreCase(loader)) return 5;
        if ("neoforge".equalsIgnoreCase(loader)) return 6;
        return 0;
    }

    private static boolean isShaderOrVisualMod(String slug, String title, String desc) {
        String combined = (slug + " " + title + " " + desc).toLowerCase(Locale.US);
        for (String kw : SHADER_EXCLUDED_KEYWORDS) {
            if (combined.contains(kw)) return true;
        }
        return false;
    }

    private static int priorityFpsRank(String slug) {
        if (slug == null) return 999;
        String lower = slug.toLowerCase(Locale.US);
        int idx = PRIORITY_FPS_SLUGS.indexOf(lower);
        return idx >= 0 ? idx : 999;
    }

    @NonNull
    private static String getStr(JsonObject obj, String key, String fallback) {
        if (obj.has(key) && !obj.get(key).isJsonNull()) {
            return obj.get(key).getAsString();
        }
        return fallback;
    }

    @NonNull
    private static String httpGet(@NonNull String urlStr, @Nullable String cfApiKey) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(10000);
        conn.setReadTimeout(12000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.1.0");
        conn.setRequestProperty("Accept", "application/json");
        if (cfApiKey != null && !cfApiKey.isEmpty()) {
            conn.setRequestProperty("x-api-key", cfApiKey);
        }
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) {
                throw new IOException("HTTP " + code);
            }
            try (InputStream in = new BufferedInputStream(conn.getInputStream());
                 ByteArrayOutputStream out = new ByteArrayOutputStream()) {
                byte[] buf = new byte[8192];
                int n;
                while ((n = in.read(buf)) != -1) out.write(buf, 0, n);
                return out.toString(StandardCharsets.UTF_8.name());
            }
        } finally {
            conn.disconnect();
        }
    }

    private static void httpDownload(@NonNull String urlStr, @NonNull File dest, @Nullable String cfApiKey) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(12000);
        conn.setReadTimeout(30000);
        conn.setInstanceFollowRedirects(true);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.1.0");
        if (cfApiKey != null && !cfApiKey.isEmpty()) {
            conn.setRequestProperty("x-api-key", cfApiKey);
        }
        File tmp = new File(dest.getParentFile(), dest.getName() + ".part");
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) throw new IOException("HTTP " + code);
            try (InputStream in = new BufferedInputStream(conn.getInputStream());
                 FileOutputStream fos = new FileOutputStream(tmp)) {
                byte[] buf = new byte[16384];
                int n;
                while ((n = in.read(buf)) != -1) fos.write(buf, 0, n);
            }
            if (dest.exists()) dest.delete();
            if (!tmp.renameTo(dest)) throw new IOException("Could not save mod file");
        } finally {
            if (tmp.exists()) tmp.delete();
            conn.disconnect();
        }
    }
}
