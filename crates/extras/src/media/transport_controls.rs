use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use gpui::{
    App, AppContext as _, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Subscription, Window, canvas, div, px,
};
use gpui_base::{Button as BaseButton, StyledExt as _, TestSupportExt as _};
use gpui_winui_components::{
    actions::{Button, ButtonStyle},
    display::TextBlock,
    overlays::{FlyoutPlacement, MenuFlyout, RadioMenuFlyoutItem},
    selection::{Slider, SliderEvent, SliderState, SliderValue},
};
use gpui_winui_foundation::{
    ColorRole, ControlColors, CornerRadiusRole, ElevationLevel, current_winui_strings,
    current_winui_theme, elevation_shadows, resolve_color_role,
};
use gpui_winui_icons::IconName;

use crate::support::{
    PointerState, animated_control_colors, apply_a11y, attach_pointer_tracking,
    focus_visual_overlay, is_keyboard_focused, row_for_direction,
};

type BoolHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type UnitHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type DurationHandler = Rc<dyn Fn(Duration, &mut Window, &mut App)>;
type FloatHandler = Rc<dyn Fn(f32, &mut Window, &mut App)>;

const DEFAULT_PLAYBACK_RATES: &[f32] = &[0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
const SEEK_SLIDER_MAX: f32 = 1000.0;

/// Formats a media playback [`Duration`] as `M:SS` (or `H:MM:SS` when `>= 1 hour`).
#[must_use]
pub fn format_media_time(duration: Duration) -> SharedString {
    let total_secs = duration.as_secs();
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;
    if hours > 0 {
        SharedString::from(format!("{hours}:{minutes:02}:{seconds:02}"))
    } else {
        SharedString::from(format!("{minutes}:{seconds:02}"))
    }
}

/// Formats the remaining playback time as `-M:SS` (or `-H:MM:SS`), clamped at `-0:00`.
#[must_use]
pub fn format_remaining_time(position: Duration, duration: Duration) -> SharedString {
    let remaining = duration.saturating_sub(position);
    SharedString::from(format!("-{}", format_media_time(remaining)))
}

/// Formats a playback speed multiplier cleanly (e.g. `1.0` → `"1x"`, `1.25` → `"1.25x"`).
#[must_use]
pub fn format_playback_rate(rate: f32) -> SharedString {
    let rate = if rate.is_finite() && rate > 0.0 {
        rate
    } else {
        1.0
    };
    if (rate - rate.round()).abs() < 1e-3 {
        SharedString::from(format!("{}x", rate.round() as i64))
    } else if ((rate * 10.0) - (rate * 10.0).round()).abs() < 1e-3 {
        SharedString::from(format!("{rate:.1}x"))
    } else {
        SharedString::from(format!("{rate:.2}x"))
    }
}

struct TransportSliderBridge {
    seek_slider: Entity<SliderState>,
    volume_slider: Entity<SliderState>,
    suppress_sync: Rc<Cell<bool>>,
    duration: Rc<Cell<Duration>>,
    on_seek: Rc<RefCell<Option<DurationHandler>>>,
    on_volume_change: Rc<RefCell<Option<FloatHandler>>>,
    _subscriptions: Vec<Subscription>,
}

impl TransportSliderBridge {
    fn new(window: &mut Window, cx: &mut gpui::Context<Self>) -> Self {
        let seek_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(SEEK_SLIDER_MAX)
                .step(1.0)
                .default_value(0.0)
        });
        let volume_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(100.0)
        });

        let suppress_sync = Rc::new(Cell::new(false));
        let duration = Rc::new(Cell::new(Duration::ZERO));
        let on_seek: Rc<RefCell<Option<DurationHandler>>> = Rc::new(RefCell::new(None));
        let on_volume_change: Rc<RefCell<Option<FloatHandler>>> = Rc::new(RefCell::new(None));

        let seek_sub = cx.subscribe_in(
            &seek_slider,
            window,
            |this, slider, event: &SliderEvent, window, cx| {
                if this.suppress_sync.get() {
                    return;
                }
                if let SliderEvent::Change(_) = event {
                    let frac = (slider.read(cx).value().start() / SEEK_SLIDER_MAX).clamp(0.0, 1.0);
                    let total = this.duration.get();
                    let target = Duration::from_secs_f64(total.as_secs_f64() * f64::from(frac));
                    let cb = this.on_seek.borrow().clone();
                    if let Some(cb) = cb {
                        cb(target, window, cx);
                    }
                }
            },
        );

        let vol_sub = cx.subscribe_in(
            &volume_slider,
            window,
            |this, slider, event: &SliderEvent, window, cx| {
                if this.suppress_sync.get() {
                    return;
                }
                if let SliderEvent::Change(_) = event {
                    let next_vol = (slider.read(cx).value().start() / 100.0).clamp(0.0, 1.0);
                    let cb = this.on_volume_change.borrow().clone();
                    if let Some(cb) = cb {
                        cb(next_vol, window, cx);
                    }
                }
            },
        );

        Self {
            seek_slider,
            volume_slider,
            suppress_sync,
            duration,
            on_seek,
            on_volume_change,
            _subscriptions: vec![seek_sub, vol_sub],
        }
    }
}

/// UI-only, backend-agnostic WinUI 3 [`MediaTransportControls`]
/// (`Microsoft.UI.Xaml.Controls.MediaTransportControls`).
///
/// Renders WinUI 3's standard two-row (or [`Self::is_compact`] single-row) media playback chrome:
/// - Seek [`Slider`] with formatted elapsed and remaining time readouts
/// - Play/Pause, optional Stop, Skip Backward / Skip Forward, optional Previous / Next track
/// - Mute toggle + Volume [`Slider`]
/// - Playback Rate [`MenuFlyout`] selector, optional Repeat toggle, and FullScreen toggle
///
/// Built entirely over GPUI WinUI controls, PR #4 Fluent media icons, and PR #2 `WinUiStrings`.
/// Applications connect their own audio/video playback engine through the controlled properties
/// and typed callbacks.
#[derive(IntoElement)]
pub struct MediaTransportControls {
    id: ElementId,
    is_playing: bool,
    position: Duration,
    duration: Duration,
    volume: f32,
    is_muted: bool,
    playback_rate: f32,
    playback_rates: Vec<f32>,
    is_full_screen: bool,
    is_repeat_enabled: bool,
    skip_backward_interval: Duration,
    skip_forward_interval: Duration,
    is_compact: bool,
    is_stop_button_visible: bool,
    is_stop_enabled: bool,
    is_skip_backward_button_visible: bool,
    is_skip_forward_button_visible: bool,
    is_previous_track_button_visible: bool,
    is_next_track_button_visible: bool,
    is_seek_bar_visible: bool,
    is_volume_button_visible: bool,
    is_volume_slider_visible: bool,
    is_playback_rate_button_visible: bool,
    is_repeat_button_visible: bool,
    is_full_window_button_visible: bool,
    disabled: bool,
    style: StyleRefinement,
    accessibility_label: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    on_play_pause: Option<BoolHandler>,
    on_stop: Option<UnitHandler>,
    on_skip_backward: Option<DurationHandler>,
    on_skip_forward: Option<DurationHandler>,
    on_previous_track: Option<UnitHandler>,
    on_next_track: Option<UnitHandler>,
    on_seek: Option<DurationHandler>,
    on_volume_change: Option<FloatHandler>,
    on_mute_change: Option<BoolHandler>,
    on_playback_rate_change: Option<FloatHandler>,
    on_repeat_change: Option<BoolHandler>,
    on_full_screen_change: Option<BoolHandler>,
}

impl MediaTransportControls {
    /// Creates a [`MediaTransportControls`] bar with WinUI 3 defaults.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            is_playing: false,
            position: Duration::ZERO,
            duration: Duration::ZERO,
            volume: 1.0,
            is_muted: false,
            playback_rate: 1.0,
            playback_rates: DEFAULT_PLAYBACK_RATES.to_vec(),
            is_full_screen: false,
            is_repeat_enabled: false,
            skip_backward_interval: Duration::from_secs(10),
            skip_forward_interval: Duration::from_secs(30),
            is_compact: false,
            is_stop_button_visible: false,
            is_stop_enabled: true,
            is_skip_backward_button_visible: true,
            is_skip_forward_button_visible: true,
            is_previous_track_button_visible: false,
            is_next_track_button_visible: false,
            is_seek_bar_visible: true,
            is_volume_button_visible: true,
            is_volume_slider_visible: true,
            is_playback_rate_button_visible: true,
            is_repeat_button_visible: false,
            is_full_window_button_visible: true,
            disabled: false,
            style: StyleRefinement::default(),
            accessibility_label: None,
            accessibility_id: None,
            on_play_pause: None,
            on_stop: None,
            on_skip_backward: None,
            on_skip_forward: None,
            on_previous_track: None,
            on_next_track: None,
            on_seek: None,
            on_volume_change: None,
            on_mute_change: None,
            on_playback_rate_change: None,
            on_repeat_change: None,
            on_full_screen_change: None,
        }
    }

    /// Sets whether playback is currently active (controls Play vs Pause icon and label).
    pub fn is_playing(mut self, playing: bool) -> Self {
        self.is_playing = playing;
        self
    }

    /// Sets the current media playback position.
    pub fn position(mut self, position: Duration) -> Self {
        self.position = position;
        self
    }

    /// Sets the total media duration.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Sets the normalized audio volume in `0.0..=1.0`.
    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self
    }

    /// Sets whether audio output is muted.
    pub fn is_muted(mut self, muted: bool) -> Self {
        self.is_muted = muted;
        self
    }

    /// Sets the active playback speed multiplier (default `1.0`).
    pub fn playback_rate(mut self, rate: f32) -> Self {
        if rate.is_finite() && rate > 0.0 {
            self.playback_rate = rate;
        }
        self
    }

    /// Customizes the available playback speed presets in the playback rate menu.
    pub fn playback_rates(mut self, rates: impl IntoIterator<Item = f32>) -> Self {
        let filtered: Vec<f32> = rates
            .into_iter()
            .filter(|r| r.is_finite() && *r > 0.0)
            .collect();
        if !filtered.is_empty() {
            self.playback_rates = filtered;
        }
        self
    }

    /// Sets whether full-screen / full-window mode is currently active.
    pub fn is_full_screen(mut self, full_screen: bool) -> Self {
        self.is_full_screen = full_screen;
        self
    }

    /// Sets whether repeat playback is enabled.
    pub fn is_repeat_enabled(mut self, repeat: bool) -> Self {
        self.is_repeat_enabled = repeat;
        self
    }

    /// Sets the step subtracted when clicking Skip Backward (default `10s`).
    pub fn skip_backward_interval(mut self, interval: Duration) -> Self {
        self.skip_backward_interval = interval;
        self
    }

    /// Sets the step added when clicking Skip Forward (default `30s`).
    pub fn skip_forward_interval(mut self, interval: Duration) -> Self {
        self.skip_forward_interval = interval;
        self
    }

    /// Toggles WinUI 3 compact single-row mode (`true`) vs standard two-row mode (`false`).
    pub fn is_compact(mut self, compact: bool) -> Self {
        self.is_compact = compact;
        self
    }

    /// Shows or hides the Stop button (default `false`, matching WinUI 3 `IsStopButtonVisible`).
    pub fn is_stop_button_visible(mut self, visible: bool) -> Self {
        self.is_stop_button_visible = visible;
        self
    }

    /// Enables or disables the Stop button independently.
    pub fn is_stop_enabled(mut self, enabled: bool) -> Self {
        self.is_stop_enabled = enabled;
        self
    }

    /// Shows or hides the Skip Backward button (default `true`).
    pub fn is_skip_backward_button_visible(mut self, visible: bool) -> Self {
        self.is_skip_backward_button_visible = visible;
        self
    }

    /// Shows or hides the Skip Forward button (default `true`).
    pub fn is_skip_forward_button_visible(mut self, visible: bool) -> Self {
        self.is_skip_forward_button_visible = visible;
        self
    }

    /// Shows or hides the Previous Track button (default `false`).
    pub fn is_previous_track_button_visible(mut self, visible: bool) -> Self {
        self.is_previous_track_button_visible = visible;
        self
    }

    /// Shows or hides the Next Track button (default `false`).
    pub fn is_next_track_button_visible(mut self, visible: bool) -> Self {
        self.is_next_track_button_visible = visible;
        self
    }

    /// Shows or hides the timeline seek slider and time readouts (default `true`).
    pub fn is_seek_bar_visible(mut self, visible: bool) -> Self {
        self.is_seek_bar_visible = visible;
        self
    }

    /// Shows or hides the Volume/Mute button (default `true`).
    pub fn is_volume_button_visible(mut self, visible: bool) -> Self {
        self.is_volume_button_visible = visible;
        self
    }

    /// Shows or hides the inline Volume slider next to the Mute button (default `true`).
    pub fn is_volume_slider_visible(mut self, visible: bool) -> Self {
        self.is_volume_slider_visible = visible;
        self
    }

    /// Shows or hides the Playback Rate menu button (default `true`).
    pub fn is_playback_rate_button_visible(mut self, visible: bool) -> Self {
        self.is_playback_rate_button_visible = visible;
        self
    }

    /// Shows or hides the Repeat toggle button (default `false`).
    pub fn is_repeat_button_visible(mut self, visible: bool) -> Self {
        self.is_repeat_button_visible = visible;
        self
    }

    /// Shows or hides the FullWindow / FullScreen button (default `true`).
    pub fn is_full_window_button_visible(mut self, visible: bool) -> Self {
        self.is_full_window_button_visible = visible;
        self
    }

    /// Alias for [`Self::is_full_window_button_visible`].
    pub fn is_full_screen_button_visible(mut self, visible: bool) -> Self {
        self.is_full_window_button_visible = visible;
        self
    }

    /// Disables all interactive transport controls.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the accessible toolbar name exposed to Windows UIA (`Role::Toolbar`).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the Windows UIA `AutomationId` exposed via AccessKit `author_id`.
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }

    /// Registers a handler invoked when Play/Pause is clicked with the requested `is_playing` state.
    pub fn on_play_pause(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_play_pause = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when Stop is clicked.
    pub fn on_stop(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_stop = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when Skip Backward is clicked, passing the clamped target position.
    pub fn on_skip_backward(
        mut self,
        handler: impl Fn(Duration, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_skip_backward = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when Skip Forward is clicked, passing the clamped target position.
    pub fn on_skip_forward(
        mut self,
        handler: impl Fn(Duration, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_skip_forward = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when Previous Track is clicked.
    pub fn on_previous_track(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_previous_track = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when Next Track is clicked.
    pub fn on_next_track(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_next_track = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when the user scrubs the seek slider.
    pub fn on_seek(mut self, handler: impl Fn(Duration, &mut Window, &mut App) + 'static) -> Self {
        self.on_seek = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when the user adjusts the volume slider (`0.0..=1.0`).
    pub fn on_volume_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_volume_change = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when the user toggles the Mute button.
    pub fn on_mute_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_mute_change = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when the user selects a new playback rate.
    pub fn on_playback_rate_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_playback_rate_change = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when the user toggles Repeat.
    pub fn on_repeat_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_repeat_change = Some(Rc::new(handler));
        self
    }

    /// Registers a handler invoked when the user toggles FullScreen.
    pub fn on_full_screen_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_full_screen_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for MediaTransportControls {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MediaTransportControls {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = current_winui_theme(window, cx);
        let strings = current_winui_strings(window, cx);
        let direction = theme.layout.direction;

        let bridge = window.use_keyed_state(
            (self.id.clone(), "winui-mtc-bridge"),
            cx,
            TransportSliderBridge::new,
        );

        let clamped_pos = self.position.min(self.duration);
        let seek_value = if !self.duration.is_zero() {
            ((clamped_pos.as_secs_f64() / self.duration.as_secs_f64()) as f32 * SEEK_SLIDER_MAX)
                .clamp(0.0, SEEK_SLIDER_MAX)
        } else {
            0.0
        };
        let effective_volume_pct = if self.is_muted {
            0.0
        } else {
            (self.volume * 100.0).clamp(0.0, 100.0)
        };

        let (seek_slider, volume_slider) = {
            let b = bridge.read(cx);
            b.duration.set(self.duration);
            *b.on_seek.borrow_mut() = self.on_seek.clone();
            *b.on_volume_change.borrow_mut() = self.on_volume_change.clone();
            let suppress = b.suppress_sync.clone();
            let seek = b.seek_slider.clone();
            let vol = b.volume_slider.clone();
            suppress.set(true);
            seek.update(cx, |s, cx| {
                if (s.value().start() - seek_value).abs() > 0.5 {
                    s.set_value(SliderValue::Single(seek_value), window, cx);
                }
            });
            vol.update(cx, |s, cx| {
                if (s.value().start() - effective_volume_pct).abs() > 0.5 {
                    s.set_value(SliderValue::Single(effective_volume_pct), window, cx);
                }
            });
            suppress.set(false);
            (seek, vol)
        };

        // MediaTransportControls_themeresources.xaml:
        // MediaTransportControlsPanelBackground = AcrylicInAppFillColorDefaultBrush,
        // MediaTransportControlsBorderBrush = SurfaceStrokeColorFlyoutBrush.
        let surface_bg = resolve_color_role(ColorRole::AcrylicInAppFillDefault, &theme);
        let surface_border = resolve_color_role(ColorRole::SurfaceStrokeFlyout, &theme);
        let radius = px(CornerRadiusRole::Overlay.radius().unwrap_or(8.0));
        let control_radius = px(CornerRadiusRole::Control.radius().unwrap_or(4.0));
        let id_prefix = self
            .accessibility_id
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("{}", self.id)));

        // Measure the flex-allocated timeline slot so the horizontal `Slider` tracks the
        // exact available width up to the remaining-time label without leaving a dead gap.
        let seek_slot_width =
            window.use_keyed_state((self.id.clone(), "winui-mtc-seek-width"), cx, |_, _| {
                None::<f32>
            });
        let measured_seek_width = *seek_slot_width.read(cx);

        // --- Timeline Seek Row ---
        let duration_for_fmt = self.duration;
        let seek_row = self.is_seek_bar_visible.then(|| {
            let elapsed_text = format_media_time(clamped_pos);
            let remaining_text = format_remaining_time(clamped_pos, self.duration);
            let fallback_seek_length = if self.is_compact { 160.0 } else { 360.0 };
            let seek_length = px(measured_seek_width
                .filter(|w| *w > 0.0)
                .unwrap_or(fallback_seek_length));
            let width_state = seek_slot_width.clone();
            let seek_observer = canvas(
                move |bounds, window, cx| {
                    let width = f32::from(bounds.size.width);
                    if width > 0.0 {
                        let prev = *width_state.read(cx);
                        if prev.is_none_or(|p| (p - width).abs() > 1.0) {
                            width_state.update(cx, |slot, _| {
                                *slot = Some(width);
                            });
                            window.request_animation_frame();
                        }
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0();
            let mut row = row_for_direction(div(), direction)
                .items_center()
                .gap(px(8.0))
                .min_w_0();
            row = if self.is_compact {
                row.flex_1()
            } else {
                row.w_full()
            };
            row.child(
                div()
                    .id((self.id.clone(), "elapsed-time"))
                    .test_support()
                    .flex_shrink_0()
                    .child(TextBlock::caption(elapsed_text).color(ColorRole::TextFillSecondary)),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .child(seek_observer)
                    .child(
                        Slider::new((self.id.clone(), "seek"), &seek_slider)
                            .horizontal()
                            .length(seek_length)
                            .disabled(self.disabled || self.duration.is_zero())
                            .accessibility_label("Seek timeline")
                            .accessibility_id(SharedString::from(format!("{id_prefix}.seek")))
                            .value_formatter(move |v| {
                                let frac = (v / SEEK_SLIDER_MAX).clamp(0.0, 1.0);
                                let pos = Duration::from_secs_f64(
                                    duration_for_fmt.as_secs_f64() * f64::from(frac),
                                );
                                format_media_time(pos)
                            }),
                    ),
            )
            .child(
                div()
                    .id((self.id.clone(), "remaining-time"))
                    .test_support()
                    .flex_shrink_0()
                    .child(TextBlock::caption(remaining_text).color(ColorRole::TextFillSecondary)),
            )
        });

        // --- Primary Playback Transport Group ---
        let mut playback_group = row_for_direction(div(), direction)
            .items_center()
            .gap(px(4.0))
            .flex_shrink_0();

        if self.is_previous_track_button_visible {
            let on_prev = self.on_previous_track;
            let mut btn = Button::new((self.id.clone(), "previous-track"))
                .style_variant(ButtonStyle::Subtle)
                .leading_icon(IconName::Previous)
                .accessibility_label("Previous track")
                .accessibility_id(SharedString::from(format!("{id_prefix}.previous")))
                .disabled(self.disabled);
            if let Some(cb) = on_prev {
                btn = btn.on_click(move |_, window, cx| cb(window, cx));
            }
            playback_group = playback_group.child(btn);
        }

        if self.is_skip_backward_button_visible {
            let on_back = self.on_skip_backward;
            let target = clamped_pos.saturating_sub(self.skip_backward_interval);
            let mut btn = Button::new((self.id.clone(), "skip-backward"))
                .style_variant(ButtonStyle::Subtle)
                .leading_icon(IconName::Rewind)
                .accessibility_label(SharedString::from(strings.backward.as_ref().to_owned()))
                .accessibility_id(SharedString::from(format!("{id_prefix}.backward")))
                .disabled(self.disabled);
            if let Some(cb) = on_back {
                btn = btn.on_click(move |_, window, cx| cb(target, window, cx));
            }
            playback_group = playback_group.child(btn);
        }

        {
            let next_playing = !self.is_playing;
            let on_pp = self.on_play_pause;
            let (icon, label_str) = if self.is_playing {
                (IconName::Pause, strings.pause.as_ref())
            } else {
                (IconName::Play, strings.play.as_ref())
            };
            let mut btn = Button::new((self.id.clone(), "play-pause"))
                .style_variant(ButtonStyle::Standard)
                .leading_icon(icon)
                .accessibility_label(SharedString::from(label_str.to_owned()))
                .accessibility_id(SharedString::from(format!("{id_prefix}.play")))
                .disabled(self.disabled);
            if let Some(cb) = on_pp {
                btn = btn.on_click(move |_, window, cx| cb(next_playing, window, cx));
            }
            playback_group = playback_group.child(btn);
        }

        if self.is_stop_button_visible {
            let on_stop = self.on_stop;
            let mut btn = Button::new((self.id.clone(), "stop"))
                .style_variant(ButtonStyle::Subtle)
                .leading_icon(IconName::Stop)
                .accessibility_label(SharedString::from(strings.stop.as_ref().to_owned()))
                .accessibility_id(SharedString::from(format!("{id_prefix}.stop")))
                .disabled(self.disabled || !self.is_stop_enabled);
            if let Some(cb) = on_stop {
                btn = btn.on_click(move |_, window, cx| cb(window, cx));
            }
            playback_group = playback_group.child(btn);
        }

        if self.is_skip_forward_button_visible {
            let on_fwd = self.on_skip_forward;
            let target = clamped_pos
                .saturating_add(self.skip_forward_interval)
                .min(self.duration);
            let mut btn = Button::new((self.id.clone(), "skip-forward"))
                .style_variant(ButtonStyle::Subtle)
                .leading_icon(IconName::FastForward)
                .accessibility_label(SharedString::from(strings.forward.as_ref().to_owned()))
                .accessibility_id(SharedString::from(format!("{id_prefix}.forward")))
                .disabled(self.disabled);
            if let Some(cb) = on_fwd {
                btn = btn.on_click(move |_, window, cx| cb(target, window, cx));
            }
            playback_group = playback_group.child(btn);
        }

        if self.is_next_track_button_visible {
            let on_next = self.on_next_track;
            let mut btn = Button::new((self.id.clone(), "next-track"))
                .style_variant(ButtonStyle::Subtle)
                .leading_icon(IconName::Next)
                .accessibility_label("Next track")
                .accessibility_id(SharedString::from(format!("{id_prefix}.next")))
                .disabled(self.disabled);
            if let Some(cb) = on_next {
                btn = btn.on_click(move |_, window, cx| cb(window, cx));
            }
            playback_group = playback_group.child(btn);
        }

        // --- Secondary Volume / Rate / Repeat / FullScreen Group ---
        let mut utility_group = row_for_direction(div(), direction)
            .items_center()
            .gap(px(4.0))
            .flex_shrink_0();

        if self.is_volume_button_visible {
            let next_muted = !self.is_muted;
            let on_mute = self.on_mute_change;
            let vol_icon = if self.is_muted || self.volume <= 0.001 {
                IconName::VolumeMute
            } else {
                IconName::Volume
            };
            let mute_label = if self.is_muted { "Unmute" } else { "Mute" };
            let mut btn = Button::new((self.id.clone(), "mute"))
                .style_variant(ButtonStyle::Subtle)
                .leading_icon(vol_icon)
                .accessibility_label(mute_label)
                .accessibility_id(SharedString::from(format!("{id_prefix}.mute")))
                .disabled(self.disabled);
            if let Some(cb) = on_mute {
                btn = btn.on_click(move |_, window, cx| cb(next_muted, window, cx));
            }
            utility_group = utility_group.child(btn);

            if self.is_volume_slider_visible && !self.is_compact {
                utility_group = utility_group.child(
                    Slider::new((self.id.clone(), "volume"), &volume_slider)
                        .horizontal()
                        .length(px(88.0))
                        .disabled(self.disabled)
                        .accessibility_label("Volume")
                        .accessibility_id(SharedString::from(format!("{id_prefix}.volume")))
                        .value_formatter(|v| SharedString::from(format!("{}%", v.round() as i64))),
                );
            }
        }

        if self.is_playback_rate_button_visible {
            let rate_label = format_playback_rate(self.playback_rate);
            let rate_focus = window
                .use_keyed_state((self.id.clone(), "playback-rate-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let focus_visible = !self.disabled && is_keyboard_focused(&rate_focus, window);
            let metrics = theme.layout.metrics();
            let rate_id: ElementId = (self.id.clone(), "playback-rate").into();
            let rate_pointer = PointerState::use_state(&rate_id, window, cx);
            let (rate_hovered, rate_pressed) =
                PointerState::snapshot(&rate_pointer, self.disabled, cx);
            let rate_colors = animated_control_colors(
                &rate_id,
                ControlColors::subtle(&theme, false, false, false),
                ControlColors::subtle(&theme, true, false, false),
                ControlColors::subtle(&theme, false, true, false),
                ControlColors::subtle(&theme, false, false, true),
                rate_hovered,
                rate_pressed,
                self.disabled,
                &theme,
                window,
                cx,
            );

            let mut trigger_btn = BaseButton::new(rate_id)
                .disabled(self.disabled)
                .track_focus(&rate_focus)
                .accessibility_label("Playback rate")
                .accessibility_id(SharedString::from(format!("{id_prefix}.playback-rate")))
                .relative()
                .min_h(px(metrics.control_height))
                .px(px(metrics.padding_horizontal))
                .py(px(metrics.padding_vertical))
                .rounded(control_radius)
                .bg(rate_colors.background)
                .text_color(rate_colors.foreground)
                .flex()
                .items_center()
                .justify_center()
                .child(TextBlock::body(rate_label).color(if self.disabled {
                    ColorRole::TextFillDisabled
                } else {
                    ColorRole::TextFillPrimary
                }));
            if !self.disabled {
                trigger_btn = attach_pointer_tracking(trigger_btn, rate_pointer, false);
            }
            if let Some(overlay) = focus_visual_overlay(focus_visible, control_radius, &theme) {
                trigger_btn = trigger_btn.child(overlay);
            }

            let mut menu = MenuFlyout::new((self.id.clone(), "playback-rate-menu"))
                .placement(FlyoutPlacement::TopEnd)
                .min_width(px(120.0))
                .disabled(self.disabled)
                .accessibility_label("Playback rate")
                .accessibility_id(SharedString::from(format!(
                    "{id_prefix}.playback-rate.menu"
                )))
                .trigger_interactive(trigger_btn);
            for (idx, rate) in self.playback_rates.iter().copied().enumerate() {
                let checked = (self.playback_rate - rate).abs() < 0.01;
                let on_rate = self.on_playback_rate_change.clone();
                let mut item = RadioMenuFlyoutItem::new(
                    (self.id.clone(), format!("rate-{idx}")),
                    format_playback_rate(rate),
                    "playback-rate",
                    checked,
                );
                if let Some(cb) = on_rate {
                    item = item.on_select(move |window, cx| cb(rate, window, cx));
                }
                menu = menu.radio_item(item);
            }
            utility_group = utility_group.child(menu);
        }

        if self.is_repeat_button_visible {
            let next_repeat = !self.is_repeat_enabled;
            let on_repeat = self.on_repeat_change;
            let style_variant = if self.is_repeat_enabled {
                ButtonStyle::Accent
            } else {
                ButtonStyle::Subtle
            };
            let mut btn = Button::new((self.id.clone(), "repeat"))
                .style_variant(style_variant)
                .leading_icon(IconName::Repeat)
                .accessibility_label("Repeat")
                .accessibility_id(SharedString::from(format!("{id_prefix}.repeat")))
                .disabled(self.disabled);
            if let Some(cb) = on_repeat {
                btn = btn.on_click(move |_, window, cx| cb(next_repeat, window, cx));
            }
            utility_group = utility_group.child(btn);
        }

        if self.is_full_window_button_visible {
            let next_fs = !self.is_full_screen;
            let on_fs = self.on_full_screen_change;
            let (fs_icon, fs_label) = if self.is_full_screen {
                (IconName::ExitFullScreen, "Exit full screen")
            } else {
                (IconName::FullScreen, "Full screen")
            };
            let mut btn = Button::new((self.id.clone(), "full-screen"))
                .style_variant(ButtonStyle::Subtle)
                .leading_icon(fs_icon)
                .accessibility_label(fs_label)
                .accessibility_id(SharedString::from(format!("{id_prefix}.fullscreen")))
                .disabled(self.disabled);
            if let Some(cb) = on_fs {
                btn = btn.on_click(move |_, window, cx| cb(next_fs, window, cx));
            }
            utility_group = utility_group.child(btn);
        }

        // --- Compose Standard (2-row) vs Compact (1-row) Layout ---
        let mut container = div()
            .id(self.id)
            .test_support()
            .flex()
            .flex_col()
            .gap(px(if self.is_compact { 0.0 } else { 6.0 }))
            .px(px(12.0))
            .py(px(if self.is_compact { 6.0 } else { 8.0 }))
            .rounded(radius)
            .bg(surface_bg)
            .border_1()
            .border_color(surface_border)
            .shadow(elevation_shadows(ElevationLevel::Card, theme.mode()))
            .refine_style(&self.style);

        container = apply_a11y(
            container,
            Role::Toolbar,
            self.accessibility_label
                .or_else(|| Some(SharedString::from("Media transport controls"))),
            None,
            self.accessibility_id,
        );

        if self.is_compact {
            let mut row = row_for_direction(div(), direction)
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .w_full()
                .child(playback_group);
            if let Some(seek) = seek_row {
                row = row.child(seek);
            }
            row = row.child(utility_group);
            container.child(row)
        } else {
            if let Some(seek) = seek_row {
                container = container.child(seek);
            }
            let controls_row = row_for_direction(div(), direction)
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .w_full()
                .child(playback_group)
                .child(utility_group);
            container.child(controls_row)
        }
    }
}
