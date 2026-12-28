package com.ahmaddragon.dragonlauncher;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.appcompat.app.AlertDialog;

import net.kdt.pojavlaunch.lifecycle.LifecycleAwareAlertDialog;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;
import net.kdt.pojavlaunch.value.launcherprofiles.LauncherProfiles;
import net.kdt.pojavlaunch.value.launcherprofiles.MinecraftProfile;

import java.io.File;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Smart Crash Doctor for DragonLauncher Mobile.
 *
 * Automatically parses the last 40 lines of latestlog.txt on non-zero JVM exits and
 * presents a crystal-clear Arabic/English diagnosis with 1-tap Auto-Fix and Copy Report actions.
 */
public final class DragonCrashDoctor {
    public static final int CAUSE_UNKNOWN = 0;
    public static final int CAUSE_OOM = 1;
    public static final int CAUSE_JRE_MISMATCH = 2;
    public static final int CAUSE_MOD_CONFLICT = 3;
    public static final int CAUSE_OPENGL = 4;
    public static final int CAUSE_JVM_ARGS = 5;
    public static final int CAUSE_NATIVE_CRASH = 6;

    private static final Pattern MOD_ID_PATTERN = Pattern.compile(
            "(?:Mod\\s+'([^']+)'|Mod ID:\\s*'([^']+)'|mod\\s+([a-z0-9_\\-]+)\\s+requires|Incompatible\\s+mods\\s+found.*?([a-zA-Z0-9_\\-]+)|Failure message:\\s*([^\\n]+))",
            Pattern.CASE_INSENSITIVE
    );

    public static final class Diagnosis {
        public final int causeType;
        @NonNull public final String title;
        @NonNull public final String explanation;
        @Nullable public final String suspectMod;
        @NonNull public final String tailSnippet;
        public final boolean canAutoFix;

        public Diagnosis(int causeType, @NonNull String title, @NonNull String explanation,
                         @Nullable String suspectMod, @NonNull String tailSnippet, boolean canAutoFix) {
            this.causeType = causeType;
            this.title = title;
            this.explanation = explanation;
            this.suspectMod = suspectMod;
            this.tailSnippet = tailSnippet;
            this.canAutoFix = canAutoFix;
        }
    }

    private DragonCrashDoctor() {}

    @NonNull
    public static String readLastLogLines(int maxLines) {
        if (Tools.DIR_GAME_HOME == null) return "";
        File logFile = new File(Tools.DIR_GAME_HOME, "latestlog.txt");
        if (!logFile.isFile() || !logFile.canRead()) return "";
        try (RandomAccessFile raf = new RandomAccessFile(logFile, "r")) {
            long len = raf.length();
            if (len <= 0) return "";
            long readLen = Math.min(len, 16384L);
            raf.seek(len - readLen);
            byte[] buf = new byte[(int) readLen];
            raf.readFully(buf);
            String text = new String(buf, StandardCharsets.UTF_8);
            String[] lines = text.split("\\r?\\n");
            int start = Math.max(0, lines.length - maxLines);
            StringBuilder sb = new StringBuilder();
            for (int i = start; i < lines.length; i++) {
                if (i > start) sb.append('\n');
                sb.append(lines[i]);
            }
            return sb.toString();
        } catch (Throwable ignored) {
            return "";
        }
    }

    @NonNull
    public static Diagnosis diagnose(@NonNull Context ctx, int exitCode, boolean isSignal) {
        String tail = readLastLogLines(45);
        String lower = tail.toLowerCase(Locale.US);

        // 1. OutOfMemoryError / Signal 9 (Android LMK OOM Kill)
        if (lower.contains("outofmemoryerror")
                || lower.contains("java heap space")
                || lower.contains("cannot allocate memory")
                || lower.contains("insufficient memory")
                || (isSignal && (exitCode == 9 || exitCode == 137))
                || exitCode == 137) {
            return new Diagnosis(
                    CAUSE_OOM,
                    ctx.getString(R.string.dragon_crash_oom_title),
                    BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_oom_desc, exitCode)),
                    null,
                    tail,
                    true
            );
        }

        // 2. Bad / incompatible JVM flags or heap reservation failure
        if (lower.contains("could not create the java virtual machine")
                || lower.contains("unrecognized vm option")
                || lower.contains("error occurred during initialization of vm")
                || lower.contains("could not reserve enough space")) {
            return new Diagnosis(
                    CAUSE_JVM_ARGS,
                    ctx.getString(R.string.dragon_crash_jvm_title),
                    BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_jvm_desc, exitCode)),
                    null,
                    tail,
                    true
            );
        }

        // 3. Java / JRE version mismatch (UnsupportedClassVersionError / class file version)
        if (lower.contains("unsupportedclassversionerror")
                || lower.contains("class file version")
                || lower.contains("has been compiled by a more recent version of the java runtime")
                || lower.contains("requires java")) {
            return new Diagnosis(
                    CAUSE_JRE_MISMATCH,
                    ctx.getString(R.string.dragon_crash_jre_title),
                    BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_jre_desc, exitCode)),
                    null,
                    tail,
                    true
            );
        }

        // 4. Mod conflict / missing dependency / Mixin crash
        if (lower.contains("incompatible mods found")
                || lower.contains("modresolutionexception")
                || lower.contains("could not find required mod")
                || lower.contains("mixinapplyerror")
                || lower.contains("mixintransformererror")
                || lower.contains("modloadingexception")
                || lower.contains("requires version")
                || lower.contains("fabricloader")) {
            String suspect = extractSuspectMod(tail);
            String desc = suspect != null
                    ? BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_mod_named_desc, BiDiUtils.ltr(suspect), exitCode))
                    : BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_mod_desc, exitCode));
            return new Diagnosis(
                    CAUSE_MOD_CONFLICT,
                    ctx.getString(R.string.dragon_crash_mod_title),
                    desc,
                    suspect,
                    tail,
                    false
            );
        }

        // 5. OpenGL / Renderer crash
        if (lower.contains("glfw error")
                || lower.contains("gl_invalid")
                || lower.contains("egl_bad_")
                || lower.contains("opengl")
                || lower.contains("vulkan")) {
            return new Diagnosis(
                    CAUSE_OPENGL,
                    ctx.getString(R.string.dragon_crash_gl_title),
                    BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_gl_desc, exitCode)),
                    null,
                    tail,
                    true
            );
        }

        // 6. Native driver / SIGSEGV crash (commonly triggered by Zink/LTW on old GPUs)
        if (lower.contains("sigsegv") || lower.contains("fatal signal 11") || (isSignal && exitCode == 11)) {
            return new Diagnosis(
                    CAUSE_NATIVE_CRASH,
                    ctx.getString(R.string.dragon_crash_native_title),
                    BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_native_desc, exitCode)),
                    null,
                    tail,
                    true
            );
        }

        // Fallback generic diagnosis
        String genericMsg = isSignal
                ? BiDiUtils.isolate(ctx.getString(R.string.mcn_signal_title, exitCode))
                : BiDiUtils.isolate(ctx.getString(R.string.mcn_exit_title, exitCode));
        return new Diagnosis(
                CAUSE_UNKNOWN,
                ctx.getString(R.string.dragon_crash_doctor_title),
                genericMsg,
                null,
                tail,
                false
        );
    }

    @Nullable
    private static String extractSuspectMod(@NonNull String logTail) {
        Matcher m = MOD_ID_PATTERN.matcher(logTail);
        while (m.find()) {
            for (int g = 1; g <= m.groupCount(); g++) {
                String found = m.group(g);
                if (found != null && !found.trim().isEmpty()) {
                    String clean = found.trim();
                    if (clean.length() > 48) clean = clean.substring(0, 48);
                    return clean;
                }
            }
        }
        return null;
    }

    private static final Pattern INSTALL_DEP_PATTERN = Pattern.compile(
            "(?:Install\\s+([a-z0-9_\\-]+)|Could not find required mod:\\s*([a-z0-9_\\-]+)|Mod ID:\\s*'([a-z0-9_\\-]+)'|requires\\s+[^\\n]*?\\bof\\s+([a-z0-9_\\-]+)|Missing\\s+or\\s+unsupported\\s+mandatory\\s+dependencies:[^\\n]*?([a-z0-9_\\-]+))",
            Pattern.CASE_INSENSITIVE
    );

    /**
     * Parses missing library/mod IDs from Fabric/Quilt/Forge resolution errors.
     */
    @NonNull
    public static List<String> extractMissingModIds(@NonNull String logText) {
        List<String> ids = new ArrayList<>();
        Matcher m = INSTALL_DEP_PATTERN.matcher(logText);
        while (m.find()) {
            for (int g = 1; g <= m.groupCount(); g++) {
                String raw = m.group(g);
                if (raw == null || raw.trim().isEmpty()) continue;
                String id = raw.trim().toLowerCase(Locale.US);
                if (id.equals("minecraft") || id.equals("java") || id.equals("fabricloader")
                        || id.equals("quilt_loader") || id.equals("forge") || id.equals("neoforge")
                        || id.equals("any") || id.equals("version") || id.equals("the")
                        || id.length() < 3) {
                    continue;
                }
                if (!ids.contains(id)) ids.add(id);
            }
        }
        return ids;
    }

    /**
     * Applies automated recovery based on detected crash cause.
     */
    public static boolean applyAutoFix(@NonNull Context ctx, @NonNull Diagnosis diagnosis) {
        if (LauncherPreferences.DEFAULT_PREF == null) return false;
        switch (diagnosis.causeType) {
            case CAUSE_OOM: {
                DragonLowEndEngine.applyProfile(ctx, DragonPerformanceProfile.POTATO);
                int lowerRam = Math.max(320, Math.min(512, LauncherPreferences.PREF_RAM_ALLOCATION - 96));
                LauncherPreferences.DEFAULT_PREF.edit()
                        .putInt("allocation", lowerRam)
                        .putBoolean(DragonLowEndEngine.PREF_USE_SERIAL_GC, true)
                        .putBoolean(DragonLowEndEngine.PREF_MEMORY_GUARD, true)
                        .commit();
                LauncherPreferences.loadPreferences(ctx);
                Toast.makeText(ctx, BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_fixed_oom, BiDiUtils.formatMb(lowerRam))), Toast.LENGTH_LONG).show();
                return true;
            }
            case CAUSE_JVM_ARGS: {
                int safeRam = DragonLowEndEngine.computeSafeRamMb(ctx, DragonPerformanceProfile.POTATO);
                LauncherPreferences.DEFAULT_PREF.edit()
                        .putString("javaArgs", "")
                        .putInt("allocation", safeRam)
                        .putBoolean(DragonLowEndEngine.PREF_USE_SERIAL_GC, true)
                        .commit();
                LauncherPreferences.loadPreferences(ctx);
                try {
                    LauncherProfiles.load();
                    MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
                    if (prof != null) {
                        prof.javaArgs = "";
                        LauncherProfiles.write();
                    }
                } catch (Throwable ignored) {}
                Toast.makeText(ctx, BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_fixed_jvm, BiDiUtils.formatMb(safeRam))), Toast.LENGTH_LONG).show();
                return true;
            }
            case CAUSE_JRE_MISMATCH: {
                LauncherProfiles.load();
                MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
                JreCompatibilityResolver.ResolutionResult res =
                        JreCompatibilityResolver.resolveAndAutoSwitch(prof, prof != null ? prof.lastVersionId : null, true);
                if (res.compatibleInstalled) {
                    Toast.makeText(ctx, BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_fixed_jre, BiDiUtils.ltr(res.getDisplayLabel()))), Toast.LENGTH_LONG).show();
                } else {
                    if (prof != null) {
                        prof.javaDir = null;
                        LauncherProfiles.write();
                    }
                    Toast.makeText(ctx, BiDiUtils.isolate(ctx.getString(R.string.dragon_crash_fixed_jre_reset, res.requiredJavaMajor)), Toast.LENGTH_LONG).show();
                }
                return true;
            }
            case CAUSE_OPENGL:
            case CAUSE_NATIVE_CRASH: {
                LauncherPreferences.DEFAULT_PREF.edit()
                        .putString("renderer", "opengles2")
                        .putString(DragonLowEndEngine.PREF_GL_SHRINK, "0")
                        .putBoolean(DragonLowEndEngine.PREF_GL_SKIP_TEX_COPIES, false)
                        .putBoolean("alternate_surface", true)
                        .commit();
                LauncherPreferences.loadPreferences(ctx);
                Toast.makeText(ctx, R.string.dragon_crash_fixed_gl, Toast.LENGTH_LONG).show();
                return true;
            }
            default:
                return false;
        }
    }

    public static void copyReportToClipboard(@NonNull Context ctx, @NonNull Diagnosis diagnosis, int exitCode) {
        try {
            ClipboardManager cm = (ClipboardManager) ctx.getSystemService(Context.CLIPBOARD_SERVICE);
            if (cm != null) {
                String report = "DragonLauncher Crash Report (Exit " + exitCode + ")\n"
                        + "Diagnosis: " + diagnosis.title + "\n"
                        + "Details: " + diagnosis.explanation + "\n"
                        + "---- Diagnostics ----\n"
                        + DragonDiagnostics.buildCompactSummary(ctx) + "\n"
                        + "---- Last 45 Lines ----\n"
                        + diagnosis.tailSnippet;
                cm.setPrimaryClip(ClipData.newPlainText("DragonCrashReport", report));
                Toast.makeText(ctx, R.string.dragon_crash_copied_toast, Toast.LENGTH_SHORT).show();
            }
        } catch (Throwable ignored) {}
    }

    private static void installMissingDepsAndRestart(@NonNull Activity activity, @NonNull List<String> missingIds) {
        Toast.makeText(activity, BiDiUtils.isolate(activity.getString(
                R.string.dragon_crash_installing_deps_now, BiDiUtils.ltr(String.join(", ", missingIds)))),
                Toast.LENGTH_LONG).show();
        net.kdt.pojavlaunch.PojavApplication.sExecutorService.execute(() -> {
            LauncherProfiles.load();
            MinecraftProfile prof = LauncherProfiles.getCurrentProfile();
            if (prof == null) {
                activity.runOnUiThread(() -> Toast.makeText(activity, R.string.dragon_mods_no_profile, Toast.LENGTH_SHORT).show());
                return;
            }
            String mcVer = DragonInstanceManager.detectMcVersion(prof.lastVersionId);
            String loader = DragonInstanceManager.detectLoader(prof.lastVersionId);
            if ("vanilla".equals(loader)) loader = "fabric";
            File modsDir = DragonInstanceManager.getContentDir(prof, ModStoreRepository.TYPE_MOD);
            List<String> installed = ModDependencyResolver.installMissingByModIds(missingIds, mcVer, loader, modsDir);
            activity.runOnUiThread(() -> {
                if (activity.isDestroyed()) return;
                Toast.makeText(activity, BiDiUtils.isolate(activity.getString(
                        R.string.dragon_crash_deps_fixed_restarting, installed.size())),
                        Toast.LENGTH_LONG).show();
                DragonUpdater.restartAppCleanly(activity);
            });
        });
    }

    /**
     * Displays Smart Crash Doctor inside an Activity (used by ExitActivity).
     */
    public static void showInActivity(@NonNull Activity activity, int exitCode, boolean isSignal,
                                      @Nullable Runnable onDismiss) {
        Diagnosis diag = diagnose(activity, exitCode, isSignal);
        AlertDialog.Builder b = new AlertDialog.Builder(activity)
                .setTitle(BiDiUtils.isolate(diag.title))
                .setMessage(diag.explanation)
                .setNeutralButton(R.string.dragon_crash_copy_btn, (d, w) -> {
                    copyReportToClipboard(activity, diag, exitCode);
                    Tools.shareLog(activity);
                })
                .setNegativeButton(android.R.string.ok, null);

        List<String> missingIds = (diag.causeType == CAUSE_MOD_CONFLICT) ? extractMissingModIds(diag.tailSnippet) : new ArrayList<>();
        if (!missingIds.isEmpty()) {
            b.setPositiveButton(R.string.dragon_crash_install_deps_restart_btn,
                    (d, w) -> installMissingDepsAndRestart(activity, missingIds));
        } else if (diag.canAutoFix) {
            b.setPositiveButton(R.string.dragon_crash_autofix_btn, (d, w) -> applyAutoFix(activity, diag));
        } else {
            b.setPositiveButton(R.string.main_share_logs, (d, w) -> Tools.shareLog(activity));
        }

        AlertDialog dialog = b.create();
        if (onDismiss != null) {
            dialog.setOnDismissListener(d -> onDismiss.run());
        }
        dialog.show();
    }

    /**
     * Returns a LifecycleAwareAlertDialog.DialogCreator for JREUtils's blocking exit dialog.
     */
    @NonNull
    public static LifecycleAwareAlertDialog.DialogCreator createLifecycleDialog(@NonNull Activity activity, int exitCode) {
        Diagnosis diag = diagnose(activity, exitCode, false);
        List<String> missingIds = (diag.causeType == CAUSE_MOD_CONFLICT) ? extractMissingModIds(diag.tailSnippet) : new ArrayList<>();
        return (dialog, builder) -> {
            builder.setTitle(BiDiUtils.isolate(diag.title))
                    .setMessage(diag.explanation)
                    .setNeutralButton(R.string.dragon_crash_copy_btn, (d, w) -> copyReportToClipboard(activity, diag, exitCode));
            if (!missingIds.isEmpty()) {
                builder.setPositiveButton(R.string.dragon_crash_install_deps_restart_btn,
                        (d, w) -> installMissingDepsAndRestart(activity, missingIds));
                builder.setNegativeButton(R.string.main_share_logs, (d, w) -> Tools.shareLog(activity));
            } else if (diag.canAutoFix) {
                builder.setPositiveButton(R.string.dragon_crash_autofix_btn, (d, w) -> applyAutoFix(activity, diag));
                builder.setNegativeButton(R.string.main_share_logs, (d, w) -> Tools.shareLog(activity));
            } else {
                builder.setPositiveButton(R.string.main_share_logs, (d, w) -> Tools.shareLog(activity));
            }
        };
    }
}
