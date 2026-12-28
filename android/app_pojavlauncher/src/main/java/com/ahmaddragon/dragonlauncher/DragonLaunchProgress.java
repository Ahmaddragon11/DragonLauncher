package com.ahmaddragon.dragonlauncher;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

/**
 * Lightweight, zero-overhead bridge broadcasting real-time game launch milestones
 * from JREUtils / Tools / MinecraftGLSurface to MainActivity's DragonLaunchOverlay.
 *
 * Eliminates the dead black-screen wait by showing exact live progress stages and
 * dismissing the overlay the moment Minecraft swaps its first frame or opens audio/UI.
 */
public final class DragonLaunchProgress {
    public static final int STAGE_INIT = 0;       // 15% - Preparing SurfaceView & fast engine
    public static final int STAGE_JRE = 1;        // 35% - Loading OpenJDK JRE
    public static final int STAGE_GL = 2;         // 55% - Initializing GL4ES / Renderer
    public static final int STAGE_MC = 3;         // 75% - Starting Minecraft JVM & classes
    public static final int STAGE_ASSETS = 4;     // 92% - Loading resources & audio
    public static final int STAGE_READY = 5;      // 100% - First frame ready -> hide overlay!

    public interface Listener {
        void onLaunchStageChanged(int stage);
    }

    private static volatile Listener sListener;
    private static volatile int sCurrentStage = STAGE_INIT;

    private DragonLaunchProgress() {}

    public static void setListener(@Nullable Listener listener) {
        sListener = listener;
        if (listener != null) {
            sCurrentStage = STAGE_INIT;
            listener.onLaunchStageChanged(STAGE_INIT);
        }
    }

    public static void clearListener() {
        sListener = null;
        sCurrentStage = STAGE_INIT;
    }

    public static void notifyStage(int stage) {
        if (stage <= sCurrentStage && stage != STAGE_INIT) return;
        sCurrentStage = stage;
        Listener l = sListener;
        if (l != null) {
            l.onLaunchStageChanged(stage);
        }
    }

    /**
     * Inspects incoming logcat/JVM output chunks without regex allocations to detect
     * exact Minecraft boot milestones in real time.
     */
    public static void inspectLogChunk(@NonNull String chunk) {
        if (sListener == null || sCurrentStage >= STAGE_READY) return;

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
                        || chunk.contains("FabricLoader"))) {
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
