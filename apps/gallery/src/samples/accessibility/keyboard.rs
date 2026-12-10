//! Port of WinUI-Gallery `Samples/AccessibilityKeyboard/AccessibilityKeyboardPage.xaml`.
//!
//! `KeyboardAccelerator`s are handled by observing the window's keystrokes, and
//! `XYFocusKeyboardNavigation="Enabled"` by moving focus between the buttons on
//! Left and Right.

use gpui::{
    AnyView, App, AppContext, Context, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, Role, Styled, Subscription, Window, div, px,
};
use gpui_winui::{
    Border, Button, Grid, GridItem, GridLength, HorizontalAlignment, HyperlinkButton, ListView,
    MenuBar, MenuBarItem, MenuFlyoutItem, Shape, StackPanel, TextBlock, ToolTip, ToolTipExt,
    VerticalAlignment, active_theme,
    text::TypeRamp,
    theme::{Brush, Color, CornerRadius, Thickness, keys},
};

use super::common::{b, br, heading, i, link, overview, region, rich, t};
use crate::{control_example::ControlExample, sample_definition};

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| KeyboardPage::new(window, cx)).into()
}

/// `Colors.Red`.
const RED: Color = Color::from_argb(0xFFFF_0000);
/// `Colors.Blue`.
const BLUE: Color = Color::from_argb(0xFF00_00FF);
/// `Colors.Chartreuse`.
const CHARTREUSE: Color = Color::from_argb(0xFF7F_FF00);

const COLORS: [&str; 4] = ["Red", "Blue", "Green", "Yellow"];
/// The "See also" `HyperlinkButton`s.
const REFERENCES: [(&str, &str); 4] = [
    (
        "Keyboard interactions: Navigation",
        "https://learn.microsoft.com/windows/apps/design/input/keyboard-interactions#navigation",
    ),
    (
        "Keyboard interactions: Home and End keys",
        "https://learn.microsoft.com/windows/apps/design/input/keyboard-interactions#home-and-end-keys",
    ),
    (
        "Keyboard interactions: Page up and Page down keys",
        "https://learn.microsoft.com/windows/apps/design/input/keyboard-interactions#page-up-and-page-down-keys",
    ),
    (
        "Keyboard interactions: Control group",
        "https://learn.microsoft.com/windows/apps/design/input/keyboard-interactions#control-group",
    ),
];
const POTATOES: [&str; 3] = ["Boil 'em", "Mash 'em", "Stick 'em in a stew"];

struct KeyboardPage {
    /// `ColorRectangle.Fill`.
    fill: Color,
    colors_selection: Vec<usize>,
    potatoes: [FocusHandle; 3],
    _accelerators: Subscription,
}

impl KeyboardPage {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        // `<KeyboardAccelerator Key="R|B|G" Modifiers="Control" />` on the three buttons.
        let accelerators = cx.observe_keystrokes(|page, event, _, cx| {
            let keystroke = &event.keystroke;
            let modifiers = keystroke.modifiers;
            if !modifiers.control || modifiers.alt || modifiers.shift || modifiers.platform {
                return;
            }
            let fill = match keystroke.key.as_str() {
                "r" => RED,
                "b" => BLUE,
                "g" => CHARTREUSE,
                _ => return,
            };
            page.set_fill(fill, cx);
        });
        Self {
            fill: RED,
            colors_selection: Vec::new(),
            potatoes: [cx.focus_handle(), cx.focus_handle(), cx.focus_handle()],
            _accelerators: accelerators,
        }
    }

    fn set_fill(&mut self, fill: Color, cx: &mut Context<Self>) {
        self.fill = fill;
        cx.notify();
    }
}

fn caption(text: &'static str) -> TextBlock {
    TextBlock::new(text).style(TypeRamp::Caption)
}

impl Render for KeyboardPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let entity = cx.entity();

        // StackPanel Spacing="4"; buttons keep HorizontalAlignment="Left".
        let automatic_tab_order = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(4.0))
            .child(Button::new("AutoFirst").content("First"))
            // Non-interactive controls should not be in the tab order.
            .child(TextBlock::new("(not present)"))
            .child(Button::new("AutoSecond").content("Second"))
            // Disabled controls should not be in the tab order.
            .child(
                Button::new("AutoNotPresent")
                    .content("(not present)")
                    .disabled(true),
            )
            .child(Button::new("AutoThird").content("Third"));

        let cell = |element: gpui::AnyElement, row: usize, column: usize| {
            GridItem::new(element).row(row).column(column)
        };
        let left_button = |button: gpui::AnyElement, row, column| {
            cell(button, row, column)
                .horizontal_alignment(HorizontalAlignment::Left)
                .vertical_alignment(VerticalAlignment::Center)
        };
        let stretched_button = |button: Button, row, column| {
            cell(button.stretch(true).into_any_element(), row, column)
                .vertical_alignment(VerticalAlignment::Center)
        };
        let manual_tab_order = div().tab_group().child(
            Grid::new("ManualTabOrder")
                .rows([GridLength::Auto; 3])
                .columns([GridLength::Auto; 3])
                .column_spacing(8.0)
                .row_spacing(8.0)
                .item(
                    cell(TextBlock::new("Column 1").into_any_element(), 0, 1)
                        .horizontal_alignment(HorizontalAlignment::Center),
                )
                .item(
                    cell(TextBlock::new("Column 2").into_any_element(), 0, 2)
                        .horizontal_alignment(HorizontalAlignment::Center),
                )
                .item(
                    cell(TextBlock::new("Row 1").into_any_element(), 1, 0)
                        .vertical_alignment(VerticalAlignment::Center),
                )
                .item(stretched_button(
                    Button::new("FirstStop").content("First stop").tab_index(1),
                    1,
                    1,
                ))
                .item(left_button(
                    Button::new("ThirdStop")
                        .content("Third stop")
                        .tab_index(3)
                        .into_any_element(),
                    1,
                    2,
                ))
                .item(
                    cell(TextBlock::new("Row 2").into_any_element(), 2, 0)
                        .vertical_alignment(VerticalAlignment::Center),
                )
                .item(stretched_button(
                    Button::new("SecondStop")
                        .content("Second stop")
                        .tab_index(2),
                    2,
                    1,
                ))
                .item(stretched_button(
                    Button::new("NotAStop")
                        .content("Not a stop")
                        .tab_stop(false),
                    2,
                    2,
                )),
        );

        let automatic_arrow_keys = {
            let page = entity.clone();
            StackPanel::new()
                // ListViews fully support arrow keys, for example.
                .child(
                    ListView::new("ColorsList", COLORS.len(), |ix, _, _| {
                        div().child(COLORS[ix]).into_any_element()
                    })
                    .w(px(300.0))
                    .accessibility_label("Colors")
                    .item_label(|ix| COLORS[ix].into())
                    .selected(self.colors_selection.clone())
                    .on_selection_changed(move |event, _, cx| {
                        let selected = event.selected.clone();
                        page.update(cx, |page, cx| {
                            page.colors_selection = selected;
                            cx.notify();
                        });
                    }),
                )
                .child(caption(
                    "Tab navigates to the control, arrow keys navigate within the control",
                ))
        };

        let potatoes = self.potatoes.clone();
        let manual_arrow_keys = StackPanel::new()
            .spacing(4.0)
            .child(
                region("PotatoesGroup", Role::Group, "Potatoes?").child(
                    Border::new()
                        .padding(Thickness::uniform(8.0))
                        .background(theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_SECONDARY_BRUSH))
                        .border_brush(theme.brush(keys::SURFACE_STROKE_COLOR_DEFAULT_BRUSH))
                        .border_thickness(Thickness::uniform(1.0))
                        .corner_radius(CornerRadius::uniform(4.0))
                        .child(
                            StackPanel::new()
                                .spacing(8.0)
                                .child(TextBlock::new("Potatoes?").style(TypeRamp::BodyStrong))
                                // XYFocusKeyboardNavigation enables arrow keys between the buttons.
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(4.0))
                                        .on_key_down(move |event: &KeyDownEvent, window, cx| {
                                            let step: isize = match event.keystroke.key.as_str() {
                                                "left" => -1,
                                                "right" => 1,
                                                _ => return,
                                            };
                                            let Some(current) = potatoes
                                                .iter()
                                                .position(|handle| handle.is_focused(window))
                                            else {
                                                return;
                                            };
                                            let next = current as isize + step;
                                            if let Some(handle) = usize::try_from(next)
                                                .ok()
                                                .and_then(|next| potatoes.get(next))
                                            {
                                                handle.focus(window, cx);
                                                cx.stop_propagation();
                                            }
                                        })
                                        .children(POTATOES.iter().enumerate().map(
                                            |(index, text)| {
                                                Button::new(("Potato", index))
                                                    .content(*text)
                                                    .track_focus(&self.potatoes[index])
                                            },
                                        )),
                                ),
                        ),
                ),
            )
            .child(caption(
                "Arrow keys navigate between each button, but tab still navigates between each button, and other buttons like Home/End do not work",
            ));

        let fill_button = |id: &'static str, text: &'static str, fill: Color| {
            let page = entity.clone();
            Button::new(id)
                .content(text)
                .on_click(move |_, _, cx| page.update(cx, |page, cx| page.set_fill(fill, cx)))
        };
        let accelerators = Grid::new("Accelerators")
            .rows([GridLength::Auto; 3])
            .columns([
                GridLength::Auto,
                GridLength::Auto,
                GridLength::Auto,
                GridLength::Star(1.0),
            ])
            .column_spacing(8.0)
            .row_spacing(8.0)
            .item(
                GridItem::new(
                    Shape::rectangle()
                        .h(px(30.0))
                        .radius(4.0, 4.0)
                        .fill(Brush::Solid(self.fill)),
                )
                .column_span(3),
            )
            // WinUI shows each accelerator in an automatic tooltip; the Chartreuse
            // button's custom tooltip replaces it and names the hotkey itself.
            .item(left_button(
                fill_button("MakeRed", "Red", RED)
                    .tool_tip("MakeRedToolTip", ToolTip::new("Ctrl+R"))
                    .into_any_element(),
                1,
                0,
            ))
            .item(left_button(
                fill_button("MakeBlue", "Blue", BLUE)
                    .tool_tip("MakeBlueToolTip", ToolTip::new("Ctrl+B"))
                    .into_any_element(),
                1,
                1,
            ))
            .item(left_button(
                fill_button("MakeChartreuse", "Chartreuse", CHARTREUSE)
                    .tool_tip(
                        "MakeChartreuseToolTip",
                        ToolTip::new("A greenish-yellow (Ctrl+G)"),
                    )
                    .into_any_element(),
                1,
                2,
            ))
            .item(
                GridItem::new(caption(
                    "Ctrl+R, Ctrl+B, and Ctrl+G trigger Red, Blue, and Chartreuse respectively",
                ))
                .row(2)
                .column_span(4),
            );

        let menu = |title: &'static str, items: &[&'static str]| {
            items.iter().fold(MenuBarItem::new(title), |menu, text| {
                menu.item(MenuFlyoutItem::new(*text))
            })
        };
        let access_keys = StackPanel::new()
            .child(
                MenuBar::new("AccessKeysMenuBar")
                    .item(menu("File", &["New", "Open...", "Save", "Exit"]))
                    .item(menu("Edit", &["Undo", "Cut", "Copy", "Paste"]))
                    .item(menu("Help", &["About"])),
            )
            .child(caption(
                "Press and release Alt to display Key Tips; use Alt+letter to move focus to items",
            ));

        StackPanel::new()
            .spacing(12.0)
            .child(rich(
                "Intro",
                [{
                    let mut inlines = overview();
                    inlines.extend([
                        br(),
                        t(
                            "If your app does not provide good keyboard access, users who are blind or have mobility issues can have difficulty using your app or may not be able to use it at all.",
                        ),
                        br(),
                    ]);
                    inlines
                }],
            ))
            .child(heading("TabOrderHeading", "Tab order", 2, TypeRamp::Subtitle, 0.0))
            .child(rich(
                "TabOrderText",
                [
                    vec![
                        t(
                            "To use the keyboard with a control, the control must have focus. The most common way to receive focus is via ",
                        ),
                        b("Tab navigation"),
                        t(", which cycles through controls that are "),
                        b("tab stops"),
                        t(". The order of these tab stops is called the "),
                        b("tab order"),
                        t("."),
                        br(),
                    ],
                    vec![
                        t(
                            "All interactive controls, like buttons, should be tab stops (unless they are in a group that's accessible in some other way), but non-interactive controls, like labels, should not. Try to put initial focus on the most useful or logical element.",
                        ),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Keyboard interactions",
                            "https://learn.microsoft.com/windows/apps/design/input/keyboard-interactions",
                        ),
                        t(" and "),
                        link(
                            "Keyboard accessibility",
                            "https://learn.microsoft.com/windows/apps/design/accessibility/keyboard-accessibility",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(heading(
                "AutomaticTabOrderHeading",
                "Automatic tab order",
                3,
                TypeRamp::BodyStrong,
                0.0,
            ))
            .child(rich(
                "AutomaticTabOrderText",
                [vec![t(
                    "By default, tab order matches the order elements are defined in XAML. This is usually the best order:",
                )]],
            ))
            .child(
                ControlExample::new(
                    "AutomaticTabOrder",
                    sample_definition!("AccessibilityKeyboard/AccessibilityKeyboardAutomaticTabOrder.txt"),
                )
                .example(automatic_tab_order)
                .source(include_str!("keyboard.rs")),
            )
            .child(heading(
                "ManualTabOrderHeading",
                "Manual tab order",
                3,
                TypeRamp::BodyStrong,
                0.0,
            ))
            .child(rich(
                "ManualTabOrderText",
                [vec![t(
                    "When the XAML order doesn't match the \"logical\" tab order, though, you can specify tab order manually:",
                )]],
            ))
            .child(
                ControlExample::new(
                    "ManualTabOrder",
                    sample_definition!("AccessibilityKeyboard/AccessibilityKeyboardManualTabOrder.txt"),
                )
                .example(manual_tab_order)
                .source(include_str!("keyboard.rs")),
            )
            .child(heading("ArrowKeysHeading", "Arrow keys", 2, TypeRamp::Subtitle, 20.0))
            .child(rich(
                "ArrowKeysText",
                [
                    vec![
                        t("Users expect groups of similar, related controls to be navigable via "),
                        b("Arrow keys"),
                        t(" , too. This can be instead of "),
                        i("or"),
                        t(" in addition to tab navigation, depending on the situation."),
                        br(),
                    ],
                    vec![t(
                        "Groups of controls that support arrow key navigation typically support Home/End and PgUp/PgDn, too.",
                    )],
                ],
            ))
            .child(div().mt(px(8.0)).child(TextBlock::new("See also:")))
            .child(
                region("ArrowKeysReferences", Role::List, "Arrow keys references")
                    .flex()
                    .flex_col()
                    .items_start()
                    .children(REFERENCES.iter().enumerate().map(|(index, (text, uri))| {
                        HyperlinkButton::new(("ArrowKeysReference", index))
                            .content(*text)
                            .navigate_uri(*uri)
                    })),
            )
            .child(heading(
                "AutomaticArrowKeysHeading",
                "Automatically supporting arrow keys",
                3,
                TypeRamp::BodyStrong,
                20.0,
            ))
            .child(rich(
                "AutomaticArrowKeysText",
                [vec![t(
                    "Most controls that group elements support arrow keys (and Home/End and PgUp/PgDn) by default:",
                )]],
            ))
            .child(
                ControlExample::new(
                    "AutomaticArrowKeys",
                    sample_definition!("AccessibilityKeyboard/AccessibilityKeyboardAutomaticArrowKeys.txt"),
                )
                .example(automatic_arrow_keys)
                .source(include_str!("keyboard.rs")),
            )
            .child(heading(
                "ManualArrowKeysHeading",
                "Manually supporting arrow keys with XYFocusKeyboardNavigation",
                3,
                TypeRamp::BodyStrong,
                20.0,
            ))
            .child(rich(
                "ManualArrowKeysText",
                [
                    vec![
                        t("You can enable arrow key navigation between items manually, too."),
                        br(),
                    ],
                    vec![
                        t(
                            "Note that if you're implementing a list of items, users may expect additional affordances like support for Home/End, PgUp/PgDn, and additional accessibility properties like PositionInSet and SizeOfSet. Keyboard navigation can get complicated, but getting it right can make your app a lot easier to use \u{2014} for everyone.",
                        ),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Focus navigation for keyboard, gamepad, remote control, and accessibility tools",
                            "https://learn.microsoft.com/windows/apps/design/input/focus-navigation",
                        ),
                        t(" and "),
                        link(
                            "Keyboard accessibility",
                            "https://learn.microsoft.com/windows/apps/design/accessibility/keyboard-accessibility",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(
                ControlExample::new(
                    "ManualArrowKeys",
                    sample_definition!("AccessibilityKeyboard/AccessibilityKeyboardManualArrowKeys.txt"),
                )
                .example(manual_arrow_keys)
                .source(include_str!("keyboard.rs")),
            )
            .child(heading(
                "KeyboardShortcutsHeading",
                "Keyboard shortcuts",
                2,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "KeyboardShortcutsText",
                [
                    vec![
                        t(
                            "Keyboard shortcuts are extremely helpful for Narrator users, keyboard users, and power users. Since keyboard shortcuts generally lack the ability to quickly switch between sections of UI like a mouse can, adding a few keyboard shortcuts for common actions can make your app much easier to use.",
                        ),
                        br(),
                    ],
                    vec![
                        t("WinUI 3 offers 2 types of keyboard shortcuts: "),
                        b("Accelerators"),
                        t(" and "),
                        b("Access keys"),
                        t(
                            ". Accelerators invoke specific app commands, while access keys set focus to specific parts of your UI.",
                        ),
                    ],
                ],
            ))
            .child(heading(
                "AcceleratorsHeading",
                "Accelerators",
                3,
                TypeRamp::BodyStrong,
                20.0,
            ))
            .child(rich(
                "AcceleratorsText",
                [
                    vec![
                        t(
                            "Accelerators are hotkeys (typically starting with the Ctrl key) that invoke specific app commands.",
                        ),
                        br(),
                    ],
                    vec![
                        t(
                            "It's important to provide an easy way of discovering keyboard accelerators. For example, with tooltips, visible labels, AutomationProperties.AcceleratorKey, accessible descriptions, etc. By default, WinUI adds a tooltip with the hotkey, but consider including the accelerator manually if you use a custom tooltip.",
                        ),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Keyboard accelerators",
                            "https://learn.microsoft.com/windows/apps/design/input/keyboard-accelerators",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(
                ControlExample::new(
                    "Accelerators",
                    sample_definition!("AccessibilityKeyboard/AccessibilityKeyboardAccelerators.txt"),
                )
                .example(accelerators)
                .source(include_str!("keyboard.rs")),
            )
            .child(heading(
                "AccessKeysHeading",
                "Access keys",
                3,
                TypeRamp::BodyStrong,
                20.0,
            ))
            .child(rich(
                "AccessKeysText",
                [
                    vec![
                        t(
                            "Access keys are keyboard shortcuts, starting with Alt, that move system focus around your UI.",
                        ),
                        br(),
                    ],
                    vec![
                        t("When users press the Alt key, WinUI shows "),
                        b("Key Tips"),
                        t(
                            " next to each control with an access key, so users can discover them. WinUI also populates AccessKey UIA property, so screen reader users can learn access keys, too.",
                        ),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Access keys",
                            "https://learn.microsoft.com/windows/apps/design/input/access-keys",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(
                ControlExample::new(
                    "AccessKeys",
                    sample_definition!("AccessibilityKeyboard/AccessibilityKeyboardAccessKeys.txt"),
                )
                .example(access_keys)
                .source(include_str!("keyboard.rs")),
            )
    }
}
