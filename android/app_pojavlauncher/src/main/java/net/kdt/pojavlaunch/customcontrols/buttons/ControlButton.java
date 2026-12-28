package net.kdt.pojavlaunch.customcontrols.buttons;

import static net.kdt.pojavlaunch.LwjglGlfwKeycode.GLFW_KEY_UNKNOWN;
import static org.lwjgl.glfw.CallbackBridge.sendKeyPress;
import static org.lwjgl.glfw.CallbackBridge.sendMouseButton;

import android.annotation.SuppressLint;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.drawable.Drawable;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.widget.TextView;

import androidx.annotation.DrawableRes;
import androidx.core.content.ContextCompat;
import androidx.core.graphics.drawable.DrawableCompat;
import androidx.core.widget.TextViewCompat;

import net.kdt.pojavlaunch.LwjglGlfwKeycode;
import net.kdt.pojavlaunch.MainActivity;
import net.kdt.pojavlaunch.R;
import net.kdt.pojavlaunch.Tools;
import net.kdt.pojavlaunch.customcontrols.ControlData;
import net.kdt.pojavlaunch.customcontrols.ControlLayout;
import net.kdt.pojavlaunch.customcontrols.handleview.EditControlSideDialog;
import net.kdt.pojavlaunch.prefs.LauncherPreferences;

import org.lwjgl.glfw.CallbackBridge;

@SuppressLint({"ViewConstructor", "AppCompatCustomView"})
public class ControlButton extends TextView implements ControlInterface {
    private final Paint mRectPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    protected ControlData mProperties;
    private final ControlLayout mControlLayout;

    /* Cache value from the ControlData radius for drawing purposes */
    private float mComputedRadius;
    private Drawable mCenterIcon;

    protected boolean mIsToggled = false;
    protected boolean mIsPointerOutOfBounds = false;

    public ControlButton(ControlLayout layout, ControlData properties) {
        super(layout.getContext());
        mControlLayout = layout;
        setGravity(Gravity.CENTER);
        setAllCaps(LauncherPreferences.PREF_BUTTON_ALL_CAPS);
        setTextColor(Color.argb(242, 248, 250, 252));
        setMaxLines(1);
        setIncludeFontPadding(false);
        int pad = Math.max(2, (int) Tools.dpToPx(3));
        setPadding(pad, 0, pad, 0);
        setOutlineProvider(null); // Disable shadow casting, removing one drawing pass
        setElevation(Tools.dpToPx(12));
        setTranslationZ(Tools.dpToPx(12));

        // Auto-size text safely with maxLines(1) so no label ever clips on any DPI
        TextViewCompat.setAutoSizeTextTypeUniformWithConfiguration(
                this, 8, 12, 1, TypedValue.COMPLEX_UNIT_SP);

        setProperties(preProcessProperties(properties, layout));
        injectBehaviors();
    }

    @Override
    public View getControlView() {
        return this;
    }

    public ControlData getProperties() {
        return mProperties;
    }

    public void setProperties(ControlData properties, boolean changePos) {
        mProperties = properties;
        ControlInterface.super.setProperties(properties, changePos);
        mComputedRadius = ControlInterface.super.computeCornerRadius(mProperties.cornerRadius);

        if (mProperties.isToggle) {
            final TypedValue value = new TypedValue();
            getContext().getTheme().resolveAttribute(R.attr.colorAccent, value, true);
            mRectPaint.setColor(value.data);
            mRectPaint.setAlpha(118);
        } else {
            mRectPaint.setColor(Color.WHITE);
            mRectPaint.setAlpha(56);
        }

        // Replace auxiliary HUD labels (MENU, KB, MOUSE, INV) with crisp translucent VectorDrawables
        // so clipped abbreviations like "MEN" or "MOUS" never appear.
        int iconRes = resolveAuxiliaryIcon(properties);
        if (iconRes != 0) {
            Drawable d = ContextCompat.getDrawable(getContext(), iconRes);
            if (d != null) {
                d = DrawableCompat.wrap(d.mutate());
                DrawableCompat.setTint(d, Color.argb(235, 248, 250, 252));
                mCenterIcon = d;
                setText("");
                return;
            }
        }
        mCenterIcon = null;
        setText(properties.name);
    }

    @DrawableRes
    private int resolveAuxiliaryIcon(ControlData props) {
        if (props == null) return 0;
        if (props.containsKeycode(ControlData.SPECIALBTN_MENU)) {
            return R.drawable.ic_dragon_hud_menu;
        }
        if (props.containsKeycode(ControlData.SPECIALBTN_KEYBOARD)) {
            return R.drawable.ic_dragon_hud_kb;
        }
        if (props.containsKeycode(ControlData.SPECIALBTN_VIRTUALMOUSE)) {
            return R.drawable.ic_dragon_hud_mouse;
        }
        if (props.containsKeycode(69) && props.name != null && "INV".equalsIgnoreCase(props.name.trim())) {
            return R.drawable.ic_dragon_hud_inv;
        }
        return 0;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        if (mCenterIcon != null && getWidth() > 0 && getHeight() > 0) {
            int side = Math.min(getWidth(), getHeight());
            int iconSize = Math.max((int) Tools.dpToPx(14), Math.round(side * 0.54f));
            int left = (getWidth() - iconSize) / 2;
            int top = (getHeight() - iconSize) / 2;
            mCenterIcon.setBounds(left, top, left + iconSize, top + iconSize);
            mCenterIcon.draw(canvas);
        }
        if (mIsToggled || (!mProperties.isToggle && isActivated())) {
            canvas.drawRoundRect(0, 0, getWidth(), getHeight(), mComputedRadius, mComputedRadius, mRectPaint);
        }
    }

    public void loadEditValues(EditControlSideDialog editControlPopup) {
        editControlPopup.loadValues(getProperties());
    }

    public void cloneButton() {
        ControlData cloneData = new ControlData(getProperties());
        cloneData.dynamicX = "0.5 * ${screen_width}";
        cloneData.dynamicY = "0.5 * ${screen_height}";
        ((ControlLayout) getParent()).addControlButton(cloneData);
    }

    public void removeButton() {
        getControlLayoutParent().getLayout().mControlDataList.remove(getProperties());
        getControlLayoutParent().removeView(this);
    }

    @SuppressLint("ClickableViewAccessibility")
    @Override
    public boolean onTouchEvent(MotionEvent event) {
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_MOVE:
                if (getProperties().passThruEnabled && CallbackBridge.isGrabbing()) {
                    View gameSurface = getControlLayoutParent().getGameSurface();
                    if (gameSurface != null) gameSurface.dispatchTouchEvent(event);
                }

                if (event.getX() < 0 || event.getX() > getWidth() ||
                        event.getY() < 0 || event.getY() > getHeight()) {
                    if (getProperties().isSwipeable && !mIsPointerOutOfBounds) {
                        if (!triggerToggle()) {
                            sendKeyPresses(false);
                        }
                    }
                    mIsPointerOutOfBounds = true;
                    getControlLayoutParent().onTouch(this, event);
                    break;
                }

                if (mIsPointerOutOfBounds) {
                    getControlLayoutParent().onTouch(this, event);
                    if (getProperties().isSwipeable && !getProperties().isToggle) {
                        sendKeyPresses(true);
                    }
                }
                mIsPointerOutOfBounds = false;
                break;

            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN:
                if (!getProperties().isToggle) {
                    sendKeyPresses(true);
                }
                break;

            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_CANCEL:
            case MotionEvent.ACTION_POINTER_UP:
                if (getProperties().passThruEnabled) {
                    View gameSurface = getControlLayoutParent().getGameSurface();
                    if (gameSurface != null) gameSurface.dispatchTouchEvent(event);
                }
                if (mIsPointerOutOfBounds) getControlLayoutParent().onTouch(this, event);
                mIsPointerOutOfBounds = false;

                if (!triggerToggle()) {
                    sendKeyPresses(false);
                }
                break;

            default:
                return false;
        }

        return super.onTouchEvent(event);
    }

    @SuppressWarnings("BooleanMethodIsAlwaysInverted")
    public boolean triggerToggle() {
        if (mProperties.isToggle) {
            mIsToggled = !mIsToggled;
            invalidate();
            sendKeyPresses(mIsToggled);
            return true;
        }
        return false;
    }

    public void sendKeyPresses(boolean isDown) {
        setActivated(isDown);
        for (int keycode : mProperties.keycodes) {
            if (keycode >= GLFW_KEY_UNKNOWN) {
                sendKeyPress(keycode, CallbackBridge.getCurrentMods(), isDown);
                CallbackBridge.setModifiers(keycode, isDown);
            } else {
                sendSpecialKey(keycode, isDown);
            }
        }
    }

    private void sendSpecialKey(int keycode, boolean isDown) {
        switch (keycode) {
            case ControlData.SPECIALBTN_KEYBOARD:
                if (isDown) MainActivity.switchKeyboardState();
                break;

            case ControlData.SPECIALBTN_TOGGLECTRL:
                if (isDown) getControlLayoutParent().toggleControlVisible();
                break;

            case ControlData.SPECIALBTN_VIRTUALMOUSE:
                if (isDown) MainActivity.toggleMouse(getContext());
                break;

            case ControlData.SPECIALBTN_MOUSEPRI:
                sendMouseButton(LwjglGlfwKeycode.GLFW_MOUSE_BUTTON_LEFT, isDown);
                break;

            case ControlData.SPECIALBTN_MOUSEMID:
                sendMouseButton(LwjglGlfwKeycode.GLFW_MOUSE_BUTTON_MIDDLE, isDown);
                break;

            case ControlData.SPECIALBTN_MOUSESEC:
                sendMouseButton(LwjglGlfwKeycode.GLFW_MOUSE_BUTTON_RIGHT, isDown);
                break;

            case ControlData.SPECIALBTN_SCROLLDOWN:
                if (!isDown) CallbackBridge.sendScroll(0, 1d);
                break;

            case ControlData.SPECIALBTN_SCROLLUP:
                if (!isDown) CallbackBridge.sendScroll(0, -1d);
                break;

            case ControlData.SPECIALBTN_MENU:
                if (isDown) mControlLayout.notifyAppMenu();
                break;
        }
    }

    @Override
    public boolean hasOverlappingRendering() {
        return false;
    }
}
