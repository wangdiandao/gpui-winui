#![cfg(feature = "test-support")]

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    AppContext as _, Context, ElementId, Entity, IntoElement, ParentElement as _, Render, Role,
    Styled, TestAppContext, Window, WindowOptions, div, px,
};
use gpui_winui_extras::media::{
    MediaTransportControls, format_media_time, format_playback_rate, format_remaining_time,
};
use gpui_winui_foundation::{
    Direction, ThemeScope, WinUiRoot, WinUiStrings, WinUiTheme,
    test::{TestQueryExt as _, TestWindowExt as _},
};

fn child_id(parent: &'static str, child: &'static str) -> ElementId {
    (ElementId::from(parent), child).into()
}

#[test]
fn media_time_and_rate_formatters() {
    assert_eq!(format_media_time(Duration::from_secs(0)), "0:00");
    assert_eq!(format_media_time(Duration::from_secs(65)), "1:05");
    assert_eq!(format_media_time(Duration::from_secs(3661)), "1:01:01");

    assert_eq!(
        format_remaining_time(Duration::from_secs(30), Duration::from_secs(125)),
        "-1:35"
    );
    assert_eq!(
        format_remaining_time(Duration::from_secs(200), Duration::from_secs(125)),
        "-0:00"
    );

    assert_eq!(format_playback_rate(1.0), "1x");
    assert_eq!(format_playback_rate(0.5), "0.5x");
    assert_eq!(format_playback_rate(1.25), "1.25x");
}

#[gpui::test]
fn media_transport_controls_interactions_compact_and_strings(cx: &mut TestAppContext) {
    cx.update(|cx| {
        WinUiRoot::init(WinUiTheme::light().reduced_motion(true), cx);
    });

    struct TransportHarness {
        is_playing: bool,
        position: Duration,
        duration: Duration,
        volume: f32,
        is_muted: bool,
        playback_rate: f32,
        is_full_screen: bool,
        is_repeat: bool,
        is_compact: bool,
        stopped_count: usize,
        rtl: bool,
        custom_strings: bool,
    }

    impl Render for TransportHarness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let mut theme = WinUiTheme::light().reduced_motion(true);
            if self.rtl {
                theme = theme.direction(Direction::Rtl);
            }
            let e_play = cx.entity().clone();
            let e_stop = cx.entity().clone();
            let e_back = cx.entity().clone();
            let e_fwd = cx.entity().clone();
            let e_mute = cx.entity().clone();
            let e_rate = cx.entity().clone();
            let e_repeat = cx.entity().clone();
            let e_fs = cx.entity().clone();

            let content = div().w(px(760.0)).p(px(16.0)).child(
                MediaTransportControls::new("test-mtc")
                    .is_playing(self.is_playing)
                    .position(self.position)
                    .duration(self.duration)
                    .volume(self.volume)
                    .is_muted(self.is_muted)
                    .playback_rate(self.playback_rate)
                    .is_full_screen(self.is_full_screen)
                    .is_repeat_enabled(self.is_repeat)
                    .is_compact(self.is_compact)
                    .is_stop_button_visible(true)
                    .is_repeat_button_visible(true)
                    .accessibility_label("Video player controls")
                    .accessibility_id("test.mtc")
                    .on_play_pause(move |next, _, cx| {
                        e_play.update(cx, |this, cx| {
                            this.is_playing = next;
                            cx.notify();
                        });
                    })
                    .on_stop(move |_, cx| {
                        e_stop.update(cx, |this, cx| {
                            this.stopped_count += 1;
                            this.is_playing = false;
                            this.position = Duration::ZERO;
                            cx.notify();
                        });
                    })
                    .on_skip_backward(move |target, _, cx| {
                        e_back.update(cx, |this, cx| {
                            this.position = target;
                            cx.notify();
                        });
                    })
                    .on_skip_forward(move |target, _, cx| {
                        e_fwd.update(cx, |this, cx| {
                            this.position = target;
                            cx.notify();
                        });
                    })
                    .on_mute_change(move |muted, _, cx| {
                        e_mute.update(cx, |this, cx| {
                            this.is_muted = muted;
                            cx.notify();
                        });
                    })
                    .on_playback_rate_change(move |rate, _, cx| {
                        e_rate.update(cx, |this, cx| {
                            this.playback_rate = rate;
                            cx.notify();
                        });
                    })
                    .on_repeat_change(move |repeat, _, cx| {
                        e_repeat.update(cx, |this, cx| {
                            this.is_repeat = repeat;
                            cx.notify();
                        });
                    })
                    .on_full_screen_change(move |fs, _, cx| {
                        e_fs.update(cx, |this, cx| {
                            this.is_full_screen = fs;
                            cx.notify();
                        });
                    }),
            );

            let mut scope = ThemeScope::new(content).theme(theme);
            if self.custom_strings {
                scope = scope.strings(WinUiStrings::default().play("播放").stop("停止"));
            }
            scope
        }
    }

    let entity_slot: Rc<RefCell<Option<Entity<TransportHarness>>>> = Rc::new(RefCell::new(None));
    let cap = entity_slot.clone();
    let handle = cx
        .update(|cx| {
            WinUiRoot::open_window(WindowOptions::default(), cx, move |_, cx| {
                let e = cx.new(|_| TransportHarness {
                    is_playing: false,
                    position: Duration::from_secs(45),
                    duration: Duration::from_secs(180),
                    volume: 0.8,
                    is_muted: false,
                    playback_rate: 1.0,
                    is_full_screen: false,
                    is_repeat: false,
                    is_compact: false,
                    stopped_count: 0,
                    rtl: false,
                    custom_strings: false,
                });
                *cap.borrow_mut() = Some(e.clone());
                e
            })
        })
        .unwrap();
    let entity = entity_slot.borrow().clone().unwrap();

    cx.update_window(handle.into(), |_, window, cx| {
        window.render_frame(cx);

        let toolbar = window.find_by_label("Video player controls");
        assert_eq!(toolbar.role(), Some(Role::Toolbar));

        // Play button uses WinUiStrings::play ("Play") and toggles to Pause.
        assert_eq!(
            window.find(child_id("test-mtc", "play-pause")).label(),
            Some("Play")
        );
        window.click(child_id("test-mtc", "play-pause"), cx);
        assert!(entity.read(cx).is_playing);
        assert_eq!(
            window.find(child_id("test-mtc", "play-pause")).label(),
            Some("Pause")
        );

        // Skip forward (+30s: 45s -> 75s) and skip backward (-10s: 75s -> 65s).
        window.click(child_id("test-mtc", "skip-forward"), cx);
        assert_eq!(entity.read(cx).position, Duration::from_secs(75));
        window.click(child_id("test-mtc", "skip-backward"), cx);
        assert_eq!(entity.read(cx).position, Duration::from_secs(65));

        // Stop resets playback and increments stopped_count.
        window.click(child_id("test-mtc", "stop"), cx);
        assert_eq!(entity.read(cx).stopped_count, 1);
        assert!(!entity.read(cx).is_playing);
        assert_eq!(entity.read(cx).position, Duration::ZERO);

        // Mute, Repeat, and FullScreen toggles.
        window.click(child_id("test-mtc", "mute"), cx);
        assert!(entity.read(cx).is_muted);
        window.click(child_id("test-mtc", "repeat"), cx);
        assert!(entity.read(cx).is_repeat);
        window.click(child_id("test-mtc", "full-screen"), cx);
        assert!(entity.read(cx).is_full_screen);

        // PlaybackRate menu opens on click and selecting 1.5x updates playback_rate.
        window.click(child_id("test-mtc", "playback-rate"), cx);
        window.render_frame(cx);
        window.click(child_id("test-mtc", "rate-4"), cx);
        assert!(
            (entity.read(cx).playback_rate - 1.5).abs() < 1e-4,
            "expected playback rate 1.5x after selecting rate-4, got {}",
            entity.read(cx).playback_rate
        );

        // Volume slider is present in standard mode.
        assert!(
            window
                .find(child_id("test-mtc", "volume"))
                .bounds()
                .size
                .width
                > px(0.0)
        );

        // Compact mode + localized WinUiStrings + RTL render cleanly.
        entity.update(cx, |h, cx| {
            h.is_compact = true;
            h.rtl = true;
            h.custom_strings = true;
            cx.notify();
        });
        window.render_frame(cx);

        assert_eq!(
            window.find(child_id("test-mtc", "play-pause")).label(),
            Some("播放")
        );
        assert_eq!(
            window.find(child_id("test-mtc", "stop")).label(),
            Some("停止")
        );
    })
    .unwrap();
}
