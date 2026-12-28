package com.ahmaddragon.dragonlauncher;

import android.util.Log;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import net.kdt.pojavlaunch.modloaders.modpacks.api.CurseforgeApi;
import net.kdt.pojavlaunch.modloaders.modpacks.api.ModpackApi;
import net.kdt.pojavlaunch.modloaders.modpacks.api.ModrinthApi;
import net.kdt.pojavlaunch.modloaders.modpacks.models.Constants;
import net.kdt.pojavlaunch.modloaders.modpacks.models.ModDetail;
import net.kdt.pojavlaunch.modloaders.modpacks.models.ModItem;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.Set;

/**
 * Unified Content Store Repository for DragonLauncher Mobile v4.0.
 *
 * Supports Modrinth API v2 & CurseForge Core API v1 across ALL 4 content categories:
 *   - Mods (TYPE_MOD -> <instance>/mods/)
 *   - Shaders (TYPE_SHADER -> <instance>/shaderpacks/)
 *   - Resource Packs (TYPE_RESOURCEPACK -> <instance>/resourcepacks/)
 *   - Modpacks (TYPE_MODPACK -> creates a new isolated instance automatically!)
 *
 * Includes Project Details (full desc, screenshot gallery, version picker, required deps),
 * Low-End Shader filtering + Heavy Shader warning flags, SHA-1 batch mod update checking
 * via Modrinth /v2/version_files/update, and 1-tap Iris+Sodium / Oculus+Embeddium installation.
 */
public final class ModStoreRepository {
    private static final String TAG = "ModStoreRepository";

    public static final String SOURCE_ALL = "all";
    public static final String SOURCE_MODRINTH = "modrinth";
    public static final String SOURCE_CURSEFORGE = "curseforge";

    public static final String TYPE_MOD = "mod";
    public static final String TYPE_SHADER = "shader";
    public static final String TYPE_RESOURCEPACK = "resourcepack";
    public static final String TYPE_MODPACK = "modpack";

    public static final String SORT_FPS = "fps";
    public static final String SORT_DOWNLOADS = "downloads";
    public static final String SORT_NEWEST = "newest";
    public static final String SORT_LOWEND_SHADERS = "lowend";

    public static final String BADGE_MR = "MR";
    public static final String BADGE_CF = "CF";

    public static final int PAGE_SIZE = 20;

    private static final String MODRINTH_API = "https://api.modrinth.com/v2";
    private static final String CURSEFORGE_API = "https://api.curseforge.com/v1";
    private static final int CF_GAME_MINECRAFT = 432;
    private static final int CF_CLASS_MODS = 6;
    private static final int CF_CLASS_RESOURCEPACKS = 12;
    private static final int CF_CLASS_MODPACKS = 4471;
    private static final int CF_CLASS_SHADERS = 6552;

    private static final List<String> PRIORITY_FPS_SLUGS = Arrays.asList(
            "sodium", "lithium", "ferrite-core", "ferritecore", "entityculling",
            "immediatelyfast", "modernfix", "lazydfu", "dynamic-fps", "clumps",
            "starlight", "krypton", "noisium", "embeddium", "canary"
    );

    private static final List<String> LOW_END_SHADER_SLUGS = Arrays.asList(
            "makeup-ultra-fast-shaders", "sildurs-enhanced-default", "miniature-shader",
            "potato-shaders", "mellow", "super-duper-vanilla", "chocapic13-high-performance-shaders",
            "vanilla-plus-shader", "builders-qol-shaders", "simply-upscaled"
    );

    private static final String[] SHADER_EXCLUDED_KEYWORDS = new String[]{
            "iris", "shader", "oculus", "optifine", "complementary", "bsl", "sildur", "distant horizons", "dh-"
    };

    private static final String[] HEAVY_SHADER_KEYWORDS = new String[]{
            "seus", "ptgi", "rethinking", "patrix", "apollo", "bliss", "kappa",
            "nostalgia", "iteration", "sildurs vibrant extreme", "ray", "path trac", "photon"
    };

    private ModStoreRepository() {}

    public static final class StoreModItem {
        @NonNull public final String id;
        @NonNull public final String slug;
        @NonNull public final String source; // BADGE_MR or BADGE_CF
        @NonNull public final String contentType; // TYPE_MOD / SHADER / RESOURCEPACK / MODPACK
        @NonNull public final String title;
        @NonNull public final String description;
        @Nullable public final String iconUrl;
        public final long downloads;
        public final int curseForgeId;
        public final boolean heavyShader;

        public StoreModItem(@NonNull String id, @NonNull String slug, @NonNull String source,
                            @NonNull String contentType, @NonNull String title,
                            @NonNull String description, @Nullable String iconUrl,
                            long downloads, int curseForgeId, boolean heavyShader) {
            this.id = id;
            this.slug = slug;
            this.source = source;
            this.contentType = contentType;
            this.title = title;
            this.description = description;
            this.iconUrl = iconUrl;
            this.downloads = downloads;
            this.curseForgeId = curseForgeId;
            this.heavyShader = heavyShader;
        }

        @NonNull
        public String uniqueKey() {
            return source + ":" + contentType + ":" + id;
        }

        @Override
        public boolean equals(Object o) {
            if (this == o) return true;
            if (!(o instanceof StoreModItem)) return false;
            StoreModItem other = (StoreModItem) o;
            return downloads == other.downloads
                    && curseForgeId == other.curseForgeId
                    && heavyShader == other.heavyShader
                    && id.equals(other.id)
                    && source.equals(other.source)
                    && contentType.equals(other.contentType)
                    && title.equals(other.title);
        }

        @Override
        public int hashCode() {
            return Objects.hash(id, source, contentType, title, downloads, heavyShader);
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

    public static final class VersionOption {
        @NonNull public final String id;
        @NonNull public final String label;
        @NonNull public final String fileName;
        public final long sizeBytes;
        @NonNull public final JsonObject rawJson;
        @NonNull public final List<String> requiredDepNames;

        public VersionOption(@NonNull String id, @NonNull String label, @NonNull String fileName,
                             long sizeBytes, @NonNull JsonObject rawJson,
                             @NonNull List<String> requiredDepNames) {
            this.id = id;
            this.label = label;
            this.fileName = fileName;
            this.sizeBytes = sizeBytes;
            this.rawJson = rawJson;
            this.requiredDepNames = requiredDepNames;
        }
    }

    public static final class ProjectDetails {
        @NonNull public final String fullDescription;
        @NonNull public final List<String> screenshotUrls;
        @NonNull public final List<VersionOption> versions;

        public ProjectDetails(@NonNull String fullDescription,
                              @NonNull List<String> screenshotUrls,
                              @NonNull List<VersionOption> versions) {
            this.fullDescription = fullDescription;
            this.screenshotUrls = screenshotUrls;
            this.versions = versions;
        }
    }

    public static final class UpdateCandidate {
        @NonNull public final String localFileName;
        @NonNull public final String newVersionNumber;
        @NonNull public final String newFileName;
        @NonNull public final String downloadUrl;
        public final long sizeBytes;

        public UpdateCandidate(@NonNull String localFileName, @NonNull String newVersionNumber,
                               @NonNull String newFileName, @NonNull String downloadUrl, long sizeBytes) {
            this.localFileName = localFileName;
            this.newVersionNumber = newVersionNumber;
            this.newFileName = newFileName;
            this.downloadUrl = downloadUrl;
            this.sizeBytes = sizeBytes;
        }
    }

    public static final class InstallResult {
        @NonNull public final String primaryFileName;
        public final int dependenciesInstalled;
        @NonNull public final List<String> dependencyNames;

        public InstallResult(@NonNull String primaryFileName, @NonNull List<String> dependencyNames) {
            this.primaryFileName = primaryFileName;
            this.dependenciesInstalled = dependencyNames.size();
            this.dependencyNames = dependencyNames;
        }
    }

    public static SearchPage search(
            @NonNull String source,
            @NonNull String contentType,
            @NonNull String query,
            @NonNull String sortMode,
            @NonNull String mcVersion,
            @NonNull String loader,
            boolean filterByVersion,
            int pageIndex
    ) throws IOException {
        boolean applyLoaderFilter = filterByVersion && TYPE_MOD.equals(contentType);
        String effectiveMc = filterByVersion ? mcVersion : "";
        String effectiveLoader = applyLoaderFilter ? loader : "";
        int cfClass = mapCurseForgeClassId(contentType);

        if (SOURCE_MODRINTH.equals(source)) {
            return searchModrinth(contentType, query, sortMode, effectiveMc, effectiveLoader, pageIndex * PAGE_SIZE, PAGE_SIZE);
        }
        if (SOURCE_CURSEFORGE.equals(source)) {
            if (!ApiConfig.isCurseForgeConfigured()) {
                return new SearchPage(Collections.emptyList(), 0, false, true);
            }
            return searchCurseForge(contentType, query, sortMode, effectiveMc, effectiveLoader, pageIndex * PAGE_SIZE, PAGE_SIZE, cfClass);
        }

        int half = ApiConfig.isCurseForgeConfigured() ? (PAGE_SIZE / 2) : PAGE_SIZE;
        SearchPage mrPage = searchModrinth(contentType, query, sortMode, effectiveMc, effectiveLoader, pageIndex * half, half);
        if (!ApiConfig.isCurseForgeConfigured()) {
            return mrPage;
        }

        SearchPage cfPage = null;
        try {
            cfPage = searchCurseForge(contentType, query, sortMode, effectiveMc, effectiveLoader, pageIndex * half, half, cfClass);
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
        return new SearchPage(merged, mrPage.totalHits + cfPage.totalHits, mrPage.hasMore || cfPage.hasMore, false);
    }

    // ==================== MODRINTH SEARCH ====================
    private static SearchPage searchModrinth(
            @NonNull String contentType,
            @NonNull String query,
            @NonNull String sortMode,
            @NonNull String mcVersion,
            @NonNull String loader,
            int offset,
            int limit
    ) throws IOException {
        boolean isFpsFilter = TYPE_MOD.equals(contentType) && SORT_FPS.equals(sortMode) && query.isEmpty();
        boolean isLowEndShader = TYPE_SHADER.equals(contentType) && SORT_LOWEND_SHADERS.equals(sortMode) && query.isEmpty();
        int fetchLimit = (isFpsFilter || isLowEndShader) ? Math.max(limit, 30) : limit;
        String indexParam = SORT_NEWEST.equals(sortMode) ? "newest" : "downloads";

        StringBuilder facets = new StringBuilder("[[\"project_type:").append(contentType).append("\"]");
        if (!loader.isEmpty() && TYPE_MOD.equals(contentType)) {
            facets.append(",[\"categories:").append(loader).append("\"]");
        }
        if (!mcVersion.isEmpty() && !TYPE_MODPACK.equals(contentType)) {
            facets.append(",[\"versions:").append(mcVersion).append("\"]");
        }
        if (isFpsFilter) {
            facets.append(",[\"categories:optimization\"]");
        } else if (isLowEndShader) {
            facets.append(",[\"categories:potato\"]");
        }
        facets.append("]");

        String urlStr = MODRINTH_API + "/search?limit=" + fetchLimit
                + "&offset=" + offset
                + "&index=" + indexParam
                + "&query=" + URLEncoder.encode(query, "UTF-8")
                + "&facets=" + URLEncoder.encode(facets.toString(), "UTF-8");

        String body;
        try {
            body = httpGet(urlStr, null);
        } catch (IOException e) {
            // If "potato" facet isn't recognized by endpoint, retry cleanly with keyword query
            if (isLowEndShader) {
                String fallbackFacets = "[[\"project_type:shader\"]"
                        + (!mcVersion.isEmpty() ? ",[\"versions:" + mcVersion + "\"]" : "") + "]";
                String fbUrl = MODRINTH_API + "/search?limit=" + fetchLimit
                        + "&offset=" + offset
                        + "&index=downloads&query=" + URLEncoder.encode("lightweight fast", "UTF-8")
                        + "&facets=" + URLEncoder.encode(fallbackFacets, "UTF-8");
                body = httpGet(fbUrl, null);
            } else {
                throw e;
            }
        }

        JsonObject root = JsonParser.parseString(body).getAsJsonObject();
        int totalHits = root.has("total_hits") ? root.get("total_hits").getAsInt() : 0;
        JsonArray hits = root.getAsJsonArray("hits");

        // Fallback if potato category returned 0 hits on this MC version
        if (isLowEndShader && (hits == null || hits.size() == 0) && offset == 0) {
            String fbFacets = "[[\"project_type:shader\"]"
                    + (!mcVersion.isEmpty() ? ",[\"versions:" + mcVersion + "\"]" : "") + "]";
            String fbUrl = MODRINTH_API + "/search?limit=" + fetchLimit
                    + "&offset=0&index=downloads&query=&facets=" + URLEncoder.encode(fbFacets, "UTF-8");
            root = JsonParser.parseString(httpGet(fbUrl, null)).getAsJsonObject();
            totalHits = root.has("total_hits") ? root.get("total_hits").getAsInt() : 0;
            hits = root.getAsJsonArray("hits");
        }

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

                if (isFpsFilter && isShaderOrVisualMod(slug, title, desc)) continue;
                boolean heavy = TYPE_SHADER.equals(contentType) && isHeavyShader(slug, title, desc);
                if (isLowEndShader && heavy) continue;

                items.add(new StoreModItem(projectId, slug, BADGE_MR, contentType, title, desc, icon, downloads, 0, heavy));
            }
        }

        if (isFpsFilter && offset == 0) {
            Collections.sort(items, (a, b) -> {
                int pa = rankSlug(PRIORITY_FPS_SLUGS, a.slug);
                int pb = rankSlug(PRIORITY_FPS_SLUGS, b.slug);
                if (pa != pb) return Integer.compare(pa, pb);
                return Long.compare(b.downloads, a.downloads);
            });
        } else if (isLowEndShader && offset == 0) {
            Collections.sort(items, (a, b) -> {
                int pa = rankSlug(LOW_END_SHADER_SLUGS, a.slug);
                int pb = rankSlug(LOW_END_SHADER_SLUGS, b.slug);
                if (pa != pb) return Integer.compare(pa, pb);
                return Long.compare(b.downloads, a.downloads);
            });
        }

        boolean hasMore = (offset + fetchLimit) < totalHits && hits != null && hits.size() > 0;
        return new SearchPage(items, totalHits, hasMore, false);
    }

    // ==================== CURSEFORGE SEARCH ====================
    private static SearchPage searchCurseForge(
            @NonNull String contentType,
            @NonNull String query,
            @NonNull String sortMode,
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

        boolean isFpsFilter = TYPE_MOD.equals(contentType) && SORT_FPS.equals(sortMode) && query.isEmpty();
        boolean isLowEndShader = TYPE_SHADER.equals(contentType) && SORT_LOWEND_SHADERS.equals(sortMode) && query.isEmpty();
        int sortField = SORT_NEWEST.equals(sortMode) ? 3 : 2; // 3 = LastUpdated, 2 = Popularity

        StringBuilder url = new StringBuilder(CURSEFORGE_API)
                .append("/mods/search?gameId=").append(CF_GAME_MINECRAFT)
                .append("&classId=").append(classId)
                .append("&pageSize=").append(pageSize)
                .append("&index=").append(index)
                .append("&sortField=").append(sortField)
                .append("&sortOrder=desc");

        if (!query.isEmpty()) {
            url.append("&searchFilter=").append(URLEncoder.encode(query, "UTF-8"));
        } else if (isFpsFilter) {
            url.append("&categoryId=6814");
        } else if (isLowEndShader) {
            url.append("&searchFilter=").append(URLEncoder.encode("fast", "UTF-8"));
        }
        if (!mcVersion.isEmpty() && !TYPE_MODPACK.equals(contentType)) {
            url.append("&gameVersion=").append(URLEncoder.encode(mcVersion, "UTF-8"));
        }
        int loaderType = TYPE_MOD.equals(contentType) ? mapCurseForgeLoaderType(loader) : 0;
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

                if (isFpsFilter && isShaderOrVisualMod(slug, title, desc)) continue;
                boolean heavy = TYPE_SHADER.equals(contentType) && isHeavyShader(slug, title, desc);
                if (isLowEndShader && heavy) continue;

                items.add(new StoreModItem(String.valueOf(cfId), slug, BADGE_CF, contentType, title, desc, icon, downloads, cfId, heavy));
            }
        }

        boolean hasMore = (index + pageSize) < Math.min(totalCount, 10000) && data != null && data.size() > 0;
        return new SearchPage(items, totalCount, hasMore, false);
    }

    // ==================== PROJECT DETAILS (GALLERY + VERSION PICKER + DEPS) ====================
    @NonNull
    public static ProjectDetails fetchProjectDetails(
            @NonNull StoreModItem item,
            @NonNull String mcVersion,
            @NonNull String loader
    ) throws IOException {
        if (BADGE_CF.equals(item.source)) {
            return fetchCurseForgeDetails(item, mcVersion, loader);
        }
        return fetchModrinthDetails(item, mcVersion, loader);
    }

    @NonNull
    private static ProjectDetails fetchModrinthDetails(
            @NonNull StoreModItem item,
            @NonNull String mcVersion,
            @NonNull String loader
    ) throws IOException {
        String projBody = httpGet(MODRINTH_API + "/project/" + URLEncoder.encode(item.id, "UTF-8"), null);
        JsonObject proj = JsonParser.parseString(projBody).getAsJsonObject();

        String fullDesc = getStr(proj, "body", item.description);
        if (fullDesc.length() > 1200) fullDesc = fullDesc.substring(0, 1197) + "...";
        // Strip raw markdown image tags so plain TextView stays neat
        fullDesc = fullDesc.replaceAll("!\\[[^]]*]\\([^)]*\\)", "").trim();

        List<String> gallery = new ArrayList<>();
        if (proj.has("gallery") && proj.get("gallery").isJsonArray()) {
            JsonArray arr = proj.getAsJsonArray("gallery");
            for (int i = 0; i < Math.min(4, arr.size()); i++) {
                JsonObject img = arr.get(i).getAsJsonObject();
                String url = getStr(img, "url", "");
                if (!url.isEmpty()) gallery.add(url);
            }
        }

        StringBuilder verUrl = new StringBuilder(MODRINTH_API)
                .append("/project/").append(URLEncoder.encode(item.id, "UTF-8")).append("/version?");
        boolean hasParam = false;
        if (TYPE_MOD.equals(item.contentType) && !loader.isEmpty()) {
            verUrl.append("loaders=").append(URLEncoder.encode("[\"" + loader + "\"]", "UTF-8"));
            hasParam = true;
        }
        if (!TYPE_MODPACK.equals(item.contentType) && !mcVersion.isEmpty()) {
            if (hasParam) verUrl.append("&");
            verUrl.append("game_versions=").append(URLEncoder.encode("[\"" + mcVersion + "\"]", "UTF-8"));
        }

        JsonArray verArr = JsonParser.parseString(httpGet(verUrl.toString(), null)).getAsJsonArray();
        if (verArr.size() == 0) {
            verArr = JsonParser.parseString(httpGet(MODRINTH_API + "/project/" + URLEncoder.encode(item.id, "UTF-8") + "/version", null)).getAsJsonArray();
        }

        List<VersionOption> options = new ArrayList<>();
        Map<String, String> depTitleCache = new HashMap<>();
        int maxVers = Math.min(18, verArr.size());
        for (int i = 0; i < maxVers; i++) {
            JsonObject v = verArr.get(i).getAsJsonObject();
            String vId = getStr(v, "id", String.valueOf(i));
            String vNum = getStr(v, "version_number", getStr(v, "name", vId));
            String vName = getStr(v, "name", vNum);
            String fileName = "file";
            long sizeBytes = 0L;
            if (v.has("files") && v.getAsJsonArray("files").size() > 0) {
                JsonObject pf = selectPrimaryModrinthFile(v.getAsJsonArray("files"));
                fileName = getStr(pf, "filename", fileName);
                sizeBytes = pf.has("size") && !pf.get("size").isJsonNull() ? pf.get("size").getAsLong() : 0L;
            }
            List<String> reqDeps = new ArrayList<>();
            if (i < 5 && v.has("dependencies") && v.get("dependencies").isJsonArray()) {
                for (JsonElement dEl : v.getAsJsonArray("dependencies")) {
                    if (!dEl.isJsonObject()) continue;
                    JsonObject d = dEl.getAsJsonObject();
                    if (!"required".equalsIgnoreCase(getStr(d, "dependency_type", ""))) continue;
                    String pid = getStr(d, "project_id", "");
                    if (pid.isEmpty()) continue;
                    String t = depTitleCache.get(pid);
                    if (t == null) {
                        t = ModDependencyResolver.fetchModrinthProjectTitle(pid);
                        if (t == null) t = pid;
                        depTitleCache.put(pid, t);
                    }
                    if (!reqDeps.contains(t)) reqDeps.add(t);
                }
            }
            String label = vName.equals(vNum) ? vNum : (vNum + " — " + vName);
            options.add(new VersionOption(vId, label, fileName, sizeBytes, v, reqDeps));
        }

        return new ProjectDetails(fullDesc, gallery, options);
    }

    @NonNull
    private static ProjectDetails fetchCurseForgeDetails(
            @NonNull StoreModItem item,
            @NonNull String mcVersion,
            @NonNull String loader
    ) throws IOException {
        String apiKey = ApiConfig.getCurseForgeApiKey();
        if (apiKey.isEmpty() || "DUMMY".equalsIgnoreCase(apiKey)) {
            throw new IOException("CurseForge API key not configured");
        }
        String body = httpGet(CURSEFORGE_API + "/mods/" + item.curseForgeId, apiKey);
        JsonObject root = JsonParser.parseString(body).getAsJsonObject();
        JsonObject data = root.has("data") && root.get("data").isJsonObject()
                ? root.getAsJsonObject("data") : new JsonObject();

        String fullDesc = getStr(data, "summary", item.description);
        List<String> gallery = new ArrayList<>();
        if (data.has("screenshots") && data.get("screenshots").isJsonArray()) {
            JsonArray sc = data.getAsJsonArray("screenshots");
            for (int i = 0; i < Math.min(4, sc.size()); i++) {
                JsonObject s = sc.get(i).getAsJsonObject();
                String url = getStr(s, "thumbnailUrl", getStr(s, "url", ""));
                if (!url.isEmpty()) gallery.add(url);
            }
        }

        StringBuilder filesUrl = new StringBuilder(CURSEFORGE_API)
                .append("/mods/").append(item.curseForgeId).append("/files?pageSize=15");
        if (!TYPE_MODPACK.equals(item.contentType) && !mcVersion.isEmpty()) {
            filesUrl.append("&gameVersion=").append(URLEncoder.encode(mcVersion, "UTF-8"));
        }
        int lt = TYPE_MOD.equals(item.contentType) ? mapCurseForgeLoaderType(loader) : 0;
        if (lt > 0) filesUrl.append("&modLoaderType=").append(lt);

        JsonObject fRoot = JsonParser.parseString(httpGet(filesUrl.toString(), apiKey)).getAsJsonObject();
        JsonArray files = fRoot.getAsJsonArray("data");
        List<VersionOption> options = new ArrayList<>();
        if (files != null) {
            for (int i = 0; i < Math.min(15, files.size()); i++) {
                JsonObject f = files.get(i).getAsJsonObject();
                String fId = String.valueOf(f.has("id") ? f.get("id").getAsInt() : i);
                String name = getStr(f, "displayName", getStr(f, "fileName", fId));
                String fileName = getStr(f, "fileName", "mod.jar");
                long size = f.has("fileLength") && !f.get("fileLength").isJsonNull()
                        ? f.get("fileLength").getAsLong() : 0L;
                List<String> deps = new ArrayList<>();
                if (f.has("dependencies") && f.get("dependencies").isJsonArray()) {
                    for (JsonElement dEl : f.getAsJsonArray("dependencies")) {
                        if (!dEl.isJsonObject()) continue;
                        JsonObject d = dEl.getAsJsonObject();
                        if (d.has("relationType") && d.get("relationType").getAsInt() == 3) {
                            deps.add("CF#" + d.get("modId").getAsInt());
                        }
                    }
                }
                options.add(new VersionOption(fId, name, fileName, size, f, deps));
            }
        }
        return new ProjectDetails(fullDesc, gallery, options);
    }

    // ==================== INSTALLERS (WITH RECURSIVE DEPENDENCIES) ====================
    @NonNull
    public static InstallResult installItem(
            @NonNull StoreModItem item,
            @Nullable JsonObject preselectedVersionObj,
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File targetDir,
            @Nullable ModDependencyResolver.ProgressCallback callback
    ) throws IOException {
        boolean resolveDeps = TYPE_MOD.equals(item.contentType);
        ModDependencyResolver.ResolutionSummary sum;
        if (BADGE_CF.equals(item.source)) {
            sum = ModDependencyResolver.installCurseForgeRecursive(
                    item.curseForgeId, item.title, preselectedVersionObj, mcVersion, loader, targetDir, resolveDeps, callback);
        } else {
            sum = ModDependencyResolver.installModrinthRecursive(
                    item.id, item.title, preselectedVersionObj, mcVersion, loader, targetDir, resolveDeps, callback);
        }
        return new InstallResult(sum.primaryFileName, sum.installedDependencyNames);
    }

    /**
     * Installs a Modrinth/CurseForge modpack as a brand-new isolated instance using Pojav's native ModpackInstaller.
     */
    public static void installModpackAsNewInstance(@NonNull android.content.Context context,
                                                   @NonNull StoreModItem item) throws IOException {
        ModItem modItem = new ModItem(
                BADGE_CF.equals(item.source) ? Constants.SOURCE_CURSEFORGE : Constants.SOURCE_MODRINTH,
                true,
                item.id,
                item.title,
                item.description,
                item.iconUrl
        );
        ModpackApi api = BADGE_CF.equals(item.source)
                ? new CurseforgeApi(ApiConfig.getCurseForgeApiKey())
                : new ModrinthApi();
        ModDetail detail = api.getModDetails(modItem);
        if (detail == null || detail.versionUrls == null || detail.versionUrls.length == 0) {
            throw new IOException("No downloadable modpack version found");
        }
        api.handleInstallation(context.getApplicationContext(), detail, 0);
    }

    /**
     * 1-Tap Shader Loader Stack Installer:
     *  - Fabric / Quilt -> Iris + Sodium (+ Indium fallback if older Sodium)
     *  - Forge / NeoForge -> Oculus + Embeddium
     */
    @NonNull
    public static List<String> installShaderLoaderStack(
            @NonNull String mcVersion,
            @NonNull String loader,
            @NonNull File modsDir,
            @Nullable ModDependencyResolver.ProgressCallback callback
    ) throws IOException {
        List<String> installed = new ArrayList<>();
        String[] slugs;
        if ("forge".equalsIgnoreCase(loader) || "neoforge".equalsIgnoreCase(loader)) {
            slugs = new String[]{"embeddium", "oculus"};
        } else {
            slugs = new String[]{"sodium", "iris"};
        }
        for (String slug : slugs) {
            ModDependencyResolver.ResolutionSummary sum = ModDependencyResolver.installModrinthRecursive(
                    slug, slug, null, mcVersion, loader, modsDir, true, callback);
            installed.add(slug);
            installed.addAll(sum.installedDependencyNames);
        }
        return installed;
    }

    // ==================== BATCH SHA-1 MOD UPDATE CHECKER (MODRINTH) ====================
    @NonNull
    public static Map<String, UpdateCandidate> checkModrinthUpdates(
            @NonNull File modsDir,
            @NonNull String mcVersion,
            @NonNull String loader
    ) throws IOException {
        Map<String, UpdateCandidate> updates = new HashMap<>();
        File[] files = modsDir.listFiles();
        if (files == null || files.length == 0) return updates;

        Map<String, File> hashToFile = new HashMap<>();
        JsonArray hashesArr = new JsonArray();
        for (File f : files) {
            if (!f.isFile()) continue;
            String n = f.getName().toLowerCase(Locale.US);
            if (!n.endsWith(".jar")) continue;
            String sha1 = computeSha1(f);
            if (sha1 != null) {
                hashToFile.put(sha1, f);
                hashesArr.add(sha1);
            }
        }
        if (hashesArr.size() == 0) return updates;

        JsonObject req = new JsonObject();
        req.add("hashes", hashesArr);
        req.addProperty("algorithm", "sha1");
        JsonArray loadersArr = new JsonArray();
        if (!loader.isEmpty() && !"vanilla".equals(loader)) loadersArr.add(loader);
        req.add("loaders", loadersArr);
        JsonArray gvArr = new JsonArray();
        if (!mcVersion.isEmpty()) gvArr.add(mcVersion);
        req.add("game_versions", gvArr);

        String respBody = httpPost(MODRINTH_API + "/version_files/update", req.toString());
        JsonObject root = JsonParser.parseString(respBody).getAsJsonObject();

        for (Map.Entry<String, JsonElement> entry : root.entrySet()) {
            String hash = entry.getKey();
            File localFile = hashToFile.get(hash);
            if (localFile == null || !entry.getValue().isJsonObject()) continue;
            JsonObject latestVer = entry.getValue().getAsJsonObject();
            if (!latestVer.has("files") || latestVer.getAsJsonArray("files").size() == 0) continue;

            JsonObject primaryFile = selectPrimaryModrinthFile(latestVer.getAsJsonArray("files"));
            String latestHash = "";
            if (primaryFile.has("hashes") && primaryFile.get("hashes").isJsonObject()) {
                latestHash = getStr(primaryFile.getAsJsonObject("hashes"), "sha1", "");
            }
            if (!latestHash.isEmpty() && latestHash.equalsIgnoreCase(hash)) continue;

            String newFileName = getStr(primaryFile, "filename", localFile.getName());
            String dlUrl = getStr(primaryFile, "url", "");
            long size = primaryFile.has("size") && !primaryFile.get("size").isJsonNull()
                    ? primaryFile.get("size").getAsLong() : 0L;
            String verNum = getStr(latestVer, "version_number", "new");
            if (!dlUrl.isEmpty() && !newFileName.equals(localFile.getName())) {
                updates.put(localFile.getName(), new UpdateCandidate(localFile.getName(), verNum, newFileName, dlUrl, size));
            }
        }
        return updates;
    }

    public static void applyModUpdate(@NonNull File modsDir, @NonNull UpdateCandidate candidate) throws IOException {
        File dst = new File(modsDir, candidate.newFileName);
        httpDownload(candidate.downloadUrl, dst, null);
        if (!candidate.localFileName.equals(candidate.newFileName)) {
            File oldFile = new File(modsDir, candidate.localFileName);
            if (oldFile.exists()) oldFile.delete();
        }
    }

    // ==================== SHARED RESOLVERS & DOWNLOADERS ====================
    @Nullable
    static JsonObject resolveModrinthBestVersion(@NonNull String projectId,
                                                 @NonNull String mcVersion,
                                                 @NonNull String loader) throws IOException {
        StringBuilder url = new StringBuilder(MODRINTH_API)
                .append("/project/").append(URLEncoder.encode(projectId, "UTF-8")).append("/version?");
        boolean hasParam = false;
        if (!loader.isEmpty() && !"vanilla".equalsIgnoreCase(loader)) {
            url.append("loaders=").append(URLEncoder.encode("[\"" + loader + "\"]", "UTF-8"));
            hasParam = true;
        }
        if (!mcVersion.isEmpty()) {
            if (hasParam) url.append("&");
            url.append("game_versions=").append(URLEncoder.encode("[\"" + mcVersion + "\"]", "UTF-8"));
        }

        JsonArray versions = JsonParser.parseString(httpGet(url.toString(), null)).getAsJsonArray();
        if (versions.size() == 0 && !loader.isEmpty() && !"vanilla".equalsIgnoreCase(loader)) {
            String fb = MODRINTH_API + "/project/" + URLEncoder.encode(projectId, "UTF-8")
                    + "/version?loaders=" + URLEncoder.encode("[\"" + loader + "\"]", "UTF-8");
            versions = JsonParser.parseString(httpGet(fb, null)).getAsJsonArray();
        }
        if (versions.size() == 0) {
            String any = MODRINTH_API + "/project/" + URLEncoder.encode(projectId, "UTF-8") + "/version";
            versions = JsonParser.parseString(httpGet(any, null)).getAsJsonArray();
        }
        if (versions.size() == 0) return null;
        return versions.get(0).getAsJsonObject();
    }

    @NonNull
    static String downloadModrinthVersionFile(@NonNull JsonObject versionObj, @NonNull File targetDir) throws IOException {
        JsonArray files = versionObj.getAsJsonArray("files");
        if (files == null || files.size() == 0) throw new IOException("Version has no downloadable files");
        JsonObject target = selectPrimaryModrinthFile(files);
        String fileUrl = getStr(target, "url", "");
        String fileName = getStr(target, "filename", "content.jar");
        File dest = new File(targetDir, fileName);
        if (!dest.exists() || dest.length() == 0) {
            httpDownload(fileUrl, dest, null);
        }
        return fileName;
    }

    @Nullable
    static JsonObject resolveCurseForgeBestFile(int modId, @NonNull String mcVersion,
                                                @NonNull String loader, @NonNull String apiKey) throws IOException {
        StringBuilder url = new StringBuilder(CURSEFORGE_API)
                .append("/mods/").append(modId).append("/files?pageSize=10");
        if (!mcVersion.isEmpty()) {
            url.append("&gameVersion=").append(URLEncoder.encode(mcVersion, "UTF-8"));
        }
        int loaderType = mapCurseForgeLoaderType(loader);
        if (loaderType > 0) url.append("&modLoaderType=").append(loaderType);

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

    @NonNull
    static String downloadCurseForgeFileObj(@NonNull JsonObject fileObj, int modId,
                                            @NonNull File targetDir, @NonNull String apiKey) throws IOException {
        String dlUrl = getStr(fileObj, "downloadUrl", "");
        String fileName = getStr(fileObj, "fileName", "cf-mod-" + modId + ".jar");
        if (dlUrl.isEmpty()) {
            int fileId = fileObj.has("id") ? fileObj.get("id").getAsInt() : 0;
            if (fileId > 0) {
                int p1 = fileId / 1000;
                int p2 = fileId % 1000;
                dlUrl = "https://edge.forgecdn.net/files/" + p1 + "/" + p2 + "/" + URLEncoder.encode(fileName, "UTF-8");
            }
        }
        if (dlUrl.isEmpty()) throw new IOException("CurseForge file download is restricted by author");

        File dest = new File(targetDir, fileName);
        if (!dest.exists() || dest.length() == 0) {
            httpDownload(dlUrl, dest, apiKey);
        }
        return fileName;
    }

    @NonNull
    private static JsonObject selectPrimaryModrinthFile(@NonNull JsonArray files) {
        for (JsonElement el : files) {
            JsonObject f = el.getAsJsonObject();
            if (f.has("primary") && f.get("primary").getAsBoolean()) return f;
        }
        return files.get(0).getAsJsonObject();
    }

    private static int mapCurseForgeClassId(@NonNull String contentType) {
        if (TYPE_SHADER.equals(contentType)) return CF_CLASS_SHADERS;
        if (TYPE_RESOURCEPACK.equals(contentType)) return CF_CLASS_RESOURCEPACKS;
        if (TYPE_MODPACK.equals(contentType)) return CF_CLASS_MODPACKS;
        return CF_CLASS_MODS;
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

    public static boolean isHeavyShader(String slug, String title, String desc) {
        String combined = (slug + " " + title + " " + desc).toLowerCase(Locale.US);
        for (String kw : HEAVY_SHADER_KEYWORDS) {
            if (combined.contains(kw)) return true;
        }
        return false;
    }

    private static int rankSlug(List<String> rankedList, String slug) {
        if (slug == null) return 999;
        int idx = rankedList.indexOf(slug.toLowerCase(Locale.US));
        return idx >= 0 ? idx : 999;
    }

    @Nullable
    private static String computeSha1(@NonNull File file) {
        try (InputStream in = new BufferedInputStream(new FileInputStream(file))) {
            MessageDigest digest = MessageDigest.getInstance("SHA-1");
            byte[] buf = new byte[16384];
            int n;
            while ((n = in.read(buf)) != -1) digest.update(buf, 0, n);
            byte[] hash = digest.digest();
            StringBuilder sb = new StringBuilder(hash.length * 2);
            for (byte b : hash) sb.append(String.format(Locale.US, "%02x", b & 0xFF));
            return sb.toString();
        } catch (Throwable ignored) {
            return null;
        }
    }

    @NonNull
    private static String getStr(JsonObject obj, String key, String fallback) {
        if (obj.has(key) && !obj.get(key).isJsonNull()) return obj.get(key).getAsString();
        return fallback;
    }

    @NonNull
    static String httpGet(@NonNull String urlStr, @Nullable String cfApiKey) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setConnectTimeout(10000);
        conn.setReadTimeout(12000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.2.0");
        conn.setRequestProperty("Accept", "application/json");
        if (cfApiKey != null && !cfApiKey.isEmpty()) conn.setRequestProperty("x-api-key", cfApiKey);
        try {
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) throw new IOException("HTTP " + code);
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

    @NonNull
    private static String httpPost(@NonNull String urlStr, @NonNull String jsonBody) throws IOException {
        HttpURLConnection conn = (HttpURLConnection) new URL(urlStr).openConnection();
        conn.setRequestMethod("POST");
        conn.setDoOutput(true);
        conn.setConnectTimeout(10000);
        conn.setReadTimeout(15000);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.2.0");
        conn.setRequestProperty("Content-Type", "application/json");
        conn.setRequestProperty("Accept", "application/json");
        byte[] bytes = jsonBody.getBytes(StandardCharsets.UTF_8);
        conn.setFixedLengthStreamingMode(bytes.length);
        try {
            try (OutputStream os = conn.getOutputStream()) {
                os.write(bytes);
            }
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) throw new IOException("HTTP " + code);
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
        conn.setReadTimeout(35000);
        conn.setInstanceFollowRedirects(true);
        conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.2.0");
        if (cfApiKey != null && !cfApiKey.isEmpty()) conn.setRequestProperty("x-api-key", cfApiKey);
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
            if (!tmp.renameTo(dest)) throw new IOException("Could not save file");
        } finally {
            if (tmp.exists()) tmp.delete();
            conn.disconnect();
        }
    }
}
