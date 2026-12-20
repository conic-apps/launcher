// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The widget styles the design system is built from.
//!
//! Every function takes the resolved [`Tokens`] and the widget's class, and
//! returns the style iced's widget of that kind expects. Call sites pass
//! `.style(move |_, status| tokens.button(ButtonClass::Default, status))`, so a
//! color is never written into a view.
//!
//! Two things iced cannot express are handled here rather than at call sites:
//!
//! * There is no per-widget opacity, so a disabled control's colors carry the
//!   alpha Slint's `opacity` would have applied.
//! * There is no per-widget transform, so the press/hover scale of
//!   `Rectangles`'s `transform-scale` lives in [`iced::widget::Scaled`].

use iced::widget::button;
use iced::widget::{
    checkbox, container, pick_list, progress_bar, scrollable, slider, text_input, toggler,
};
use iced::{Background, Border, Color, Shadow};

use crate::graphics::theme::Tokens;

/// `Slint`'s `Rectangle.opacity` has no iced counterpart; a disabled control
/// paints its colors at this alpha instead.
const DISABLED: f32 = 0.5;

/// `transparentize(0.15)`.
const HOVER_SOLID: f32 = 0.85;

/// `transparentize(0.1)`, the default label alpha of every control.
const LABEL: f32 = 0.9;

/// What a button paints behind its label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonClass {
    /// The default surface, with the hover and pressed states on top.
    Default,
}

/// `controls/button.slint`'s per-instance overrides. `None` keeps the default,
/// which is how the `.slint` component's `transparent` sentinel behaves.
#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonOverrides {
    pub background: Option<Color>,
    pub border_color: Option<Color>,
    pub hover_background: Option<Color>,
    pub text_color: Option<Color>,
    pub hover_text_color: Option<Color>,
    pub radius: Option<f32>,
}

impl Tokens {
    /// `controls/button.slint`.
    pub fn button(
        &self,
        class: ButtonClass,
        overrides: ButtonOverrides,
        enabled: bool,
        status: button::Status,
    ) -> button::Style {
        let ButtonClass::Default = class;

        let pressed = matches!(status, button::Status::Pressed);
        let hovered = matches!(status, button::Status::Hovered);

        let background = match overrides.background {
            Some(color) => color,
            None if pressed => self.surface_2,
            None if hovered => overrides
                .hover_background
                .unwrap_or_else(|| alpha(self.surface_2, HOVER_SOLID)),
            None => self.controllers_background,
        };

        let label = overrides
            .text_color
            .unwrap_or_else(|| alpha(self.default_text_color, LABEL));
        let label = match overrides.hover_text_color {
            Some(color) if hovered => color,
            _ => label,
        };

        let border_color = overrides.border_color.unwrap_or(self.controllers_border);

        let mut style = button::Style {
            background: Some(Background::Color(background)),
            text_color: label,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: (overrides.radius.unwrap_or(self.controllers_border_radius)).into(),
            },
            shadow: Shadow::default(),
            snap: true,
        };

        if !enabled {
            style.background = style.background.map(|background| match background {
                Background::Color(color) => Background::Color(alpha(color, DISABLED)),
                gradient => gradient,
            });
            style.text_color = alpha(style.text_color, DISABLED);
            style.border.color = alpha(style.border.color, DISABLED);
        }

        style
    }

    /// A plain surface: panels, rows and the dialog body all sit on one.
    pub fn container(&self, class: ContainerClass) -> container::Style {
        let (background, border_width, border_color, radius) = match class {
            ContainerClass::Panel => (self.controllers_background, 0.0, Color::TRANSPARENT, 0.0),
            ContainerClass::Card => (
                self.card_background,
                1.0,
                self.card_border,
                self.controllers_border_radius,
            ),
            ContainerClass::Dialog => (
                self.dialog_background,
                1.0,
                self.dialog_border,
                self.dialog_border_radius,
            ),
            ContainerClass::SettingItem => (
                self.setting_item_background,
                0.0,
                Color::TRANSPARENT,
                self.controllers_border_radius,
            ),
            ContainerClass::Transparent => (Color::TRANSPARENT, 0.0, Color::TRANSPARENT, 0.0),
        };

        container::Style {
            text_color: Some(self.default_text_color),
            background: Some(Background::Color(background)),
            border: Border {
                color: border_color,
                width: border_width,
                radius: radius.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// `controls/input.slint`.
    pub fn text_input(&self, status: text_input::Status) -> text_input::Style {
        let focused = matches!(status, text_input::Status::Focused { .. });

        text_input::Style {
            background: Background::Color(self.controllers_background),
            border: Border {
                color: if focused {
                    self.controllers_outline_focus
                } else {
                    self.controllers_border
                },
                width: 1.0,
                radius: self.controllers_border_radius.into(),
            },
            icon: self.overlay_1,
            placeholder: self.overlay_1,
            value: self.default_text_color,
            selection: alpha(self.lavender, 0.4),
        }
    }

    /// `controls/checkbox.slint`.
    pub fn checkbox(&self, status: checkbox::Status) -> checkbox::Style {
        let hovered = matches!(
            status,
            checkbox::Status::Hovered { .. } | checkbox::Status::Active { .. }
        );

        checkbox::Style {
            background: Background::Color(if hovered {
                self.controllers_background_hover
            } else {
                self.controllers_background
            }),
            icon_color: self.lavender,
            border: Border {
                color: self.controllers_border,
                width: 1.0,
                radius: (self.controllers_border_radius * 0.5).into(),
            },
            text_color: Some(self.default_text_color),
        }
    }

    /// `controls/switch.slint`.
    pub fn toggler(&self, active: bool, status: toggler::Status) -> toggler::Style {
        let hovered = matches!(status, toggler::Status::Hovered { .. });

        toggler::Style {
            background: Background::Color(if active {
                self.toggle_switch_active
            } else {
                self.toggle_switch_background
            }),
            background_border_width: 1.0,
            background_border_color: self.toggle_switch_outline,
            foreground: Background::Color(if active {
                self.default_text_color
            } else {
                self.toggle_switch_button
            }),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
            text_color: Some(if hovered {
                self.default_text_color
            } else {
                alpha(self.default_text_color, LABEL)
            }),
            border_radius: None,
            padding_ratio: 0.1,
        }
    }

    /// `controls/slider-bar.slint`: the rail is the unfilled track, the bar the
    /// filled one, and the handle is round.
    pub fn slider(&self, status: slider::Status) -> slider::Style {
        let hovered_or_dragged = !matches!(status, slider::Status::Active);
        let radius = 10.0;

        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(self.controllers_background),
                    Background::Color(if hovered_or_dragged {
                        self.lavender
                    } else {
                        self.overlay_1
                    }),
                ),
                width: 4.0,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: radius.into(),
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 7.0 },
                background: Background::Color(self.default_text_color),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        }
    }

    /// `controls/progress.slint`.
    pub fn progress_bar(&self, accent: Option<Color>) -> progress_bar::Style {
        progress_bar::Style {
            background: Background::Color(self.controllers_background),
            bar: Background::Color(accent.unwrap_or(self.lavender)),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: (self.controllers_border_radius * 0.5).into(),
            },
        }
    }

    /// `controls/dropdown-select.slint` and `controls/select.slint`.
    pub fn pick_list(&self, status: pick_list::Status) -> pick_list::Style {
        let opened = matches!(status, pick_list::Status::Opened { .. });

        pick_list::Style {
            text_color: self.default_text_color,
            placeholder_color: self.overlay_1,
            handle_color: self.overlay_1,
            background: Background::Color(if opened {
                self.controllers_background_focus
            } else {
                self.controllers_background
            }),
            border: Border {
                color: self.controllers_border,
                width: 1.0,
                radius: self.controllers_border_radius.into(),
            },
        }
    }

    /// `containers/scroll-view.slint`: a transparent viewport with a slim,
    /// pill-rounded thumb that brightens while hovered or dragged.
    pub fn scrollable(&self, status: scrollable::Status) -> scrollable::Style {
        let (vertical_hot, horizontal_hot) = match status {
            scrollable::Status::Active { .. } => (false, false),
            scrollable::Status::Hovered {
                is_horizontal_scrollbar_hovered,
                is_vertical_scrollbar_hovered,
                ..
            } => (
                is_vertical_scrollbar_hovered,
                is_horizontal_scrollbar_hovered,
            ),
            scrollable::Status::Dragged {
                is_horizontal_scrollbar_dragged,
                is_vertical_scrollbar_dragged,
                ..
            } => (
                is_vertical_scrollbar_dragged,
                is_horizontal_scrollbar_dragged,
            ),
        };

        let rail = |hot: bool| {
            let scroller = scrollable::Scroller {
                background: Background::Color(alpha(self.text, if hot { 0.55 } else { 0.35 })),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 999.0.into(),
                },
            };

            scrollable::Rail {
                background: None,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 0.0.into(),
                },
                scroller,
            }
        };

        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail(vertical_hot),
            horizontal_rail: rail(horizontal_hot),
            gap: None,
            auto_scroll: scrollable::AutoScroll {
                background: Background::Color(self.surface_2),
                border: Border {
                    color: self.controllers_border,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                shadow: Shadow::default(),
                icon: self.default_text_color,
            },
        }
    }
}

/// What a container is: the four surfaces the interface is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerClass {
    /// A bare surface with no border: the window body, a sidebar.
    Panel,
    /// `Theme.card-background` and `Theme.card-border`.
    Card,
    /// `Theme.dialog-background` and `Theme.dialog-border`.
    Dialog,
    /// `Theme.setting-item-background`.
    SettingItem,
    /// No paint at all, for layout-only wrappers.
    Transparent,
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
