package net.kdt.pojavlaunch.customcontrols;

import java.util.ArrayList;
import java.util.Iterator;
import java.util.List;

public class LayoutSanitizer {

    // Reject null, empty, NaN, or Infinity formulas so buttons never render off-screen or crash
    private static boolean isInvalidFormula(String formula) {
        if (formula == null || formula.trim().isEmpty()) return true;
        return formula.contains("Infinity") || formula.contains("NaN");
    }

    private static boolean isSaneData(ControlData controlData) {
        if (controlData == null) return false;
        if (controlData.getWidth() <= 0 || controlData.getHeight() <= 0) return false;
        if (isInvalidFormula(controlData.dynamicX) || isInvalidFormula(controlData.dynamicY)) return false;
        return true;
    }

    private static ControlData getControlData(Object dataEntry) {
        if (dataEntry instanceof ControlData) {
            return (ControlData) dataEntry;
        } else if (dataEntry instanceof ControlDrawerData) {
            return ((ControlDrawerData) dataEntry).properties;
        } else {
            return null;
        }
    }

    private static boolean sanitizeList(List<?> controlDataList) {
        if (controlDataList == null) return false;
        boolean madeChanges = false;
        Iterator<?> iterator = controlDataList.iterator();
        while (iterator.hasNext()) {
            Object next = iterator.next();
            if (next == null) {
                madeChanges = true;
                iterator.remove();
                continue;
            }
            ControlData controlData = getControlData(next);
            if (!isSaneData(controlData)) {
                madeChanges = true;
                iterator.remove();
                continue;
            }
            // Clamp invisible opacity to a safe default so controls never vanish completely
            if (controlData.opacity <= 0.05f || Float.isNaN(controlData.opacity)) {
                controlData.opacity = 0.85f;
                madeChanges = true;
            }
        }
        return madeChanges;
    }

    /**
     * Check all buttons in a control layout and ensure they're sane (contain values valid enough
     * to be displayed properly). Initializes null lists, fixes zero/NaN scale and invisible opacity.
     * @param controls the original control layout.
     * @return whether the sanitization process made any changes to the layout
     */
    public static boolean sanitizeLayout(CustomControls controls) {
        if (controls == null) return false;
        boolean madeChanges = false;
        if (controls.mControlDataList == null) {
            controls.mControlDataList = new ArrayList<>();
            madeChanges = true;
        }
        if (controls.mDrawerDataList == null) {
            controls.mDrawerDataList = new ArrayList<>();
            madeChanges = true;
        }
        if (controls.mJoystickDataList == null) {
            controls.mJoystickDataList = new ArrayList<>();
            madeChanges = true;
        }
        if (controls.scaledAt <= 1f || Float.isNaN(controls.scaledAt) || Float.isInfinite(controls.scaledAt)) {
            controls.scaledAt = 100f;
            madeChanges = true;
        }
        if (sanitizeList(controls.mControlDataList)) madeChanges = true;
        if (sanitizeList(controls.mDrawerDataList)) madeChanges = true;
        if (sanitizeList(controls.mJoystickDataList)) madeChanges = true;
        return madeChanges;
    }
}
