package com.ahmaddragon.dragonlauncher;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.core.text.BidiFormatter;
import androidx.core.text.TextDirectionHeuristicsCompat;

import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Ironclad RTL & BiDi utility for DragonLauncher Mobile.
 *
 * Wraps Latin technical tokens, signed percentages (-70%), numeric ranges (3-4GB, 4GB+),
 * memory counters (507 / 1795 MB, 704MB), file extensions/paths (.jar, .minecraft),
 * JRE versions (JRE 8/17/21/25), and key labels (F, Q, Tab, F3, F5, PvP) in Unicode
 * Left-to-Right Isolate markers (LRI \u2066 ... PDI \u2069) so Arabic RTL text never
 * reverses numbers, signs, extensions, or parentheses.
 */
public final class BiDiUtils {
    public static final String LRI = "\u2066";
    public static final String PDI = "\u2069";
    public static final String RLI = "\u2067";

    private static final BidiFormatter RTL_FORMATTER = BidiFormatter.getInstance(true);

    /**
     * Matches LTR technical tokens that would otherwise flip or break punctuation inside Arabic text:
     *  - Dot-prefixed extensions/paths: .jar, .minecraft, .json, options.txt, latestlog.txt
     *  - Signed or ranged numbers with units: -70%, 55%, 3-4GB, 4GB+, 2GB, 704MB, 507 / 1795 MB, 1.16.5
     *  - Latin brand/tech/key identifiers and hyphenated/slashed combos: Modrinth, Fabric, Forge,
     *    OptiFine, Quilt, Vanilla, GL4ES, LTW, Zink, OLED, PvP, Joystick, JRE 8, F/Q/Tab, F3, F5, JVM, JAR, MB, GB
     */
    private static final Pattern LTR_TOKEN_PATTERN = Pattern.compile(
            "(?:[+-]?\\d+(?:[./\\-–]\\d+)*(?:\\s*/\\s*\\d+(?:\\.\\d+)?)*\\s*(?:GB\\+|GB|MB|KB|%|ms|ch|Hz|fps|FPS)?)"
            + "|(?:\\.[A-Za-z0-9_.-]+)"
            + "|(?:[A-Za-z][A-Za-z0-9_./+\\-]*(?:\\s+[A-Za-z0-9_./+\\-]+)*)"
    );

    private BiDiUtils() {}

    /**
     * Wraps an arbitrary LTR token cleanly in Unicode Left-to-Right Isolate marks.
     */
    @NonNull
    public static String ltr(@Nullable String token) {
        if (token == null || token.isEmpty()) return "";
        if (token.startsWith(LRI) && token.endsWith(PDI)) return token;
        return LRI + token + PDI;
    }

    /**
     * Uses AndroidX BidiFormatter to wrap an LTR segment for safe embedding in an RTL context.
     */
    @NonNull
    public static String wrapLtrForRtl(@Nullable String value) {
        if (value == null || value.isEmpty()) return "";
        return RTL_FORMATTER.unicodeWrap(value, TextDirectionHeuristicsCompat.LTR);
    }

    /**
     * Isolates all embedded technical LTR tokens (numbers, units, negative signs, ranges,
     * file extensions, Latin brand names, and keyboard keys) inside an Arabic sentence while
     * preserving natural RTL reading order for the surrounding Arabic text.
     */
    @NonNull
    public static String isolate(@Nullable String text) {
        if (text == null || text.isEmpty()) return "";
        if (!containsArabic(text)) {
            return text;
        }
        // Strip existing isolate marks to stay idempotent
        String cleaned = text.replace(LRI, "").replace(PDI, "");
        Matcher matcher = LTR_TOKEN_PATTERN.matcher(cleaned);
        StringBuffer sb = new StringBuffer(cleaned.length() + 16);
        while (matcher.find()) {
            String match = matcher.group();
            // Do not wrap pure whitespace
            if (match == null || match.trim().isEmpty()) continue;
            matcher.appendReplacement(sb, Matcher.quoteReplacement(LRI + match + PDI));
        }
        matcher.appendTail(sb);
        return sb.toString();
    }

    /**
     * Formats an Arabic/English telemetry pair like "507 / 1795 MB" strictly LTR.
     */
    @NonNull
    public static String formatMemoryRatio(int availMb, int totalMb) {
        return ltr(availMb + " / " + totalMb + " MB");
    }

    /**
     * Formats signed GPU savings like "-70%" strictly LTR so it never turns into "%70-".
     */
    @NonNull
    public static String formatGpuSavings(int savingsPercent) {
        return ltr("-" + Math.max(0, savingsPercent) + "%");
    }

    /**
     * Formats a megabyte amount like "704MB" strictly LTR.
     */
    @NonNull
    public static String formatMb(int mb) {
        return ltr(mb + "MB");
    }

    /**
     * Formats a percentage like "55%" strictly LTR.
     */
    @NonNull
    public static String formatPercent(int pct) {
        return ltr(pct + "%");
    }

    public static boolean containsArabic(@Nullable CharSequence text) {
        if (text == null) return false;
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if ((c >= 0x0600 && c <= 0x06FF)
                    || (c >= 0x0750 && c <= 0x077F)
                    || (c >= 0x08A0 && c <= 0x08FF)
                    || (c >= 0xFB50 && c <= 0xFDFF)
                    || (c >= 0xFE70 && c <= 0xFEFF)) {
                return true;
            }
        }
        return false;
    }
}
