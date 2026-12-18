// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dialogs/account-add/account-add-yggdrasil.slint`: "Sign in with
//! Yggdrasil", the add-account dialog's second screen, in its four states — the
//! form, the wait, the error and the profile chooser — swapped without an
//! animation.
//!
//! The wizard's step carries the same screen and differs in one row: the dialog
//! puts a `Cancel` beside "Verify and add profile".
//! `app/src/screens/setup/setup_account_add_yggdrasil.rs` is the other port
//! of it, and the wizard's copy is the one to retire when its screen can name
//! this module.
//!
//! The form is a direct child of the screen's column rather than a form row: one
//! level deeper, the `.slint` measured a wrapping `Text` as a single line for its
//! three and clipped the buttons away. iced measures a `Text` where it is laid
//! out, so the nesting is free here, and it stays as the `.slint` has it.
//!
//! The 500ms debounce that looks an API root's name up after typing stops has no
//! home in a `view`: [`Message::ApiRoot`] reports every keystroke, and the caller
//! restarts its timer on each one, which is what `server-lookup.restart()` does in
//! the `.slint`. The `init` block that empties the form is the caller's too, on
//! the same terms as the offline screen's.
//!
//! `YggdrasilProfileItem` becomes [`YggdrasilProfileItem`]: its `id` is the row's
//! index, which is what `toggle-yggdrasil-profile` takes, and its `avatar` is the
//! head the caller cut out of the skin. A row without one draws an empty box
//! where the `.slint` draws nothing at all, which the chooser only sees for a
//! profile whose skin has not answered yet.
//!
//! The chooser rows take `opacity: added ? 0.4 : 1.0`; iced has no per-element
//! opacity, so the factor multiplies into the row's fills and into the name and
//! the checkbox — whose colours are fixed when it is built — keeps full strength.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{Space, column, container, image, row, text};
use iced::{Border, Color, Element, Length, Padding, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::controls::button::Button;
use crate::graphics::widgets::controls::checkbox::Checkbox;
use crate::graphics::widgets::controls::input::Input;
use crate::graphics::widgets::controls::loading::Loading;
use crate::overlays::pressable_fill::PressableFill;

/// The description's `font-size` and `line-height-factor`.
const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_LINE_FACTOR: f32 = 1.3;
/// `default-text-color.transparentize(0.1)`.
const LABEL_ALPHA: f32 = 0.9;
/// The field labels and the sub-label.
const ROW_LABEL_SIZE: f32 = 13.0;
const HINT_SIZE: f32 = 12.0;
const HINT_ALPHA: f32 = 0.5;
/// The sub-label's `width`, which is what its elision is measured against.
const SERVER_NAME_WIDTH: f32 = 200.0;
/// The label column's `spacing`.
const LABEL_SPACING: f32 = 2.0;
/// The fields' `input-width`.
const INPUT_WIDTH: f32 = 300.0;
/// The description's 8px bottom margin, and the form's own `spacing`.
const FORM_TOP: f32 = 8.0;
const FORM_SPACING: f32 = 8.0;
/// The rows' 8px `padding-top` under the description.
const PROFILES_TOP: f32 = 8.0;
/// The buttons' `padding-top`, and the gaps between two of them.
const BUTTON_TOP: f32 = 12.0;
const BUTTON_GAP: f32 = 8.0;
const BACK_GAP: f32 = 16.0;
/// The error state's `Button`'s `button-width`.
const BACK_BUTTON_WIDTH: f32 = 100.0;
/// The wait screen's box; the error state's.
const PROCESSING_HEIGHT: f32 = 180.0;
const ERROR_HEIGHT: f32 = 120.0;
/// The spinner's box and its padding.
const LOADING_SIZE: f32 = 40.0;
const LOADING_STROKE: f32 = 5.0;
const LOADING_GAP: f32 = 12.0;
/// The chooser: a row is 44px in a list that stops growing at 234px, 8px apart,
/// inside 2px of vertical and 4px of horizontal padding.
const PROFILE_HEIGHT: f32 = 44.0;
const PROFILE_RADIUS: f32 = 8.0;
const PROFILE_GAP: f32 = 8.0;
const LIST_TOP: f32 = 2.0;
const LIST_SIDE: f32 = 4.0;
const LIST_MAX_HEIGHT: f32 = 234.0;
/// Where a row puts its checkbox, its head and its name.
const CHECKBOX_SLOT: f32 = 28.0;
const ROW_INSET: f32 = 10.0;
const HEAD_SIZE: f32 = 28.0;
const NAME_TOP: f32 = 10.0;
/// The row's `animate background { duration: 150ms }`.
const ROW_FADE: std::time::Duration = std::time::Duration::from_millis(150);
/// `opacity: added ? 0.4 : 1.0`.
const ADDED_ALPHA: f32 = 0.4;

/// One profile the auth server answered with, as a chooser row.
#[derive(Debug, Clone)]
pub struct YggdrasilProfileItem {
    /// The profile's name, as the auth server reports it.
    pub name: String,
    /// Whether the launcher already holds this profile, shown as " (added)".
    pub added: bool,
    /// Whether the row is checked.
    pub selected: bool,
    /// The head the caller cut out of the profile's skin.
    pub avatar: Option<image::Handle>,
}

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `yggdrasil-api-root`, with the text the field now holds.
    ApiRoot(String),
    /// `yggdrasil-username`.
    Username(String),
    /// `yggdrasil-password`.
    Password(String),
    /// `yggdrasil-login`: "Verify and add profile".
    Submit,
    /// `yggdrasil-view = "form"`: the "Back" buttons.
    Back,
    /// `yggdrasil-add-profiles`.
    AddProfiles,
    /// `toggle-yggdrasil-profile`, by row.
    ToggleProfile(usize),
    /// `close`, from the Cancel button.
    Close,
}

/// "Sign in with Yggdrasil".
pub struct AccountAddYggdrasil<'a> {
    view: &'a str,
    api_root: &'a str,
    username: &'a str,
    password: &'a str,
    error: &'a str,
    server_name: &'a str,
    profiles: &'a [YggdrasilProfileItem],
    can_submit: bool,
    has_selection: bool,
}

impl<'a> AccountAddYggdrasil<'a> {
    /// The `.slint` component's defaults: the form, empty, with nothing to
    /// submit.
    pub fn new() -> Self {
        Self {
            view: "form",
            api_root: "",
            username: "",
            password: "",
            error: "",
            server_name: "",
            profiles: &[],
            can_submit: false,
            has_selection: false,
        }
    }

    /// `yggdrasil-view`: `"form"`, `"processing"`, `"error"` or `"profiles"`.
    pub fn view_name(mut self, view: &'a str) -> Self {
        self.view = view;
        self
    }

    /// `yggdrasil-api-root`.
    pub fn api_root(mut self, api_root: &'a str) -> Self {
        self.api_root = api_root;
        self
    }

    /// `yggdrasil-username`.
    pub fn username(mut self, username: &'a str) -> Self {
        self.username = username;
        self
    }

    /// `yggdrasil-password`.
    pub fn password(mut self, password: &'a str) -> Self {
        self.password = password;
        self
    }

    /// `yggdrasil-error`.
    pub fn error(mut self, error: &'a str) -> Self {
        self.error = error;
        self
    }

    /// `yggdrasil-server-name`: the `meta.serverName` the API root answered
    /// with.
    pub fn server_name(mut self, server_name: &'a str) -> Self {
        self.server_name = server_name;
        self
    }

    /// `yggdrasil-profiles`.
    pub fn profiles(mut self, profiles: &'a [YggdrasilProfileItem]) -> Self {
        self.profiles = profiles;
        self
    }

    /// `yggdrasil-can-submit`.
    pub fn can_submit(mut self, can_submit: bool) -> Self {
        self.can_submit = can_submit;
        self
    }

    /// `yggdrasil-has-selection`.
    pub fn has_selection(mut self, has_selection: bool) -> Self {
        self.has_selection = has_selection;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        match self.view {
            "processing" => self.processing(tokens),
            "error" => self.error_view(tokens),
            "profiles" => self.profiles_view(tokens),
            _ => self.form(tokens),
        }
    }

    fn form(&self, tokens: Tokens) -> Element<'a, Message> {
        let label = fade(tokens.default_text_color, LABEL_ALPHA);

        let server = column![
            text(crate::i18n::account::account_add_yggdrasil::auth_server_address_api_root())
                .size(ROW_LABEL_SIZE)
                .font(tokens.body_font())
                .color(label),
            if self.server_name.is_empty() {
                Element::from(Space::new())
            } else {
                text(
                    crate::i18n::account::account_add_yggdrasil::auth_service()
                        .replace("{}", self.server_name),
                )
                .size(HINT_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, HINT_ALPHA))
                // `overflow: elide` has no iced counterpart; a name longer
                // than the 200px is clipped.
                .width(Length::Fixed(SERVER_NAME_WIDTH))
                .wrapping(Wrapping::None)
                .into()
            },
        ]
        .spacing(LABEL_SPACING)
        .align_x(alignment::Horizontal::Left);

        let form = column![
            row![
                server,
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .value(self.api_root)
                    .on_input(Message::ApiRoot)
                    .view(),
            ]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                field_label(
                    tokens,
                    crate::i18n::account::account_add_yggdrasil::username()
                ),
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .value(self.username)
                    .on_input(Message::Username)
                    .view(),
            ]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                field_label(
                    tokens,
                    crate::i18n::account::account_add_yggdrasil::password()
                ),
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .value(self.password)
                    .on_input(Message::Password)
                    .view(),
            ]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
        ]
        .spacing(FORM_SPACING)
        .padding(Padding {
            top: FORM_TOP,
            ..Padding::ZERO
        })
        .width(Length::Fill);

        column![
            text(crate::i18n::account::account_add_yggdrasil::sign_in_to_a_minecraft_account_through_a_third_party_yggdrasil_auth_server_for_skin_sites_self_hosted_auth_servers_and_other_unofficial_account_systems())
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(label)
                .wrapping(Wrapping::Word)
                .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
                .width(Length::Fill),
            form,
            row![
                super::stretched(Button::new(tokens, crate::i18n::account::account_add_yggdrasil::cancel()).on_press(Message::Close).into()),
                Space::new().width(Length::Fixed(BUTTON_GAP)),
                super::stretched(
                    Button::new(tokens, crate::i18n::account::account_add_yggdrasil::verify_and_add_profile())
                        .background(tokens.latte_lavender)
                        .text_color(Color::BLACK)
                        .enabled(self.can_submit)
                        .on_press(Message::Submit)
                        .into()
                ),
            ]
            .padding(Padding {
                top: BUTTON_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }

    fn processing(&self, tokens: Tokens) -> Element<'a, Message> {
        // An 8px padding around the arc; a single child gets no `spacing`.
        let spinner = row![
            Loading::new(tokens)
                .size(LOADING_SIZE)
                .stroke_width(LOADING_STROKE)
                .gap(LOADING_GAP)
        ]
        .align_y(alignment::Vertical::Center)
        .padding(Padding::new(8.0));

        container(
            column![
                container(spinner).center_x(Length::Fill),
                text(crate::i18n::account::account_add_yggdrasil::please_wait())
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, LABEL_ALPHA))
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
            ]
            .spacing(8)
            .align_x(alignment::Horizontal::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PROCESSING_HEIGHT))
        .align_y(alignment::Vertical::Center)
        .into()
    }

    fn error_view(&self, tokens: Tokens) -> Element<'a, Message> {
        // The message stretches because `cross-axis-alignment: center` would
        // hand over the unwrapped width, leaving nothing to wrap at.
        container(
            column![
                text(self.error)
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(tokens.red)
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center)
                    .wrapping(Wrapping::Word),
                Button::new(tokens, crate::i18n::account::account_add_yggdrasil::back())
                    .width(Some(BACK_BUTTON_WIDTH))
                    .on_press(Message::Back),
            ]
            .spacing(16)
            .padding(Padding {
                bottom: 8.0,
                ..Padding::ZERO
            })
            .align_x(alignment::Horizontal::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(ERROR_HEIGHT))
        .align_y(alignment::Vertical::Center)
        .into()
    }

    fn profiles_view(&self, tokens: Tokens) -> Element<'a, Message> {
        let list = column(
            self.profiles
                .iter()
                .enumerate()
                .map(|(index, profile)| profile_row(tokens, index, profile))
                .collect::<Vec<_>>(),
        )
        .spacing(PROFILE_GAP)
        .padding(Padding {
            top: LIST_TOP,
            right: LIST_SIDE,
            bottom: LIST_TOP,
            left: LIST_SIDE,
        })
        .width(Length::Fill);

        let list: Element<'a, Message> = ScrollView::new(tokens, list).view();

        // As tall as its 44px rows, up to 234px.
        let wrapper = container(list)
            .width(Length::Fill)
            .height(Length::Fixed(list_height(self.profiles.len())));

        column![
            text(crate::i18n::account::account_add_yggdrasil::this_account_has_more_than_one_profile_choose_the_ones_to_add())
            .size(DESCRIPTION_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, LABEL_ALPHA))
            .wrapping(Wrapping::Word)
            .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
            .width(Length::Fill),
            Space::new().height(Length::Fixed(PROFILES_TOP)),
            wrapper,
            row![
                super::stretched(
                    Button::new(tokens, crate::i18n::account::account_add_yggdrasil::back())
                        .on_press(Message::Back)
                        .into()
                ),
                Space::new().width(Length::Fixed(BACK_GAP)),
                super::stretched(
                    Button::new(tokens, crate::i18n::account::account_add_yggdrasil::add_profiles())
                        .background(tokens.latte_lavender)
                        .text_color(Color::BLACK)
                        .enabled(self.has_selection)
                        .on_press(Message::AddProfiles)
                        .into()
                ),
            ]
            .padding(Padding {
                top: BUTTON_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for AccountAddYggdrasil<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// One row of the chooser: a checked box, the head, and the name.
fn profile_row<'a>(
    tokens: Tokens,
    index: usize,
    profile: &'a YggdrasilProfileItem,
) -> Element<'a, Message> {
    let alpha = if profile.added { ADDED_ALPHA } else { 1.0 };

    // `AvatarMask.rounded(profile.avatar, 10000px, 28px)` cuts the round in the
    // pixels; iced's `border_radius` rounds the raster the same way. The
    // `.slint` leaves the row's `y` off, so the box and the head sit at the top
    // of the 44px row while the name centres in it.
    let head: Element<'a, Message> = match &profile.avatar {
        Some(handle) => image::Image::new(handle.clone())
            .width(Length::Fixed(HEAD_SIZE))
            .height(Length::Fixed(HEAD_SIZE))
            .border_radius(HEAD_SIZE / 2.0)
            .into(),
        None => Space::new()
            .width(Length::Fixed(HEAD_SIZE))
            .height(Length::Fixed(HEAD_SIZE))
            .into(),
    };

    let name = if profile.added {
        format!(
            "{}{}",
            profile.name,
            crate::i18n::account::account_add_yggdrasil::added()
        )
    } else {
        profile.name.clone()
    };

    let content = row![
        container(
            Checkbox::new(tokens)
                .checked(profile.selected)
                .checkbox_enabled(false)
        )
        .width(Length::Fixed(CHECKBOX_SLOT))
        .height(Length::Fill)
        .align_y(alignment::Vertical::Top),
        container(head)
            .width(Length::Fixed(HEAD_SIZE))
            .height(Length::Fill)
            .align_y(alignment::Vertical::Top),
        container(
            text(name)
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(fade(fade(tokens.default_text_color, LABEL_ALPHA), alpha))
                .wrapping(Wrapping::None)
        )
        .padding(Padding::ZERO.left(NAME_TOP))
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center),
    ]
    .width(Length::Fill);

    // A selected row rests on `surface-2`, which is also what hovering any row
    // moves it to.
    PressableFill::new(content)
        .rest(if profile.selected {
            fade(tokens.surface_2, alpha)
        } else {
            fade(tokens.surface_1, alpha)
        })
        .hover(fade(tokens.surface_2, alpha))
        .press(fade(tokens.overlay_0, alpha))
        .border(Border {
            color: if profile.selected {
                tokens.latte_lavender
            } else {
                Color::TRANSPARENT
            },
            width: if profile.selected { 1.0 } else { 0.0 },
            radius: PROFILE_RADIUS.into(),
        })
        .size(Length::Fill, PROFILE_HEIGHT)
        .padding(Padding::ZERO.left(ROW_INSET))
        .duration(ROW_FADE)
        .enabled(!profile.added)
        .on_press(Message::ToggleProfile(index))
        .into()
}

/// `height: min(234px, 4px + length*44px + max(0, length - 1)*8px)`.
fn list_height(rows: usize) -> f32 {
    let gaps = rows.saturating_sub(1) as f32;

    (LIST_TOP * 2.0 + rows as f32 * PROFILE_HEIGHT + gaps * PROFILE_GAP).min(LIST_MAX_HEIGHT)
}

fn field_label<'a>(tokens: Tokens, label: &'a str) -> Element<'a, Message> {
    text(label)
        .size(ROW_LABEL_SIZE)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, LABEL_ALPHA))
        .into()
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::{LIST_MAX_HEIGHT, PROFILE_GAP, PROFILE_HEIGHT, list_height};

    /// The list is its rows plus the 8px between them and its 2px of vertical
    /// padding, and stops at 234px however many rows there are.
    #[test]
    fn the_list_grows_with_its_rows_up_to_the_234px_cap() {
        assert!((list_height(0) - 4.0).abs() < 0.001);
        assert!((list_height(1) - (4.0 + PROFILE_HEIGHT)).abs() < 0.001);
        assert!((list_height(2) - (4.0 + 2.0 * PROFILE_HEIGHT + PROFILE_GAP)).abs() < 0.001);
        assert!((list_height(100) - LIST_MAX_HEIGHT).abs() < 0.001);
    }
}
