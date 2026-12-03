use std::sync::{Arc, LazyLock};

macro_rules! define_winui_strings {
    (
        $(
            #[doc = $doc:literal]
            $field:ident => $default:literal,
        )*
    ) => {
        /// Pure-value table of built-in WinUI 3 control labels and accessibility strings.
        ///
        /// Uses shared [`Arc<str>`] storage (matching [`crate::FontFamilies`]) so cloning
        /// and scoping strings across subtrees does not allocate on the heap.
        ///
        /// All fields default to English Windows 11 control strings. Applications may override
        /// them globally or per subtree via `ThemeScope::strings`; explicit per-component label
        /// setters always take precedence.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct WinUiStrings {
            $(
                #[doc = $doc]
                pub $field: Arc<str>,
            )*
            /// Full month names from January (`0`) through December (`11`).
            pub month_names: Arc<[Arc<str>; 12]>,
            /// Short month abbreviations from `"Jan"` (`0`) through `"Dec"` (`11`).
            pub month_short_names: Arc<[Arc<str>; 12]>,
            /// Short weekday abbreviations starting Sunday (`"Su"`..=`"Sa"`).
            pub weekday_short_names: Arc<[Arc<str>; 7]>,
        }

        impl WinUiStrings {
            $(
                #[doc = concat!("Sets [`Self::", stringify!($field), "`].")]
                pub fn $field(mut self, value: impl Into<Arc<str>>) -> Self {
                    self.$field = value.into();
                    self
                }
            )*

            /// Sets [`Self::month_names`] (January through December).
            pub fn month_names(mut self, names: [impl Into<Arc<str>>; 12]) -> Self {
                self.month_names = Arc::new(names.map(Into::into));
                self
            }

            /// Sets [`Self::month_short_names`] (January through December abbreviations).
            pub fn month_short_names(mut self, names: [impl Into<Arc<str>>; 12]) -> Self {
                self.month_short_names = Arc::new(names.map(Into::into));
                self
            }

            /// Sets [`Self::weekday_short_names`] (Sunday through Saturday abbreviations).
            pub fn weekday_short_names(mut self, names: [impl Into<Arc<str>>; 7]) -> Self {
                self.weekday_short_names = Arc::new(names.map(Into::into));
                self
            }
        }

        impl Default for WinUiStrings {
            fn default() -> Self {
                static DEFAULT: LazyLock<WinUiStrings> = LazyLock::new(|| WinUiStrings {
                    $(
                        $field: Arc::from($default),
                    )*
                    month_names: Arc::new([
                        Arc::from("January"),
                        Arc::from("February"),
                        Arc::from("March"),
                        Arc::from("April"),
                        Arc::from("May"),
                        Arc::from("June"),
                        Arc::from("July"),
                        Arc::from("August"),
                        Arc::from("September"),
                        Arc::from("October"),
                        Arc::from("November"),
                        Arc::from("December"),
                    ]),
                    month_short_names: Arc::new([
                        Arc::from("Jan"),
                        Arc::from("Feb"),
                        Arc::from("Mar"),
                        Arc::from("Apr"),
                        Arc::from("May"),
                        Arc::from("Jun"),
                        Arc::from("Jul"),
                        Arc::from("Aug"),
                        Arc::from("Sep"),
                        Arc::from("Oct"),
                        Arc::from("Nov"),
                        Arc::from("Dec"),
                    ]),
                    weekday_short_names: Arc::new([
                        Arc::from("Su"),
                        Arc::from("Mo"),
                        Arc::from("Tu"),
                        Arc::from("We"),
                        Arc::from("Th"),
                        Arc::from("Fr"),
                        Arc::from("Sa"),
                    ]),
                });
                DEFAULT.clone()
            }
        }

        #[cfg(feature = "serde")]
        impl serde::Serialize for WinUiStrings {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                #[derive(serde::Serialize)]
                #[serde(rename = "WinUiStrings")]
                struct SerializedStrings<'a> {
                    $(
                        $field: &'a str,
                    )*
                    month_names: [&'a str; 12],
                    month_short_names: [&'a str; 12],
                    weekday_short_names: [&'a str; 7],
                }

                SerializedStrings {
                    $(
                        $field: self.$field.as_ref(),
                    )*
                    month_names: std::array::from_fn(|i| self.month_names[i].as_ref()),
                    month_short_names: std::array::from_fn(|i| self.month_short_names[i].as_ref()),
                    weekday_short_names: std::array::from_fn(|i| {
                        self.weekday_short_names[i].as_ref()
                    }),
                }
                .serialize(serializer)
            }
        }

        #[cfg(feature = "serde")]
        impl<'de> serde::Deserialize<'de> for WinUiStrings {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                #[derive(Default, serde::Deserialize)]
                #[serde(rename = "WinUiStrings", default)]
                struct SerializedStrings {
                    $(
                        $field: Option<String>,
                    )*
                    month_names: Option<[String; 12]>,
                    month_short_names: Option<[String; 12]>,
                    weekday_short_names: Option<[String; 7]>,
                }

                let raw = SerializedStrings::deserialize(deserializer)?;
                let d = Self::default();
                Ok(Self {
                    $(
                        $field: raw.$field.map(Into::into).unwrap_or(d.$field),
                    )*
                    month_names: raw
                        .month_names
                        .map(|names| Arc::new(names.map(Into::into)))
                        .unwrap_or(d.month_names),
                    month_short_names: raw
                        .month_short_names
                        .map(|names| Arc::new(names.map(Into::into)))
                        .unwrap_or(d.month_short_names),
                    weekday_short_names: raw
                        .weekday_short_names
                        .map(|names| Arc::new(names.map(Into::into)))
                        .unwrap_or(d.weekday_short_names),
                })
            }
        }
    };
}

define_winui_strings! {
    /// Back navigation button label (defaults to `"Back"`, e.g. `TitleBar`, `NavigationView`).
    back => "Back",
    /// Generic close label (defaults to `"Close"`, e.g. `ContentDialog`, `TeachingTip`, caption button, `StandardUICommand`).
    close => "Close",
    /// Generic cancel label (defaults to `"Cancel"`, e.g. `ContentDialog`).
    cancel => "Cancel",
    /// Generic confirmation label (defaults to `"OK"`, e.g. `ContentDialog`, pickers).
    confirm => "OK",
    /// Generic dismiss label (defaults to `"Dismiss"`).
    dismiss => "Dismiss",
    /// Accessible label for dismissing an `InfoBar` (defaults to `"Dismiss notification"`).
    dismiss_infobar => "Dismiss notification",
    /// Accessible label for clearing a text input (defaults to `"Clear"`, e.g. `TextBox`, `AutoSuggestBox`).
    clear => "Clear",
    /// Default accessible label for a `PasswordBox` (defaults to `"Password"`).
    password => "Password",
    /// Accessible label for revealing a `PasswordBox` (defaults to `"Show password"`).
    show_password => "Show password",
    /// Accessible label for hiding a `PasswordBox` (defaults to `"Hide password"`).
    hide_password => "Hide password",
    /// Accessible label for hold-to-peek password reveal button (defaults to `"Reveal password"`).
    reveal_password => "Reveal password",
    /// Accessible label for opening the `NavigationView` pane (defaults to `"Open navigation"`).
    open_navigation => "Open navigation",
    /// Accessible label for closing the `NavigationView` pane (defaults to `"Close navigation"`).
    close_navigation => "Close navigation",
    /// Default navigation landmark label (defaults to `"Navigation"`).
    navigation => "Navigation",
    /// Built-in `NavigationView` settings item label (defaults to `"Settings"`).
    settings => "Settings",
    /// Default search box placeholder / accessible label (defaults to `"Search"`).
    search => "Search",
    /// Empty-state message for `AutoSuggestBox` and search results (defaults to `"No results found"`).
    no_results => "No results found",
    /// Accessible label for opening a dropdown (`ComboBox`, `DropDownButton`) (defaults to `"Open options"`).
    open_options => "Open options",
    /// Accessible label for closing a dropdown (defaults to `"Close options"`).
    close_options => "Close options",
    /// Accessible label for overflow triggers (`CommandBar`, `MenuBar`) (defaults to `"More actions"`).
    more_actions => "More actions",
    /// Accessible label for expanding an `Expander` or `SettingsExpander` (defaults to `"Expand"`).
    expand => "Expand",
    /// Accessible label for collapsing an `Expander` or `SettingsExpander` (defaults to `"Collapse"`).
    collapse => "Collapse",
    /// Accessible label for `NumberBox` increment button (defaults to `"Increase"`).
    increment => "Increase",
    /// Accessible label for `NumberBox` decrement button (defaults to `"Decrease"`).
    decrement => "Decrease",
    /// Accessible label for window minimize caption button (defaults to `"Minimize"`).
    minimize => "Minimize",
    /// Accessible label for window maximize caption button (defaults to `"Maximize"`).
    maximize => "Maximize",
    /// Accessible label for window restore caption button (defaults to `"Restore"`).
    restore => "Restore",
    /// Accessible label for `PipsPager` / `FlipView` previous button (defaults to `"Previous page"`).
    previous_page => "Previous page",
    /// Accessible label for `PipsPager` / `FlipView` next button (defaults to `"Next page"`).
    next_page => "Next page",
    /// Accessible label for `DatePicker` / `CalendarDatePicker` trigger (defaults to `"Pick a date"`).
    select_date => "Pick a date",
    /// Accessible label for `TimePicker` trigger (defaults to `"Pick a time"`).
    select_time => "Pick a time",
    /// Accessible label for `ColorPicker` (defaults to `"Select color"`).
    select_color => "Select color",
    /// Accessible label for `RefreshContainer` and `StandardUICommandKind::Refresh` (defaults to `"Refresh"`).
    refresh => "Refresh",
    /// Status message while `RefreshContainer` is refreshing (defaults to `"Refreshing..."`).
    refreshing => "Refreshing...",
    /// Prompt text while pulling a `RefreshContainer` (defaults to `"Pull to refresh"`).
    pull_to_refresh => "Pull to refresh",
    /// Prompt text once pull threshold is reached in `RefreshContainer` (defaults to `"Release to refresh"`).
    release_to_refresh => "Release to refresh",
    /// Accessible label for `BreadcrumbBar` landmark (defaults to `"Breadcrumb"`).
    breadcrumb => "Breadcrumb",
    /// Accessible label for `BreadcrumbBar` overflow ellipsis button (defaults to `"More breadcrumbs"`).
    more_breadcrumbs => "More breadcrumbs",
    /// Default on-state label for `ToggleSwitch` (defaults to `"On"`).
    toggle_on => "On",
    /// Default off-state label for `ToggleSwitch` (defaults to `"Off"`).
    toggle_off => "Off",
    /// Accessible label for `TabView` add-tab button (defaults to `"Add new tab"`).
    add_tab => "Add new tab",
    /// Accessible label for `TabViewItem` close button (defaults to `"Close tab"`).
    close_tab => "Close tab",
    /// Default accessible label for `RatingControl` (defaults to `"Rating"`).
    rating => "Rating",
    /// Default accessible label for `InfoBar` (defaults to `"Notification"`).
    notification => "Notification",
    /// Default accessible label for `PersonPicture` (defaults to `"Person picture"`).
    person_picture => "Person picture",
    /// Placeholder / column label for month selection in `DatePicker` (defaults to `"Month"`).
    month => "Month",
    /// Placeholder / column label for day selection in `DatePicker` (defaults to `"Day"`).
    day => "Day",
    /// Placeholder / column label for year selection in `DatePicker` (defaults to `"Year"`).
    year => "Year",
    /// Placeholder / column label for hour selection in `TimePicker` (defaults to `"Hour"`).
    hour => "Hour",
    /// Placeholder / column label for minute selection in `TimePicker` (defaults to `"Minute"`).
    minute => "Minute",
    /// Ante meridiem period label in 12-hour `TimePicker` (defaults to `"AM"`).
    am => "AM",
    /// Post meridiem period label in 12-hour `TimePicker` (defaults to `"PM"`).
    pm => "PM",
    /// Accessible label for `CalendarView` previous-month button (defaults to `"Previous month"`).
    previous_month => "Previous month",
    /// Accessible label for `CalendarView` next-month button (defaults to `"Next month"`).
    next_month => "Next month",
    /// Label for jumping to today's date in `CalendarView` (defaults to `"Today"`).
    today => "Today",
    /// `StandardUICommandKind::Cut` label (defaults to `"Cut"`).
    cut => "Cut",
    /// `StandardUICommandKind::Copy` label (defaults to `"Copy"`).
    copy => "Copy",
    /// `StandardUICommandKind::Paste` label (defaults to `"Paste"`).
    paste => "Paste",
    /// `StandardUICommandKind::Delete` label (defaults to `"Delete"`).
    delete => "Delete",
    /// `StandardUICommandKind::Save` label (defaults to `"Save"`).
    save => "Save",
    /// `StandardUICommandKind::Undo` label (defaults to `"Undo"`).
    undo => "Undo",
    /// `StandardUICommandKind::Redo` label (defaults to `"Redo"`).
    redo => "Redo",
    /// `StandardUICommandKind::SelectAll` label (defaults to `"Select all"`).
    select_all => "Select all",
    /// `StandardUICommandKind::Share` label (defaults to `"Share"`).
    share => "Share",
    /// `StandardUICommandKind::Play` label (defaults to `"Play"`).
    play => "Play",
    /// `StandardUICommandKind::Pause` label (defaults to `"Pause"`).
    pause => "Pause",
    /// `StandardUICommandKind::Stop` label (defaults to `"Stop"`).
    stop => "Stop",
    /// `StandardUICommandKind::Forward` label (defaults to `"Forward"`).
    forward => "Forward",
    /// `StandardUICommandKind::Backward` label (defaults to `"Backward"`).
    backward => "Backward",
    /// `StandardUICommandKind::Find` label (defaults to `"Find"`).
    find => "Find",
    /// `StandardUICommandKind::Open` label (defaults to `"Open"`).
    open => "Open",
    /// `StandardUICommandKind::Print` label (defaults to `"Print"`).
    print => "Print",
}
