// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/dropdown-overlay.slint`: the list a [`crate::graphics::widgets::DropdownSelect`]
//! opens, mounted at the app root so no clipping container cuts it off.
//!
//! The entries, the anchored box and the upward flip are the caller's, because a
//! `view` reads no global and cannot measure the window.
//!
//! What the `.slint` does that this port cannot:
//!
//! * The 200ms `panel-height`/`panel-opacity` reveal, and with it the clipped
//!   viewport the rows grow out of, is
//!   [`crate::graphics::widgets::Reveal`]: the band clips the panel as it grows
//!   and fades what is in it as one picture. The closing half is the caller's,
//!   since iced unmounts an element the moment its layer stops asking for it.
//! * The `animate background { duration: 30ms }` on a row, for the same reason.
//! * The `scroll-event => accept` guards that keep a wheel from scrolling the
//!   screen below. iced's `mouse_area` reports no wheel, so a wheel over the
//!   panel still reaches the scrollable underneath.
//!
//! The choice itself is not a gap: a row reports [`Message::Chosen`] with its
//! key, which is what `Dropdown.chosen` plus the `choose-serial` bump used to
//! say.

use iced::widget::{column, container, mouse_area, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Vector};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Reveal;
use crate::graphics::widgets::{AppIcon, DropdownOption};

/// `natural-height: 18px + count * 26px + max(0, count - 1) * 4px`.
const PANEL_PADDING: f32 = 18.0;
const ROW_HEIGHT: f32 = 26.0;
const ROW_SPACING: f32 = 4.0;

/// The inner list: `padding: 8px 10px`, a 4px gap, inside the 1px border.
const LIST_PADDING: Padding = Padding {
    top: 8.0,
    right: 10.0,
    bottom: 8.0,
    left: 10.0,
};

/// `panel.border-radius: Theme.dialog-border-radius` is passed in through the
/// tokens; the border itself is the 1px `controllers-border` hairline.
const BORDER_WIDTH: f32 = 1.0;

/// `drop-shadow-color: #4500611d`, `drop-shadow-blur: 10px`.
const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 69.0 / 255.0);
const SHADOW_BLUR: f32 = 10.0;

/// The current entry's `#ffffff17` fill. The `#ffffff1f` a hovered row takes has
/// no counterpart: a ported `container` does not track the pointer.
const CURRENT_FILL: Color = Color::from_rgba(1.0, 1.0, 1.0, 23.0 / 255.0);

/// The labels: `font-size: 12px`, `transparentize(0.1)`.
const LABEL_SIZE: f32 = 12.0;
const LABEL_ALPHA: f32 = 0.9;

/// The list a dropdown opens.
#[derive(Debug, Clone, PartialEq)]
pub struct DropdownOverlay {
    open: bool,
    current: String,
    options: Vec<DropdownOption>,
    anchor_x: f32,
    anchor_y: f32,
    anchor_width: f32,
    expand_upwards: bool,
    natural_height: f32,
}

impl DropdownOverlay {
    /// The `.slint` defaults: closed, anchored at the origin and growing
    /// downwards.
    pub fn new() -> Self {
        Self {
            open: false,
            current: String::new(),
            options: Vec::new(),
            anchor_x: 0.0,
            anchor_y: 0.0,
            anchor_width: 0.0,
            expand_upwards: false,
            natural_height: 0.0,
        }
    }

    /// `Dropdown.open`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `Dropdown.current`: the key drawn in the filled row.
    pub fn current(mut self, current: impl Into<String>) -> Self {
        self.current = current.into();
        self
    }

    /// `Dropdown.options`.
    pub fn options(mut self, options: impl IntoIterator<Item = DropdownOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// `anchor-x`, `anchor-y` and `anchor-width`: the box the panel grows out of.
    pub fn anchor(mut self, x: f32, y: f32, width: f32) -> Self {
        self.anchor_x = x;
        self.anchor_y = y;
        self.anchor_width = width;
        self
    }

    /// `Dropdown.expand-upwards`: the panel opens above the anchor.
    pub fn expand_upwards(mut self, expand_upwards: bool) -> Self {
        self.expand_upwards = expand_upwards;
        self
    }

    /// `natural-height`: the `.slint` derives it from the entry count; the caller
    /// passes the same number in.
    pub fn natural_height(mut self, natural_height: f32) -> Self {
        self.natural_height = natural_height;
        self
    }

    /// `option-count`: the number of entries in the list.
    pub fn option_count(&self) -> usize {
        self.options.len()
    }

    /// `natural-height` from the entry count, for a caller that has none yet.
    pub fn height_for(count: usize) -> f32 {
        PANEL_PADDING + count as f32 * ROW_HEIGHT + count.saturating_sub(1) as f32 * ROW_SPACING
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        if !self.open {
            return iced::widget::space().into();
        }

        let mut rows = column![].spacing(ROW_SPACING);

        for option in &self.options {
            let selected = option.key == self.current;
            let label_text = option.label.clone();
            let icon = option.icon.clone();

            let label = text(label_text)
                .size(Pixels(LABEL_SIZE))
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill);

            let mut line = iced::widget::row![].spacing(8.0);
            if !icon.is_empty() {
                line = line.push(AppIcon::new(tokens, icon).size(14.0));
            }

            let row = line
                .push(label)
                .padding(Padding {
                    top: 0.0,
                    right: 8.0,
                    bottom: 0.0,
                    left: 8.0,
                })
                .height(Length::Fixed(ROW_HEIGHT))
                .align_y(iced::Alignment::Center);

            rows = rows.push(self.row(tokens, row.into(), selected, option.key.clone()));
        }

        let panel = container(rows)
            .padding(LIST_PADDING)
            .width(Length::Fixed(self.anchor_width))
            .height(Length::Fixed(self.natural_height))
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.base)),
                border: Border {
                    color: tokens.controllers_border,
                    width: BORDER_WIDTH,
                    radius: tokens.dialog_border_radius.into(),
                },
                shadow: Shadow {
                    color: SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: SHADOW_BLUR,
                },
                ..container::Style::default()
            });

        // `revealed`/`panel-opacity`: the panel is laid out at its natural height
        // and drawn through a band that grows from the anchor, faded as it goes.
        // The shadow is cast from the band itself, because the revealed layer
        // would cut the panel's own shadow off at its edge.
        let panel: Element<'static, Message> = Reveal::new(panel, true)
            .flip_y(self.expand_upwards)
            .shadow(
                Shadow {
                    color: SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: SHADOW_BLUR,
                },
                tokens.dialog_border_radius,
            )
            .into();

        // While open, `panel-height` equals `natural-height`, so the viewport's
        // upward edge lands on the anchor either way.
        let y = self.anchor_y;

        // The `.slint` places the viewport at an absolute `x`/`y`; iced pads it in
        // from the top-left corner of the window instead.
        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::alignment::Vertical::Top)
            .padding(Padding {
                top: y.max(0.0),
                right: 0.0,
                bottom: 0.0,
                left: self.anchor_x.max(0.0),
            })
            .into()
    }

    /// One row: the resting/hover/current fills, and the press that reports it.
    fn row(
        &self,
        tokens: Tokens,
        content: Element<'static, Message>,
        selected: bool,
        key: String,
    ) -> Element<'static, Message> {
        let radius = tokens.controllers_border_radius;

        let fill = container(content)
            .width(Length::Fill)
            .height(Length::Fixed(ROW_HEIGHT))
            .style(move |_| container::Style {
                background: Some(Background::Color(if selected {
                    CURRENT_FILL
                } else {
                    Color::TRANSPARENT
                })),
                border: Border {
                    radius: radius.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        mouse_area(fill).on_press(Message::Chosen(key)).into()
    }
}

impl Default for DropdownOverlay {
    fn default() -> Self {
        Self::new()
    }
}

/// `DropdownOverlay`'s callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// A row was pressed: its key becomes `Dropdown.chosen`, the serial bumps and
    /// the list closes.
    Chosen(String),
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

/// The dropdown layer from the shared dropdown state.
pub fn overlay(state: &crate::shared::DropdownState, tokens: Tokens) -> Element<'static, Message> {
    DropdownOverlay::new()
        .open(state.open)
        .current(state.current.clone())
        .options(state.options.clone())
        .anchor(state.anchor.0, state.anchor.1, state.anchor.2)
        .view(tokens)
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{DropdownOverlay, Message};
    use crate::graphics::Tokens;
    use crate::graphics::widgets::DropdownOption;

    #[test]
    fn the_list_counts_its_options() {
        let options = DropdownOverlay::new().options([
            DropdownOption {
                key: "a".into(),
                label: "A".into(),
                icon: String::new(),
            },
            DropdownOption {
                key: "b".into(),
                label: "B".into(),
                icon: String::new(),
            },
        ]);
        assert_eq!(options.option_count(), 2);
        assert_eq!(DropdownOverlay::height_for(2), 18.0 + 52.0 + 4.0);
    }

    #[test]
    fn a_closed_list_draws_nothing() {
        let closed = DropdownOverlay::new();
        let view: Element<'_, Message, Theme> = closed.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Shrink);
    }
}
