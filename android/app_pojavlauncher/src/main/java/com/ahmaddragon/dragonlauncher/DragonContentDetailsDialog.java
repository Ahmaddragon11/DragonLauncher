package com.ahmaddragon.dragonlauncher;

import static net.kdt.pojavlaunch.PojavApplication.sExecutorService;

import android.app.Activity;
import android.app.Dialog;
import android.graphics.Color;
import android.graphics.Outline;
import android.graphics.drawable.ColorDrawable;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewOutlineProvider;
import android.view.Window;
import android.widget.AdapterView;
import android.widget.ArrayAdapter;
import android.widget.ImageButton;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.Spinner;
import android.widget.TextView;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;

import com.google.gson.JsonObject;

import net.kdt.pojavlaunch.R;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;

/**
 * Two-Pane Landscape Content Details Sheet for DragonLauncher Mobile v4.0.
 *
 * Displays full project description, 2GB-safe thumbnail screenshot gallery,
 * interactive Version Picker, file size, required dependencies list, and Install CTA.
 */
public final class DragonContentDetailsDialog {

    public interface OnInstallVersionSelectedListener {
        void onInstallSelected(@NonNull ModStoreRepository.StoreModItem item,
                               @Nullable JsonObject preselectedVersionObj);
    }

    private DragonContentDetailsDialog() {}

    public static void show(
            @NonNull Activity activity,
            @NonNull ModStoreRepository.StoreModItem item,
            @NonNull String mcVersion,
            @NonNull String loader,
            boolean alreadyInstalled,
            @NonNull OnInstallVersionSelectedListener listener
    ) {
        if (activity.isFinishing() || activity.isDestroyed()) return;

        Dialog dialog = new Dialog(activity);
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE);
        View view = LayoutInflater.from(activity).inflate(R.layout.dialog_dragon_content_details, null, false);
        dialog.setContentView(view);

        Window win = dialog.getWindow();
        if (win != null) {
            win.setBackgroundDrawable(new ColorDrawable(Color.TRANSPARENT));
            int screenW = activity.getResources().getDisplayMetrics().widthPixels;
            int targetW = Math.min(Math.round(screenW * 0.88f), DragonUiUtils.dp(activity, 700f));
            win.setLayout(targetW, ViewGroup.LayoutParams.WRAP_CONTENT);
        }

        DragonThemeManager.Palette p = DragonThemeManager.getPalette();
        view.setBackground(DragonUiUtils.makeSurfaceCard(activity, p.surface1, p.hairline, 16f));

        ImageView icon = view.findViewById(R.id.details_icon);
        TextView sourceBadge = view.findViewById(R.id.details_source_badge);
        TextView title = view.findViewById(R.id.details_title);
        TextView downloads = view.findViewById(R.id.details_downloads);
        TextView desc = view.findViewById(R.id.details_description);
        TextView galleryLabel = view.findViewById(R.id.details_gallery_label);
        View galleryScroll = view.findViewById(R.id.details_gallery_scroll);
        LinearLayout galleryContainer = view.findViewById(R.id.details_gallery_container);
        ImageButton closeBtn = view.findViewById(R.id.details_close_btn);
        ProgressBar loadingBar = view.findViewById(R.id.details_loading_bar);
        Spinner versionSpinner = view.findViewById(R.id.details_version_spinner);
        TextView sizeText = view.findViewById(R.id.details_size_text);
        TextView depsText = view.findViewById(R.id.details_deps_text);
        TextView installBtn = view.findViewById(R.id.details_install_btn);

        final int rPx = DragonUiUtils.dp(activity, 10f);
        icon.setOutlineProvider(new ViewOutlineProvider() {
            @Override
            public void getOutline(View v, Outline outline) {
                outline.setRoundRect(0, 0, v.getWidth(), v.getHeight(), rPx);
            }
        });
        icon.setClipToOutline(true);
        DragonModIconLoader.getInstance(activity).loadIcon(item.iconUrl, icon);

        boolean isCf = ModStoreRepository.BADGE_CF.equals(item.source);
        sourceBadge.setText(item.source);
        if (isCf) {
            sourceBadge.setTextColor(Color.parseColor("#F97316"));
            sourceBadge.setBackground(DragonUiUtils.makePillBadge(activity, Color.argb(40, 249, 115, 22), Color.TRANSPARENT));
        } else {
            sourceBadge.setTextColor(Color.parseColor("#10B981"));
            sourceBadge.setBackground(DragonUiUtils.makePillBadge(activity, Color.argb(40, 16, 185, 129), Color.TRANSPARENT));
        }

        title.setText(item.title);
        downloads.setText(BiDiUtils.formatCompactDownloads(item.downloads) + " ↓");
        DragonUiUtils.applyTabularNumbers(downloads);
        DragonUiUtils.applyTabularNumbers(sizeText);
        desc.setText(item.description);

        if (alreadyInstalled) {
            installBtn.setText(R.string.dragon_mods_installed_ok);
            installBtn.setBackground(DragonUiUtils.makeTonalButton(activity, 10f));
            installBtn.setTextColor(Color.parseColor("#10B981"));
        } else {
            installBtn.setText(R.string.dragon_details_install_now);
            installBtn.setBackground(DragonUiUtils.makeGradientPlayButton(activity, 10f));
            installBtn.setTextColor(p.onAccent);
        }

        closeBtn.setOnClickListener(v -> dialog.dismiss());
        DragonUiUtils.applyPressScale(installBtn);

        final List<ModStoreRepository.VersionOption> loadedVersions = new ArrayList<>();
        final int[] selectedIndex = new int[]{0};

        installBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            JsonObject chosenRaw = null;
            if (!loadedVersions.isEmpty() && selectedIndex[0] >= 0 && selectedIndex[0] < loadedVersions.size()) {
                chosenRaw = loadedVersions.get(selectedIndex[0]).rawJson;
            }
            dialog.dismiss();
            listener.onInstallSelected(item, chosenRaw);
        });

        versionSpinner.setVisibility(View.GONE);
        sizeText.setText(BiDiUtils.isolate(activity.getString(R.string.dragon_details_loading)));

        sExecutorService.execute(() -> {
            ModStoreRepository.ProjectDetails fetched = null;
            try {
                fetched = ModStoreRepository.fetchProjectDetails(item, mcVersion, loader);
            } catch (Throwable ignored) {}
            final ModStoreRepository.ProjectDetails details = fetched;
            activity.runOnUiThread(() -> {
                if (activity.isFinishing() || activity.isDestroyed() || !dialog.isShowing()) return;
                loadingBar.setVisibility(View.GONE);

                if (details == null) {
                    sizeText.setText("");
                    return;
                }

                if (!details.fullDescription.isEmpty()) {
                    desc.setText(details.fullDescription);
                }

                // Populate Screenshot Gallery thumbnails (capped at 320px in DragonModIconLoader)
                if (!details.screenshotUrls.isEmpty()) {
                    galleryLabel.setVisibility(View.VISIBLE);
                    galleryScroll.setVisibility(View.VISIBLE);
                    galleryContainer.removeAllViews();
                    int thumbW = DragonUiUtils.dp(activity, 160f);
                    int thumbH = DragonUiUtils.dp(activity, 92f);
                    int gap = DragonUiUtils.dp(activity, 8f);
                    for (String shotUrl : details.screenshotUrls) {
                        ImageView iv = new ImageView(activity);
                        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(thumbW, thumbH);
                        lp.setMarginEnd(gap);
                        iv.setLayoutParams(lp);
                        iv.setBackground(DragonUiUtils.makeSurfaceCard(activity, p.surface2, p.hairlineSoft, 8f));
                        iv.setScaleType(ImageView.ScaleType.CENTER_CROP);
                        iv.setOutlineProvider(new ViewOutlineProvider() {
                            @Override
                            public void getOutline(View v, Outline outline) {
                                outline.setRoundRect(0, 0, v.getWidth(), v.getHeight(), DragonUiUtils.dp(activity, 8f));
                            }
                        });
                        iv.setClipToOutline(true);
                        DragonModIconLoader.getInstance(activity).loadScreenshot(shotUrl, iv);
                        galleryContainer.addView(iv);
                    }
                }

                // Populate Version Picker Spinner
                loadedVersions.clear();
                loadedVersions.addAll(details.versions);
                if (!loadedVersions.isEmpty()) {
                    List<String> labels = new ArrayList<>();
                    for (ModStoreRepository.VersionOption opt : loadedVersions) labels.add(opt.label);
                    ArrayAdapter<String> adapter = new ArrayAdapter<>(activity, R.layout.item_simple_list_1, labels);
                    versionSpinner.setAdapter(adapter);
                    versionSpinner.setVisibility(View.VISIBLE);
                    versionSpinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
                        @Override
                        public void onItemSelected(AdapterView<?> parent, View v, int position, long id) {
                            selectedIndex[0] = position;
                            ModStoreRepository.VersionOption opt = loadedVersions.get(position);
                            sizeText.setText(opt.sizeBytes > 0
                                    ? BiDiUtils.isolate(activity.getString(R.string.dragon_details_size_fmt, BiDiUtils.ltr(formatBytes(opt.sizeBytes))))
                                    : "");
                            if (!opt.requiredDepNames.isEmpty()) {
                                depsText.setText(BiDiUtils.ltr(String.join("\n• ", prependBullet(opt.requiredDepNames))));
                            } else {
                                depsText.setText(R.string.dragon_details_no_deps);
                            }
                        }

                        @Override
                        public void onNothingSelected(AdapterView<?> parent) {}
                    });
                } else {
                    sizeText.setText("");
                }
            });
        });

        dialog.show();
    }

    @NonNull
    private static List<String> prependBullet(@NonNull List<String> items) {
        List<String> out = new ArrayList<>(items.size());
        for (int i = 0; i < items.size(); i++) {
            out.add(i == 0 ? ("• " + items.get(i)) : items.get(i));
        }
        return out;
    }

    @NonNull
    private static String formatBytes(long bytes) {
        if (bytes >= 1024L * 1024L) {
            return String.format(Locale.US, "%.2f MB", bytes / (1024.0 * 1024.0));
        }
        return String.format(Locale.US, "%.1f KB", bytes / 1024.0);
    }
}
