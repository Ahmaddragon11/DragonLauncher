package com.ahmaddragon.dragonlauncher;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.os.Handler;
import android.os.Looper;
import android.util.LruCache;
import android.widget.ImageView;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import net.kdt.pojavlaunch.R;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * 2GB-RAM-safe asynchronous Modrinth icon loader.
 *
 * Strictly enforces:
 *  - Downsampled decoding via BitmapFactory.Options.inSampleSize capped at <= 96x96px
 *  - Memory-bounded LruCache (max 3 MB on 2GB devices, capped at 1/16 of heap)
 *  - Lightweight disk cache under cacheDir/dragon_mod_icons (self-pruned at 6 MB)
 *  - Zero main-thread I/O and ViewHolder tag checking to prevent recycled-image flicker
 */
public final class DragonModIconLoader {
    private static final int MAX_ICON_PX = 96;
    private static final long MAX_DISK_CACHE_BYTES = 6L * 1024L * 1024L;
    private static final int TAG_ICON_URL = R.id.dragon_icon_url_tag;

    private static volatile DragonModIconLoader sInstance;

    private final LruCache<String, Bitmap> mMemoryCache;
    private final File mDiskCacheDir;
    private final ExecutorService mExecutor;
    private final Handler mMainHandler = new Handler(Looper.getMainLooper());

    private DragonModIconLoader(@NonNull Context appContext) {
        int maxMemKb = (int) (Runtime.getRuntime().maxMemory() / 1024L);
        int cacheSizeKb = Math.min(3072, Math.max(1024, maxMemKb / 16));
        mMemoryCache = new LruCache<String, Bitmap>(cacheSizeKb) {
            @Override
            protected int sizeOf(@NonNull String key, @NonNull Bitmap value) {
                return Math.max(1, value.getByteCount() / 1024);
            }
        };
        mDiskCacheDir = new File(appContext.getCacheDir(), "dragon_mod_icons");
        if (!mDiskCacheDir.exists()) {
            mDiskCacheDir.mkdirs();
        }
        mExecutor = Executors.newFixedThreadPool(2, r -> {
            Thread t = new Thread(r, "DragonModIcon");
            t.setPriority(Thread.MIN_PRIORITY);
            return t;
        });
        mExecutor.execute(this::pruneDiskCacheIfNeeded);
    }

    @NonNull
    public static DragonModIconLoader getInstance(@NonNull Context context) {
        if (sInstance == null) {
            synchronized (DragonModIconLoader.class) {
                if (sInstance == null) {
                    sInstance = new DragonModIconLoader(context.getApplicationContext());
                }
            }
        }
        return sInstance;
    }

    public void loadIcon(@Nullable String iconUrl, @NonNull ImageView targetView) {
        targetView.setTag(TAG_ICON_URL, iconUrl);

        if (iconUrl == null || iconUrl.trim().isEmpty()) {
            setFallbackIcon(targetView);
            return;
        }

        Bitmap cached = mMemoryCache.get(iconUrl);
        if (cached != null && !cached.isRecycled()) {
            targetView.setImageTintList(null);
            targetView.setScaleType(ImageView.ScaleType.CENTER_CROP);
            targetView.setPadding(0, 0, 0, 0);
            targetView.setImageBitmap(cached);
            return;
        }

        setFallbackIcon(targetView);

        mExecutor.execute(() -> {
            Bitmap bmp = loadFromDiskOrNetwork(iconUrl, MAX_ICON_PX);
            if (bmp == null) return;
            mMemoryCache.put(iconUrl, bmp);
            mMainHandler.post(() -> {
                Object currentTag = targetView.getTag(TAG_ICON_URL);
                if (iconUrl.equals(currentTag) && !bmp.isRecycled()) {
                    targetView.setImageTintList(null);
                    targetView.setScaleType(ImageView.ScaleType.CENTER_CROP);
                    targetView.setPadding(0, 0, 0, 0);
                    targetView.setImageBitmap(bmp);
                }
            });
        });
    }

    /**
     * Loads a screenshot thumbnail capped at 320px wide inside the same bounded LruCache (safe on 2GB RAM).
     */
    public void loadScreenshot(@Nullable String url, @NonNull ImageView targetView) {
        String key = url != null ? ("shot:" + url) : "";
        targetView.setTag(TAG_ICON_URL, key);
        if (url == null || url.trim().isEmpty()) {
            setFallbackIcon(targetView);
            return;
        }
        Bitmap cached = mMemoryCache.get(key);
        if (cached != null && !cached.isRecycled()) {
            targetView.setImageTintList(null);
            targetView.setScaleType(ImageView.ScaleType.CENTER_CROP);
            targetView.setPadding(0, 0, 0, 0);
            targetView.setImageBitmap(cached);
            return;
        }
        setFallbackIcon(targetView);
        mExecutor.execute(() -> {
            Bitmap bmp = loadFromDiskOrNetwork(url, 320);
            if (bmp == null) return;
            mMemoryCache.put(key, bmp);
            mMainHandler.post(() -> {
                if (key.equals(targetView.getTag(TAG_ICON_URL)) && !bmp.isRecycled()) {
                    targetView.setImageTintList(null);
                    targetView.setScaleType(ImageView.ScaleType.CENTER_CROP);
                    targetView.setPadding(0, 0, 0, 0);
                    targetView.setImageBitmap(bmp);
                }
            });
        });
    }

    private void setFallbackIcon(@NonNull ImageView targetView) {
        int pad = DragonUiUtils.dp(targetView.getContext(), 10f);
        targetView.setPadding(pad, pad, pad, pad);
        targetView.setScaleType(ImageView.ScaleType.CENTER_INSIDE);
        targetView.setImageResource(R.drawable.ic_dragon_mods);
        targetView.setImageTintList(android.content.res.ColorStateList.valueOf(
                DragonThemeManager.getPalette().accent
        ));
    }

    @Nullable
    private Bitmap loadFromDiskOrNetwork(@NonNull String urlStr, int maxPx) {
        File cacheFile = new File(mDiskCacheDir, hashKey(urlStr + "_" + maxPx) + ".img");
        if (cacheFile.exists() && cacheFile.length() > 0) {
            Bitmap diskBmp = decodeSampledFile(cacheFile, maxPx);
            if (diskBmp != null) {
                cacheFile.setLastModified(System.currentTimeMillis());
                return diskBmp;
            }
            cacheFile.delete();
        }

        HttpURLConnection conn = null;
        try {
            URL url = new URL(urlStr);
            conn = (HttpURLConnection) url.openConnection();
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(10000);
            conn.setInstanceFollowRedirects(true);
            conn.setRequestProperty("User-Agent", "DragonLauncher-Mobile/1.2.0");
            int code = conn.getResponseCode();
            if (code < 200 || code >= 300) return null;

            ByteArrayOutputStream buffer = new ByteArrayOutputStream(16384);
            try (InputStream in = new BufferedInputStream(conn.getInputStream(), 8192)) {
                byte[] chunk = new byte[8192];
                int read;
                int total = 0;
                // Guard against absurdly huge files on 2GB phones (cap raw fetch at 2 MB)
                while ((read = in.read(chunk)) != -1) {
                    total += read;
                    if (total > 2 * 1024 * 1024) return null;
                    buffer.write(chunk, 0, read);
                }
            }
            byte[] raw = buffer.toByteArray();
            Bitmap bmp = decodeSampledBytes(raw, maxPx);
            if (bmp != null) {
                try (FileOutputStream fos = new FileOutputStream(cacheFile)) {
                    Bitmap.CompressFormat fmt = maxPx > MAX_ICON_PX ? Bitmap.CompressFormat.JPEG : Bitmap.CompressFormat.PNG;
                    bmp.compress(fmt, maxPx > MAX_ICON_PX ? 82 : 90, fos);
                } catch (Throwable ignored) {}
            }
            return bmp;
        } catch (Throwable ignored) {
            return null;
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    @Nullable
    private static Bitmap decodeSampledFile(@NonNull File file, int maxPx) {
        try {
            BitmapFactory.Options bounds = new BitmapFactory.Options();
            bounds.inJustDecodeBounds = true;
            BitmapFactory.decodeFile(file.getAbsolutePath(), bounds);
            if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null;

            BitmapFactory.Options opts = new BitmapFactory.Options();
            opts.inSampleSize = computeInSampleSize(bounds.outWidth, bounds.outHeight, maxPx);
            opts.inPreferredConfig = Bitmap.Config.RGB_565;
            Bitmap decoded = BitmapFactory.decodeFile(file.getAbsolutePath(), opts);
            return clampBitmapSize(decoded, maxPx);
        } catch (Throwable ignored) {
            return null;
        }
    }

    @Nullable
    private static Bitmap decodeSampledBytes(@NonNull byte[] data, int maxPx) {
        try {
            BitmapFactory.Options bounds = new BitmapFactory.Options();
            bounds.inJustDecodeBounds = true;
            BitmapFactory.decodeByteArray(data, 0, data.length, bounds);
            if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null;

            BitmapFactory.Options opts = new BitmapFactory.Options();
            opts.inSampleSize = computeInSampleSize(bounds.outWidth, bounds.outHeight, maxPx);
            opts.inPreferredConfig = maxPx > MAX_ICON_PX ? Bitmap.Config.RGB_565 : Bitmap.Config.ARGB_8888;
            Bitmap decoded = BitmapFactory.decodeByteArray(data, 0, data.length, opts);
            return clampBitmapSize(decoded, maxPx);
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static int computeInSampleSize(int width, int height, int maxPx) {
        int inSampleSize = 1;
        while ((width / inSampleSize) > maxPx * 2 || (height / inSampleSize) > maxPx * 2) {
            inSampleSize *= 2;
        }
        return inSampleSize;
    }

    @Nullable
    private static Bitmap clampBitmapSize(@Nullable Bitmap src, int maxPx) {
        if (src == null) return null;
        int w = src.getWidth();
        int h = src.getHeight();
        if (w <= maxPx && h <= maxPx) return src;
        float scale = Math.min((float) maxPx / w, (float) maxPx / h);
        int nw = Math.max(1, Math.round(w * scale));
        int nh = Math.max(1, Math.round(h * scale));
        Bitmap scaled = Bitmap.createScaledBitmap(src, nw, nh, true);
        if (scaled != src) {
            src.recycle();
        }
        return scaled;
    }

    private void pruneDiskCacheIfNeeded() {
        try {
            File[] files = mDiskCacheDir.listFiles();
            if (files == null || files.length == 0) return;
            long total = 0;
            for (File f : files) total += f.length();
            if (total <= MAX_DISK_CACHE_BYTES) return;
            java.util.Arrays.sort(files, (a, b) -> Long.compare(a.lastModified(), b.lastModified()));
            for (File f : files) {
                if (total <= MAX_DISK_CACHE_BYTES / 2) break;
                long len = f.length();
                if (f.delete()) total -= len;
            }
        } catch (Throwable ignored) {}
    }

    @NonNull
    private static String hashKey(@NonNull String url) {
        try {
            MessageDigest md = MessageDigest.getInstance("SHA-256");
            byte[] digest = md.digest(url.getBytes(StandardCharsets.UTF_8));
            StringBuilder sb = new StringBuilder(32);
            for (int i = 0; i < 16 && i < digest.length; i++) {
                sb.append(String.format(java.util.Locale.US, "%02x", digest[i] & 0xFF));
            }
            return sb.toString();
        } catch (Exception e) {
            return String.valueOf(url.hashCode());
        }
    }

    public void clearMemoryCache() {
        mMemoryCache.evictAll();
    }
}
