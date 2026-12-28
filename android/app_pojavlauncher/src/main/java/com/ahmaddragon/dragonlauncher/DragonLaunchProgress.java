package com.ahmaddragon.dragonlauncher;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import java.util.List;

/**
 * Lightweight, zero-overhead bridge broadcasting real-time game launch milestones,
 * active OpenJDK JRE major version, latest concise log line, AND instant Fabric/Forge
 * mod-resolution errors to MainActivity's Live Boot Telemetry Overlay.
 */
public final class DragonLaunchProgress {
    public static final int STAGE_INIT = 0;       // 15% - Memory purge & surface preparation
    public static final int STAGE_JRE = 1;        // 35% - Starting JVM (JRE X)
    public static final int STAGE_GL = 2;         // 55% - Initializing GL4ES graphics engine
    public static final int STAGE_MC = 3;         // 75% - Loading mods & resources
    public static final int STAGE_ASSETS = 4;     // 92% - Building world / opening main menu
    public static final int STAGE_READY = 5;      // 100% - Texture atlas created / first frame -> fade out!

    public interface Listener {
        void onLaunchStageChanged(int stage, int jreMajor, @Nullable String latestLogLine);
        default void onModResolutionError(@NonNull List<String> missingModIds, @NonNull String rawSnippet) {}
    }

    private static volatile Listener sListener;
    private static volatile int sCurrentStage = STAGE_INIT;
    private static volatile int sActiveJreMajor = 0;
    private static volatile String sLatestLogLine = "";
    private static volatile boolean sResolutionErrorFired = false;
    private static final StringBuilder sRecentBuffer = new StringBuilder();

    private DragonLaunchProgress() {}

    public static void setListener(@Nullable Listener listener) {
        sListener = listener;
        sResolutionErrorFired = false;
        synchronized (sRecentBuffer) {
            sRecentBuffer.setLength(0);
        }
        if (listener != null) {
            sCurrentStage = STAGE_INIT;
            sLatestLogLine = "";
            listener.onLaunchStageChanged(STAGE_INIT, sActiveJreMajor, sLatestLogLine);
        }
    }

    public static void clearListener() {
        sListener = null;
        sCurrentStage = STAGE_INIT;
        sLatestLogLine = "";
        sResolutionErrorFired = false;
        synchronized (sRecentBuffer) {
            sRecentBuffer.setLength(0);
        }
    }

    public static void notifyJreMajor(int jreMajor) {
        if (jreMajor > 0) {
            sActiveJreMajor = jreMajor;
            Listener l = sListener;
            if (l != null) {
                l.onLaunchStageChanged(sCurrentStage, sActiveJreMajor, sLatestLogLine);
            }
        }
    }

    public static void notifyStage(int stage) {
        if (stage <= sCurrentStage && stage != STAGE_INIT) return;
        sCurrentStage = stage;
        Listener l = sListener;
        if (l != null) {
            l.onLaunchStageChanged(stage, sActiveJreMajor, sLatestLogLine);
        }
    }

    /**
     * Inspects incoming logcat/latestlog.txt chunks to advance boot milestones AND immediately
     * catch Fabric/Quilt/Forge "Mod resolution failed" / "Incompatible mods found!" crashes.
     */
    public static void inspectLogChunk(@NonNull String chunk) {
        Listener l = sListener;
        if (l == null || chunk.isEmpty()) return;

        // Append to rolling 4 KB ring buffer for multi-line mod dependency parsing
        String window;
        synchronized (sRecentBuffer) {
            sRecentBuffer.append(chunk);
            if (sRecentBuffer.length() > 4096) {
                sRecentBuffer.delete(0, sRecentBuffer.length() - 4096);
            }
            window = sRecentBuffer.toString();
        }

        // Check for missing mod dependencies IMMEDIATELY (even before JVM finishes exiting!)
        if (!sResolutionErrorFired && (window.contains("Mod resolution failed")
                || window.contains("Incompatible mods found!"))) {
            List<String> missing = DragonCrashDoctor.extractMissingModIds(window);
            if (!missing.isEmpty() || window.contains("Install ") || window.contains("Replace ")) {
                sResolutionErrorFired = true;
                l.onModResolutionError(missing, window);
                return;
            }
        }

        if (sCurrentStage >= STAGE_READY) return;

        // Extract concise single-line preview for Live Boot Telemetry
        String trimmed = chunk.trim();
        if (!trimmed.isEmpty()) {
            int lastNl = trimmed.lastIndexOf('\n');
            String candidate = lastNl >= 0 ? trimmed.substring(lastNl + 1).trim() : trimmed;
            if (candidate.length() > 120) candidate = candidate.substring(0, 117) + "...";
            if (!candidate.isEmpty()) {
                sLatestLogLine = candidate;
                l.onLaunchStageChanged(sCurrentStage, sActiveJreMajor, sLatestLogLine);
            }
        }

        // Instant dismiss on texture atlas creation ("Created:") or sound engine ready
        if (chunk.contains("Created:")
                || chunk.contains("OpenAL initialized")
                || chunk.contains("Sound engine started")
                || chunk.contains("Realms library version")
                || chunk.contains("Narrator library")) {
            notifyStage(STAGE_READY);
            return;
        }
        if (sCurrentStage < STAGE_ASSETS && (
                chunk.contains("Reloading ResourceManager")
                        || chunk.contains("Loading ResourceManager")
                        || chunk.contains("LWJGL Version")
                        || chunk.contains("Backend library: LWJGL"))) {
            notifyStage(STAGE_ASSETS);
            return;
        }
        if (sCurrentStage < STAGE_MC && (
                chunk.contains("Setting user:")
                        || chunk.contains("Loading Minecraft")
                        || chunk.contains("ModLauncher running")
                        || chunk.contains("FabricLoader")
                        || (chunk.contains("Loading ") && chunk.contains(" mods")))) {
            notifyStage(STAGE_MC);
            return;
        }
        if (sCurrentStage < STAGE_GL && (
                chunk.contains("LIBGL:")
                        || chunk.contains("GL4ES")
                        || chunk.contains("Loaded libgl4es")
                        || chunk.contains("Using GLES"))) {
            notifyStage(STAGE_GL);
        }
    }
}
