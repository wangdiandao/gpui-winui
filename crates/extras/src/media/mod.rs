//! Optional WinUI 3 media playback chrome controls: [`MediaTransportControls`].

mod transport_controls;

pub use transport_controls::{
    MediaTransportControls, format_media_time, format_playback_rate, format_remaining_time,
};
