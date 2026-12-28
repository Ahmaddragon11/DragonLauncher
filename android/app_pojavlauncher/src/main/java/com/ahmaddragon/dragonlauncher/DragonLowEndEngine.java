package com.ahmaddragon.dragonlauncher;

import android.app.ActivityManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.Build;
import android.util.Log;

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

/**
 * Core hardware-aware optimization engine for weak/low-end Android devices.
 * Handles:
 *  - Device RAM/CPU profiling and safe auto-tuning on first launch
 *  - GL4ES low-end GPU environment tuning (texture shrink, mipmap strip, skip tex copies)
 *  - Low-RAM JVM garbage collector & tiered JIT tuning (SerialGC / tuned G1GC)
 *  - Pre-launch options.txt lightweight patcher (preserves user controls/servers/language)
 *  - Pre-launch memory trim to keep Android LMK from killing the JVM
 */
public final class DragonLowEndEngine {
    private static final String TAG = "DragonLowEndEngine";

    public static final String PREF_INITIALIZED = "dragon_lowend_initialized";
    public static final String PREF_PROFILE = "dragon_perf_profile";
    public static final String PREF_AUTO_PATCH_OPTIONS = "dragon_auto_patch_options";
    public static final String PREF_RENDER_DISTANCE = "dragon_render_distance";
    public static final String PREF_GL_SHRINK = "dragon_gl_shrink";
    public static final String PREF_GL_DISABLE_MIPMAP = "dragon_gl_disable_mipmap";
    public static final String PREF_GL_SKIP_TEX_COPIES = "dragon_gl_skip_tex_copies";
    public static final String PREF_USE_SERIAL_GC = "dragon_use_serial_gc";
    public static final String PREF_MEMORY_GUARD = "dragon_memory_guard";
    public static final String PREF_SHOW_HUD = "dragon_show_hud";
    public static final String PREF_ANTI_OVERHEAT = "dragon_anti_overheat";

    private DragonLowEndEngine() {}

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
    public static void ensureInitialAutoTune(Context ctx) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        if (prefs.getBoolean(PREF_INITIALIZED, false)) return;

        DeviceInfo info = analyzeDevice(ctx);
        Log.i(TAG, "First-run device scan: totalRam=" + info.totalRamMb + "MB, cores=" + info.cpuCores
                + ", 32bit=" + info.is32Bit + ", recommended=" + info.recommendedProfile.id);
        prefs.edit().putBoolean(PREF_INITIALIZED, true).apply();
        applyProfile(ctx, info.recommendedProfile);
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
            target = Math.min(target, 696);
        }
        // Leave headroom so Android LMK doesn't kill the game process on weak devices
        int hardCeiling = Math.max(296, info.totalRamMb - 768);
        if (info.totalRamMb <= 2048) {
            hardCeiling = Math.min(hardCeiling, 640);
        }
        target = Math.min(target, hardCeiling);
        // Round to multiple of 16MB
        return Math.max(288, (target / 16) * 16);
    }

    public static void applyProfile(Context ctx, DragonPerformanceProfile profile) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;
        SharedPreferences.Editor ed = prefs.edit();
        ed.putString(PREF_PROFILE, profile.id);

        if (profile != DragonPerformanceProfile.CUSTOM) {
            int safeRam = computeSafeRamMb(ctx, profile);
            ed.putInt("resolutionRatio", profile.resolutionPercent);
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
            ed.putBoolean("alternate_surface", true); // Hardware SurfaceView eliminates TextureView double-compositing lag!
            ed.putBoolean("sustainedPerformance", profile == DragonPerformanceProfile.POTATO);
            ed.putBoolean("bigCoreAffinity", profile == DragonPerformanceProfile.PERFORMANCE);
            ed.putBoolean(PREF_ANTI_OVERHEAT, profile == DragonPerformanceProfile.POTATO);
        } else {
            ed.putBoolean(PREF_AUTO_PATCH_OPTIONS, false);
        }
        ed.apply();
        LauncherPreferences.loadPreferences(ctx);
    }

    /**
     * Injects GL4ES / graphics low-end environment variables right before JVM startup.
     */
    public static void injectGlEnvironment(Map<String, String> envMap) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;

        DragonPerformanceProfile profile = getCurrentProfile();
        String renderer = Tools.LOCAL_RENDERER != null ? Tools.LOCAL_RENDERER : LauncherPreferences.PREF_RENDERER;
        boolean isGl4es = renderer == null || renderer.equals("opengles2");

        if (isGl4es) {
            boolean disableMipmap = prefs.getBoolean(PREF_GL_DISABLE_MIPMAP, profile.disableMipmap);
            boolean skipTexCopies = prefs.getBoolean(PREF_GL_SKIP_TEX_COPIES, profile.skipTexCopies);
            String shrinkMode = prefs.getString(PREF_GL_SHRINK, profile.glShrinkMode);

            if (disableMipmap) {
                envMap.put("LIBGL_MIPMAP", "0");
            }
            if (skipTexCopies) {
                envMap.put("LIBGL_SKIPTEXCOPIES", "1");
            }
            if (shrinkMode != null && !"0".equals(shrinkMode)) {
                envMap.put("LIBGL_SHRINK", shrinkMode);
            }
            // Safe GL4ES low-end performance flags (avoid LIBGL_FB=3 which breaks MC 1.15+ FBOs)
            envMap.put("LIBGL_NOERROR", "1");
            envMap.put("LIBGL_SILENTSTUB", "1");
        }

        if (prefs.getBoolean(PREF_ANTI_OVERHEAT, false)) {
            envMap.remove("POJAV_BIG_CORE_AFFINITY");
        }

        Logger.appendToLog("[DragonBoost] Profile=" + profile.id
                + " Res=" + Math.round(LauncherPreferences.PREF_SCALE_FACTOR * 100) + "%"
                + " Renderer=" + renderer
                + " Shrink=" + envMap.get("LIBGL_SHRINK")
                + " Mipmap=" + envMap.get("LIBGL_MIPMAP"));
    }

    /**
     * Appends safe, version-verified JVM GC, fast-startup, and JIT flags tuned for low-RAM ARM phones.
     * Inspects BOTH userArgs and version/modloader JVMArgs so we never trigger conflicting GC errors.
     */
    public static void appendLowEndJvmArgs(List<String> userArgs, List<String> loaderJvmArgs, int javaMajorVersion, int ramMb) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null) return;

        boolean gcAlreadySpecified = hasGcFlag(userArgs) || hasGcFlag(loaderJvmArgs);
        boolean tieredAlreadySpecified = hasTieredFlag(userArgs) || hasTieredFlag(loaderJvmArgs);

        DragonPerformanceProfile profile = getCurrentProfile();
        boolean useSerial = prefs.getBoolean(PREF_USE_SERIAL_GC, profile.useSerialGc) || ramMb <= 640;

        if (!gcAlreadySpecified) {
            if (useSerial) {
                userArgs.add("-XX:+UseSerialGC");
                Logger.appendToLog("[DragonBoost] JVM GC: SerialGC (ultra-low RAM mode)");
            } else {
                userArgs.add("-XX:+UseG1GC");
                userArgs.add("-XX:+UnlockExperimentalVMOptions");
                userArgs.add("-XX:G1NewSizePercent=20");
                userArgs.add("-XX:G1ReservePercent=15");
                userArgs.add("-XX:MaxGCPauseMillis=45");
                userArgs.add("-XX:G1HeapRegionSize=" + (ramMb >= 768 ? "16M" : "8M"));
                Logger.appendToLog("[DragonBoost] JVM GC: Tuned Low-Pause G1GC");
            }
        }

        // Fast startup & low CPU contention during Minecraft launch
        if (!tieredAlreadySpecified && profile == DragonPerformanceProfile.POTATO) {
            userArgs.add("-XX:+TieredCompilation");
            userArgs.add("-XX:TieredStopAtLevel=1");
            if (!hasArgPrefix(userArgs, "-XX:CICompilerCount")) {
                userArgs.add("-XX:CICompilerCount=1");
            }
            Logger.appendToLog("[DragonBoost] JVM JIT: Fast C1 Mode (Potato)");
        } else if (!hasArgPrefix(userArgs, "-XX:CICompilerCount") && profile != DragonPerformanceProfile.CUSTOM) {
            // Limit JIT compiler threads to 2 so startup & render thread aren't starved on weak CPUs
            userArgs.add("-XX:CICompilerCount=2");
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
     * Safely clamps RAM allocation when Memory Guard is enabled so weak phones don't OOM-crash.
     */
    public static int guardRamAllocation(Context ctx, int requestedMb) {
        SharedPreferences prefs = LauncherPreferences.DEFAULT_PREF;
        if (prefs == null || !prefs.getBoolean(PREF_MEMORY_GUARD, true)) return requestedMb;

        DeviceInfo info = analyzeDevice(ctx);
        int maxSafe = Math.max(296, (int) (info.totalRamMb * 0.60f));
        if (info.is32Bit) {
            maxSafe = Math.min(maxSafe, 768);
        }
        if (info.availRamMb > 0 && info.availRamMb < 450 && requestedMb > 512) {
            Logger.appendToLog("[DragonBoost] Low free RAM detected (" + info.availRamMb + "MB) — capping heap safely");
            maxSafe = Math.min(maxSafe, Math.max(384, info.availRamMb + 128));
        }
        if (requestedMb > maxSafe) {
            Logger.appendToLog("[DragonBoost] Memory Guard clamped RAM from " + requestedMb + "MB to " + maxSafe + "MB");
            return (maxSafe / 16) * 16;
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
        map.put("renderClouds", "\"" + profile.clouds + "\"");
        map.put("clouds", "false".equals(profile.clouds) ? "false" : "true");
        map.put("entityShadows", String.valueOf(profile.entityShadows));
        map.put("mipmapLevels", String.valueOf(profile.mipmapLevels));
        map.put("biomeBlendRadius", String.valueOf(profile.biomeBlendRadius));
        map.put("enableVsync", "false");
        map.put("maxFps", String.valueOf(profile.maxFps));
        map.put("bobView", "false");
        map.put("entityDistanceScaling", String.format(Locale.US, "%.2f", profile.entityDistanceScaling));

        // Preserve MC version format for ambient occlusion ("false"/"true" vs "0"/"2")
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
     * Non-blocking pre-launch cleanup: avoids System.gc()/runFinalization() pauses that caused
     * 1-2s startup stalls on weak phones.
     */
    public static void trimMemoryBeforeLaunch() {
        // Intentionally non-blocking on launch; manual in-game clean uses requestManualRamTrim()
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
