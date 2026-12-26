// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The sort and group selectors of the instance list's toolbar.
//!
//! Pressing the head reports an anchor, the options, the current key and the
//! owner id so the shell can fill the app-root dropdown and route the chosen key
//! back. iced clips the selected label instead of shaping an ellipsis.

use iced::widget::{container, row, text};
use iced::{Element, Length, Padding, Pixels};

use super::controller::view_state::{GroupMode, SortMode};
use crate::graphics::widgets::DropdownAction;
use crate::graphics::widgets::controls::dropdown::{
    DropdownAnchor, DropdownChevron, DropdownOption,
};

const HEIGHT: f32 = 25.0;

const RADIUS: f32 = 4.0;

const TEXT_SIZE: f32 = 13.0;

const LABEL_PADDING_X: f32 = 12.0;

const SELECTED_PADDING_X: f32 = 12.0;

const CHEVRON_SIZE: f32 = 14.0;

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
        use crate::localization::game::instance_list_dropdown as text;

        match self {
            Self::Sort => text::sort(),
            Self::Group => text::group(),
        }
    }

    fn options(self) -> Vec<DropdownOption> {
        let entries: Vec<(&'static str, &'static str)> = match self {
            Self::Sort => [
                SortMode::Name,
                SortMode::Version,
                SortMode::Playtime,
                SortMode::LastPlay,
            ]
            .into_iter()
            .map(|mode| (mode.key(), sort_label(mode)))
            .collect(),
            Self::Group => [GroupMode::None, GroupMode::Loader]
                .into_iter()
                .map(|mode| (mode.key(), group_label(mode)))
                .collect(),
        };

        entries
            .into_iter()
            .map(|(key, label)| DropdownOption {
                key: key.to_string(),
                label: label.to_string(),
                icon: String::new(),
            })
            .collect()
    }
}

fn sort_label(mode: SortMode) -> &'static str {
    use crate::localization::game::instance_list_dropdown as text;

    match mode {
        SortMode::Name => text::name(),
        SortMode::Version => text::version(),
        SortMode::LastPlay => text::last_played(),
        SortMode::Playtime => text::play_time(),
    }
}

fn group_label(mode: GroupMode) -> &'static str {
    use crate::localization::game::instance_list_dropdown as text;

    match mode {
        GroupMode::Loader => text::mod_loader(),
        GroupMode::None => text::ungrouped(),
    }
}

/// The current selection, matching the dropdown's kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Selected {
    Sort(SortMode),
    Group(GroupMode),
}

impl Selected {
    fn key(self) -> &'static str {
        match self {
            Self::Sort(mode) => mode.key(),
            Self::Group(mode) => mode.key(),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Sort(mode) => sort_label(mode),
            Self::Group(mode) => group_label(mode),
        }
    }
}

/// A sort or group selector.
pub struct InstanceListDropdown {
    kind: Kind,
    selected: Selected,
    dropdown_id: String,
    opened: bool,
}

impl InstanceListDropdown {
    /// The defaults: the default mode and the dropdown id.
    pub fn new(kind: Kind) -> Self {
        let selected = match kind {
            Kind::Sort => Selected::Sort(SortMode::default()),
            Kind::Group => Selected::Group(GroupMode::default()),
        };
        Self {
            kind,
            selected,
            dropdown_id: "instance-list".to_string(),
            opened: false,
        }
    }

    /// The sort the menu marks as current.
    pub fn selected_sort(mut self, selected: SortMode) -> Self {
        self.selected = Selected::Sort(selected);
        self
    }

    /// The group the menu marks as current.
    pub fn selected_group(mut self, selected: GroupMode) -> Self {
        self.selected = Selected::Group(selected);
        self
    }

    pub fn dropdown_id(mut self, dropdown_id: impl Into<String>) -> Self {
        self.dropdown_id = dropdown_id.into();
        self
    }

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
        let current = self.selected.key().to_string();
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
            text(self.selected.label())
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
