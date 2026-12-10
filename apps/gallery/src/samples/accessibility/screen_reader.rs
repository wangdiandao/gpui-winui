//! Port of WinUI-Gallery `Samples/AccessibilityScreenReader/AccessibilityScreenReaderPage.xaml`.
//!
//! `AutomationProperties` map to GPUI accessibility attributes: `Name` and
//! `LabeledBy` to labels, `HeadingLevel` to heading roles, `LandmarkType` to
//! landmark roles, and `AccessibilityView="Raw"` to elements without a node.

use std::{collections::HashMap, path::Path};

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Role, Styled,
    Window, div, px,
};
use gpui_winui::{
    AutoSuggestBox, Border, Button, CheckBox, Grid, GridItem, GridLength, Image, Inline, ListView,
    ListViewBase, RichTextBlock, StackPanel, TextBlock, TextBox, TextWrapping, ToggleState,
    ToolTip, ToolTipExt, active_theme,
    text::TypeRamp,
    theme::{Thickness, keys},
};

use super::common::{b, br, heading, heading_block, link, overview, region, rich, t};
use crate::{catalog::GALLERY_ROOT, control_example::ControlExample, sample_definition};

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| ScreenReaderPage {
        selection: HashMap::new(),
        clear_cache: false,
    })
    .into()
}

const CONTACTS: [&str; 4] = [
    "Nathan Quinn",
    "Jessica Lamber",
    "Carl Bond",
    "Jessica Russel",
];
const MY_ALBUMS: [&str; 2] = ["Trip to Redmond", "Visiting Ben"];
const SHARED_ALBUMS: [&str; 3] = [
    "Valeria's cat",
    "Paul's winter vacation",
    "Cool street photography",
];

struct ScreenReaderPage {
    selection: HashMap<&'static str, Vec<usize>>,
    clear_cache: bool,
}

impl ScreenReaderPage {
    /// A `ListView` of strings whose selection the page keeps.
    fn list(
        &self,
        entity: &Entity<Self>,
        id: &'static str,
        items: &'static [&'static str],
    ) -> ListViewBase {
        let page = entity.clone();
        ListView::new(id, items.len(), move |ix, _, _| {
            div().child(items[ix]).into_any_element()
        })
        .item_label(move |ix| items[ix].into())
        .selected(self.selection.get(id).cloned().unwrap_or_default())
        .on_selection_changed(move |event, _, cx| {
            let selected = event.selected.clone();
            page.update(cx, |page, cx| {
                page.selection.insert(id, selected);
                cx.notify();
            });
        })
    }
}

/// `ScreenReaderOutputStyle`: a `RichTextBlock` with `FontSize="12"`.
fn output(id: &'static str, paragraphs: impl IntoIterator<Item = Vec<Inline>>) -> RichTextBlock {
    rich(id, paragraphs).font_size(12.0)
}

fn wrapped(text: &'static str) -> TextBlock {
    TextBlock::new(text).wrapping(TextWrapping::WrapWholeWords)
}

fn caption(text: &'static str) -> TextBlock {
    TextBlock::new(text)
        .style(TypeRamp::Caption)
        .wrapping(TextWrapping::Wrap)
}

fn image(name: &str) -> Image {
    Image::new(
        Path::new(GALLERY_ROOT)
            .join("Assets/SampleMedia")
            .join(name),
    )
}

fn example(
    id: &'static str,
    definition: crate::catalog::SampleDefinition,
    content: impl IntoElement,
) -> ControlExample {
    ControlExample::new(id, definition)
        .example(content)
        .source(include_str!("screen_reader.rs"))
}

impl Render for ScreenReaderPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = active_theme(cx).clone();
        let entity = cx.entity();
        let control_radius = theme.corner_radius(keys::CONTROL_CORNER_RADIUS);

        let name_from_content = StackPanel::new()
            .spacing(12.0)
            .child(
                div()
                    .flex()
                    .child(Button::new("DownloadSurvey").content("Download survey")),
            )
            .child(output(
                "NameFromContentOutput",
                [vec![
                    t("Screen readers will read this button as "),
                    b("Download survey"),
                    t(". The name is automatically derived from the Button's Content."),
                ]],
            ));

        let name_from_header = StackPanel::new()
            .spacing(12.0)
            // Headers are promoted to name.
            .child(TextBox::new("NameBox").width(200.0).header("Name"))
            // As are placeholders.
            .child(TextBox::new("NicknameBox").width(200.0).placeholder("Nickname"))
            // If both are provided, headers are name and placeholders are moved to description.
            .child(
                TextBox::new("EmailBox")
                    .min_width(200.0)
                    .header("Email")
                    .placeholder("test@example.com"),
            )
            .child(output(
                "NameFromHeaderOutput",
                [
                    vec![
                        t("Screen readers will read these TextBoxes as "),
                        b("Name"),
                        t(", "),
                        b("Nickname"),
                        t(" and "),
                        b("Email"),
                        t(". The names are automatically derived from their headers or placeholders."),
                        br(),
                    ],
                    vec![t(
                        "When both Header and PlaceholderText are present, Header is used as name and PlaceholderText is used as description.",
                    )],
                ],
            ));

        let name_on_list_view = StackPanel::new()
            .spacing(12.0)
            .child(
                self.list(&entity, "ContactsList", &CONTACTS)
                    .w(px(300.0))
                    .accessibility_label("Contacts"),
            )
            .child(output(
                "NameOnListViewOutput",
                [vec![
                    t("Screen readers will read this ListView as "),
                    b("Contacts"),
                    t(", while each item will be read using its respective text content."),
                ]],
            ));

        let name_on_image = StackPanel::new()
            .spacing(12.0)
            .child(
                div().flex().child(
                    region("GrapesImage", Role::Image, "Grapes").child(
                        Border::new()
                            .corner_radius(control_radius)
                            .child(image("grapes.jpg").h(px(150.0))),
                    ),
                ),
            )
            .child(output(
                "NameOnImageOutput",
                [vec![
                    t("The image above will be read out as "),
                    b("Grapes"),
                    t(
                        ". To navigate in Narrator through elements that aren't focusable, use Caps + Left/Right arrow.",
                    ),
                ]],
            ));

        let labeled_by = StackPanel::new()
            .spacing(8.0)
            // AccessibilityView="Raw": the label is read through the TextBox.
            .child(TextBlock::new("Searching Photos:").style(TypeRamp::Body))
            .child(
                TextBox::new("SearchingPhotosBox")
                    .width(200.0)
                    .accessibility_label("Searching Photos:"),
            )
            .child(output(
                "LabeledByOutput",
                [vec![
                    t("The TextBox above is labeled by the TextBlock and will be read as "),
                    b("Searching Photos"),
                    t("."),
                ]],
            ));

        const CLEAR_CACHE_DESCRIPTION: &str = "Deletes all cached items when closing the browser. This includes cookies, images, and browsing history.";
        let description = StackPanel::new()
            .spacing(8.0)
            // Use FullDescription to connect visible descriptions to their controls.
            .child(
                StackPanel::new()
                    .spacing(8.0)
                    .child(div().flex().child({
                        let page = entity.clone();
                        CheckBox::new("ClearCacheCheckBox")
                            .content("Clear cache on exit")
                            .accessibility_description(CLEAR_CACHE_DESCRIPTION)
                            .checked(self.clear_cache)
                            .on_change(move |state, _, cx| {
                                page.update(cx, |page, cx| {
                                    page.clear_cache = state == ToggleState::Checked;
                                    cx.notify();
                                });
                            })
                    }))
                    // AccessibilityView="Raw": read through the CheckBox's description.
                    .child(
                        TextBlock::new(CLEAR_CACHE_DESCRIPTION)
                            .foreground(theme.color(keys::TEXT_FILL_COLOR_SECONDARY_BRUSH)),
                    ),
            )
            // Use HelpText and/or tooltips to explain nuances of controls.
            .child(
                div().flex().child(
                    Button::new("CancelSubscriptions")
                        .content("Cancel RSS subscriptions")
                        .accessibility_description("Launch the cancellation wizard")
                        .tool_tip(
                            "CancelSubscriptionsToolTip",
                            ToolTip::new("Launch the cancellation wizard"),
                        ),
                ),
            );

        let position_in_set = StackPanel::new()
            .child(TextBlock::new("Students").style(TypeRamp::BodyStrong))
            .child(
                self.list(&entity, "StudentsList", &CONTACTS)
                    .accessibility_label("Students"),
            )
            // Custom layouts may need to specify PositionInSet and SizeOfSet manually.
            .child(
                div().flex().flex_row().gap(px(8.0)).children(
                    ["View", "Rename", "Delete"]
                        .into_iter()
                        .enumerate()
                        .map(|(index, text)| {
                            Button::new(text)
                                .content(text)
                                .position_in_set(index + 1, 3)
                        }),
                ),
            );

        let remove_from_view = div()
            .flex()
            .flex_row()
            .items_start()
            // AccessibilityView="Raw": the decorative image has no accessible node.
            .child(
                Border::new()
                    .corner_radius(control_radius)
                    .child(image("treetops.jpg").h(px(40.0))),
            )
            .child(
                div().max_w(px(400.0)).ml(px(8.0)).mt(px(-4.0)).child(wrapped(
                    "This is some demo text. The image on the right is just for decoration and serves no informational purpose. To prevent Narrator or other screen readers from reading out the image, we set the accessibility view to \"Raw\" which removes it from the content visual tree.",
                )),
            );

        let stroke = theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH);
        let landmarks = StackPanel::new()
            .child(div().mb(px(10.0)).child(caption(
                "The sample below showcases landmarks. To navigate landmarks in Narrator, press D or Shift+D while in Scan mode.",
            )))
            .child(
                Grid::new("LandmarksGrid")
                    .columns([
                        GridLength::Pixel(200.0),
                        GridLength::Star(1.0),
                        GridLength::Pixel(200.0),
                    ])
                    // The navigation pane for our app.
                    .item(region("NavigationLandmark", Role::Navigation, "Navigation").child(
                        StackPanel::new()
                            .padding(Thickness::uniform(6.0))
                            .background(stroke.clone())
                            .spacing(8.0)
                            .rounded(px(control_radius.top_left))
                            .child(
                                region("SearchLandmark", Role::Search, "Search")
                                    .child(AutoSuggestBox::new("LandmarkSearch").placeholder("Search")),
                            )
                            .child(div().flex().child(Button::new("OpenSettings").content("Open settings"))),
                    ))
                    // The main content of our app.
                    .item(
                        GridItem::new(region("MainLandmark", Role::Main, "Main").p(px(6.0)).child(
                            wrapped(
                                "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum",
                            ),
                        ))
                        .column(1),
                    )
                    // A custom sidebar with a custom landmark name.
                    .item(
                        GridItem::new(
                            region("CustomLandmark", Role::Region, "Current viewers").child(
                                StackPanel::new()
                                    .padding(Thickness::uniform(6.0))
                                    .background(stroke)
                                    .spacing(8.0)
                                    .rounded(px(control_radius.top_left))
                                    .child(heading_block(
                                        "CurrentViewersHeading",
                                        "Current viewers",
                                        1,
                                        TextBlock::new("Current viewers").style(TypeRamp::BodyStrong),
                                    ))
                                    .child(
                                        TextBlock::new("(No other users viewing)")
                                            .style(TypeRamp::Body)
                                            .italic(),
                                    ),
                            ),
                        )
                        .column(2),
                    ),
            );

        let sample_heading = |id: &'static str, text: &'static str, level: usize, size: f32| {
            heading_block(id, text, level, TextBlock::new(text).font_size(size))
        };
        let headings = div()
            .flex()
            .flex_col()
            .items_start()
            .child(div().mb(px(10.0)).child(caption(
                "The sample below showcases headings. To navigate headings in Narrator, press H or Shift+H while in Scan mode.",
            )))
            .child(
                div()
                    .max_w(px(500.0))
                    .flex()
                    .flex_col()
                    // The main header for the whole text gets HeadingLevel 1.
                    .child(sample_heading("LoremIpsums", "Lorem ipsums", 1, 26.0))
                    .child(sample_heading("LoremIpsum", "Lorem ipsum", 2, 22.0))
                    .child(wrapped(
                        "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Pellentesque feugiat velit pulvinar, vehicula nisi at, molestie risus. Duis consequat auctor libero vitae consectetur. Nullam efficitur euismod lacinia.",
                    ))
                    .child(sample_heading("CatIpsum", "Cat ipsum", 2, 22.0))
                    .child(sample_heading("Standard", "Standard", 3, 18.0))
                    .child(wrapped(
                        "Mice litter kitter kitty litty little kitten big roar roar feed me but i will ruin the couch with my claws and hunt by meowing loudly at 5am next to human.",
                    ))
                    .child(sample_heading("CatBreeds", "Cat breeds", 3, 18.0))
                    .child(wrapped(
                        "Tabby abyssinian for jaguar. Thai russian blue and ragdoll, ocicat. Mouser puma so american bobtail for donskoy balinese . Scottish fold manx so siamese.",
                    ))
                    .child(sample_heading("BaconIpsum", "Bacon ipsum", 2, 22.0))
                    .child(wrapped(
                        "Bacon ipsum dolor amet meatball nulla labore, tempor sirloin chicken frankfurter tail drumstick ex cupim ground round.",
                    )),
            );

        let control_groups = StackPanel::new()
            .spacing(8.0)
            .child(TextBlock::new(
                "The sample below groups items using accessible names. Screen readers will read this as users navigate between different groups. To force read the current context in Narrator, press Caps+/.",
            ).style(TypeRamp::Caption))
            .child(TextBlock::new(
                "Note how Narrator reads 'My albums' or 'Shared with me' if you tab between the ListViews, and reads the additional context 'Album browser' when Caps+/ is pressed.",
            ).style(TypeRamp::Caption))
            .child(
                region("AlbumBrowser", Role::Group, "Album browser")
                    .flex()
                    .flex_col()
                    .child(
                        region("MyAlbums", Role::Group, "My albums")
                            .child(TextBlock::new("My albums").style(TypeRamp::BodyStrong))
                            .child(self.list(&entity, "MyAlbumsList", &MY_ALBUMS)),
                    )
                    .child(
                        region("SharedWithMe", Role::Group, "Shared with me")
                            .child(TextBlock::new("Shared with me").style(TypeRamp::BodyStrong))
                            .child(self.list(&entity, "SharedAlbumsList", &SHARED_ALBUMS)),
                    ),
            );

        StackPanel::new()
            .spacing(12.0)
            .child(rich(
                "Intro",
                [
                    overview(),
                    vec![
                        t("Screen readers, such as "),
                        link(
                            "Narrator",
                            "https://support.microsoft.com/windows/complete-guide-to-narrator-e4397a0d-ef4f-b386-d8ae-c172f109bdb1",
                        ),
                        t(
                            " , convert text into spoken words to help blind or low vision users. Screen readers use the UI Automation (UIA) names of each control to report their name, role and content.",
                        ),
                    ],
                ],
            ))
            .child(heading(
                "AccessibleNamesHeading",
                "Accessible names",
                2,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "AccessibleNamesText",
                [
                    vec![
                        t("An "),
                        b("accessible name"),
                        t(" is a short, descriptive text string that a screen reader uses to describe a UI element."),
                        br(),
                    ],
                    vec![
                        t(
                            "Typically, the accessible name should be short and match the visual label of the control. Screen reader users will hear this name every time they navigate to that control.",
                        ),
                        br(),
                    ],
                    vec![
                        t(
                            "If the control's content can be converted to a string, an accessible name is automatically determined from the visible text. However, elements such as images or input fields need to have a custom accessible name.",
                        ),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Expose basic accessibility information#Accessible name",
                            "https://learn.microsoft.com/windows/apps/design/accessibility/basic-accessibility-information#accessible-name",
                        ),
                        t(" and "),
                        link(
                            "Expose basic accessibility information#Name from inner text",
                            "https://learn.microsoft.com/windows/apps/design/accessibility/basic-accessibility-information#name-from-inner-text",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(heading(
                "AutomaticNameHeading",
                "Getting an accessible name automatically",
                3,
                TypeRamp::BodyStrong,
                20.0,
            ))
            .child(rich(
                "AutomaticNameText",
                [vec![t(
                    "For most controls, XAML automatically sets an accessible name from the control's content (if the content is a string).",
                )]],
            ))
            .child(example(
                "NameFromContent",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderNameFromContent.txt"),
                name_from_content,
            ))
            .child(example(
                "NameFromHeader",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderNameFromHeader.txt"),
                name_from_header,
            ))
            .child(heading(
                "ManualNameHeading",
                "Setting an accessible name manually",
                3,
                TypeRamp::BodyStrong,
                20.0,
            ))
            .child(rich(
                "ManualNameText",
                [vec![t(
                    "Controls without stringable content will not get an accessible name automatically.",
                )]],
            ))
            .child(example(
                "NameOnListView",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderNameOnListView.txt"),
                name_on_list_view,
            ))
            .child(example(
                "NameOnImage",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderNameOnImage.txt"),
                name_on_image,
            ))
            .child(heading(
                "LabeledByHeading",
                "Using another control to provide an accessible name",
                3,
                TypeRamp::BodyStrong,
                20.0,
            ))
            .child(rich(
                "LabeledByText",
                [vec![
                    t(
                        "Controls with accessible names can be used as labels for other controls. They should be removed from the UIA tree (see ",
                    ),
                    b("Visual tree"),
                    t(" below), to avoid being redundant."),
                ]],
            ))
            .child(example(
                "LabeledBy",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderLabeledBy.txt"),
                labeled_by,
            ))
            .child(heading(
                "CommonPropertiesHeading",
                "Common accessibility properties",
                2,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "CommonPropertiesText",
                [
                    vec![
                        t("Besides accessible name, common accessibility properties include:"),
                        br(),
                        br(),
                        t("- Description and help text"),
                        br(),
                        t("- Position in set"),
                        br(),
                        t("- Headings and landmarks (see below)"),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Expose basic accessibility information",
                            "https://learn.microsoft.com/windows/apps/design/accessibility/basic-accessibility-information",
                        ),
                        t(" and "),
                        link(
                            "UWP XAML: Setting supplemental information on a control",
                            "https://learn.microsoft.com/accessibility-tools-docs/items/uwpxaml/control_fulldescription_describedby_helptext",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(example(
                "DescriptionHelpText",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderDescriptionHelpTextAdd.txt"),
                description,
            ))
            .child(example(
                "PositionInSet",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderPositionIndicatePositionElement.txt"),
                position_in_set,
            ))
            .child(heading(
                "VisualTreeHeading",
                "Visual tree",
                2,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "VisualTreeText",
                [
                    vec![
                        t("UIA exposes multiple views of the UI tree: Control, Content, and Raw."),
                        br(),
                    ],
                    vec![
                        t(
                            "Most accessibility tools use the \"Control\" or \"Content\" views, so you can effectively \"hide\" redundant or unhelpful controls from screen readers by putting them in the \"Raw\" view.",
                        ),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Expose basic accessibility information#Influencing the UI Automation tree views",
                            "https://learn.microsoft.com/windows/apps/design/accessibility/basic-accessibility-information#influencing-the-ui-automation-tree-views",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(example(
                "RemoveFromView",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderRemoveControlContentVisual.txt"),
                remove_from_view,
            ))
            .child(heading(
                "LandmarksAndHeadingsHeading",
                "Landmarks and headings",
                2,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "LandmarksAndHeadingsText",
                [
                    vec![
                        b("Landmarks and headings"),
                        t(
                            " indicate, or label, different sections of a user interface for screen readers and other Assistive Technologies (ATs), just like visible headings do for visual users. Marking up your content with landmarks and headings lets screen reader users skim content similarly to sighted users.",
                        ),
                        br(),
                    ],
                    vec![
                        t("See "),
                        link(
                            "Landmarks and headings",
                            "https://learn.microsoft.com/windows/apps/design/accessibility/landmarks-and-headings",
                        ),
                        t(" ."),
                    ],
                ],
            ))
            .child(heading(
                "LandmarksHeading",
                "Landmarks",
                3,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "LandmarksText",
                [vec![
                    b("Landmarks"),
                    t(
                        " typically identify big sections of your UI, like \"search\", \"main content\", or \"navigation.\" You can also add landmarks with custom names.",
                    ),
                ]],
            ))
            .child(example(
                "Landmarks",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderLandmarks.txt"),
                landmarks,
            ))
            .child(heading(
                "HeadingsHeading",
                "Headings",
                3,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "HeadingsText",
                [
                    vec![
                        b("Headings"),
                        t(
                            " typically identify smaller groups of content. They usually correspond to the \"visual\" headings in your UI \u{2014} the text that labels sections in your UI visually.",
                        ),
                        br(),
                    ],
                    vec![t(
                        "For example, all of the section headings on this page are accessible headings.",
                    )],
                ],
            ))
            .child(example(
                "Headings",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderHeadings.txt"),
                headings,
            ))
            .child(heading(
                "ControlGroupsHeading",
                "Associating smaller groups of controls",
                3,
                TypeRamp::Subtitle,
                20.0,
            ))
            .child(rich(
                "ControlGroupsText",
                [
                    vec![
                        t(
                            "You can also group controls together manually, even if the controls don't have a visible heading or landmark, by adding an accessible name to the parent container. When entering a region with a name or a landmark, Narrator will read it out as ",
                        ),
                        b("Context"),
                        t(". Narrator users can control their "),
                        b("Context level"),
                        t(" in Settings."),
                        br(),
                    ],
                    vec![t(
                        "This is helpful in complicated UI with many similar elements, where the grouping might be obvious to visual users, but not screen reader users.",
                    )],
                ],
            ))
            .child(example(
                "ControlGroups",
                sample_definition!("AccessibilityScreenReader/AccessibilityScreenReaderControlGroups.txt"),
                control_groups,
            ))
    }
}
