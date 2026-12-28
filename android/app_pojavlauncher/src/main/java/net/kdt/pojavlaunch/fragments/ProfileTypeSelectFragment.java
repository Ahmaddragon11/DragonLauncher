package net.kdt.pojavlaunch.fragments;

import android.graphics.Color;
import android.os.Bundle;
import android.view.View;
import android.widget.ImageView;
import android.widget.TextView;
import android.widget.Toast;

import androidx.annotation.NonNull;
import androidx.annotation.Nullable;
import androidx.fragment.app.Fragment;

import com.ahmaddragon.dragonlauncher.BiDiUtils;
import com.ahmaddragon.dragonlauncher.DragonThemeManager;
import com.ahmaddragon.dragonlauncher.DragonUiUtils;

import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;

public class ProfileTypeSelectFragment extends Fragment implements DragonThemeManager.ThemeChangeListener {
    public static final String TAG = "ProfileTypeSelectFragment";

    private View mRootView;
    private View mVanillaCard, mModdedCard;
    private View mVanillaBtn, mOptiFineBtn, mFabricBtn, mForgeBtn, mQuiltBtn, mModpackBtn, mBtaBtn;
    private TextView mBadgeOptiFine, mBadgeFabric, mBadgeForge, mBadgeQuilt;
    private TextView mTitleVanilla, mTitleModded, mTextVanilla, mTextOptiFine, mTextBta;
    private ImageView mIconVanilla, mIconModpack, mIconBta;

    public ProfileTypeSelectFragment() {
        super(R.layout.fragment_profile_type);
    }

    @Override
    public void onViewCreated(@NonNull View view, @Nullable Bundle savedInstanceState) {
        super.onViewCreated(view, savedInstanceState);
        mRootView = view;
        mVanillaCard = view.findViewById(R.id.profile_type_vanilla_card);
        mModdedCard = view.findViewById(R.id.profile_type_modded_card);
        mVanillaBtn = view.findViewById(R.id.vanilla_profile);
        mOptiFineBtn = view.findViewById(R.id.optifine_profile);
        mFabricBtn = view.findViewById(R.id.modded_profile_fabric);
        mForgeBtn = view.findViewById(R.id.modded_profile_forge);
        mQuiltBtn = view.findViewById(R.id.modded_profile_quilt);
        mModpackBtn = view.findViewById(R.id.modded_profile_modpack);
        mBtaBtn = view.findViewById(R.id.modded_profile_bta);

        mBadgeOptiFine = view.findViewById(R.id.badge_profile_optifine);
        mBadgeFabric = view.findViewById(R.id.badge_profile_fabric);
        mBadgeForge = view.findViewById(R.id.badge_profile_forge);
        mBadgeQuilt = view.findViewById(R.id.badge_profile_quilt);

        mTitleVanilla = view.findViewById(R.id.title_textview);
        mTitleModded = view.findViewById(R.id.title_modded_textview);
        mTextVanilla = view.findViewById(R.id.text_vanilla_profile);
        mTextOptiFine = view.findViewById(R.id.text_optifine_profile);
        mTextBta = view.findViewById(R.id.text_profile_bta);

        mIconVanilla = view.findViewById(R.id.icon_vanilla_profile);
        mIconModpack = view.findViewById(R.id.icon_profile_modpack);
        mIconBta = view.findViewById(R.id.icon_profile_bta);

        if (mTitleVanilla != null) mTitleVanilla.setText(BiDiUtils.isolate(getString(R.string.create_profile_vanilla_like_versions)));
        if (mTextVanilla != null) mTextVanilla.setText(BiDiUtils.isolate(getString(R.string.create_profile_vanilla)));
        if (mTextOptiFine != null) mTextOptiFine.setText(BiDiUtils.isolate(getString(R.string.create_profile_optifine)));
        if (mTextBta != null) mTextBta.setText(BiDiUtils.isolate(getString(R.string.create_bta_profile)));

        mVanillaBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            Tools.swapFragment(requireActivity(), ProfileEditorFragment.class,
                    ProfileEditorFragment.TAG, new Bundle(1));
        });

        // NOTE: Special care needed! If you wll decide to add these to the back stack, please read
        // the comment in FabricInstallFragment.onDownloadFinished() and amend the code
        // in FabricInstallFragment.onDownloadFinished() and ModVersionListFragment.onDownloadFinished()
        mOptiFineBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            tryInstall(OptiFineInstallFragment.class, OptiFineInstallFragment.TAG);
        });
        mFabricBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            tryInstall(FabricInstallFragment.class, FabricInstallFragment.TAG);
        });
        mForgeBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            tryInstall(ForgeInstallFragment.class, ForgeInstallFragment.TAG);
        });
        mModpackBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            tryInstall(SearchModFragment.class, SearchModFragment.TAG);
        });
        mQuiltBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            tryInstall(QuiltInstallFragment.class, QuiltInstallFragment.TAG);
        });
        mBtaBtn.setOnClickListener(v -> {
            DragonUiUtils.hapticTap(v);
            tryInstall(BTAInstallFragment.class, BTAInstallFragment.TAG);
        });

        DragonUiUtils.applyPressScale(mVanillaBtn);
        DragonUiUtils.applyPressScale(mOptiFineBtn);
        DragonUiUtils.applyPressScale(mFabricBtn);
        DragonUiUtils.applyPressScale(mForgeBtn);
        DragonUiUtils.applyPressScale(mQuiltBtn);
        DragonUiUtils.applyPressScale(mModpackBtn);
        DragonUiUtils.applyPressScale(mBtaBtn);

        DragonThemeManager.addThemeChangeListener(this);
        applyTheme(DragonThemeManager.getPalette());
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        DragonThemeManager.removeThemeChangeListener(this);
    }

    @Override
    public void onDragonThemeChanged(@NonNull DragonThemeManager.Palette palette) {
        if (!isAdded() || getActivity() == null) return;
        getActivity().runOnUiThread(() -> applyTheme(palette));
    }

    private void applyTheme(@NonNull DragonThemeManager.Palette p) {
        if (!isAdded() || getContext() == null) return;
        if (mRootView != null) mRootView.setBackgroundColor(p.surface0);
        if (mVanillaCard != null) mVanillaCard.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        if (mModdedCard != null) mModdedCard.setBackground(DragonUiUtils.makeSurfaceCard(requireContext(), p.surface1, p.hairline, 14f));
        if (mTitleVanilla != null) mTitleVanilla.setTextColor(p.accent);
        if (mTitleModded != null) mTitleModded.setTextColor(Color.parseColor("#F59E0B"));

        if (mVanillaBtn != null) mVanillaBtn.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 11f));
        if (mOptiFineBtn != null) mOptiFineBtn.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 11f));
        if (mFabricBtn != null) mFabricBtn.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 11f));
        if (mForgeBtn != null) mForgeBtn.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 11f));
        if (mQuiltBtn != null) mQuiltBtn.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 11f));
        if (mModpackBtn != null) mModpackBtn.setBackground(DragonUiUtils.makeRippleCard(requireContext(), p.surface2, p.hairline, 11f));
        if (mBtaBtn != null) mBtaBtn.setBackground(DragonUiUtils.makeOutlinedButton(requireContext(), 11f));

        if (mIconVanilla != null) mIconVanilla.setImageTintList(android.content.res.ColorStateList.valueOf(p.accent));
        if (mIconModpack != null) mIconModpack.setImageTintList(android.content.res.ColorStateList.valueOf(Color.parseColor("#10B981")));
        if (mIconBta != null) mIconBta.setImageTintList(android.content.res.ColorStateList.valueOf(p.textSecondary));

        if (mBadgeOptiFine != null) mBadgeOptiFine.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 34, 211, 238), Color.TRANSPARENT));
        if (mBadgeFabric != null) mBadgeFabric.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 16, 185, 129), Color.TRANSPARENT));
        if (mBadgeForge != null) mBadgeForge.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 245, 158, 11), Color.TRANSPARENT));
        if (mBadgeQuilt != null) mBadgeQuilt.setBackground(DragonUiUtils.makePillBadge(requireContext(), Color.argb(38, 168, 85, 247), Color.TRANSPARENT));
    }

    private void tryInstall(Class<? extends Fragment> fragmentClass, String tag) {
        if (Tools.isDemoProfile(requireContext())) {
            Toast.makeText(requireContext(), R.string.toast_not_available_demo, Toast.LENGTH_LONG).show();
        } else {
            Tools.swapFragment(requireActivity(), fragmentClass, tag, null);
        }
    }
}
