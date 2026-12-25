// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The sort and group selectors of
//! the instance list's toolbar.
//!
//! The head is a surface-1 label chip, the selected option's label and a 14px
//! chevron, in one surface-0 box with a 4px radius. The list is the app-root
//! dropdown-overlay panel: pressing the head reports an anchor, a current key, the
//! options and the owner id so
//! the shell can fill the app-root dropdown and route the chosen key back.
//!
//! `overflow: elide` on the selected label is still a one-line clip: iced shapes
//! no ellipsis in this field.

use iced::widget::{container, row, text};
use iced::{Element, Length, Padding, Pixels};

use crate::graphics::widgets::DropdownAction;
use crate::graphics::widgets::controls::dropdown::{
    DropdownAnchor, DropdownChevron, DropdownOption,
};

/// `height: 25px`.
const HEIGHT: f32 = 25.0;

/// `border-radius: 4px`, on the root and on the label chip.
const RADIUS: f32 = 4.0;

/// `font-size: 13px` on the chip's label and on the selection.
const TEXT_SIZE: f32 = 13.0;

/// The label chip's `padding-left` and `padding-right`.
const LABEL_PADDING_X: f32 = 12.0;

/// The selected box's `padding-left` and `padding-right`.
const SELECTED_PADDING_X: f32 = 12.0;

/// `AppIcon { size: 14px }`, the chevron.
const CHEVRON_SIZE: f32 = 14.0;

/// `Theme.default-text-color.transparentize(0.1)` on the chip, the selection and
/// the chevron.
const LABEL_ALPHA: f32 = 0.9;

/// The list a head opens, or the press that closes it.
#[derive(Debug, Clone, PartialEq)]
pub enum DropdownEvent {
    Open {
        anchor: DropdownAnchor,
        options: Vec<DropdownOption>,
        current: String,
        owner: String,
    },
    Close,
}

/// This dropdown's messages.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    Dropdown(DropdownEvent),
}

/// Which list the selector opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Sort,
    Group,
}

impl Kind {
    fn label(self) -> &'static str {
        use crate::i18n::game::instance_list_dropdown as text;

        match self {
            Self::Sort => text::sort(),
            Self::Group => text::group(),
        }
    }

    fn options(self) -> Vec<DropdownOption> {
        use crate::i18n::game::instance_list_dropdown as text;

        let entries: &[(&str, &'static str)] = match self {
            Self::Sort => &[
                ("name", text::name()),
                ("version", text::version()),
                ("playtime", text::play_time()),
                ("lastplay", text::last_played()),
            ],
            Self::Group => &[("none", text::ungrouped()), ("loader", text::mod_loader())],
        };

        entries
            .iter()
            .map(|(key, label)| DropdownOption {
                key: (*key).to_string(),
                label: (*label).to_string(),
                icon: String::new(),
            })
            .collect()
    }

    fn selected(self, key: &str) -> &'static str {
        use crate::i18n::game::instance_list_dropdown as text;

        match self {
            Self::Sort => match key {
                "name" => text::name(),
                "version" => text::version(),
                "lastplay" => text::last_played(),
                _ => text::play_time(),
            },
            Self::Group if key == "loader" => text::mod_loader(),
            Self::Group => text::ungrouped(),
        }
    }
}

/// A sort or group selector.
pub struct InstanceListDropdown {
    kind: Kind,
    selected_key: String,
    dropdown_id: String,
    opened: bool,
}

impl InstanceListDropdown {
    /// The defaults: no key and the `instance-list` id.
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            selected_key: String::new(),
            dropdown_id: "instance-list".to_string(),
            opened: false,
        }
    }

    /// `selected-key`: the key the menu marks as current.
    pub fn selected_key(mut self, selected_key: impl Into<String>) -> Self {
        self.selected_key = selected_key.into();
        self
    }

    /// `dropdown-id`: the owner the app-root dropdown routes a choice back to.
    pub fn dropdown_id(mut self, dropdown_id: impl Into<String>) -> Self {
        self.dropdown_id = dropdown_id.into();
        self
    }

    /// `opened`: the chevron turns over while this dropdown is the open one.
    pub fn opened(mut self, opened: bool) -> Self {
        self.opened = opened;
        self
    }

    /// The id this dropdown was given.
    pub fn id(&self) -> &str {
        &self.dropdown_id
    }

    pub fn view(&self, tokens: crate::graphics::Tokens) -> Element<'static, Message> {
        let options = self.kind.options();
        let current = self.selected_key.clone();
        let owner = self.dropdown_id.clone();
        let on_action = move |action: DropdownAction| {
            Message::Dropdown(match action {
                DropdownAction::Open(anchor) => DropdownEvent::Open {
                    anchor,
                    options: options.clone(),
                    current: current.clone(),
                    owner: owner.clone(),
                },
                DropdownAction::Close => DropdownEvent::Close,
            })
        };

        crate::graphics::widgets::DropdownTrigger::bare(
            Length::Fill,
            HEIGHT,
            self.opened,
            self.head(tokens),
            std::rc::Rc::new(on_action),
        )
        .into()
    }

    /// The chip, the selection and the chevron: the pixels of the head.
    fn head(&self, tokens: crate::graphics::Tokens) -> Element<'static, Message> {
        let label = alpha(tokens.default_text_color, LABEL_ALPHA);

        let chip = container(
            text(self.kind.label())
                .size(Pixels(TEXT_SIZE))
                .font(tokens.body_font())
                .color(label),
        )
        .height(Length::Fixed(HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: LABEL_PADDING_X,
            bottom: 0.0,
            left: LABEL_PADDING_X,
        })
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| filled(tokens.surface_1, RADIUS));

        let chevron: Element<'static, Message> = DropdownChevron::new(tokens, CHEVRON_SIZE)
            .opened(self.opened)
            .into();

        let selected = container(
            text(self.kind.selected(&self.selected_key))
                .size(Pixels(TEXT_SIZE))
                .font(tokens.body_font())
                .color(label)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .width(Length::Fill)
        .clip(true);

        let selection = container(row![selected, chevron].align_y(iced::Alignment::Center))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: SELECTED_PADDING_X,
                bottom: 0.0,
                left: SELECTED_PADDING_X,
            })
            .align_y(iced::alignment::Vertical::Center)
            .clip(true);

        container(row![chip, selection].height(Length::Fixed(HEIGHT)))
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .style(move |_| filled(tokens.surface_0, RADIUS))
            .into()
    }
}

fn filled(color: iced::Color, radius: f32) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(iced::Background::Color(color)),
        border: iced::Border {
            color: iced::Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        ..iced::widget::container::Style::default()
    }
}

fn alpha(mut color: iced::Color, alpha: f32) -> iced::Color {
    color.a *= alpha;
    color
}
