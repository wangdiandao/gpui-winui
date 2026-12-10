//! Animated visual sources from `controls/dev/AnimatedIcon/AnimatedVisuals`
//! (microsoft-ui-xaml `winui3/release/2.5.4-experimental`), transcribed from the
//! LottieGen output into [`AnimatedVisual`] data.

use std::time::Duration;

use super::animated_visual::{AnimatedVisual, Ease, Key, SpriteShape};

/// `AnimatedChevronUpDownSmallVisualSource`: the `Expander` chevron. 260 frames at
/// 60 fps (`Duration()` = 43333333 ticks).
pub const CHEVRON_UP_DOWN_SMALL: AnimatedVisual = AnimatedVisual {
    size: [48.0, 48.0],
    duration: Duration::from_nanos(4_333_333_300),
    markers: &[
        ("NormalOnToNormalOff_Start", 0.0),
        ("NormalOnToNormalOff_End", 0.111730769230769),
        ("NormalOnToPointerOverOn_Start", 0.115576923076923),
        ("NormalOnToPointerOverOn_End", 0.150192307692308),
        ("NormalOnToPressedOn_Start", 0.154038461538462),
        ("NormalOnToPressedOn_End", 0.188653846153846),
        ("NormalOffToNormalOn_Start", 0.1925),
        ("NormalOffToNormalOn_End", 0.304038461538462),
        ("NormalOffToPointerOverOff_Start", 0.307884615384615),
        ("NormalOffToPointerOverOff_End", 0.3425),
        ("NormalOffToPressedOff_Start", 0.346346153846154),
        ("NormalOffToPressedOff_End", 0.380961538461538),
        ("PointerOverOnToPointerOverOff_Start", 0.384807692307692),
        ("PointerOverOnToPointerOverOff_End", 0.419423076923077),
        ("PointerOverOnToNormalOn_Start", 0.423269230769231),
        ("PointerOverOnToNormalOn_End", 0.457884615384615),
        ("PointerOverOnToPressedOn_Start", 0.461730769230769),
        ("PointerOverOnToPressedOn_End", 0.496346153846154),
        ("PointerOverOffToPointerOverOn_Start", 0.500192307692308),
        ("PointerOverOffToPointerOverOn_End", 0.534807692307692),
        ("PointerOverOffToNormalOff_Start", 0.538653846153846),
        ("PointerOverOffToNormalOff_End", 0.573269230769231),
        ("PointerOverOffToPressedOff_Start", 0.577115384615385),
        ("PointerOverOffToPressedOff_End", 0.611730769230769),
        ("PressedOnToPressedOff_Start", 0.615576923076923),
        ("PressedOnToPressedOff_End", 0.650192307692308),
        ("PressedOnToPointerOverOff_Start", 0.654038461538462),
        ("PressedOnToPointerOverOff_End", 0.727115384615385),
        ("PressedOnToNormalOff_Start", 0.730961538461539),
        ("PressedOnToNormalOff_End", 0.804038461538462),
        ("PressedOffToPressedOn_Start", 0.807884615384615),
        ("PressedOffToPressedOn_End", 0.8425),
        ("PressedOffToPointerOverOn_Start", 0.846346153846154),
        ("PressedOffToPointerOverOn_End", 0.919423076923077),
        ("PressedOffToNormalOn_Start", 0.923269230769231),
        ("PressedOffToNormalOn_End", 0.996346153846154),
    ],
    shapes: &[SpriteShape {
        // `Geometry()`: one open figure.
        figures: &[&[[-3.543, -1.793], [0.02, 1.707], [3.489, -1.715]]],
        scale: [4.0, 4.0],
        stroke_thickness: 1.0,
        rotation: CHEVRON_UP_DOWN_SMALL_ROTATION,
        offset: CHEVRON_UP_DOWN_SMALL_OFFSET,
    }],
};

/// `RotationAngleInDegreesScalarAnimation_180_to_180`.
const CHEVRON_UP_DOWN_SMALL_ROTATION: &[Key<f32>] = &[
    Key::new(0.0, 180.0, Ease::StepThenHold),
    Key::new(0.05769231, 180.0, Ease::HoldThenStep),
    Key::new(0.09615385, 0.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.1153846, 180.0, Ease::HoldThenStep),
    Key::new(0.1538462, 180.0, Ease::HoldThenStep),
    Key::new(0.1923077, 0.0, Ease::HoldThenStep),
    Key::new(0.25, 0.0, Ease::HoldThenStep),
    Key::new(0.2884615, 180.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.3076923, 0.0, Ease::HoldThenStep),
    Key::new(0.3461539, 0.0, Ease::HoldThenStep),
    Key::new(0.3846154, 180.0, Ease::HoldThenStep),
    Key::new(0.4192308, 0.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.4230769, 180.0, Ease::HoldThenStep),
    Key::new(0.4615385, 180.0, Ease::HoldThenStep),
    Key::new(0.5, 0.0, Ease::HoldThenStep),
    Key::new(0.5346154, 180.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.5384616, 0.0, Ease::HoldThenStep),
    Key::new(0.5769231, 0.0, Ease::HoldThenStep),
    Key::new(0.6153846, 180.0, Ease::HoldThenStep),
    Key::new(0.65, 0.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.6538461, 180.0, Ease::HoldThenStep),
    Key::new(0.6730769, 180.0, Ease::HoldThenStep),
    Key::new(0.7115384, 0.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.7307692, 180.0, Ease::HoldThenStep),
    Key::new(0.75, 180.0, Ease::HoldThenStep),
    Key::new(0.7884616, 0.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.8076923, 0.0, Ease::HoldThenStep),
    Key::new(0.8423077, 180.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.8461539, 0.0, Ease::HoldThenStep),
    Key::new(0.8653846, 0.0, Ease::HoldThenStep),
    Key::new(0.9038461, 180.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
    Key::new(0.9230769, 0.0, Ease::HoldThenStep),
    Key::new(0.9423077, 0.0, Ease::HoldThenStep),
    Key::new(0.9807692, 180.0, Ease::CubicBezier(0.167, 0.167, 0.0, 1.0)),
];

/// `OffsetVector2Animation`.
const CHEVRON_UP_DOWN_SMALL_OFFSET: &[Key<[f32; 2]>] = &[
    Key::new(0.0, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(
        0.03846154,
        [24.0, 26.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(
        0.05769231,
        [24.0, 18.0],
        Ease::CubicBezier(0.85, 0.0, 0.75, 1.0),
    ),
    Key::new(
        0.1115385,
        [24.171, 23.923],
        Ease::CubicBezier(0.35, 0.0, 0.0, 1.0),
    ),
    Key::new(0.1153846, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(0.1538462, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(
        0.1884615,
        [24.0, 26.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(0.1923077, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(
        0.2307692,
        [24.0, 22.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(0.25, [24.0, 30.0], Ease::CubicBezier(0.85, 0.0, 0.45, 1.0)),
    Key::new(
        0.3038462,
        [24.0, 24.0],
        Ease::CubicBezier(0.35, 0.0, 0.0, 1.0),
    ),
    Key::new(0.3461539, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(
        0.3807692,
        [24.0, 22.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(0.3846154, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(0.4615385, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(
        0.4961538,
        [24.0, 26.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(0.5, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(0.5769231, [24.0, 24.0], Ease::HoldThenStep),
    Key::new(
        0.6115385,
        [24.0, 22.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(0.6153846, [24.0, 26.0], Ease::HoldThenStep),
    Key::new(
        0.65,
        [24.0, 22.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(0.6538461, [24.0, 26.0], Ease::HoldThenStep),
    Key::new(
        0.6730769,
        [24.0, 18.0],
        Ease::CubicBezier(0.85, 0.0, 0.75, 1.0),
    ),
    Key::new(
        0.726923,
        [24.171, 23.923],
        Ease::CubicBezier(0.35, 0.0, 0.0, 1.0),
    ),
    Key::new(0.7307692, [24.0, 26.0], Ease::HoldThenStep),
    Key::new(0.75, [24.0, 18.0], Ease::CubicBezier(0.85, 0.0, 0.75, 1.0)),
    Key::new(
        0.8038462,
        [24.171, 23.923],
        Ease::CubicBezier(0.35, 0.0, 0.0, 1.0),
    ),
    Key::new(0.8076923, [24.0, 22.0], Ease::HoldThenStep),
    Key::new(
        0.8423077,
        [24.0, 26.0],
        Ease::CubicBezier(0.167, 0.167, 0.0, 1.0),
    ),
    Key::new(0.8461539, [24.0, 22.0], Ease::HoldThenStep),
    Key::new(
        0.8653846,
        [24.0, 30.0],
        Ease::CubicBezier(0.85, 0.0, 0.45, 1.0),
    ),
    Key::new(
        0.9192308,
        [24.0, 24.0],
        Ease::CubicBezier(0.35, 0.0, 0.0, 1.0),
    ),
    Key::new(0.9230769, [24.0, 22.0], Ease::HoldThenStep),
    Key::new(
        0.9423077,
        [24.0, 30.0],
        Ease::CubicBezier(0.85, 0.0, 0.45, 1.0),
    ),
    Key::new(
        0.9961538,
        [24.0, 24.0],
        Ease::CubicBezier(0.35, 0.0, 0.0, 1.0),
    ),
];
