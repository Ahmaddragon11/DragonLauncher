package net.kdt.pojavlaunch.customcontrols.handleview;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.util.AttributeSet;
import android.view.View;

import androidx.annotation.Nullable;
import androidx.core.graphics.drawable.DrawableCompat;
import androidx.vectordrawable.graphics.drawable.VectorDrawableCompat;

import net.kdt.pojavlaunch.R;

public class DrawerPullButton extends View {
    public DrawerPullButton(Context context) { super(context); init(); }
    public DrawerPullButton(Context context, @Nullable AttributeSet attrs) { super(context, attrs); init(); }

    private final Paint mBackgroundPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint mStrokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF mPillRect = new RectF();
    private VectorDrawableCompat mDrawable;

    private void init() {
        mDrawable = VectorDrawableCompat.create(getContext().getResources(), R.drawable.ic_dragon_hud_menu, null);
        if (mDrawable != null) {
            DrawableCompat.setTint(mDrawable.mutate(), Color.parseColor("#F8FAFC"));
        }
        setAlpha(0.88f);
        mBackgroundPaint.setColor(Color.parseColor("#CC0A0F1A"));
        mBackgroundPaint.setStyle(Paint.Style.FILL);
        mStrokePaint.setColor(Color.parseColor("#4D38BDF8"));
        mStrokePaint.setStyle(Paint.Style.STROKE);
        mStrokePaint.setStrokeWidth(Math.max(1.5f, getResources().getDisplayMetrics().density));
    }

    @Override
    protected void onDraw(Canvas canvas) {
        float w = getWidth();
        float h = getHeight();
        float radius = h * 0.5f;
        mPillRect.set(1f, -radius, w - 1f, h - 1f);
        canvas.drawRoundRect(mPillRect, radius, radius, mBackgroundPaint);
        canvas.drawRoundRect(mPillRect, radius, radius, mStrokePaint);

        if (mDrawable != null) {
            int iconSize = Math.round(Math.min(w, h) * 0.68f);
            int left = Math.round((w - iconSize) / 2f);
            int top = Math.round((h - iconSize) / 2f);
            mDrawable.setBounds(left, top, left + iconSize, top + iconSize);
            mDrawable.draw(canvas);
        }
    }
}
