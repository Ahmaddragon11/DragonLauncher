package com.ahmaddragon.dragonlauncher;

import android.annotation.SuppressLint;
import android.app.ActivityManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.Build;
import android.util.Log;

import androidx.annotation.NonNull;

import net.kdt.pojavlaunch.Architecture;
import net.kdt.pojavlaunch.Logger;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.File;
import java.io.FileReader;
import java.io.FileWriter;
import java.io.IOException;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.CopyOnWriteArrayList;

/**
 * Core hardware-aware optimization & fast-boot acceleration engine for weak/low-end Android devices.
 *
 * Single Source of Truth for:
 *  - Performance profiles (POTATO / PERFORMANCE / BALANCED / CUSTOM) with synchronous commit() & broadcast listeners
 *  - Fast-boot JVM flags (TieredStopAtLevel=1 C1-only JIT, SerialGC, -Xms128m, safe -Xmx, no FML early window/LWJGL debug)
 *  - Persistent GL4ES shader disk cache + LIBGL_MIPMAP=0 + LIBGL_BATCH=1 + LIBGL_NOERROR=1
 *  - Pre-launch launcher RAM purge (evicts mod icon caches + GC right before starting :game process)
 *  - Pre-launch options.txt lightweight patcher (preserves controls, language, and servers)
 */
public final class DragonLowEndEngine {
    private static final String TAG = "DragonLowEndEngine";

    public static final String PREF_INITIALIZED = "dragon_lowend_initialized";
    public static final String PREF_ENGINE_SCHEMA = "dragon_engine_schema_ver";
    private static final int ENGINE_SCHEMA_VER = 2;

    public static final String PREF_PROFILE = "dragon_perf_profile";
    public static final String PREF_GPU_REDUCTION_PCT = "dragon_gpu_reduction_pct";
    public static final String PREF_AUTO_PATCH_OPTIONS = "dragon_auto_patch_options";
    public static final String PREF_RENDER_DISTANCE = "dragon_render_distance";
    public static final String PREF_GL_SHRINK = "dragon_gl_shrink";
    public static final String PREF_GL_DISABLE_MIPMAP = "dragon_gl_disable_mipmap";
    public static final String PREF_GL_SKIP_TEX_COPIES = "dragon_gl_skip_tex_copies";
    public static final String PREF_USE_SERIAL_GC = "dragon_use_serial_gc";
    public static final String PREF_MEMORY_GUARD = "dragon_memory_guard";
    public static final String PREF_SHOW_HUD = "dragon_show_hud";
    public static final String PREF_ANTI_OVERHEAT = "dragon_anti_overheat";

    public interface ProfileChangeListener {
        void onPerformanceProfileChanged(@NonNull DragonPerformanceProfile profile);
    }

    private static final CopyOnWriteArrayList<ProfileChangeListener> sListeners = new CopyOnWriteArrayList<>();

    private DragonLowEndEngine() {}

    public static void addProfileChangeListener(@NonNull ProfileChangeListener listener) {
        if (!sListeners.contains(listener)) {
            sListeners.add(listener);
        }
    }

    public static void removeProfileChangeListener(@NonNull ProfileChangeListener listener) {
        sListeners.remove(listener);
    }

    public static void notifyProfileChanged(@NonNull DragonPerformanceProfile profile) {
        for (ProfileChangeListener l : sListeners) {
            try {
                l.onPerformanceProfileChanged(profile);
            } catch (Throwable ignored) {}
        }
    }

    public static class DeviceInfo {
        public final int totalRamMb;
        public final int availRamMb;
        public final int cpuCores;
        public final boolean isLowRamFlag;
        public final boolean is32Bit;
        public final DragonPerformanceProfile recommendedProfile;

        public DeviceInfo(int totalRamMb, int availRamMb, int cpuCores, boolean isLowRamFlag, boolean is32Bit, DragonPerformanceProfile recommended) {
            this.totalRamMb = totalRamMb;
            this.availRamMb = availRamMb;
            this.cpuCores = cpuCores;
            this.isLowRamFlag = isLowRamFlag;
            this.is32Bit = is32Bit;
            this.recommendedProfile = recommended;
        }
    }

    public static DeviceInfo analyzeDevice(Context ctx) {
        ActivityManager am = (ActivityManager) ctx.getSystemService(Context.ACTIVITY_SERVICE);
        int totalMb = Tools.getTotalDeviceMemory(ctx);
        int availMb = totalMb / 2;
        boolean lowRam = false;
        if (am != null) {
            ActivityManager.MemoryInfo mi = new ActivityManager.MemoryInfo();
            am.getMemoryInfo(mi);
            if (mi.totalMem > 0) totalMb = (int) (mi.totalMem / (1024L * 1024L));
            availMb = (int) (mi.availMem / (1024L * 1024L));
            lowRam = am.isLowRamDevice();
        }
        int cores = Math.max(1, Runtime.getRuntime().availableProcessors());
        boolean is32 = Architecture.is32BitsDevice();

        DragonPerformanceProfile rec;
        if (lowRam || totalMb <= 2300 || is32 || Build.VERSION.SDK_INT < Build.VERSION_CODES.O) {
            rec = DragonPerformanceProfile.POTATO;
        } else if (totalMb <= 4400 || cores <= 4) {
            rec = DragonPerformanceProfile.PERFORMANCE;
        } else {
            rec = DragonPerformanceProfile.BALANCED;
        }

        return new DeviceInfo(totalMb, availMb, cores, lowRam, is32, rec);
    }

    /**
     * Runs once on first app launch to auto-tune weak devices safely without ever
     * overwriting user changes later.
     */
    @SuppressLint("ApplySharedPref")
    public static void ensureInitialAutoTune(Context ctx) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        if (prefs.getBoolean(PREF_INITIALIZED, false)) return;

        DeviceInfo info = analyzeDevice(ctx);
        Log.i(TAG, "First-run device scan: totalRam=" + info.totalRamMb + "MB, cores=" + info.cpuCores
                + ", 32bit=" + info.is32Bit + ", recommended=" + info.recommendedProfile.id);
        prefs.edit()
                .putBoolean(PREF_INITIALIZED, true)
                .putInt(PREF_ENGINE_SCHEMA, ENGINE_SCHEMA_VER)
                .commit();
        applyProfile(ctx, info.recommendedProfile);
    }

    /**
     * Repairs State Desync from older versions (where PREF_PROFILE was "potato" while
     * resolutionRatio was still 100%). Guarantees Single Source of Truth across all screens.
     */
    @SuppressLint("ApplySharedPref")
    public static void ensureProfileConsistency(Context ctx) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        DragonPerformanceProfile active = getCurrentProfile();
        int schemaVer = prefs.getInt(PREF_ENGINE_SCHEMA, 1);
        int storedRes = prefs.getInt("resolutionRatio", -1);

        if (active != DragonPerformanceProfile.CUSTOM) {
            if (schemaVer < ENGINE_SCHEMA_VER || storedRes != active.resolutionPercent) {
                Log.i(TAG, "Reconciling desynced profile " + active.id
                        + " (storedRes=" + storedRes + " -> expected=" + active.resolutionPercent + ")");
                applyProfile(ctx, active);
                prefs.edit().putInt(PREF_ENGINE_SCHEMA, ENGINE_SCHEMA_VER).commit();
            } else {
                // Ensure static field matches persisted preference
                LauncherPreferences.PREF_SCALE_FACTOR = storedRes / 100f;
            }
        } else if (schemaVer < ENGINE_SCHEMA_VER) {
            prefs.edit().putInt(PREF_ENGINE_SCHEMA, ENGINE_SCHEMA_VER).commit();
        }
    }

    /**
     * Switches to CUSTOM profile cleanly when the user manually drags resolution/RD/RAM sliders
     * in Settings so the active preset badge never contradicts actual applied values.
     */
    @SuppressLint("ApplySharedPref")
    public static void markCustomProfile(Context ctx) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        int resPct = Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f);
        prefs.edit()
                .putString(PREF_PROFILE, DragonPerformanceProfile.CUSTOM.id)
                .putInt(PREF_GPU_REDUCTION_PCT, estimateGpuSavingsPercent(resPct))
                .commit();
        notifyProfileChanged(DragonPerformanceProfile.CUSTOM);
    }

    public static DragonPerformanceProfile getCurrentProfile() {
        if (LauncherPreferences.DEFAULT_PREF == null) return DragonPerformanceProfile.PERFORMANCE;
        return DragonPerformanceProfile.fromId(
                LauncherPreferences.DEFAULT_PREF.getString(PREF_PROFILE, DragonPerformanceProfile.PERFORMANCE.id));
    }

    public static int computeSafeRamMb(Context ctx, DragonPerformanceProfile profile) {
        DeviceInfo info = analyzeDevice(ctx);
        int target = (info.totalRamMb * profile.ramCapPercent) / 100;
        target = Math.max(profile.ramMinMb, Math.min(profile.ramMaxMb, target));
        if (info.is32Bit) {
            target = Math.min(target, 640);
        }
        // Leave headroom so Android LMK / zRAM thrashing doesn't freeze or kill the JVM
        int hardCeiling = Math.max(296, info.totalRamMb - 768);
        if (info.totalRamMb <= 2150) {
            // 45%–55% usable RAM (~512–640MB on 2GB phones) avoids Linux zRAM thrashing
            hardCeiling = Math.min(hardCeiling, 624);
        }
        target = Math.min(target, hardCeiling);
        // Round to multiple of 16MB
        return Math.max(288, (target / 16) * 16);
    }

    /**
     * Evaluates RAM safety health for the active allocation:
     *  0 = Safe (Green) | 1 = Elevated (Amber) | 2 = OOM / zRAM Thrash Risk (Red)
     */
    public static int evaluateRamHealth(Context ctx, int allocatedMb) {
        DeviceInfo info = analyzeDevice(ctx);
        if (info.totalRamMb <= 0) return 0;
        float ratio = (float) allocatedMb / (float) info.totalRamMb;
        if (allocatedMb > info.totalRamMb - 550 || ratio > 0.56f || (info.is32Bit && allocatedMb > 768)) {
            return 2; // Red - crash risk
        }
        if (allocatedMb > info.availRamMb + 140 || ratio > 0.44f) {
            return 1; // Orange - elevated
        }
        return 0; // Green - safe
    }

    @SuppressLint("ApplySharedPref")
    public static void applyProfile(Context ctx, DragonPerformanceProfile profile) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        SharedPreferences.Editor ed = prefs.edit();
        ed.putString(PREF_PROFILE, profile.id);
        ed.putInt(PREF_ENGINE_SCHEMA, ENGINE_SCHEMA_VER);

        if (profile != DragonPerformanceProfile.CUSTOM) {
            int safeRam = computeSafeRamMb(ctx, profile);
            int gpuReduction = estimateGpuSavingsPercent(profile.resolutionPercent);
            ed.putInt("resolutionRatio", profile.resolutionPercent);
            ed.putInt(PREF_GPU_REDUCTION_PCT, gpuReduction);
            ed.putString("renderer", profile.renderer);
            ed.putInt("allocation", safeRam);
            ed.putInt(PREF_RENDER_DISTANCE, profile.renderDistance);
            ed.putString(PREF_GL_SHRINK, profile.glShrinkMode);
            ed.putBoolean(PREF_GL_DISABLE_MIPMAP, profile.disableMipmap);
            ed.putBoolean(PREF_GL_SKIP_TEX_COPIES, profile.skipTexCopies);
            ed.putBoolean(PREF_USE_SERIAL_GC, profile.useSerialGc);
            ed.putBoolean(PREF_AUTO_PATCH_OPTIONS, true);
            ed.putBoolean(PREF_MEMORY_GUARD, true);
            ed.putBoolean("force_vsync", false);
            ed.putBoolean("vsync_in_zink", false);
            ed.putBoolean("alternate_surface", true);
            ed.putBoolean("sustainedPerformance", profile == DragonPerformanceProfile.POTATO);
            ed.putBoolean("bigCoreAffinity", profile == DragonPerformanceProfile.PERFORMANCE);
            ed.putBoolean(PREF_ANTI_OVERHEAT, profile == DragonPerformanceProfile.POTATO);
        } else {
            int curRes = prefs.getInt("resolutionRatio", Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100f));
            ed.putInt(PREF_GPU_REDUCTION_PCT, estimateGpuSavingsPercent(curRes));
            ed.putBoolean(PREF_AUTO_PATCH_OPTIONS, false);
        }
        // Synchronous commit guarantees :game process sees identical values immediately
        ed.commit();
        LauncherPreferences.loadPreferences(ctx);
        if (profile != DragonPerformanceProfile.CUSTOM) {
            LauncherPreferences.PREF_SCALE_FACTOR = profile.resolutionPercent / 100f;
        }
        notifyProfileChanged(profile);
    }

    /**
     * Injects GL4ES / graphics low-end environment variables and persistent disk shader cache
     * right before JVM startup to slash initial graphics stall time.
     */
    public static void injectGlEnvironment(Map<String, String> envMap) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;

        DragonPerformanceProfile profile = getCurrentProfile();
        String renderer = Tools.LOCAL_RENDERER != null ? Tools.LOCAL_RENDERER : LauncherPreferences.PREF_RENDERER;
        boolean isGl4es = renderer == null || renderer.equals("opengles2");

        // Persistent GLES / GL4ES shader disk cache so shaders aren't recompiled every boot
        if (Tools.DIR_CACHE != null) {
            File shaderCacheDir = new File(Tools.DIR_CACHE, "dragon_gl_shader_cache");
            if (!shaderCacheDir.exists()) shaderCacheDir.mkdirs();
            String cachePath = shaderCacheDir.getAbsolutePath();
            envMap.put("LIBGL_SHADERCONVERTER", "1");
            envMap.put("LIBGL_CACHE_DIR", cachePath);
            envMap.put("MESA_SHADER_CACHE_DIR", cachePath);
            envMap.put("MESA_GLSL_CACHE_DISABLE", "false");
        }

        if (isGl4es) {
            boolean disableMipmap = prefs.getBoolean(PREF_GL_DISABLE_MIPMAP, profile.disableMipmap);
            boolean skipTexCopies = prefs.getBoolean(PREF_GL_SKIP_TEX_COPIES, profile.skipTexCopies);
            String shrinkMode = prefs.getString(PREF_GL_SHRINK, profile.glShrinkMode);

            if (disableMipmap || profile == DragonPerformanceProfile.POTATO || profile == DragonPerformanceProfile.PERFORMANCE) {
                envMap.put("LIBGL_MIPMAP", "0");
            }
            if (skipTexCopies) {
                envMap.put("LIBGL_SKIPTEXCOPIES", "1");
            }
            if (shrinkMode != null && !"0".equals(shrinkMode)) {
                envMap.put("LIBGL_SHRINK", shrinkMode);
            }
            // Safe GL4ES fast-boot & batching flags (never set LIBGL_FB=3 which breaks MC 1.15+ FBOs)
            envMap.put("LIBGL_BATCH", "1");
            envMap.put("LIBGL_NOERROR", "1");
            envMap.put("LIBGL_SILENTSTUB", "1");
        }

        if (prefs.getBoolean(PREF_ANTI_OVERHEAT, false)) {
            envMap.remove("POJAV_BIG_CORE_AFFINITY");
        }

        Logger.appendToLog("[DragonBoost] Profile=" + profile.id
                + " Res=" + Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100) + "%"
                + " Renderer=" + renderer
                + " Batch=" + envMap.get("LIBGL_BATCH")
                + " Mipmap=" + envMap.get("LIBGL_MIPMAP"));
    }

    /**
     * Appends surgically tuned Fast-Boot JVM flags for weak ARM devices:
     *  - -XX:+TieredCompilation -XX:TieredStopAtLevel=1 (disables heavy C2 JIT, cuts boot time dramatically)
     *  - -XX:+UseSerialGC (lowest RAM overhead & fastest boot on 2GB devices)
     *  - -Dfml.earlyprogresswindow=false & -Dorg.lwjgl.util.Debug=false
     *  - -Djava.net.preferIPv4Stack=true & -XX:-UsePerfData
     */
    public static void appendLowEndJvmArgs(List<String> userArgs, List<String> loaderJvmArgs, int javaMajorVersion, int ramMb) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;

        boolean gcAlreadySpecified = hasGcFlag(userArgs) || hasGcFlag(loaderJvmArgs);
        boolean tieredAlreadySpecified = hasTieredFlag(userArgs) || hasTieredFlag(loaderJvmArgs);

        DragonPerformanceProfile profile = getCurrentProfile();
        boolean isLowEndMode = profile == DragonPerformanceProfile.POTATO || profile == DragonPerformanceProfile.PERFORMANCE;
        // Respect explicit user choice in Settings; only force SerialGC as an OOM safeguard <= 448MB
        boolean useSerial = prefs.contains(PREF_USE_SERIAL_GC)
                ? (prefs.getBoolean(PREF_USE_SERIAL_GC, profile.useSerialGc) || ramMb <= 448)
                : (profile.useSerialGc || ramMb <= 640 || isLowEndMode);

        if (!gcAlreadySpecified) {
            if (useSerial) {
                userArgs.add("-XX:+UseSerialGC");
                Logger.appendToLog("[DragonBoost] JVM GC: SerialGC (fast-boot low-RAM mode)");
            } else {
                userArgs.add("-XX:+UseG1GC");
                userArgs.add("-XX:+UnlockExperimentalVMOptions");
                userArgs.add("-XX:+ParallelRefProcEnabled");
                userArgs.add("-XX:G1NewSizePercent=20");
                userArgs.add("-XX:G1ReservePercent=15");
                userArgs.add("-XX:MaxGCPauseMillis=45");
                userArgs.add("-XX:G1HeapRegionSize=" + (ramMb >= 768 ? "16M" : "8M"));
                Logger.appendToLog("[DragonBoost] JVM GC: Tuned Low-Pause G1GC");
            }
        }

        // Release soft-referenced caches much faster on constrained mobile RAM (default is 1000ms/MB!)
        if (!hasArgPrefix(userArgs, "-XX:SoftRefLRUPolicyMSPerMB")) {
            userArgs.add("-XX:SoftRefLRUPolicyMSPerMB=" + (isLowEndMode ? "50" : "250"));
        }

        // Fast-Boot C1-only JIT for POTATO & PERFORMANCE modes — eliminates 10+ minute C2 thrashing on 2GB ARM CPUs
        if (!tieredAlreadySpecified && isLowEndMode) {
            userArgs.add("-XX:+TieredCompilation");
            userArgs.add("-XX:TieredStopAtLevel=1");
            if (!hasArgPrefix(userArgs, "-XX:CICompilerCount")) {
                userArgs.add("-XX:CICompilerCount=1");
            }
            Logger.appendToLog("[DragonBoost] JVM JIT: Fast C1-Only Mode (TieredStopAtLevel=1)");
        } else if (!hasArgPrefix(userArgs, "-XX:CICompilerCount") && profile != DragonPerformanceProfile.CUSTOM) {
            userArgs.add("-XX:CICompilerCount=2");
        }

        // Disable LWJGL debug logging & Forge early progress window for faster startup
        if (!hasArgPrefix(userArgs, "-Dorg.lwjgl.util.Debug")) {
            userArgs.add("-Dorg.lwjgl.util.Debug=false");
        }
        if (!hasArgPrefix(userArgs, "-Dfml.earlyprogresswindow")) {
            userArgs.add("-Dfml.earlyprogresswindow=false");
        }

        // Java 8 class verification skip speeds up Vanilla/Forge 1.7–1.16 boot significantly
        if (javaMajorVersion == 8 && !hasArgPrefix(userArgs, "-Xverify:") && !hasArgPrefix(userArgs, "-noverify")) {
            userArgs.add("-Xverify:none");
        }

        // Avoid IPv6 DNS resolution stalls on mobile networks during launch
        if (!hasArgPrefix(userArgs, "-Djava.net.preferIPv4Stack")) {
            userArgs.add("-Djava.net.preferIPv4Stack=true");
        }

        if (!hasArgPrefix(userArgs, "-XX:-UsePerfData") && !hasArgPrefix(userArgs, "-XX:+UsePerfData")) {
            userArgs.add("-XX:-UsePerfData");
        }
    }

    private static boolean hasGcFlag(List<String> args) {
        if (args == null) return false;
        for (String arg : args) {
            if (arg != null && arg.startsWith("-XX:+Use") && arg.endsWith("GC")) return true;
        }
        return false;
    }

    private static boolean hasTieredFlag(List<String> args) {
        if (args == null) return false;
        for (String arg : args) {
            if (arg != null && (arg.contains("TieredCompilation") || arg.contains("TieredStopAtLevel"))) return true;
        }
        return false;
    }

    private static boolean hasArgPrefix(List<String> args, String prefix) {
        for (String a : args) {
            if (a != null && a.startsWith(prefix)) return true;
        }
        return false;
    }

    /**
     * Safely clamps RAM allocation when Memory Guard is enabled so weak phones don't OOM-crash or thrash zRAM.
     */
    public static int guardRamAllocation(Context ctx, int requestedMb) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null || !prefs.getBoolean(PREF_MEMORY_GUARD, true)) return requestedMb;

        DeviceInfo info = analyzeDevice(ctx);
        int maxSafe = Math.max(296, (int) (info.totalRamMb * 0.55f));
        if (info.totalRamMb <= 2150) {
            maxSafe = Math.min(maxSafe, 640);
        }
        if (info.is32Bit) {
            maxSafe = Math.min(maxSafe, 696);
        }
        if (info.availRamMb > 0 && info.availRamMb < 420 && requestedMb > 512) {
            Logger.appendToLog("[DragonBoost] Low free RAM detected (" + info.availRamMb + "MB) — capping heap safely");
            maxSafe = Math.min(maxSafe, Math.max(384, info.availRamMb + 144));
        }
        if (requestedMb > maxSafe) {
            Logger.appendToLog("[DragonBoost] Memory Guard clamped RAM from " + requestedMb + "MB to " + maxSafe + "MB");
            return Math.max(288, (maxSafe / 16) * 16);
        }
        return requestedMb;
    }

    /**
     * Patches Minecraft's options.txt cleanly before launch to enforce low-end graphics settings
     * while preserving all user keybinds, language, audio volumes, and servers.
     */
    public static void optimizeMinecraftOptions(File gameDir) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null || gameDir == null) return;
        DragonPerformanceProfile profile = getCurrentProfile();
        boolean autoPatch = prefs.getBoolean(PREF_AUTO_PATCH_OPTIONS, profile != DragonPerformanceProfile.CUSTOM);
        if (!autoPatch || profile == DragonPerformanceProfile.CUSTOM) return;

        File optionsFile = new File(gameDir, "options.txt");
        LinkedHashMap<String, String> map = new LinkedHashMap<>();

        if (optionsFile.exists() && optionsFile.isFile()) {
            try (BufferedReader reader = new BufferedReader(new FileReader(optionsFile))) {
                String line;
                while ((line = reader.readLine()) != null) {
                    int idx = line.indexOf(':');
                    if (idx > 0) {
                        map.put(line.substring(0, idx), line.substring(idx + 1));
                    }
                }
            } catch (IOException e) {
                Log.w(TAG, "Failed reading options.txt for Dragon optimization", e);
            }
        }

        int renderDist = prefs.getInt(PREF_RENDER_DISTANCE, profile.renderDistance);
        renderDist = Math.max(2, Math.min(16, renderDist));
        int simDist = Math.max(2, Math.min(renderDist, profile.simulationDistance));

        map.put("renderDistance", String.valueOf(renderDist));
        map.put("simulationDistance", String.valueOf(simDist));
        map.put("particles", String.valueOf(profile.particles));
        map.put("fancyGraphics", "false");
        map.put("graphicsMode", "0");
        String existingClouds = map.get("renderClouds");
        if (existingClouds != null && existingClouds.startsWith("\"")) {
            map.put("renderClouds", "\"" + profile.clouds + "\"");
        } else {
            map.put("renderClouds", profile.clouds);
        }
        map.put("clouds", "false".equals(profile.clouds) ? "false" : "true");
        map.put("entityShadows", String.valueOf(profile.entityShadows));
        map.put("mipmapLevels", String.valueOf(profile.mipmapLevels));
        map.put("biomeBlendRadius", String.valueOf(profile.biomeBlendRadius));
        map.put("enableVsync", "false");
        map.put("maxFps", String.valueOf(profile.maxFps));
        map.put("bobView", "false");
        map.put("entityDistanceScaling", String.format(Locale.US, "%.2f", profile.entityDistanceScaling));

        String existingAo = map.get("ao");
        if (existingAo != null) {
            if ("true".equalsIgnoreCase(existingAo) || "false".equalsIgnoreCase(existingAo)) {
                map.put("ao", String.valueOf(profile.smoothLighting));
            } else {
                map.put("ao", profile.smoothLighting ? "1" : "0");
            }
        } else {
            map.put("ao", profile.smoothLighting ? "1" : "0");
        }

        try {
            if (optionsFile.getParentFile() != null) {
                optionsFile.getParentFile().mkdirs();
            }
            try (BufferedWriter writer = new BufferedWriter(new FileWriter(optionsFile, false))) {
                for (Map.Entry<String, String> entry : map.entrySet()) {
                    writer.write(entry.getKey());
                    writer.write(':');
                    writer.write(entry.getValue());
                    writer.newLine();
                }
            }
            Logger.appendToLog("[DragonBoost] Patched options.txt (RD=" + renderDist
                    + ", Sim=" + simDist + ", Particles=" + profile.particles + ", Mipmap=" + profile.mipmapLevels + ")");
        } catch (IOException e) {
            Log.w(TAG, "Failed writing optimized options.txt", e);
        }
    }

    /**
     * Pre-Launch Memory Purge: clears launcher-side icon/store caches and triggers GC right
     * before launching MinecraftActivity so maximum physical RAM is handed to the JVM.
     */
    public static void purgeLauncherMemoryBeforeLaunch(Context ctx) {
        try {
            if (ctx != null) {
                DragonModIconLoader.getInstance(ctx).clearMemoryCache();
            }
        } catch (Throwable ignored) {}
        try {
            Runtime.getRuntime().gc();
        } catch (Throwable ignored) {}
    }

    public static void trimMemoryBeforeLaunch() {
        try {
            Runtime.getRuntime().gc();
        } catch (Throwable ignored) {}
    }

    public static void requestManualRamTrim() {
        try {
            Runtime.getRuntime().gc();
        } catch (Throwable ignored) {}
    }

    public static String getRamSummary(Context ctx) {
        DeviceInfo info = analyzeDevice(ctx);
        return String.format(Locale.US, "%d MB / %d MB", info.availRamMb, info.totalRamMb);
    }

    public static int estimateGpuSavingsPercent(int resolutionPercent) {
        float scale = Math.max(0.25f, Math.min(1.0f, resolutionPercent / 100f));
        return Math.max(0, Math.round((1f - (scale * scale)) * 100f));
    }

    public static List<String> getRecommendedFpsMods() {
        List<String> list = new ArrayList<>();
        list.add("Lithium");
        list.add("FerriteCore");
        list.add("EntityCulling");
        list.add("ImmediatelyFast");
        list.add("Sodium");
        return list;
    }
}
