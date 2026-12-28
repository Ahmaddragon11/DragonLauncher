package com.ahmaddragon.dragonlauncher;

import android.content.Context;

import net.kdt.pojavlaunch.R;

/**
 * DragonLauncher Mobile performance presets engineered specifically for
 * weak, low-RAM, and budget Android devices.
 */
public enum DragonPerformanceProfile {
    POTATO(
            "potato",
            55,
            "opengles2",
            2,
            2,
            2,
            "false",
            false,
            false,
            0,
            0,
            60,
            0.5f,
            "0",
            true,
            false,
            true,
            35,
            320,
            640
    ),
    PERFORMANCE(
            "performance",
            70,
            "opengles2",
            4,
            4,
            1,
            "fast",
            false,
            false,
            0,
            0,
            60,
            0.75f,
            "0",
            true,
            false,
            false,
            42,
            448,
            1024
    ),
    BALANCED(
            "balanced",
            85,
            "opengles2",
            6,
            5,
            1,
            "fast",
            true,
            false,
            1,
            1,
            90,
            1.0f,
            "0",
            false,
            false,
            false,
            48,
            768,
            1536
    ),
    CUSTOM(
            "custom",
            100,
            "opengles2",
            6,
            6,
            0,
            "true",
            true,
            true,
            2,
            2,
            120,
            1.0f,
            "0",
            false,
            false,
            false,
            50,
            512,
            2048
    );

    public final String id;
    public final int resolutionPercent;
    public final String renderer;
    public final int renderDistance;
    public final int simulationDistance;
    public final int particles; // 0=All, 1=Decreased, 2=Minimal
    public final String clouds; // "false", "fast", "true"
    public final boolean smoothLighting;
    public final boolean entityShadows;
    public final int mipmapLevels;
    public final int biomeBlendRadius;
    public final int maxFps;
    public final float entityDistanceScaling;
    public final String glShrinkMode; // "0"=off, "1"=half, "2"=quarter
    public final boolean disableMipmap;
    public final boolean skipTexCopies;
    public final boolean useSerialGc;
    public final int ramCapPercent;
    public final int ramMinMb;
    public final int ramMaxMb;

    DragonPerformanceProfile(
            String id,
            int resolutionPercent,
            String renderer,
            int renderDistance,
            int simulationDistance,
            int particles,
            String clouds,
            boolean smoothLighting,
            boolean entityShadows,
            int mipmapLevels,
            int biomeBlendRadius,
            int maxFps,
            float entityDistanceScaling,
            String glShrinkMode,
            boolean disableMipmap,
            boolean skipTexCopies,
            boolean useSerialGc,
            int ramCapPercent,
            int ramMinMb,
            int ramMaxMb
    ) {
        this.id = id;
        this.resolutionPercent = resolutionPercent;
        this.renderer = renderer;
        this.renderDistance = renderDistance;
        this.simulationDistance = simulationDistance;
        this.particles = particles;
        this.clouds = clouds;
        this.smoothLighting = smoothLighting;
        this.entityShadows = entityShadows;
        this.mipmapLevels = mipmapLevels;
        this.biomeBlendRadius = biomeBlendRadius;
        this.maxFps = maxFps;
        this.entityDistanceScaling = entityDistanceScaling;
        this.glShrinkMode = glShrinkMode;
        this.disableMipmap = disableMipmap;
        this.skipTexCopies = skipTexCopies;
        this.useSerialGc = useSerialGc;
        this.ramCapPercent = ramCapPercent;
        this.ramMinMb = ramMinMb;
        this.ramMaxMb = ramMaxMb;
    }

    public static DragonPerformanceProfile fromId(String id) {
        if (id == null) return PERFORMANCE;
        for (DragonPerformanceProfile p : values()) {
            if (p.id.equalsIgnoreCase(id)) return p;
        }
        return PERFORMANCE;
    }

    public String getDisplayName(Context ctx) {
        switch (this) {
            case POTATO: return ctx.getString(R.string.dragon_profile_potato);
            case PERFORMANCE: return ctx.getString(R.string.dragon_profile_performance);
            case BALANCED: return ctx.getString(R.string.dragon_profile_balanced);
            case CUSTOM: default: return ctx.getString(R.string.dragon_profile_custom);
        }
    }

    public String getDescription(Context ctx) {
        switch (this) {
            case POTATO: return ctx.getString(R.string.dragon_profile_potato_desc);
            case PERFORMANCE: return ctx.getString(R.string.dragon_profile_performance_desc);
            case BALANCED: return ctx.getString(R.string.dragon_profile_balanced_desc);
            case CUSTOM: default: return ctx.getString(R.string.dragon_profile_custom_desc);
        }
    }
}
