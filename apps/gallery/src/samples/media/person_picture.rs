//! Port of WinUI-Gallery `Samples/PersonPicture/PersonPicturePage.xaml`.
//!
//! The "Profile type" RadioButtons start on "Profile Image", which loads the
//! profile picture from the web.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::PersonPicture;

use crate::{control_example::ControlExample, sample_definition};

/// `ProfileImageRadio`: the picture the page loads.
const PROFILE_PICTURE: &str = "https://learn.microsoft.com/windows/uwp/contacts-and-calendar/images/shoulder-tap-static-payload.png";

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| PersonPicturePage).into()
}

struct PersonPicturePage;

impl Render for PersonPicturePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(
            ControlExample::new(
                "personpicture-1",
                sample_definition!("PersonPicture/PersonPictureSelectDifferentLooksPerson.txt"),
            )
            .example(
                PersonPicture::new("personPicture")
                    .height(300.0)
                    .profile_picture(PROFILE_PICTURE),
            )
            .source(include_str!("person_picture.rs")),
        )
    }
}
