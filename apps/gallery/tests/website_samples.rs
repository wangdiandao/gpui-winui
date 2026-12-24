//! Usage samples of the documentation website.
//!
//! The website shows the text between `// sample: <Gallery page UniqueId>` and `// end`
//! verbatim. Each sample is a method of a view, so `self` is the state the application
//! owns; the samples only have to compile.

#![allow(dead_code)]

/// The application state the samples read and change.
struct Samples {
    accent_color: gpui_winui::theme::Color,
    articles: Vec<gpui::SharedString>,
    attendees: usize,
    bold: bool,
    breadcrumbs: Vec<gpui::SharedString>,
    checked_folders: Vec<gpui::SharedString>,
    confirm_delete: bool,
    contacts: Vec<gpui::SharedString>,
    current_photo: usize,
    current_step: usize,
    date: Option<gpui_winui::Date>,
    documents: Vec<gpui::SharedString>,
    downloaded: f64,
    find_text: gpui::SharedString,
    font_index: Option<usize>,
    list_enabled: bool,
    name: gpui::SharedString,
    notes: gpui::SharedString,
    notifications: bool,
    offline: bool,
    page: Option<gpui::SharedString>,
    page_index: usize,
    pane_open: bool,
    password: gpui::SharedString,
    photos: Vec<gpui::SharedString>,
    pinned: bool,
    popup_open: bool,
    quantity: f64,
    rating: Option<f64>,
    scroll: gpui_winui::ScrollViewHandle,
    selected_contacts: Vec<usize>,
    selected_file: Option<usize>,
    selected_photos: Vec<usize>,
    selected_tab: Option<usize>,
    size: usize,
    subscribed: bool,
    tip_open: bool,
    trip_dates: Vec<gpui_winui::Date>,
    view: usize,
    volume: f64,
    wake_time: Option<gpui_winui::Time>,
    zoomed_in: bool,
}

// Basic input.
impl Samples {
    fn button(&self) -> impl gpui::IntoElement {
        // sample: Button
        use gpui_winui::{Button, ButtonStyle};

        Button::new("save")
            .style(ButtonStyle::Accent)
            .content("Save")
            .on_click(|_, _, _| println!("Saved"))
        // end
    }

    fn drop_down_button(&self) -> impl gpui::IntoElement {
        // sample: DropDownButton
        use gpui_winui::{DropDownButton, MenuFlyout, MenuFlyoutItem};

        DropDownButton::new("email").content("Email").flyout(
            MenuFlyout::new("email-menu")
                .item(MenuFlyoutItem::new("Send").on_click(|_, _| println!("Send")))
                .item(MenuFlyoutItem::new("Reply").on_click(|_, _| println!("Reply"))),
        )
        // end
    }

    fn split_button(&self) -> impl gpui::IntoElement {
        // sample: SplitButton
        use gpui_winui::{MenuFlyout, MenuFlyoutItem, SplitButton};

        SplitButton::new("paste")
            .content("Paste")
            .on_click(|_, _| println!("Paste"))
            .flyout(MenuFlyout::new("paste-options").item(
                MenuFlyoutItem::new("Paste as text").on_click(|_, _| println!("Paste as text")),
            ))
        // end
    }

    fn toggle_split_button(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: ToggleSplitButton
        use gpui_winui::{MenuFlyout, MenuFlyoutItem, ToggleSplitButton};

        ToggleSplitButton::new("list")
            .content("Bulleted list")
            .checked(self.list_enabled)
            .on_checked_change(cx.processor(|this, checked, _, cx| {
                this.list_enabled = checked;
                cx.notify();
            }))
            .flyout(
                MenuFlyout::new("list-styles")
                    .item(MenuFlyoutItem::new("Disc").on_click(|_, _| println!("Disc")))
                    .item(MenuFlyoutItem::new("Circle").on_click(|_, _| println!("Circle"))),
            )
        // end
    }

    fn combo_box(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: ComboBox
        use gpui_winui::ComboBox;

        ComboBox::new("font")
            .header("Font")
            .placeholder("Pick a font")
            .items(["Arial", "Georgia", "Segoe UI"])
            .selected_index(self.font_index)
            .on_selection_change(cx.processor(|this, index, _, cx| {
                this.font_index = index;
                cx.notify();
            }))
        // end
    }

    fn hyperlink_button(&self) -> impl gpui::IntoElement {
        // sample: HyperlinkButton
        use gpui_winui::HyperlinkButton;

        HyperlinkButton::new("homepage")
            .content("Open the project page")
            .navigate_uri("https://github.com/wangdiandao/gpui-winui")
        // end
    }

    fn repeat_button(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: RepeatButton
        use std::time::Duration;

        use gpui_winui::RepeatButton;

        let view = cx.entity();
        RepeatButton::new("add-attendee")
            .content("Add attendee")
            .interval(Duration::from_millis(100))
            .on_click(move |_, cx| {
                view.update(cx, |this, cx| {
                    this.attendees += 1;
                    cx.notify();
                })
            })
        // end
    }

    fn toggle_button(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: ToggleButton
        use gpui_winui::{ToggleButton, ToggleState};

        ToggleButton::new("bold")
            .content("Bold")
            .checked(self.bold)
            .on_change(cx.processor(|this, state: ToggleState, _, cx| {
                this.bold = state.is_checked();
                cx.notify();
            }))
        // end
    }

    fn check_box(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: CheckBox
        use gpui_winui::{CheckBox, ToggleState};

        CheckBox::new("subscribe")
            .content("Subscribe to the newsletter")
            .checked(self.subscribed)
            .on_change(cx.processor(|this, state: ToggleState, _, cx| {
                this.subscribed = state.is_checked();
                cx.notify();
            }))
        // end
    }

    fn color_picker(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: ColorPicker
        use gpui_winui::{ColorPicker, ColorSpectrumShape};

        ColorPicker::new("accent-color")
            .color(self.accent_color)
            .color_spectrum_shape(ColorSpectrumShape::Ring)
            .alpha_enabled(true)
            .on_change(cx.processor(|this, color, _, cx| {
                this.accent_color = color;
                cx.notify();
            }))
        // end
    }

    fn radio_button(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: RadioButton
        use gpui::ParentElement;
        use gpui_winui::{RadioButton, StackPanel};

        let sizes = ["Small", "Medium", "Large"];
        StackPanel::new().children(sizes.into_iter().enumerate().map(|(index, size)| {
            RadioButton::new(size)
                .content(size)
                .checked(self.size == index)
                .position_in_set(index + 1, sizes.len())
                .on_change(cx.processor(move |this, _checked, _, cx| {
                    this.size = index;
                    cx.notify();
                }))
        }))
        // end
    }

    fn rating_control(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: RatingControl
        use gpui_winui::RatingControl;

        RatingControl::new("rating")
            .value(self.rating)
            .placeholder_value(Some(3.5))
            .caption("312 ratings")
            .accessibility_label("Your rating")
            .on_change(cx.processor(|this, value, _, cx| {
                this.rating = value;
                cx.notify();
            }))
        // end
    }

    fn slider(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: Slider
        use gpui::{Styled, px};
        use gpui_winui::Slider;

        Slider::new("volume")
            .header("Volume")
            .range(0.0, 100.0)
            .step_frequency(5.0)
            .value(self.volume)
            .w(px(240.0))
            .on_change(cx.processor(|this, value, _, cx| {
                this.volume = value;
                cx.notify();
            }))
        // end
    }

    fn toggle_switch(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: ToggleSwitch
        use gpui_winui::ToggleSwitch;

        ToggleSwitch::new("notifications")
            .header("Notifications")
            .on_content("Allowed")
            .off_content("Blocked")
            .is_on(self.notifications)
            .on_change(cx.processor(|this, is_on, _, cx| {
                this.notifications = is_on;
                cx.notify();
            }))
        // end
    }
}

// Text.
impl Samples {
    fn auto_suggest_box(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: AutoSuggestBox
        use gpui_winui::{AutoSuggestBox, QuerySubmitted, icons::glyphs};

        let view = cx.entity();
        let matches = self
            .articles
            .iter()
            .filter(|a| a.contains(&*self.find_text));
        AutoSuggestBox::new("search")
            .placeholder("Search articles")
            .query_icon(glyphs::SEARCH)
            .suggestions(matches.cloned())
            .on_text_changed(move |text, _reason, _, cx| {
                view.update(cx, |this, cx| {
                    this.find_text = text.clone();
                    cx.notify();
                })
            })
            .on_query_submitted(|query: &QuerySubmitted, _, _| println!("{}", query.query_text))
        // end
    }

    fn number_box(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: NumberBox
        use gpui_winui::{NumberBox, SpinButtonPlacement};

        NumberBox::new("quantity")
            .header("Quantity")
            .minimum(1.0)
            .maximum(99.0)
            .spin_button_placement(SpinButtonPlacement::Inline)
            .value(self.quantity)
            .on_value_changed(cx.processor(|this, value, _, cx| {
                this.quantity = value;
                cx.notify();
            }))
        // end
    }

    fn password_box(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: PasswordBox
        use gpui::SharedString;
        use gpui_winui::PasswordBox;

        PasswordBox::new("password")
            .header("Password")
            .placeholder("Enter your password")
            .on_password_changed(cx.listener(|this, password: &SharedString, _, cx| {
                this.password = password.clone();
                cx.notify();
            }))
        // end
    }

    fn rich_edit_box(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: RichEditBox
        use gpui::SharedString;
        use gpui_winui::RichEditBox;

        RichEditBox::new("notes")
            .header("Notes")
            .height(160.0)
            .text(self.notes.clone())
            .on_text_changed(cx.listener(|this, text: &SharedString, _, cx| {
                this.notes = text.clone();
                cx.notify();
            }))
        // end
    }

    fn rich_text_block(&self) -> impl gpui::IntoElement {
        // sample: RichTextBlock
        use gpui_winui::{Inline, Paragraph, RichTextBlock, Run};

        RichTextBlock::new("about")
            .paragraph(Paragraph::new([
                Inline::text("Text can be "),
                Run::new("bold").bold().into(),
                Inline::text(" or "),
                Run::new("italic").italic().into(),
                Inline::text("."),
            ]))
            .paragraph(Paragraph::new([Inline::hyperlink(
                "Read more",
                "https://github.com/wangdiandao/gpui-winui",
            )]))
        // end
    }

    fn text_block(&self) -> impl gpui::IntoElement {
        // sample: TextBlock
        use gpui::ParentElement;
        use gpui_winui::{StackPanel, TextBlock, TextTrimming, text::TypeRamp};

        StackPanel::new()
            .spacing(8.0)
            .child(TextBlock::new("Downloads").style(TypeRamp::Subtitle))
            .child(
                TextBlock::new("Files you save from the web appear here.")
                    .max_lines(1)
                    .trimming(TextTrimming::CharacterEllipsis),
            )
        // end
    }

    fn text_box(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: TextBox
        use gpui::SharedString;
        use gpui_winui::TextBox;

        TextBox::new("name")
            .header("Name")
            .placeholder("Enter your name")
            .text(self.name.clone())
            .on_text_changed(cx.listener(|this, text: &SharedString, _, cx| {
                this.name = text.clone();
                cx.notify();
            }))
        // end
    }
}

// Collections.
impl Samples {
    fn flip_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: FlipView
        use gpui::{IntoElement, Styled, px};
        use gpui_winui::{FlipView, TextBlock};

        let photos = self.photos.clone();
        FlipView::new("photos", photos.len(), move |index, _, _| {
            TextBlock::new(photos[index].clone()).into_any_element()
        })
        .w(px(400.0))
        .h(px(240.0))
        .selected_index(self.current_photo)
        .on_selection_changed(cx.processor(|this, index, _, cx| {
            this.current_photo = index;
            cx.notify();
        }))
        // end
    }

    fn grid_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: GridView
        use gpui::{IntoElement, ParentElement, Styled, div, px};
        use gpui_winui::{GridView, SelectionChangedEvent, SelectionMode};

        let photos = self.photos.clone();
        GridView::new("photos", photos.len(), move |index, _, _| {
            let tile = div().w(px(160.0)).h(px(100.0));
            tile.child(photos[index].clone()).into_any_element()
        })
        .h(px(320.0))
        .selection_mode(SelectionMode::Multiple)
        .selected(self.selected_photos.clone())
        .on_selection_changed(cx.listener(
            |this, event: &SelectionChangedEvent, _, cx| {
                this.selected_photos = event.selected.clone();
                cx.notify();
            },
        ))
        // end
    }

    fn items_repeater(&self) -> impl gpui::IntoElement {
        // sample: ItemsRepeater
        use gpui::IntoElement;
        use gpui_winui::{ItemsRepeater, Layout, TextBlock, UniformGridLayout};

        let photos = self.photos.clone();
        ItemsRepeater::new("photos", photos.len(), move |index, _, _| {
            TextBlock::new(photos[index].clone()).into_any_element()
        })
        .layout(Layout::UniformGrid(UniformGridLayout {
            min_item_width: 160.0,
            min_item_height: 100.0,
            min_column_spacing: 8.0,
            min_row_spacing: 8.0,
            ..Default::default()
        }))
        // end
    }

    fn items_view(&self) -> impl gpui::IntoElement {
        // sample: ItemsView
        use gpui::{IntoElement, Styled, px};
        use gpui_winui::{ItemsView, Layout, TextBlock, UniformGridLayout};

        let photos = self.photos.clone();
        ItemsView::new("photos", photos.len(), move |index, _, _| {
            TextBlock::new(photos[index].clone()).into_any_element()
        })
        .h(px(320.0))
        .layout(Layout::UniformGrid(UniformGridLayout {
            min_item_width: 160.0,
            min_item_height: 100.0,
            ..Default::default()
        }))
        .item_invoked_enabled(true)
        .on_item_invoked(|index, _, _| println!("Open photo {index}"))
        // end
    }

    fn list_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: ListView
        use gpui::{IntoElement, Styled, px};
        use gpui_winui::{ListView, SelectionChangedEvent, TextBlock};

        let contacts = self.contacts.clone();
        ListView::new("contacts", contacts.len(), move |index, _, _| {
            TextBlock::new(contacts[index].clone()).into_any_element()
        })
        .h(px(320.0))
        .selected(self.selected_contacts.clone())
        .on_selection_changed(cx.listener(
            |this, event: &SelectionChangedEvent, _, cx| {
                this.selected_contacts = event.selected.clone();
                cx.notify();
            },
        ))
        // end
    }

    fn table_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: TableView
        use gpui::{Styled, px};
        use gpui_winui::{GridLength, TableView, TableViewColumn};

        let files = [("Report.docx", "24 KB"), ("Photo.png", "1.8 MB")];
        let name = TableViewColumn::text("Name", move |row| files[row].0.into());
        let size = TableViewColumn::text("Size", move |row| files[row].1.into());
        TableView::new("files", [name.width(GridLength::Star(1.0)), size])
            .h(px(320.0))
            .items(0..files.len())
            .selected(self.selected_file)
            .on_selection_changed(cx.processor(|this, item, _, cx| {
                this.selected_file = item;
                cx.notify();
            }))
        // end
    }

    fn tree_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: TreeView
        use gpui::SharedString;
        use gpui_winui::{SelectionMode, TreeView, TreeViewNode};

        let documents = TreeViewNode::new("documents", "Documents")
            .expanded(true)
            .child(TreeViewNode::new("invoices", "Invoices"))
            .child(TreeViewNode::new("letters", "Letters"));
        TreeView::new("folders", [documents])
            .selection_mode(SelectionMode::Multiple)
            .selected(self.checked_folders.clone())
            .on_selection_changed(cx.listener(|this, keys: &[SharedString], _, cx| {
                this.checked_folders = keys.to_vec();
                cx.notify();
            }))
        // end
    }
}

// Date and time.
impl Samples {
    fn calendar_date_picker(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: CalendarDatePicker
        use gpui_winui::{CalendarDatePicker, Date};

        CalendarDatePicker::new("arrival")
            .header("Arrival date")
            .placeholder("Pick a date")
            .min_date(Date::today())
            .date(self.date)
            .on_date_changed(cx.processor(|this, date, _, cx| {
                this.date = date;
                cx.notify();
            }))
        // end
    }

    fn calendar_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: CalendarView
        use gpui_winui::{CalendarView, CalendarViewSelectionMode, Date, DayOfWeek};

        CalendarView::new("trip")
            .selection_mode(CalendarViewSelectionMode::Multiple)
            .first_day_of_week(DayOfWeek::Monday)
            .blackout(|date| date.day_of_week() == DayOfWeek::Sunday)
            .selected_dates(self.trip_dates.clone())
            .on_selected_dates_changed(cx.listener(|this, dates: &[Date], _, cx| {
                this.trip_dates = dates.to_vec();
                cx.notify();
            }))
        // end
    }

    fn date_picker(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: DatePicker
        use gpui_winui::{Date, DatePicker};

        DatePicker::new("birthday")
            .header("Birthday")
            .max_year(Date::today())
            .selected_date(self.date)
            .on_selected_date_changed(cx.processor(|this, date, _, cx| {
                this.date = date;
                cx.notify();
            }))
        // end
    }

    fn time_picker(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: TimePicker
        use gpui_winui::{ClockIdentifier, TimePicker};

        TimePicker::new("alarm")
            .header("Alarm")
            .clock_identifier(ClockIdentifier::TwentyFourHour)
            .minute_increment(15)
            .selected_time(self.wake_time)
            .on_selected_time_changed(cx.processor(|this, time, _, cx| {
                this.wake_time = time;
                cx.notify();
            }))
        // end
    }
}

// Dialogs and flyouts.
impl Samples {
    fn content_dialog(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: ContentDialog
        use gpui_winui::{ContentDialog, ContentDialogButton, ContentDialogResult};

        ContentDialog::new("delete-dialog")
            .open(self.confirm_delete)
            .title("Delete this file?")
            .content("You cannot undo this action.")
            .primary_button_text("Delete")
            .close_button_text("Cancel")
            .default_button(ContentDialogButton::Close)
            .on_result(cx.processor(|this, result, _, cx| {
                if result == ContentDialogResult::Primary {
                    println!("Deleted");
                }
                this.confirm_delete = false;
                cx.notify();
            }))
        // end
    }

    fn flyout(&self) -> impl gpui::IntoElement {
        // sample: Flyout
        use gpui_winui::{Button, Flyout, FlyoutPlacementMode, TextBlock};

        Flyout::new("empty-cart-flyout")
            .placement(FlyoutPlacementMode::Bottom)
            .target(|flyout, _, _| {
                let flyout = flyout.clone();
                Button::new("empty-cart")
                    .content("Empty cart")
                    .on_click(move |_, window, cx| flyout.show(window, cx))
            })
            .content(|_, _, _| TextBlock::new("All items will be removed."))
        // end
    }

    fn popup(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: Popup
        use gpui::ParentElement;
        use gpui_winui::{Popup, TextBlock};

        let view = cx.entity();
        Popup::new("details")
            .open(self.popup_open)
            .light_dismiss(true)
            .vertical_offset(8.0)
            .child(TextBlock::new("Last edited yesterday"))
            .on_closed(move |_, cx| {
                view.update(cx, |this, cx| {
                    this.popup_open = false;
                    cx.notify();
                })
            })
        // end
    }

    fn teaching_tip(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: TeachingTip
        use gpui_winui::{Button, TeachingTip};

        TeachingTip::new("save-tip")
            .target(Button::new("save").content("Save"))
            .title("Saving automatically")
            .subtitle("Your changes are saved as you go.")
            .open(self.tip_open)
            .on_closed(cx.processor(|this, _reason, _, cx| {
                this.tip_open = false;
                cx.notify();
            }))
        // end
    }
}

// Menus and toolbars.
impl Samples {
    fn app_bar_button(&self) -> impl gpui::IntoElement {
        // sample: AppBarButton
        use gpui_winui::{AppBarButton, KeyboardAccelerator, icons::glyphs};

        AppBarButton::new("save")
            .icon(glyphs::SAVE)
            .label("Save")
            .keyboard_accelerator(KeyboardAccelerator::control("S"))
            .on_click(|_, _| println!("Saved"))
        // end
    }

    fn app_bar_separator(&self) -> impl gpui::IntoElement {
        // sample: AppBarSeparator
        use gpui_winui::{AppBarButton, AppBarSeparator, CommandBar, icons::glyphs};

        CommandBar::new("editing")
            .primary(AppBarButton::new("undo").icon(glyphs::UNDO).label("Undo"))
            .primary(AppBarSeparator::new("separator"))
            .primary(AppBarButton::new("copy").icon(glyphs::COPY).label("Copy"))
        // end
    }

    fn app_bar_toggle_button(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: AppBarToggleButton
        use gpui_winui::{AppBarToggleButton, icons::glyphs};

        AppBarToggleButton::new("pin")
            .icon(glyphs::PIN)
            .label("Pin")
            .checked(self.pinned)
            .on_change(cx.processor(|this, checked, _, cx| {
                this.pinned = checked == Some(true);
                cx.notify();
            }))
        // end
    }

    fn command_bar(&self) -> impl gpui::IntoElement {
        // sample: CommandBar
        use gpui_winui::{AppBarButton, CommandBar, CommandBarDefaultLabelPosition, icons::glyphs};

        let add = AppBarButton::new("add").icon(glyphs::ADD).label("Add");
        let edit = AppBarButton::new("edit").icon(glyphs::EDIT).label("Edit");
        let settings = AppBarButton::new("settings").label("Settings");
        CommandBar::new("commands")
            .default_label_position(CommandBarDefaultLabelPosition::Right)
            .primary(add.on_click(|_, _| println!("Add")))
            .primary(edit.on_click(|_, _| println!("Edit")))
            .secondary(settings.on_click(|_, _| println!("Settings")))
        // end
    }

    fn command_bar_flyout(&self) -> impl gpui::IntoElement {
        // sample: CommandBarFlyout
        use gpui_winui::{AppBarButton, Button, CommandBarFlyout, FlyoutShowMode, icons::glyphs};

        let share = AppBarButton::new("share")
            .icon(glyphs::SHARE)
            .label("Share");
        let resize = AppBarButton::new("resize").label("Resize");
        CommandBarFlyout::new("photo-commands")
            .primary(share.on_click(|_, _| println!("Share")))
            .secondary(resize.on_click(|_, _| println!("Resize")))
            .target(|flyout, _, _| {
                let flyout = flyout.clone();
                Button::new("photo")
                    .content("Photo")
                    .on_click(move |_, window, cx| {
                        flyout.show(FlyoutShowMode::Transient, window, cx)
                    })
            })
        // end
    }

    fn menu_bar(&self) -> impl gpui::IntoElement {
        // sample: MenuBar
        use gpui_winui::{
            KeyboardAccelerator, MenuBar, MenuBarItem, MenuFlyoutItem, MenuFlyoutSeparator,
        };

        let open = MenuFlyoutItem::new("Open")
            .keyboard_accelerator(KeyboardAccelerator::control("O"))
            .on_click(|_, _| println!("Open"));
        let exit = MenuFlyoutItem::new("Exit").on_click(|_, cx| cx.quit());
        MenuBar::new("menu")
            .item(
                MenuBarItem::new("File")
                    .item(open)
                    .item(MenuFlyoutSeparator)
                    .item(exit),
            )
            .item(MenuBarItem::new("Help").item(MenuFlyoutItem::new("About")))
        // end
    }

    fn menu_flyout(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: MenuFlyout
        use gpui_winui::{MenuFlyout, MenuFlyoutItem, TextBlock, ToggleMenuFlyoutItem};

        MenuFlyout::new("file-menu")
            .context_target(TextBlock::new("Right-click this file"))
            .item(MenuFlyoutItem::new("Rename").on_click(|_, _| println!("Rename")))
            .item(
                ToggleMenuFlyoutItem::new("Keep offline")
                    .checked(self.offline)
                    .on_change(cx.processor(|this, checked, _, cx| {
                        this.offline = checked;
                        cx.notify();
                    })),
            )
        // end
    }

    fn swipe_control(&self) -> impl gpui::IntoElement {
        // sample: SwipeControl
        use gpui::{Styled, px};
        use gpui_winui::{
            AppBarIcon, SwipeControl, SwipeItem, SwipeItems, SwipeMode, icons::glyphs,
        };

        let delete = SwipeItem::new("Delete")
            .icon(|| AppBarIcon::Symbol(glyphs::DELETE))
            .on_invoked(|_, _| println!("Deleted"));
        SwipeControl::new("message")
            .w(px(320.0))
            .h(px(68.0))
            .content("Swipe left to delete")
            .right_items(SwipeItems::new(SwipeMode::Execute).item(delete))
        // end
    }

    fn standard_ui_command(&self) -> impl gpui::IntoElement {
        // sample: StandardUICommand
        use gpui::ParentElement;
        use gpui_winui::{
            AppBarButton, MenuFlyout, StackPanel, StandardUICommand, StandardUICommandKind,
            TextBlock,
        };

        // The kind supplies the label, icon, Delete key, and description.
        let delete = StandardUICommand::new(StandardUICommandKind::Delete)
            .on_execute_requested(|_parameter, _, _| println!("Deleted"));
        let menu = MenuFlyout::new("file-menu")
            .item(delete.menu_flyout_item())
            .context_target(TextBlock::new("Report.docx"));
        StackPanel::new()
            .child(AppBarButton::new("delete").command(&delete))
            .child(menu)
        // end
    }

    fn xaml_ui_command(&self) -> impl gpui::IntoElement {
        // sample: XamlUICommand
        use gpui_winui::{AppBarButton, KeyboardAccelerator, XamlUICommand, icons::glyphs};

        let export = XamlUICommand::new()
            .with_label("Export")
            .with_description("Export the document")
            .with_icon(glyphs::SHARE)
            .with_keyboard_accelerator(KeyboardAccelerator::control("E"))
            .on_execute_requested(|_parameter, _, _| println!("Exported"));
        AppBarButton::new("export").command(&export)
        // end
    }
}

// Navigation.
impl Samples {
    fn breadcrumb_bar(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: BreadcrumbBar
        use gpui_winui::BreadcrumbBar;

        BreadcrumbBar::new("path")
            .items(self.breadcrumbs.clone())
            .on_item_clicked(cx.processor(|this, index, _, cx| {
                this.breadcrumbs.truncate(index + 1);
                cx.notify();
            }))
        // end
    }

    fn navigation_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: NavigationView
        use gpui_winui::{
            NavigationView, NavigationViewItem, NavigationViewSelectionChanged, icons::glyphs,
        };

        NavigationView::new("navigation")
            .menu_items([
                NavigationViewItem::new("home", "Home").icon(glyphs::HOME),
                NavigationViewItem::new("mail", "Mail").icon(glyphs::MAIL),
            ])
            .selected(self.page.clone())
            .content("Page content")
            .on_selection_changed(cx.listener(
                |this, event: &NavigationViewSelectionChanged, _, cx| {
                    this.page = Some(event.selected_key.clone());
                    cx.notify();
                },
            ))
        // end
    }

    fn pivot(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: Pivot
        use gpui_winui::{Pivot, PivotItem};

        Pivot::new("mail")
            .title("Mail")
            .item(PivotItem::new("All").content("All messages"))
            .item(PivotItem::new("Unread").content("Unread messages"))
            .selected_index(self.view)
            .on_selection_changed(cx.processor(|this, index, _, cx| {
                this.view = index;
                cx.notify();
            }))
        // end
    }

    fn selector_bar(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: SelectorBar
        use gpui_winui::{SelectorBar, SelectorBarItem, icons::glyphs};

        SelectorBar::new("views")
            .item(SelectorBarItem::new("Recent").icon(glyphs::CLOCK))
            .item(SelectorBarItem::new("Shared").icon(glyphs::SHARE))
            .selected(Some(self.view))
            .on_selection_changed(cx.processor(|this, index, _, cx| {
                this.view = index;
                cx.notify();
            }))
        // end
    }

    fn tab_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: TabView
        use gpui_winui::{TabView, TabViewItem};

        let tabs = self.documents.iter();
        TabView::new("documents")
            .items(tabs.map(|name| TabViewItem::new(name.clone()).header(name.clone())))
            .add_tab_button_visible(false)
            .selected_index(self.selected_tab)
            .on_selection_changed(cx.processor(|this, index, _, cx| {
                this.selected_tab = Some(index);
                cx.notify();
            }))
            .on_tab_close_requested(cx.processor(|this, index, _, cx| {
                this.documents.remove(index);
                let (selected, left) = (this.selected_tab, this.documents.len());
                this.selected_tab = TabView::selected_index_after_removal(selected, index, left);
                cx.notify();
            }))
        // end
    }
}

// Scrolling.
impl Samples {
    fn annotated_scroll_bar(&self) -> impl gpui::IntoElement {
        // sample: AnnotatedScrollBar
        use gpui::{ParentElement, Styled, div, px};
        use gpui_winui::{
            AnnotatedScrollBar, AnnotatedScrollBarLabel, ScrollBarVisibility, ScrollView,
        };

        let years = [("2026", 0.0), ("2025", 1200.0), ("2024", 2400.0)];
        let photos = ScrollView::new("photos")
            .track_scroll(&self.scroll)
            .vertical_scroll_bar_visibility(ScrollBarVisibility::Hidden)
            .flex_1()
            .child(div().h(px(4000.0)));
        let bar = AnnotatedScrollBar::new("years", &self.scroll)
            .labels(years.map(|(year, offset)| AnnotatedScrollBarLabel::new(year, offset)));
        div().flex().h(px(400.0)).child(photos).child(bar)
        // end
    }

    fn pips_pager(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: PipsPager
        use gpui_winui::{PipsPager, PipsPagerButtonVisibility};

        PipsPager::new("steps")
            .number_of_pages(Some(5))
            .previous_button_visibility(PipsPagerButtonVisibility::Visible)
            .next_button_visibility(PipsPagerButtonVisibility::Visible)
            .selected_page_index(self.current_step)
            .on_selected_index_changed(cx.processor(|this, index, _, cx| {
                this.current_step = index;
                cx.notify();
            }))
        // end
    }

    fn pager_control(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: PagerControl
        use gpui_winui::{PagerControl, PagerControlDisplayMode};

        PagerControl::new("results")
            .display_mode(PagerControlDisplayMode::ButtonPanel)
            .number_of_pages(Some(20))
            .selected_page_index(self.page_index)
            .on_selected_index_changed(cx.processor(|this, index, _, cx| {
                this.page_index = index;
                cx.notify();
            }))
        // end
    }

    fn scroll_view(&self) -> impl gpui::IntoElement {
        // sample: ScrollView
        use gpui::{ParentElement, Styled, div, px};
        use gpui_winui::{Button, ScrollView, ScrollingAnimationMode};

        let scroll = self.scroll.clone();
        let article = ScrollView::new("article")
            .track_scroll(&self.scroll)
            .h(px(320.0))
            .child(div().h(px(2000.0)).child("Long content"));
        let to_top = Button::new("to-top").content("Back to top");
        div()
            .child(article)
            .child(to_top.on_click(move |_, window, cx| {
                scroll.scroll_to(0.0, 0.0, ScrollingAnimationMode::Auto, window, cx);
            }))
        // end
    }

    fn scroll_viewer(&self) -> impl gpui::IntoElement {
        // sample: ScrollViewer
        use gpui::{ParentElement, Styled, div, px};
        use gpui_winui::{ScrollBarVisibility, ScrollViewer};

        // `self.scroll` is a `ScrollViewHandle` kept by the view.
        ScrollViewer::new("article")
            .track_scroll(&self.scroll)
            .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
            .h(px(320.0))
            .child(div().h(px(2000.0)).child("Long content"))
        // end
    }

    fn semantic_zoom(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: SemanticZoom
        use gpui::{Styled, px};
        use gpui_winui::{SemanticZoom, TextBlock};

        SemanticZoom::new("contacts")
            .h(px(320.0))
            .zoomed_in_view(TextBlock::new("Every contact"))
            .zoomed_out_view(TextBlock::new("A to Z"))
            .is_zoomed_in_view_active(self.zoomed_in)
            .on_view_change(cx.processor(|this, zoomed_in, _, cx| {
                this.zoomed_in = zoomed_in;
                cx.notify();
            }))
        // end
    }
}

// Status and info.
impl Samples {
    fn info_badge(&self) -> impl gpui::IntoElement {
        // sample: InfoBadge
        use gpui_winui::{InfoBadge, InfoBadgeSeverity};

        InfoBadge::new("unread")
            .severity(InfoBadgeSeverity::Attention)
            .value(Some(5))
        // end
    }

    fn info_bar(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: InfoBar
        use gpui_winui::{InfoBar, InfoBarAction, InfoBarSeverity};

        let view = cx.entity();
        InfoBar::new("offline")
            .severity(InfoBarSeverity::Warning)
            .title("You are offline")
            .message("Changes are saved on this device.")
            .action(InfoBarAction::button("Retry", |_, _| println!("Retry")))
            .is_open(self.offline)
            .on_close(move |_, cx| {
                view.update(cx, |this, cx| {
                    this.offline = false;
                    cx.notify();
                })
            })
        // end
    }

    fn progress_bar(&self) -> impl gpui::IntoElement {
        // sample: ProgressBar
        use gpui::{Styled, px};
        use gpui_winui::ProgressBar;

        ProgressBar::new("download")
            .accessibility_label("Download progress")
            .value(self.downloaded)
            .w(px(240.0))
        // end
    }

    fn progress_ring(&self) -> impl gpui::IntoElement {
        // sample: ProgressRing
        use gpui::{Styled, px};
        use gpui_winui::ProgressRing;

        ProgressRing::new("loading")
            .accessibility_label("Loading")
            .active(self.downloaded < 100.0)
            .size(px(32.0))
        // end
    }

    fn tool_tip(&self) -> impl gpui::IntoElement {
        // sample: ToolTip
        use gpui_winui::{Button, ToolTip, ToolTipExt, ToolTipPlacement};

        Button::new("sync").content("Sync").tool_tip(
            "sync-tip",
            ToolTip::new("Last synced 5 minutes ago").placement(ToolTipPlacement::Bottom),
        )
        // end
    }
}

// Layout.
impl Samples {
    fn border(&self, cx: &gpui::App) -> impl gpui::IntoElement {
        // sample: Border
        use gpui::ParentElement;
        use gpui_winui::theme::{CornerRadius, Thickness, keys};
        use gpui_winui::{Border, TextBlock, active_theme};

        let theme = active_theme(cx);
        Border::new()
            .background(theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH))
            .border_brush(theme.brush(keys::CARD_STROKE_COLOR_DEFAULT_BRUSH))
            .border_thickness(Thickness::uniform(1.0))
            .corner_radius(CornerRadius::uniform(8.0))
            .padding(Thickness::uniform(16.0))
            .child(TextBlock::new("Card"))
        // end
    }

    fn canvas(&self) -> impl gpui::IntoElement {
        // sample: Canvas
        use gpui::{Styled, px};
        use gpui_winui::{Button, Canvas, CanvasItem, TextBlock};

        Canvas::new()
            .w(px(240.0))
            .h(px(120.0))
            .item(CanvasItem::new(16.0, 16.0, TextBlock::new("At 16, 16")))
            .item(CanvasItem::new(80.0, 64.0, Button::new("ok").content("OK")).z_index(1))
        // end
    }

    fn expander(&self) -> impl gpui::IntoElement {
        // sample: Expander
        use gpui::{Styled, px};
        use gpui_winui::{Expander, HorizontalAlignment};

        Expander::new("advanced")
            .header("Advanced settings")
            .content("Settings most people do not need.")
            .horizontal_content_alignment(HorizontalAlignment::Left)
            .w(px(320.0))
            .on_expanding(|_, _| println!("Opened"))
        // end
    }

    fn grid(&self) -> impl gpui::IntoElement {
        // sample: Grid
        use gpui::{Styled, px};
        use gpui_winui::{Button, Grid, GridItem, GridLength, TextBox};

        Grid::new("form")
            .w(px(400.0))
            .columns([GridLength::Star(1.0), GridLength::Auto])
            .rows([GridLength::Auto, GridLength::Auto])
            .column_spacing(8.0)
            .row_spacing(8.0)
            .item(GridItem::new(TextBox::new("to").placeholder("To")).column_span(2))
            .item(GridItem::new(TextBox::new("subject").placeholder("Subject")).row(1))
            .item(
                GridItem::new(Button::new("send").content("Send"))
                    .row(1)
                    .column(1),
            )
        // end
    }

    fn layout_panel(&self) -> impl gpui::IntoElement {
        // sample: LayoutPanel
        use gpui::ParentElement;
        use gpui_winui::theme::Thickness;
        use gpui_winui::{Button, Layout, LayoutPanel, Orientation, StackLayout};

        let layout = StackLayout {
            orientation: Orientation::Vertical,
            spacing: 8.0,
        };
        LayoutPanel::new("actions", Layout::Stack(layout))
            .padding(Thickness::uniform(12.0))
            .child(Button::new("copy").content("Copy"))
            .child(Button::new("move").content("Move"))
        // end
    }

    fn relative_panel(&self) -> impl gpui::IntoElement {
        // sample: RelativePanel
        use gpui::{Styled, px};
        use gpui_winui::{Button, Relation, RelativeItem, RelativePanel, TextBlock};

        let title = RelativeItem::new("title", TextBlock::new("Report"));
        let open = RelativeItem::new("open", Button::new("open").content("Open"));
        RelativePanel::new("header")
            .w(px(320.0))
            .item(title.relation(Relation::AlignLeftWithPanel))
            .item(
                open.relation(Relation::AlignRightWithPanel)
                    .relation(Relation::Below("title".into())),
            )
        // end
    }

    fn split_view(&self, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        // sample: SplitView
        use gpui::{Styled, px};
        use gpui_winui::{SplitView, SplitViewDisplayMode, TextBlock};

        SplitView::new("folders")
            .h(px(320.0))
            .display_mode(SplitViewDisplayMode::Overlay)
            .open_pane_length(240.0)
            .pane(TextBlock::new("Folders"))
            .content(TextBlock::new("Messages"))
            .pane_open(self.pane_open)
            .on_pane_open_change(cx.processor(|this, open, _, cx| {
                this.pane_open = open;
                cx.notify();
            }))
        // end
    }

    fn stack_panel(&self) -> impl gpui::IntoElement {
        // sample: StackPanel
        use gpui::ParentElement;
        use gpui_winui::{Button, Orientation, StackPanel};

        StackPanel::new()
            .orientation(Orientation::Horizontal)
            .spacing(8.0)
            .child(Button::new("yes").content("Yes"))
            .child(Button::new("no").content("No"))
        // end
    }

    fn variable_sized_wrap_grid(&self) -> impl gpui::IntoElement {
        // sample: VariableSizedWrapGrid
        use gpui_winui::{Button, Orientation, VariableSizedWrapGrid, WrapGridItem};

        let tile = |name: &'static str| WrapGridItem::new(Button::new(name).content(name));
        VariableSizedWrapGrid::new(88.0, 48.0)
            .orientation(Orientation::Horizontal)
            .maximum_rows_or_columns(3)
            .item(tile("Mail").column_span(2))
            .item(tile("Photos").row_span(2))
            .item(tile("Maps"))
            .item(tile("Music"))
        // end
    }

    fn viewbox(&self) -> impl gpui::IntoElement {
        // sample: Viewbox
        use gpui_winui::{Stretch, TextBlock, Viewbox};

        Viewbox::new(200.0, 80.0, |scale, _, _| {
            TextBlock::new("12:30").font_size(14.0 * scale.uniform())
        })
        .stretch(Stretch::Uniform)
        // end
    }

    fn wrap_panel(&self) -> impl gpui::IntoElement {
        // sample: WrapPanel
        use gpui::ParentElement;
        use gpui_winui::{Button, WrapPanel};

        let tags = ["Design", "Rust", "Windows", "Controls"];
        WrapPanel::new()
            .item_spacing(8.0)
            .line_spacing(8.0)
            .children(tags.map(|tag| Button::new(tag).content(tag)))
        // end
    }
}

// Media.
impl Samples {
    fn image(&self) -> impl gpui::IntoElement {
        // sample: Image
        use std::path::Path;

        use gpui::{Styled, px};
        use gpui_winui::{Image, Stretch};

        Image::new(Path::new("images/lake.jpg"))
            .w(px(320.0))
            .h(px(180.0))
            .stretch(Stretch::UniformToFill)
        // end
    }

    fn person_picture(&self) -> impl gpui::IntoElement {
        // sample: PersonPicture
        use gpui_winui::PersonPicture;

        PersonPicture::new("author")
            .display_name("Jane Doe")
            .size(48.0)
        // end
    }
}

// Styles.
impl Samples {
    fn acrylic(&self, cx: &gpui::App) -> impl gpui::IntoElement {
        // sample: Acrylic
        use gpui::ParentElement;
        use gpui_winui::theme::{Thickness, keys};
        use gpui_winui::{Border, TextBlock, active_theme};

        let theme = active_theme(cx);
        Border::new()
            .background(theme.brush(keys::ACRYLIC_IN_APP_FILL_COLOR_DEFAULT_BRUSH))
            .corner_radius(theme.corner_radius(keys::OVERLAY_CORNER_RADIUS))
            .padding(Thickness::uniform(16.0))
            .child(TextBlock::new("Now playing"))
        // end
    }

    fn animated_icon(&self) -> impl gpui::IntoElement {
        // sample: AnimatedIcon
        use gpui_winui::{AnimatedIcon, AnimatedVisualSource, icons::glyphs};

        AnimatedIcon::new("pane-chevron")
            .source(AnimatedVisualSource::ChevronRightDownSmall)
            .fallback(glyphs::CHEVRON_DOWN)
            .state(if self.pane_open {
                "NormalOn"
            } else {
                "NormalOff"
            })
        // end
    }

    fn compact_sizing(&self) -> impl gpui::IntoElement {
        // sample: CompactSizing
        use gpui::ParentElement;
        use gpui_winui::{StackPanel, TextBox, ThemeScope, theme::Density};

        // `gpui_winui::set_density(Density::Compact, cx)` does this for the whole app.
        let form = StackPanel::new()
            .spacing(8.0)
            .child(TextBox::new("first-name").header("First name"))
            .child(TextBox::new("last-name").header("Last name"));
        ThemeScope::new(form).density(Density::Compact)
        // end
    }

    fn icon_element(&self) -> impl gpui::IntoElement {
        // sample: IconElement
        use gpui::ParentElement;
        use gpui_winui::{FontIcon, StackPanel, Symbol, SymbolIcon, icons::glyphs};

        StackPanel::new()
            .horizontal()
            .spacing(12.0)
            .child(SymbolIcon::new(Symbol::Accept))
            .child(FontIcon::new(glyphs::SETTINGS).font_size(24.0))
        // end
    }

    fn line(&self, cx: &gpui::App) -> impl gpui::IntoElement {
        // sample: Line
        use gpui_winui::{Shape, active_theme, theme::keys};

        Shape::line(0.0, 0.0, 200.0, 40.0)
            .stroke(active_theme(cx).brush(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH))
            .stroke_thickness(2.0)
        // end
    }

    fn radial_gradient_brush(&self) -> impl gpui::IntoElement {
        // sample: RadialGradientBrush
        use gpui::{Styled, px};
        use gpui_winui::{GradientStop, RadialGradientBrush, theme::Color};

        let stop = |argb, offset| GradientStop {
            color: Color::from_argb(argb),
            offset,
        };
        RadialGradientBrush {
            gradient_stops: vec![stop(0xFFFFFF00, 0.0), stop(0xFF0000FF, 1.0)],
            ..Default::default()
        }
        .fill("sun")
        .size(px(200.0))
        // end
    }

    fn shape(&self, cx: &gpui::App) -> impl gpui::IntoElement {
        // sample: Shape
        use gpui::{Styled, px};
        use gpui_winui::{Shape, active_theme, theme::keys};

        let theme = active_theme(cx);
        Shape::rectangle()
            .w(px(120.0))
            .h(px(80.0))
            .radius(8.0, 8.0)
            .fill(theme.brush(keys::ACCENT_FILL_COLOR_DEFAULT_BRUSH))
            .stroke(theme.brush(keys::TEXT_FILL_COLOR_PRIMARY_BRUSH))
            .stroke_thickness(2.0)
        // end
    }

    fn system_backdrop_element(&self) -> impl gpui::IntoElement {
        // sample: SystemBackdropElement
        use gpui::{Styled, px};
        use gpui_winui::{SystemBackdrop, SystemBackdropElement, theme::CornerRadius};

        SystemBackdropElement::new(SystemBackdrop::DesktopAcrylic)
            .corner_radius(CornerRadius::uniform(8.0))
            .w(px(240.0))
            .h(px(120.0))
        // end
    }

    fn system_backdrops(window: &mut gpui::Window, cx: &mut gpui::App) {
        // sample: SystemBackdrops
        use gpui_winui::{SystemBackdrop, WinUiRoot};

        // Pass the first backdrop to `WinUiRoot::open_window`, then change it at any time.
        let backdrop = if SystemBackdrop::MicaAlt.is_supported() {
            SystemBackdrop::MicaAlt
        } else {
            SystemBackdrop::None
        };
        WinUiRoot::set_backdrop(backdrop, window, cx);
        // end
    }

    fn theme_shadow(&self, cx: &gpui::App) -> impl gpui::IntoElement {
        // sample: ThemeShadow
        use gpui::{ParentElement, Styled, canvas, div, px};
        use gpui_winui::theme::{CornerRadius, keys};
        use gpui_winui::{Border, active_theme, shadow::paint_theme_shadow};

        let theme = active_theme(cx);
        let (variant, radius) = (theme.variant(), CornerRadius::uniform(8.0));
        let shadow = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| paint_theme_shadow(bounds, radius, 32.0, variant, window),
        );
        let card = Border::new()
            .background(theme.brush(keys::CARD_BACKGROUND_FILL_COLOR_DEFAULT_BRUSH))
            .corner_radius(radius);
        // The shadow is painted first, so that the card covers it.
        let area = div().relative().size(px(160.0));
        area.child(shadow.absolute().size_full())
            .child(card.size_full())
        // end
    }
}

// Windowing.
impl Samples {
    fn app_window_title_bar(&self) -> impl gpui::IntoElement {
        // sample: AppWindowTitleBar
        use gpui_winui::{AppWindowTitleBar, TitleBarColors, TitleBarTheme, theme::Color};

        // For windows opened with `TitlebarOptions { appears_transparent: true, .. }`.
        AppWindowTitleBar::new("system-title-bar", "Photos")
            .preferred_theme(TitleBarTheme::UseDefaultAppMode)
            .colors(TitleBarColors {
                background: Some(Color::from_argb(0xFF20_4060)),
                foreground: Some(Color::from_argb(0xFFFF_FFFF)),
                ..Default::default()
            })
        // end
    }

    fn title_bar(&self) -> impl gpui::IntoElement {
        // sample: TitleBar
        use gpui_winui::{AutoSuggestBox, TitleBar};

        // For windows opened with `TitlebarOptions { appears_transparent: true, .. }`.
        TitleBar::new("title-bar")
            .window_title_bar(true)
            .title("Photos")
            .subtitle("Preview")
            .content(AutoSuggestBox::new("search").placeholder("Search"))
            .back_button_visible(true)
            .on_back_requested(|_, _| println!("Back"))
        // end
    }
}

#[test]
fn samples_compile() {}
