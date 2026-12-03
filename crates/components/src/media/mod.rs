//! WinUI 3 media and procedural vector animation controls:
//! [`Image`], [`AnimatedIcon`], [`ParallaxView`], and [`AnimatedVisualPlayer`].

mod animated_icon;
mod animated_visual_player;
mod image;
mod parallax_view;

pub use animated_icon::{AnimatedIcon, AnimatedIconSource, AnimatedIconState, AnimatedIconVisual};
pub use animated_visual_player::{
    AnimatedVisualPlayer, AnimatedVisualPlayerState, AnimatedVisualSource,
    ClosureAnimatedVisualSource,
};
pub use image::{Image, ImageLoadState, ImageStretch};
pub use parallax_view::{ParallaxView, compute_parallax_offset};
