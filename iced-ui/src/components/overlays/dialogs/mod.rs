// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/dialogs/`: the confirmations the shell raises over the window.
//!
//! A dialog here is a pure widget. It takes what the `.slint` read out of a
//! global as its own properties and reports the callbacks as its own `Message`,
//! so what `Dialogs.confirm-…-visible = false` and `DeleteSaveState.confirm()`
//! used to do directly stays with the composition root.
//!
//! They also share the shell — `ui/overlays/shell/dialog.slint`'s dim and its
//! centred panel — which lives here as `panel` rather than as a component of
//! its own: the shell's remaining property, `dismissible`, is left at its default
//! by every dialog in this directory, so a press on the dim closes nothing.
//!
//! What the shell does that a `view` cannot:
//!
//! * The enter and the leave. The `.slint` fades the dim over 200ms, scales the
//!   panel from 90% and fades it over 300ms, and eases every later height change.
//!   A `view` builds the panel from scratch each frame and owns no state, so the
//!   panel appears and disappears at once and a height change snaps. The dim holds
//!   a fade while the dialog stays mounted, because it is [`Scrim`], which owns
//!   one — 0.26 of black over 150ms rather than the dialog's 0.259 over 200ms; a
//!   dialog that `visible` takes out of the tree comes back already dimmed.
//! * `content-scale` and `opacity` on the panel, which no iced element applies to
//!   a subtree.
//! * A press on the dim reaches `FocusManager.clear()` and `WindowDrag.start()`.
//!   iced has no window-wide focus, and the drag belongs to the shell, so the port
//!   keeps the press from reaching the screen below ([`opaque`]) and stops there.
//! * `clip-box`, which cuts the content to the panel's inner box. iced clips to a
//!   rectangle and this port clips nothing, so a body taller than the panel draws
//!   past it.

pub mod confirm_cancel_task;
pub mod confirm_delete_account;
pub mod confirm_delete_instance;
pub mod confirm_delete_save;
pub mod confirm_quit_app;
pub mod confirm_stop_game;
pub mod confirm_warning;
pub mod restart_required;

use std::borrow::Cow;

use iced::widget::{Stack, container, opaque, text};
use iced::{Alignment, Color, Element, Length, Padding, Pixels, Shadow, Vector, alignment};

use crate::components::Scrim;
use crate::styles::{ButtonClass, ButtonOverrides, ContainerClass};
use crate::theme::Tokens;

/// `dialog-width: 500px`, which every dialog in this directory pins.
const PANEL_WIDTH: f32 = 500.0;

/// `width: min(…, root.width - 20px)`: the room the panel leaves on each side.
const PANEL_MARGIN: f32 = 10.0;

/// `content` at `x: 15px; y: 15px` inside the 1px border: the padding the panel
/// keeps around its body, and so the 32px in `dialog-height: body.preferred-height
/// + 32px`.
const PANEL_PADDING: f32 = 16.0;

/// `drop-shadow-color: #00000071; drop-shadow-blur: 50px`.
const PANEL_SHADOW: Shadow = Shadow {
    color: Color::from_rgba8(0x00, 0x00, 0x00, 0x71 as f32 / 255.0),
    offset: Vector::ZERO,
    blur_radius: 50.0,
};

/// The dim and the panel a dialog draws its body on.
fn panel<'a, Message: 'a>(
    tokens: Tokens,
    body: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let card = container(body)
        .width(Length::Fill)
        .max_width(PANEL_WIDTH)
        .padding(PANEL_PADDING)
        .style(move |_| container::Style {
            shadow: PANEL_SHADOW,
            ..tokens.container(ContainerClass::Dialog)
        });

    let centred = container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(PANEL_MARGIN)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);

    opaque(
        Stack::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .push(Scrim::new().wanted(true))
            .push(centred),
    )
}

/// `ui/graphics/controls/button.slint`'s `height: 30px`, `font-size: 11px`, and the
/// 16px its `min-width` adds on each side of the label.
const BUTTON_HEIGHT: f32 = 30.0;
const BUTTON_LABEL_SIZE: f32 = 11.0;
const BUTTON_PADDING: f32 = 16.0;

/// The 8px gap a dialog leaves between its two equally stretched buttons.
const BUTTON_GAP: f32 = 8.0;

/// `button-radius: 4px`, which the pair overrides the theme's controller radius
/// with.
const BUTTON_RADIUS: f32 = 4.0;

/// One button of a dialog's pair: `button-background`, `text-color`,
/// `button-radius` and `button-enabled` of `controls/button.slint`, stretched to
/// its share of the row.
///
/// It is iced's own button wearing [`Tokens::button`] rather than
/// [`crate::components::Button`] because the pair is `horizontal-stretch: 1`: the
/// ported widget fixes its width from its label, and only a button whose size is
/// [`Length::Fill`] takes a share of the row. The fills, the border, the radius and
/// the 50% disabled alpha are the design system's; the cost of the swap is the
/// 150ms `transform-scale` — and since `button-background` pins the fill, that
/// scale is all a pressed button had.
fn dialog_button<'a, Message: Clone + 'a>(
    tokens: Tokens,
    label: impl Into<Cow<'a, str>>,
    fill: Color,
    enabled: bool,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let label = label.into();

    let overrides = ButtonOverrides {
        background: Some(fill),
        text_color: Some(tokens.text_inverse),
        radius: Some(BUTTON_RADIUS),
        ..ButtonOverrides::default()
    };

    // iced places a button's content at its padding box's top-left corner, so the
    // label is handed the whole box to centre itself in.
    let label = container(
        text(label)
            .size(Pixels(BUTTON_LABEL_SIZE))
            .font(tokens.body_font()),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .align_x(alignment::Horizontal::Center)
    .align_y(Alignment::Center);

    iced::widget::button(label)
        .width(Length::Fill)
        .height(Length::Fixed(BUTTON_HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: BUTTON_PADDING,
            bottom: 0.0,
            left: BUTTON_PADDING,
        })
        .style(move |_, status| tokens.button(ButtonClass::Default, overrides, enabled, status))
        .on_press_maybe(on_press)
        .into()
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::confirm_cancel_task::ConfirmCancelTask;
    use super::confirm_delete_account::ConfirmDeleteAccount;
    use super::confirm_delete_instance::{ConfirmDeleteInstance, Message as DeleteInstanceMessage};
    use super::confirm_delete_save::ConfirmDeleteSave;
    use super::confirm_quit_app::ConfirmQuitApp;
    use super::confirm_stop_game::ConfirmStopGame;
    use super::restart_required::RestartRequired;
    use crate::theme::{Flavor, Tokens};

    /// Every dialog in this directory draws the same shell, and that is what a test
    /// can reach without a renderer: an open dialog covers the window, and one whose
    /// `dialog-visible` is down draws nothing.
    #[test]
    fn an_open_dialog_fills_the_window_and_a_closed_one_draws_nothing() {
        let tokens = Tokens::new(Flavor::Mocha, false);

        let open = ConfirmCancelTask::new().visible(true).subject("New World");
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmCancelTask::new().view(tokens));

        let open = ConfirmDeleteAccount::new()
            .visible(true)
            .name("Conic")
            .deleting(true);
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmDeleteAccount::new().view(tokens));

        let open = ConfirmDeleteSave::new().visible(true).folder("New World");
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmDeleteSave::new().view(tokens));

        let open = ConfirmQuitApp::new().visible(true);
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmQuitApp::new().view(tokens));

        let open = ConfirmStopGame::new().visible(true);
        fills_the_window(open.view(tokens));
        draws_nothing(ConfirmStopGame::new().view(tokens));

        let open = RestartRequired::new().visible(true);
        fills_the_window(open.view(tokens));
        draws_nothing(RestartRequired::new().view(tokens));

        let open: ConfirmDeleteInstance<'_, DeleteInstanceMessage> =
            ConfirmDeleteInstance::new().visible(true);
        fills_the_window(open.view(tokens));
        let closed: ConfirmDeleteInstance<'_, DeleteInstanceMessage> = ConfirmDeleteInstance::new();
        draws_nothing(closed.view(tokens));
    }

    fn fills_the_window<Message: 'static>(element: Element<'_, Message>) {
        let size = element.as_widget().size_hint();

        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }

    fn draws_nothing<Message: 'static>(element: Element<'_, Message>) {
        let size = element.as_widget().size_hint();

        assert_eq!(size.width, Length::Shrink);
        assert_eq!(size.height, Length::Shrink);
    }
}
