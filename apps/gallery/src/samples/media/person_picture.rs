//! Port of WinUI-Gallery `Samples/PersonPicture/PersonPicturePage.xaml`.

use gpui::{
    AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div,
};
use gpui_winui::{PersonPicture, RadioButtons};

use crate::{control_example::ControlExample, sample_definition};

/// `ProfileImageRadio`: the picture the page loads.
const PROFILE_PICTURE: &str = "https://learn.microsoft.com/windows/uwp/contacts-and-calendar/images/shoulder-tap-static-payload.png";

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    // RadioButtons SelectedIndex="0": "Profile Image".
    cx.new(|_| PersonPicturePage { profile: 0 }).into()
}

struct PersonPicturePage {
    profile: usize,
}

impl Render for PersonPicturePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        // RadioButtons_SelectionChanged: a profile picture, a display name, or initials.
        let picture = PersonPicture::new("personPicture").height(300.0);
        let picture = match self.profile {
            1 => picture.display_name("Jane Doe"),
            2 => picture.initials("SB"),
            _ => picture.profile_picture(PROFILE_PICTURE),
        };
        div().flex().flex_col().child(
            ControlExample::new(
                "personpicture-1",
                sample_definition!("PersonPicture/PersonPictureSelectDifferentLooksPerson.txt"),
            )
            .example(picture)
            .options(
                RadioButtons::new("ProfileType")
                    .header("Profile type")
                    .items(["Profile Image", "Display Name", "Initials"])
                    .selected_index(Some(self.profile))
                    .on_change(move |index, _, cx| {
                        entity.update(cx, |page, cx| {
                            page.profile = index;
                            cx.notify();
                        })
                    }),
            )
            .source(include_str!("person_picture.rs")),
        )
    }
}
