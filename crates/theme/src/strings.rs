use std::sync::{Arc, LazyLock};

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
    /// Back navigation button label (defaults to `"Back"`, e.g. `TitleBar`, `NavigationView`).
    pub back: Arc<str>,
    /// Generic close label (defaults to `"Close"`, e.g. `ContentDialog`, `TeachingTip`, caption button).
    pub close: Arc<str>,
    /// Generic cancel label (defaults to `"Cancel"`, e.g. `ContentDialog`).
    pub cancel: Arc<str>,
    /// Generic confirmation label (defaults to `"OK"`, e.g. `ContentDialog`, pickers).
    pub confirm: Arc<str>,
    /// Generic dismiss label (defaults to `"Dismiss"`).
    pub dismiss: Arc<str>,
    /// Accessible label for dismissing an `InfoBar` (defaults to `"Dismiss notification"`).
    pub dismiss_infobar: Arc<str>,
    /// Accessible label for clearing a text input (defaults to `"Clear"`, e.g. `TextBox`, `AutoSuggestBox`).
    pub clear: Arc<str>,
    /// Accessible label for revealing a `PasswordBox` (defaults to `"Show password"`).
    pub show_password: Arc<str>,
    /// Accessible label for hiding a `PasswordBox` (defaults to `"Hide password"`).
    pub hide_password: Arc<str>,
    /// Accessible label for opening the `NavigationView` pane (defaults to `"Open navigation"`).
    pub open_navigation: Arc<str>,
    /// Accessible label for closing the `NavigationView` pane (defaults to `"Close navigation"`).
    pub close_navigation: Arc<str>,
    /// Default navigation landmark label (defaults to `"Navigation"`).
    pub navigation: Arc<str>,
    /// Built-in `NavigationView` settings item label (defaults to `"Settings"`).
    pub settings: Arc<str>,
    /// Default search box placeholder / accessible label (defaults to `"Search"`).
    pub search: Arc<str>,
    /// Empty-state message for `AutoSuggestBox` and search results (defaults to `"No results found"`).
    pub no_results: Arc<str>,
    /// Accessible label for opening a dropdown (`ComboBox`, `DropDownButton`) (defaults to `"Open options"`).
    pub open_options: Arc<str>,
    /// Accessible label for closing a dropdown (defaults to `"Close options"`).
    pub close_options: Arc<str>,
    /// Accessible label for overflow triggers (`CommandBar`, `MenuBar`) (defaults to `"More actions"`).
    pub more_actions: Arc<str>,
    /// Accessible label for expanding an `Expander` or `SettingsExpander` (defaults to `"Expand"`).
    pub expand: Arc<str>,
    /// Accessible label for collapsing an `Expander` or `SettingsExpander` (defaults to `"Collapse"`).
    pub collapse: Arc<str>,
    /// Accessible label for `NumberBox` increment button (defaults to `"Increase"`).
    pub increment: Arc<str>,
    /// Accessible label for `NumberBox` decrement button (defaults to `"Decrease"`).
    pub decrement: Arc<str>,
    /// Accessible label for window minimize caption button (defaults to `"Minimize"`).
    pub minimize: Arc<str>,
    /// Accessible label for window maximize caption button (defaults to `"Maximize"`).
    pub maximize: Arc<str>,
    /// Accessible label for window restore caption button (defaults to `"Restore"`).
    pub restore: Arc<str>,
    /// Accessible label for `PipsPager` / `FlipView` previous button (defaults to `"Previous page"`).
    pub previous_page: Arc<str>,
    /// Accessible label for `PipsPager` / `FlipView` next button (defaults to `"Next page"`).
    pub next_page: Arc<str>,
    /// Accessible label for `DatePicker` / `CalendarDatePicker` trigger (defaults to `"Pick a date"`).
    pub select_date: Arc<str>,
    /// Accessible label for `TimePicker` trigger (defaults to `"Pick a time"`).
    pub select_time: Arc<str>,
    /// Accessible label for `ColorPicker` (defaults to `"Select color"`).
    pub select_color: Arc<str>,
    /// Accessible label for `RefreshContainer` (defaults to `"Refresh"`).
    pub refresh: Arc<str>,
    /// Accessible label for `BreadcrumbBar` landmark (defaults to `"Breadcrumb"`).
    pub breadcrumb: Arc<str>,
    /// Accessible label for `BreadcrumbBar` overflow ellipsis button (defaults to `"More breadcrumbs"`).
    pub more_breadcrumbs: Arc<str>,
}

impl WinUiStrings {
    /// Sets [`Self::back`].
    pub fn back(mut self, value: impl Into<Arc<str>>) -> Self {
        self.back = value.into();
        self
    }

    /// Sets [`Self::close`].
    pub fn close(mut self, value: impl Into<Arc<str>>) -> Self {
        self.close = value.into();
        self
    }

    /// Sets [`Self::cancel`].
    pub fn cancel(mut self, value: impl Into<Arc<str>>) -> Self {
        self.cancel = value.into();
        self
    }

    /// Sets [`Self::confirm`].
    pub fn confirm(mut self, value: impl Into<Arc<str>>) -> Self {
        self.confirm = value.into();
        self
    }

    /// Sets [`Self::dismiss`].
    pub fn dismiss(mut self, value: impl Into<Arc<str>>) -> Self {
        self.dismiss = value.into();
        self
    }

    /// Sets [`Self::dismiss_infobar`].
    pub fn dismiss_infobar(mut self, value: impl Into<Arc<str>>) -> Self {
        self.dismiss_infobar = value.into();
        self
    }

    /// Sets [`Self::clear`].
    pub fn clear(mut self, value: impl Into<Arc<str>>) -> Self {
        self.clear = value.into();
        self
    }

    /// Sets [`Self::show_password`].
    pub fn show_password(mut self, value: impl Into<Arc<str>>) -> Self {
        self.show_password = value.into();
        self
    }

    /// Sets [`Self::hide_password`].
    pub fn hide_password(mut self, value: impl Into<Arc<str>>) -> Self {
        self.hide_password = value.into();
        self
    }

    /// Sets [`Self::open_navigation`].
    pub fn open_navigation(mut self, value: impl Into<Arc<str>>) -> Self {
        self.open_navigation = value.into();
        self
    }

    /// Sets [`Self::close_navigation`].
    pub fn close_navigation(mut self, value: impl Into<Arc<str>>) -> Self {
        self.close_navigation = value.into();
        self
    }

    /// Sets [`Self::navigation`].
    pub fn navigation(mut self, value: impl Into<Arc<str>>) -> Self {
        self.navigation = value.into();
        self
    }

    /// Sets [`Self::settings`].
    pub fn settings(mut self, value: impl Into<Arc<str>>) -> Self {
        self.settings = value.into();
        self
    }

    /// Sets [`Self::search`].
    pub fn search(mut self, value: impl Into<Arc<str>>) -> Self {
        self.search = value.into();
        self
    }

    /// Sets [`Self::no_results`].
    pub fn no_results(mut self, value: impl Into<Arc<str>>) -> Self {
        self.no_results = value.into();
        self
    }

    /// Sets [`Self::open_options`].
    pub fn open_options(mut self, value: impl Into<Arc<str>>) -> Self {
        self.open_options = value.into();
        self
    }

    /// Sets [`Self::close_options`].
    pub fn close_options(mut self, value: impl Into<Arc<str>>) -> Self {
        self.close_options = value.into();
        self
    }

    /// Sets [`Self::more_actions`].
    pub fn more_actions(mut self, value: impl Into<Arc<str>>) -> Self {
        self.more_actions = value.into();
        self
    }

    /// Sets [`Self::expand`].
    pub fn expand(mut self, value: impl Into<Arc<str>>) -> Self {
        self.expand = value.into();
        self
    }

    /// Sets [`Self::collapse`].
    pub fn collapse(mut self, value: impl Into<Arc<str>>) -> Self {
        self.collapse = value.into();
        self
    }

    /// Sets [`Self::increment`].
    pub fn increment(mut self, value: impl Into<Arc<str>>) -> Self {
        self.increment = value.into();
        self
    }

    /// Sets [`Self::decrement`].
    pub fn decrement(mut self, value: impl Into<Arc<str>>) -> Self {
        self.decrement = value.into();
        self
    }

    /// Sets [`Self::minimize`].
    pub fn minimize(mut self, value: impl Into<Arc<str>>) -> Self {
        self.minimize = value.into();
        self
    }

    /// Sets [`Self::maximize`].
    pub fn maximize(mut self, value: impl Into<Arc<str>>) -> Self {
        self.maximize = value.into();
        self
    }

    /// Sets [`Self::restore`].
    pub fn restore(mut self, value: impl Into<Arc<str>>) -> Self {
        self.restore = value.into();
        self
    }

    /// Sets [`Self::previous_page`].
    pub fn previous_page(mut self, value: impl Into<Arc<str>>) -> Self {
        self.previous_page = value.into();
        self
    }

    /// Sets [`Self::next_page`].
    pub fn next_page(mut self, value: impl Into<Arc<str>>) -> Self {
        self.next_page = value.into();
        self
    }

    /// Sets [`Self::select_date`].
    pub fn select_date(mut self, value: impl Into<Arc<str>>) -> Self {
        self.select_date = value.into();
        self
    }

    /// Sets [`Self::select_time`].
    pub fn select_time(mut self, value: impl Into<Arc<str>>) -> Self {
        self.select_time = value.into();
        self
    }

    /// Sets [`Self::select_color`].
    pub fn select_color(mut self, value: impl Into<Arc<str>>) -> Self {
        self.select_color = value.into();
        self
    }

    /// Sets [`Self::refresh`].
    pub fn refresh(mut self, value: impl Into<Arc<str>>) -> Self {
        self.refresh = value.into();
        self
    }

    /// Sets [`Self::breadcrumb`].
    pub fn breadcrumb(mut self, value: impl Into<Arc<str>>) -> Self {
        self.breadcrumb = value.into();
        self
    }

    /// Sets [`Self::more_breadcrumbs`].
    pub fn more_breadcrumbs(mut self, value: impl Into<Arc<str>>) -> Self {
        self.more_breadcrumbs = value.into();
        self
    }
}

impl Default for WinUiStrings {
    fn default() -> Self {
        static DEFAULT: LazyLock<WinUiStrings> = LazyLock::new(|| WinUiStrings {
            back: Arc::from("Back"),
            close: Arc::from("Close"),
            cancel: Arc::from("Cancel"),
            confirm: Arc::from("OK"),
            dismiss: Arc::from("Dismiss"),
            dismiss_infobar: Arc::from("Dismiss notification"),
            clear: Arc::from("Clear"),
            show_password: Arc::from("Show password"),
            hide_password: Arc::from("Hide password"),
            open_navigation: Arc::from("Open navigation"),
            close_navigation: Arc::from("Close navigation"),
            navigation: Arc::from("Navigation"),
            settings: Arc::from("Settings"),
            search: Arc::from("Search"),
            no_results: Arc::from("No results found"),
            open_options: Arc::from("Open options"),
            close_options: Arc::from("Close options"),
            more_actions: Arc::from("More actions"),
            expand: Arc::from("Expand"),
            collapse: Arc::from("Collapse"),
            increment: Arc::from("Increase"),
            decrement: Arc::from("Decrease"),
            minimize: Arc::from("Minimize"),
            maximize: Arc::from("Maximize"),
            restore: Arc::from("Restore"),
            previous_page: Arc::from("Previous page"),
            next_page: Arc::from("Next page"),
            select_date: Arc::from("Pick a date"),
            select_time: Arc::from("Pick a time"),
            select_color: Arc::from("Select color"),
            refresh: Arc::from("Refresh"),
            breadcrumb: Arc::from("Breadcrumb"),
            more_breadcrumbs: Arc::from("More breadcrumbs"),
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
            back: &'a str,
            close: &'a str,
            cancel: &'a str,
            confirm: &'a str,
            dismiss: &'a str,
            dismiss_infobar: &'a str,
            clear: &'a str,
            show_password: &'a str,
            hide_password: &'a str,
            open_navigation: &'a str,
            close_navigation: &'a str,
            navigation: &'a str,
            settings: &'a str,
            search: &'a str,
            no_results: &'a str,
            open_options: &'a str,
            close_options: &'a str,
            more_actions: &'a str,
            expand: &'a str,
            collapse: &'a str,
            increment: &'a str,
            decrement: &'a str,
            minimize: &'a str,
            maximize: &'a str,
            restore: &'a str,
            previous_page: &'a str,
            next_page: &'a str,
            select_date: &'a str,
            select_time: &'a str,
            select_color: &'a str,
            refresh: &'a str,
            breadcrumb: &'a str,
            more_breadcrumbs: &'a str,
        }

        SerializedStrings {
            back: self.back.as_ref(),
            close: self.close.as_ref(),
            cancel: self.cancel.as_ref(),
            confirm: self.confirm.as_ref(),
            dismiss: self.dismiss.as_ref(),
            dismiss_infobar: self.dismiss_infobar.as_ref(),
            clear: self.clear.as_ref(),
            show_password: self.show_password.as_ref(),
            hide_password: self.hide_password.as_ref(),
            open_navigation: self.open_navigation.as_ref(),
            close_navigation: self.close_navigation.as_ref(),
            navigation: self.navigation.as_ref(),
            settings: self.settings.as_ref(),
            search: self.search.as_ref(),
            no_results: self.no_results.as_ref(),
            open_options: self.open_options.as_ref(),
            close_options: self.close_options.as_ref(),
            more_actions: self.more_actions.as_ref(),
            expand: self.expand.as_ref(),
            collapse: self.collapse.as_ref(),
            increment: self.increment.as_ref(),
            decrement: self.decrement.as_ref(),
            minimize: self.minimize.as_ref(),
            maximize: self.maximize.as_ref(),
            restore: self.restore.as_ref(),
            previous_page: self.previous_page.as_ref(),
            next_page: self.next_page.as_ref(),
            select_date: self.select_date.as_ref(),
            select_time: self.select_time.as_ref(),
            select_color: self.select_color.as_ref(),
            refresh: self.refresh.as_ref(),
            breadcrumb: self.breadcrumb.as_ref(),
            more_breadcrumbs: self.more_breadcrumbs.as_ref(),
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
            back: Option<String>,
            close: Option<String>,
            cancel: Option<String>,
            confirm: Option<String>,
            dismiss: Option<String>,
            dismiss_infobar: Option<String>,
            clear: Option<String>,
            show_password: Option<String>,
            hide_password: Option<String>,
            open_navigation: Option<String>,
            close_navigation: Option<String>,
            navigation: Option<String>,
            settings: Option<String>,
            search: Option<String>,
            no_results: Option<String>,
            open_options: Option<String>,
            close_options: Option<String>,
            more_actions: Option<String>,
            expand: Option<String>,
            collapse: Option<String>,
            increment: Option<String>,
            decrement: Option<String>,
            minimize: Option<String>,
            maximize: Option<String>,
            restore: Option<String>,
            previous_page: Option<String>,
            next_page: Option<String>,
            select_date: Option<String>,
            select_time: Option<String>,
            select_color: Option<String>,
            refresh: Option<String>,
            breadcrumb: Option<String>,
            more_breadcrumbs: Option<String>,
        }

        let raw = SerializedStrings::deserialize(deserializer)?;
        let d = Self::default();
        Ok(Self {
            back: raw.back.map(Into::into).unwrap_or(d.back),
            close: raw.close.map(Into::into).unwrap_or(d.close),
            cancel: raw.cancel.map(Into::into).unwrap_or(d.cancel),
            confirm: raw.confirm.map(Into::into).unwrap_or(d.confirm),
            dismiss: raw.dismiss.map(Into::into).unwrap_or(d.dismiss),
            dismiss_infobar: raw
                .dismiss_infobar
                .map(Into::into)
                .unwrap_or(d.dismiss_infobar),
            clear: raw.clear.map(Into::into).unwrap_or(d.clear),
            show_password: raw.show_password.map(Into::into).unwrap_or(d.show_password),
            hide_password: raw.hide_password.map(Into::into).unwrap_or(d.hide_password),
            open_navigation: raw
                .open_navigation
                .map(Into::into)
                .unwrap_or(d.open_navigation),
            close_navigation: raw
                .close_navigation
                .map(Into::into)
                .unwrap_or(d.close_navigation),
            navigation: raw.navigation.map(Into::into).unwrap_or(d.navigation),
            settings: raw.settings.map(Into::into).unwrap_or(d.settings),
            search: raw.search.map(Into::into).unwrap_or(d.search),
            no_results: raw.no_results.map(Into::into).unwrap_or(d.no_results),
            open_options: raw.open_options.map(Into::into).unwrap_or(d.open_options),
            close_options: raw.close_options.map(Into::into).unwrap_or(d.close_options),
            more_actions: raw.more_actions.map(Into::into).unwrap_or(d.more_actions),
            expand: raw.expand.map(Into::into).unwrap_or(d.expand),
            collapse: raw.collapse.map(Into::into).unwrap_or(d.collapse),
            increment: raw.increment.map(Into::into).unwrap_or(d.increment),
            decrement: raw.decrement.map(Into::into).unwrap_or(d.decrement),
            minimize: raw.minimize.map(Into::into).unwrap_or(d.minimize),
            maximize: raw.maximize.map(Into::into).unwrap_or(d.maximize),
            restore: raw.restore.map(Into::into).unwrap_or(d.restore),
            previous_page: raw.previous_page.map(Into::into).unwrap_or(d.previous_page),
            next_page: raw.next_page.map(Into::into).unwrap_or(d.next_page),
            select_date: raw.select_date.map(Into::into).unwrap_or(d.select_date),
            select_time: raw.select_time.map(Into::into).unwrap_or(d.select_time),
            select_color: raw.select_color.map(Into::into).unwrap_or(d.select_color),
            refresh: raw.refresh.map(Into::into).unwrap_or(d.refresh),
            breadcrumb: raw.breadcrumb.map(Into::into).unwrap_or(d.breadcrumb),
            more_breadcrumbs: raw
                .more_breadcrumbs
                .map(Into::into)
                .unwrap_or(d.more_breadcrumbs),
        })
    }
}
