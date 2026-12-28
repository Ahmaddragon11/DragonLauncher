package com.ahmaddragon.dragonlauncher;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

/**
 * Lightweight, zero-overhead bridge broadcasting real-time game launch milestones,
 * active OpenJDK JRE major version, and latest concise log line to MainActivity's
 * Live Boot Telemetry Overlay.
 */
public final class DragonLaunchProgress {
    public static final int STAGE_INIT = 0;       // 15% - Memory purge & surface preparation
    public static final int STAGE_JRE = 1;        // 35% - Starting JVM (JRE X)
    public static final int STAGE_GL = 2;         // 55% - Initializing GL4ES graphics engine
    public static final int STAGE_MC = 3;         // 75% - Loading mods & resources
    public static final int STAGE_ASSETS = 4;     // 92% - Building world / opening main menu
    public static final int STAGE_READY = 5;      // 100% - First OpenGL frame rendered -> fade out!

    public interface Listener {
        void onLaunchStageChanged(int stage, int jreMajor, @Nullable String latestLogLine);
    }

    private static volatile Listener sListener;
    private static volatile int sCurrentStage = STAGE_INIT;
    private static volatile int sActiveJreMajor = 0;
    private static volatile String sLatestLogLine = "";

    private DragonLaunchProgress() {}

    public static void setListener(@Nullable Listener listener) {
        sListener = listener;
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
     * Inspects incoming logcat/JVM output chunks without regex allocations to detect
     * exact Minecraft boot milestones and forward concise live log lines in real time.
     */
    public static void inspectLogChunk(@NonNull String chunk) {
        Listener l = sListener;
        if (l == null || sCurrentStage >= STAGE_READY) return;

        // Extract concise single-line preview for Live Boot Telemetry
        String trimmed = chunk.trim();
        if (!trimmed.isEmpty()) {
            int lastNl = trimmed.lastIndexOf('\n');
            String candidate = lastNl >= 0 ? trimmed.substring(lastNl + 1).trim() : trimmed;
            if (candidate.length() > 120) {
                candidate = candidate.substring(0, 117) + "...";
            }
            if (!candidate.isEmpty()) {
                sLatestLogLine = candidate;
                l.onLaunchStageChanged(sCurrentStage, sActiveJreMajor, sLatestLogLine);
            }
        }

        if (chunk.contains("OpenAL initialized")
                || chunk.contains("Sound engine started")
                || chunk.contains("Created: ")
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
                        || chunk.contains("Loading ") && chunk.contains(" mods"))) {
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
