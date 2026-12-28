package com.ahmaddragon.dragonlauncher;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.core.text.BidiFormatter;
import androidx.core.text.TextDirectionHeuristicsCompat;

import java.util.Locale;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Ironclad RTL, BiDi & Western Numeral utility for DragonLauncher Mobile.
 *
 * Strictly enforces:
 *  1. Pure Western ASCII digits (0-9) across all Arabic/English screens (never mixes ٢ / ٨ with 443 / 624MB).
 *  2. Unicode Left-to-Right Isolate markers (LRI \u2066 ... PDI \u2069) around Latin technical tokens,
 *     signed percentages (-70%), numeric ranges (3-4GB, 55%–70%, 4GB+), memory counters (507 / 1795 MB),
 *     file extensions/paths (.jar, .minecraft), JRE versions (JRE 8/17/21/25), and keybinds (F5, Tab, Q, F).
 */
public final class BiDiUtils {
    public static final String LRI = "\u2066";
    public static final String PDI = "\u2069";
    public static final String RLI = "\u2067";

    private static final BidiFormatter RTL_FORMATTER = BidiFormatter.getInstance(true);

    /**
     * Matches LTR technical tokens that would otherwise flip or break punctuation inside Arabic text:
     *  - Dot-prefixed extensions/paths: .jar, .minecraft, .json, options.txt, latestlog.txt
     *  - Signed or ranged numbers with units: -70%, 55%, 55%-70%, 3-4GB, 4GB+, 2GB, 624MB, 507 / 1795 MB, 1.20.1
     *  - Latin brand/tech/key identifiers and hyphenated/slashed combos: Modrinth, CurseForge, Fabric,
     *    Forge, OptiFine, Quilt, Vanilla, GL4ES, LTW, Zink, OLED, PvP, Joystick, JRE 17, F5, Tab, Q, F, GPU, RAM
     */
    private static final Pattern LTR_TOKEN_PATTERN = Pattern.compile(
            "(?:[+-]?\\d+(?:[.,/\\-–]\\d+)*(?:\\s*/\\s*\\d+(?:\\.\\d+)?)*\\s*(?:GB\\+|GB|MB|KB|%|ms|ch|Hz|fps|FPS|s)?)"
            + "|(?:\\.[A-Za-z0-9_.-]+)"
            + "|(?:[A-Za-z][A-Za-z0-9_./+\\-]*(?:\\s+[A-Za-z0-9_./+\\-]+)*)"
    );

    private BiDiUtils() {}

    /**
     * Converts any Arabic-Indic (٠-٩) or Extended Arabic-Indic (۰-۹) digits to Western ASCII (0-9)
     * so numbers never mix Eastern and Western scripts in the same UI.
     */
    @NonNull
    public static String normalizeDigits(@Nullable String input) {
        if (input == null || input.isEmpty()) return "";
        StringBuilder sb = null;
        for (int i = 0; i < input.length(); i++) {
            char c = input.charAt(i);
            char mapped = c;
            if (c >= '\u0660' && c <= '\u0669') {
                mapped = (char) ('0' + (c - '\u0660'));
            } else if (c >= '\u06F0' && c <= '\u06F9') {
                mapped = (char) ('0' + (c - '\u06F0'));
            } else if (c == '\u066B') {
                mapped = '.';
            } else if (c == '\u066C') {
                mapped = ',';
            }
            if (mapped != c) {
                if (sb == null) {
                    sb = new StringBuilder(input.length());
                    sb.append(input, 0, i);
                }
                sb.append(mapped);
            } else if (sb != null) {
                sb.append(c);
            }
        }
        return sb == null ? input : sb.toString();
    }

    /**
     * Locale.US-locked String.format with guaranteed Western digits.
     */
    @NonNull
    public static String formatUs(@NonNull String format, Object... args) {
        return normalizeDigits(String.format(Locale.US, format, args));
    }

    /**
     * Wraps an arbitrary LTR token cleanly in Unicode Left-to-Right Isolate marks with Western digits.
     */
    @NonNull
    public static String ltr(@Nullable String token) {
        if (token == null || token.isEmpty()) return "";
        String norm = normalizeDigits(token);
        if (norm.startsWith(LRI) && norm.endsWith(PDI)) return norm;
        return LRI + norm + PDI;
    }

    /**
     * Uses AndroidX BidiFormatter to wrap an LTR segment for safe embedding in an RTL context.
     */
    @NonNull
    public static String wrapLtrForRtl(@Nullable String value) {
        if (value == null || value.isEmpty()) return "";
        return RTL_FORMATTER.unicodeWrap(normalizeDigits(value), TextDirectionHeuristicsCompat.LTR);
    }

    /**
     * Normalizes all digits to Western ASCII (0-9) and isolates all embedded technical LTR tokens
     * (numbers, units, negative signs, ranges, file extensions, Latin brand names, and keyboard keys)
     * inside an Arabic sentence while preserving natural RTL reading order.
     */
    @NonNull
    public static String isolate(@Nullable String text) {
        if (text == null || text.isEmpty()) return "";
        String normalized = normalizeDigits(text);
        if (!containsArabic(normalized)) {
            return normalized;
        }
        String cleaned = normalized.replace(LRI, "").replace(PDI, "");
        Matcher matcher = LTR_TOKEN_PATTERN.matcher(cleaned);
        StringBuffer sb = new StringBuffer(cleaned.length() + 16);
        while (matcher.find()) {
            String match = matcher.group();
            if (match == null || match.trim().isEmpty()) continue;
            matcher.appendReplacement(sb, Matcher.quoteReplacement(LRI + match + PDI));
        }
        matcher.appendTail(sb);
        return sb.toString();
    }

    /**
     * Formats an Arabic/English telemetry pair like "507 / 1795 MB" strictly LTR with Western digits.
     */
    @NonNull
    public static String formatMemoryRatio(int availMb, int totalMb) {
        return ltr(String.format(Locale.US, "%d / %d MB", availMb, totalMb));
    }

    /**
     * Formats signed GPU savings like "-70%" strictly LTR so it never turns into "%70-".
     */
    @NonNull
    public static String formatGpuSavings(int savingsPercent) {
        return ltr(String.format(Locale.US, "-%d%%", Math.max(0, savingsPercent)));
    }

    /**
     * Formats a megabyte amount like "624MB" strictly LTR.
     */
    @NonNull
    public static String formatMb(int mb) {
        return ltr(String.format(Locale.US, "%dMB", mb));
    }

    /**
     * Formats a percentage like "55%" strictly LTR.
     */
    @NonNull
    public static String formatPercent(int pct) {
        return ltr(String.format(Locale.US, "%d%%", pct));
    }

    /**
     * Formats a comma-separated Western integer like "12,450".
     */
    @NonNull
    public static String formatNumber(long value) {
        return ltr(String.format(Locale.US, "%,d", value));
    }

    /**
     * Formats compact download counts like "4.2M" or "128K" strictly in Western numerals.
     */
    @NonNull
    public static String formatCompactDownloads(long downloads) {
        if (downloads >= 1_000_000L) {
            return ltr(String.format(Locale.US, "%.1fM", downloads / 1_000_000.0));
        }
        if (downloads >= 1_000L) {
            return ltr(String.format(Locale.US, "%.1fK", downloads / 1_000.0));
        }
        return ltr(String.format(Locale.US, "%d", downloads));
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
