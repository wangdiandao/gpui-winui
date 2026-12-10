//! `Stretch` and `StretchDirection`, shared by `Image` and `Viewbox`.

/// `Stretch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stretch {
    /// `None`: the natural size, centered and clipped.
    None,
    /// `Fill`: the whole area, ignoring the aspect ratio.
    Fill,
    /// `Uniform`: as large as fits, keeping the aspect ratio.
    #[default]
    Uniform,
    /// `UniformToFill`: covers the area, keeping the aspect ratio, clipped.
    UniformToFill,
}

/// `StretchDirection`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StretchDirection {
    /// `UpOnly`: content is only scaled up.
    UpOnly,
    /// `DownOnly`: content is only scaled down.
    DownOnly,
    /// `Both`.
    #[default]
    Both,
}

/// `Viewbox::ComputeScaleFactor`: the horizontal and vertical scale that fits
/// `content` into `available` with `stretch` and `direction`.
pub fn scale_factor(
    available: (f32, f32),
    content: (f32, f32),
    stretch: Stretch,
    direction: StretchDirection,
) -> (f32, f32) {
    let ratio = |available: f32, content: f32| {
        if content > 0.0 && available.is_finite() {
            Some(available / content)
        } else {
            None
        }
    };
    let (x, y) = (ratio(available.0, content.0), ratio(available.1, content.1));
    let (mut sx, mut sy) = match stretch {
        Stretch::None => (1.0, 1.0),
        Stretch::Fill => (x.unwrap_or(1.0), y.unwrap_or(1.0)),
        Stretch::Uniform | Stretch::UniformToFill => {
            let pick = |a: f32, b: f32| {
                if stretch == Stretch::Uniform {
                    a.min(b)
                } else {
                    a.max(b)
                }
            };
            let scale = match (x, y) {
                (Some(x), Some(y)) => pick(x, y),
                (Some(scale), None) | (None, Some(scale)) => scale,
                (None, None) => 1.0,
            };
            (scale, scale)
        }
    };
    match direction {
        StretchDirection::UpOnly => {
            sx = sx.max(1.0);
            sy = sy.max(1.0);
        }
        StretchDirection::DownOnly => {
            sx = sx.min(1.0);
            sy = sy.min(1.0);
        }
        StretchDirection::Both => {}
    }
    (sx, sy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_factors_follow_stretch_and_direction() {
        let both = StretchDirection::Both;
        assert_eq!(
            scale_factor((200.0, 200.0), (100.0, 50.0), Stretch::Uniform, both),
            (2.0, 2.0)
        );
        assert_eq!(
            scale_factor((200.0, 200.0), (100.0, 50.0), Stretch::UniformToFill, both),
            (4.0, 4.0)
        );
        assert_eq!(
            scale_factor((200.0, 200.0), (100.0, 50.0), Stretch::Fill, both),
            (2.0, 4.0)
        );
        assert_eq!(
            scale_factor((200.0, 200.0), (100.0, 50.0), Stretch::None, both),
            (1.0, 1.0)
        );
        assert_eq!(
            scale_factor(
                (200.0, 200.0),
                (100.0, 50.0),
                Stretch::Uniform,
                StretchDirection::DownOnly
            ),
            (1.0, 1.0)
        );
        assert_eq!(
            scale_factor(
                (20.0, 20.0),
                (100.0, 50.0),
                Stretch::Uniform,
                StretchDirection::UpOnly
            ),
            (1.0, 1.0)
        );
    }
}
