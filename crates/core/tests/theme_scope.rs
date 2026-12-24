//! `ThemeScope`: a subtree with its own requested theme and density.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gpui::{
    App, AppContext, Context, IntoElement, ParentElement, Render, RenderOnce, Styled,
    TestAppContext, Window, canvas, div, px,
};
use gpui_base::Root;
use gpui_winui_core::{
    RequestedTheme, ThemeScope, WinUiTheme, accent_colors, read_system_inputs,
    resources::{AccentColors, Color, Density, ThemeVariant},
    set_accent_colors, set_requested_theme, theme,
};

type Seen = Rc<RefCell<Vec<(&'static str, ThemeVariant, Density)>>>;

/// Records the theme it sees while rendering, prepainting, and painting.
#[derive(IntoElement)]
struct Probe {
    seen: Seen,
}

impl RenderOnce for Probe {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let record = |seen: &Seen, phase, cx: &App| {
            let theme = theme(cx);
            seen.borrow_mut()
                .push((phase, theme.variant(), theme.density()));
        };
        record(&self.seen, "render", cx);
        let (prepaint, paint) = (self.seen.clone(), self.seen.clone());
        canvas(
            move |_, _, cx| record(&prepaint, "prepaint", cx),
            move |_, _, _, cx| record(&paint, "paint", cx),
        )
        .w(px(10.0))
        .h(px(10.0))
    }
}

struct View {
    seen: Seen,
    outside: Seen,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                ThemeScope::new(Probe {
                    seen: self.seen.clone(),
                })
                .requested_theme(RequestedTheme::Dark)
                .density(Density::Compact),
            )
            .child(Probe {
                seen: self.outside.clone(),
            })
    }
}

#[gpui::test]
fn scope_overrides_the_theme_for_its_subtree_only(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    cx.update(|cx| set_requested_theme(RequestedTheme::Light, cx));
    let seen = Seen::default();
    let outside = Seen::default();
    let (view_seen, view_outside) = (seen.clone(), outside.clone());
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            seen: view_seen,
            outside: view_outside,
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let phases: Vec<_> = seen.borrow().iter().map(|(phase, ..)| *phase).collect();
    assert!(
        phases.contains(&"render") && phases.contains(&"prepaint") && phases.contains(&"paint")
    );
    assert!(seen.borrow().iter().all(
        |(_, variant, density)| *variant == ThemeVariant::Dark && *density == Density::Compact
    ));
    assert!(!outside.borrow().is_empty());
    assert!(
        outside
            .borrow()
            .iter()
            .all(|(_, variant, density)| *variant == ThemeVariant::Light
                && *density == Density::Standard)
    );
    cx.update(|_, cx| {
        assert_eq!(theme(cx).variant(), ThemeVariant::Light);
        assert_eq!(theme(cx).density(), Density::Standard);
    });
}

#[gpui::test]
fn observers_of_the_theme_hear_changes_but_not_scopes(cx: &mut TestAppContext) {
    cx.update(gpui_winui_core::init);
    cx.update(|cx| set_requested_theme(RequestedTheme::Light, cx));
    let changes = Rc::new(Cell::new(0));
    let count = changes.clone();
    cx.update(|cx| {
        cx.observe_global::<WinUiTheme>(move |_| count.set(count.get() + 1))
            .detach();
    });
    let (_root, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| View {
            seen: Seen::default(),
            outside: Seen::default(),
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(changes.get(), 0);
    cx.update(|_, cx| set_requested_theme(RequestedTheme::Light, cx));
    assert_eq!(changes.get(), 0);
    cx.update(|_, cx| set_requested_theme(RequestedTheme::Dark, cx));
    assert_eq!(changes.get(), 1);
}

#[gpui::test]
fn application_accent_replaces_the_system_accent(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_winui_core::init(cx);
        let accent = AccentColors {
            accent: Color::from_argb(0xFF12_3456),
            ..Default::default()
        };
        set_accent_colors(Some(accent), cx);
        assert_eq!(accent_colors(cx), Some(accent));
        assert_eq!(theme(cx).inputs().accent, accent);

        // Other changes keep it.
        set_requested_theme(RequestedTheme::Dark, cx);
        assert_eq!(theme(cx).inputs().accent, accent);

        set_accent_colors(None, cx);
        assert_eq!(theme(cx).inputs().accent, read_system_inputs().accent);
    });
}
