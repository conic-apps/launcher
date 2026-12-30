// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Command palette modes, actions, command tables, row projection, and
//! viewport-reveal geometry.

use iced::widget::image::Handle;
use instance::Instance;

use crate::overlays::command_palette::{
    ActionKind, CommandPaletteItem, SectionKind, SubtitleKind, TitleKind,
};
use crate::overlays::content::controller::{Panel, cached_icon, unknown_icon};

use super::controller::{LABEL_HEIGHT, ROW_HEIGHT, ROW_HEIGHT_TAGGED};

const REVEAL_SLACK: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// The five commands, or the instances when the query matches none of them.
    #[default]
    Root,
    /// The instances alone, selected to launch.
    LaunchInstance,
    /// One instance's five operations.
    InstanceActions,
    /// A site search.
    SearchOnline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    Modrinth,
    CurseForge,
}

impl Source {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Modrinth => "modrinth",
            Self::CurseForge => "curseforge",
        }
    }
}

/// What a row does when it is chosen. Resolved when the list is built rather than
/// from the key on the way out, so a press carrying only an index can find the
/// thing behind it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Action {
    #[default]
    None,
    /// A command that opens a sub-mode; `source` is only read for the online one.
    EnterMode {
        mode: Mode,
        source: Source,
    },
    CreateInstance,
    AddAccount,
    /// Selects the instance and opens the launch screen: the "launch instance"
    /// mode's rows.
    LaunchInstance {
        id: String,
    },
    /// The root mode's instance row: switches the list to that instance's five
    /// operations instead of selecting it.
    EnterInstanceActions {
        id: String,
        name: String,
    },
    /// One operation of an instance's sub-menu. Selecting it switches to the
    /// instance and then presses the matching button in the summary.
    InstanceCommand {
        id: String,
        kind: InstanceCommandKind,
    },
    /// The game screen, then the project's detail panel.
    OpenProject {
        platform: Source,
        subtitle_kind: SubtitleKind,
        id: String,
    },
}

/// Which of the instance summary's buttons an operation stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceCommandKind {
    Launch,
    Settings,
    Content(Panel),
}

/// One of the root mode's five commands: the source title the filter matches,
/// the kind that labels it, its icon and its action.
pub(super) struct Command {
    pub(super) key: &'static str,
    pub(super) title_kind: TitleKind,
    pub(super) title: &'static str,
    pub(super) icon: &'static str,
    pub(super) icon_is_brand: bool,
    pub(super) has_children: bool,
    pub(super) action: Action,
}

pub(super) fn commands() -> [Command; 5] {
    [
        Command {
            key: "launch-instance",
            title_kind: TitleKind::LaunchInstance,
            title: "Launch instance",
            icon: "play",
            icon_is_brand: false,
            has_children: true,
            action: Action::EnterMode {
                mode: Mode::LaunchInstance,
                source: Source::Modrinth,
            },
        },
        Command {
            key: "create-instance",
            title_kind: TitleKind::CreateInstance,
            title: "Create instance",
            icon: "add",
            icon_is_brand: false,
            has_children: false,
            action: Action::CreateInstance,
        },
        Command {
            key: "add-account",
            title_kind: TitleKind::AddAccount,
            title: "Add game profile",
            icon: "user-add",
            icon_is_brand: false,
            has_children: false,
            action: Action::AddAccount,
        },
        Command {
            key: "search-modrinth",
            title_kind: TitleKind::SearchModrinth,
            title: "Search on Modrinth",
            icon: "modrinth",
            icon_is_brand: true,
            has_children: true,
            action: Action::EnterMode {
                mode: Mode::SearchOnline,
                source: Source::Modrinth,
            },
        },
        Command {
            key: "search-curseforge",
            title_kind: TitleKind::SearchCurseForge,
            title: "Search on CurseForge",
            icon: "curseforge",
            icon_is_brand: true,
            has_children: true,
            action: Action::EnterMode {
                mode: Mode::SearchOnline,
                source: Source::CurseForge,
            },
        },
    ]
}

/// One operation of an instance's sub-menu: its filter title, label kind, icon
/// and action.
pub(super) struct InstanceCommand {
    pub(super) key: &'static str,
    pub(super) title_kind: TitleKind,
    pub(super) title: &'static str,
    pub(super) icon: &'static str,
    pub(super) kind: InstanceCommandKind,
}

/// The five operations, in the order the sub-menu lists them.
pub(super) fn instance_commands() -> [InstanceCommand; 5] {
    [
        InstanceCommand {
            key: "instance-launch",
            title_kind: TitleKind::InstanceLaunch,
            title: "Launch",
            icon: "play",
            kind: InstanceCommandKind::Launch,
        },
        InstanceCommand {
            key: "instance-settings",
            title_kind: TitleKind::InstanceSettings,
            title: "Open settings",
            icon: "settings",
            kind: InstanceCommandKind::Settings,
        },
        InstanceCommand {
            key: "instance-saves",
            title_kind: TitleKind::InstanceSaves,
            title: "Open saves list",
            icon: "save-outline",
            kind: InstanceCommandKind::Content(Panel::Saves),
        },
        InstanceCommand {
            key: "instance-mods",
            title_kind: TitleKind::InstanceMods,
            title: "Open mods list",
            icon: "extension-puzzle-outline",
            kind: InstanceCommandKind::Content(Panel::Mods),
        },
        InstanceCommand {
            key: "instance-resourcepacks",
            title_kind: TitleKind::InstanceResourcepacks,
            title: "Open resource packs list",
            icon: "folder-outline",
            kind: InstanceCommandKind::Content(Panel::ResourcePacks),
        },
    ]
}

/// A row as the projection keeps it, before [`Row::item`] resolves its text.
///
/// A title is a *kind* plus the source string, because a string resolved at push
/// time would not follow a language change.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Row {
    /// What a press reports and what the selection is compared against:
    /// `instance-<id>`, `modrinth-<id>`, `curseforge-<id>`, or a command's key.
    pub(super) key: String,
    pub(super) title: String,
    pub(super) title_kind: TitleKind,
    pub(super) author: String,
    pub(super) loaders: Vec<String>,
    pub(super) subtitle: String,
    pub(super) subtitle_kind: SubtitleKind,
    /// The `AppIcon` name, or the site an online result came from.
    pub(super) icon: &'static str,
    /// Whether `icon` is a site mark rather than a glyph, which is inked
    /// differently.
    pub(super) icon_is_brand: bool,
    /// The project's own icon URL; whether one landed is our broken state's test.
    pub(super) icon_url: String,
    /// The bitmap the icon pass decoded, if any.
    pub(super) icon_image: Option<Handle>,
    pub(super) has_children: bool,
    pub(super) action_kind: ActionKind,
    pub(super) section_kind: SectionKind,
    /// The row's offset from the top of the list, heading included.
    pub(super) row_y: f32,
    pub(super) action: Action,
}

impl Row {
    pub(super) fn label_height(&self) -> f32 {
        if self.section_kind == SectionKind::None {
            0.0
        } else {
            LABEL_HEIGHT
        }
    }

    pub(super) fn row_height(&self) -> f32 {
        if self.loaders.is_empty() {
            ROW_HEIGHT
        } else {
            ROW_HEIGHT_TAGGED
        }
    }

    /// Where the row sits in the list: its slot's top, and its own height.
    pub(super) fn span(&self) -> Span {
        Span {
            top: self.row_y,
            height: self.row_height(),
        }
    }

    pub(super) fn item(&self) -> CommandPaletteItem {
        let mut item = CommandPaletteItem::new(self.key.as_str())
            .title(self.title.clone())
            .title_kind(self.title_kind)
            .author(self.author.clone())
            .loaders(self.loaders.clone())
            .subtitle(self.subtitle.clone())
            .subtitle_kind(self.subtitle_kind)
            .icon(self.icon)
            .icon_is_brand(self.icon_is_brand)
            // Drawn whenever the search returned a URL, whether or not the bitmap
            // arrived; the cached or unknown picture is the broken state.
            .has_icon_image(!self.icon_url.is_empty())
            .has_children(self.has_children)
            .row_height(self.row_height())
            .label_height(self.label_height())
            .section_kind(self.section_kind);

        if !self.icon_url.is_empty() {
            let image = self
                .icon_image
                .clone()
                .or_else(|| cached_icon(&self.icon_url))
                .or_else(unknown_icon);
            if let Some(image) = image {
                item = item.icon_image(image);
            }
        }

        item
    }
}

/// One row a site's search returned, before it becomes a [`Row`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteResult {
    pub key: String,
    pub title: String,
    pub author: String,
    pub icon_url: String,
    pub loaders: Vec<String>,
    pub subtitle_kind: SubtitleKind,
    pub platform: Source,
    pub id: String,
}

impl RemoteResult {
    pub(super) fn to_row(&self) -> Row {
        Row {
            key: self.key.clone(),
            title: self.title.clone(),
            author: self.author.clone(),
            loaders: self.loaders.clone(),
            subtitle_kind: self.subtitle_kind,
            // The site's own mark is used as the project icon when the search
            // returned none.
            icon: self.platform.key(),
            icon_is_brand: true,
            icon_url: self.icon_url.clone(),
            action_kind: ActionKind::Open,
            action: Action::OpenProject {
                platform: self.platform,
                subtitle_kind: self.subtitle_kind,
                id: self.id.clone(),
            },
            ..Row::default()
        }
    }
}

/// A row's place in the list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    /// The row's slot, heading included, from the top of the list.
    pub top: f32,
    /// The row's own height, which takes its tags into account.
    pub height: f32,
}

/// The list as the scrollable currently shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    /// The scrollable's offset from the top of the list.
    pub offset: f32,
    /// The scrollable's visible height.
    pub height: f32,
}

/// The offset that brings `span` into `viewport`, or `None` when it is already
/// there.
///
/// The arrived-at edge keeps [`REVEAL_SLACK`] of air, so an arrow key that moved
/// the selection onto a row just past the edge does not leave it flush against
/// it.
pub fn reveal(span: Span, viewport: Viewport) -> Option<f32> {
    let bottom = span.top + span.height;
    let first = viewport.offset;
    let last = viewport.offset + viewport.height;

    if span.top < first {
        Some((span.top - REVEAL_SLACK).max(0.0))
    } else if bottom > last {
        Some((bottom + REVEAL_SLACK - viewport.height).max(0.0))
    } else {
        None
    }
}

/// One instance row: `launch` is the "launch instance" mode's, which launches
/// what it selects; the root mode's offers the instance's operations instead.
pub(super) fn instance_row(instance: &Instance, launch: bool) -> Row {
    let runtime = &instance.config.runtime;
    let loader = runtime.mod_loader_type.as_ref().map(ToString::to_string);

    Row {
        key: format!("instance-{}", instance.id),
        title: instance.config.name.clone(),
        icon: "minecraft",
        subtitle: match &loader {
            Some(loader) => format!("{loader} · {}", runtime.minecraft),
            None => runtime.minecraft.clone(),
        },
        // Only the root mode's row opens a list, so only it gets the chevron.
        has_children: !launch,
        action_kind: if launch {
            ActionKind::Launch
        } else {
            ActionKind::Open
        },
        action: if launch {
            Action::LaunchInstance {
                id: instance.id.clone(),
            }
        } else {
            Action::EnterInstanceActions {
                id: instance.id.clone(),
                name: instance.config.name.clone(),
            }
        },
        ..Row::default()
    }
}

pub(super) fn command_row(command: &Command, first: bool) -> Row {
    Row {
        key: command.key.to_owned(),
        title: command.title.to_owned(),
        title_kind: command.title_kind,
        icon: command.icon,
        icon_is_brand: command.icon_is_brand,
        has_children: command.has_children,
        action_kind: ActionKind::Open,
        section_kind: if first {
            SectionKind::Commands
        } else {
            SectionKind::None
        },
        action: command.action.clone(),
        ..Row::default()
    }
}

pub(super) fn instance_command_row(command: &InstanceCommand, id: &str) -> Row {
    Row {
        key: command.key.to_owned(),
        title: command.title.to_owned(),
        title_kind: command.title_kind,
        icon: command.icon,
        action_kind: ActionKind::Open,
        action: Action::InstanceCommand {
            id: id.to_owned(),
            kind: command.kind,
        },
        ..Row::default()
    }
}

/// The mod loader type, or "vanilla" when there is none, as the instance filter
/// compares it.
pub(super) fn loader_name(instance: &Instance) -> String {
    instance
        .config
        .runtime
        .mod_loader_type
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_else(|| "vanilla".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_heights_follow_the_stylesheet() {
        let plain = Row::default();
        assert_eq!(plain.row_height(), ROW_HEIGHT);
        assert_eq!(plain.label_height(), 0.0);

        let tagged = Row {
            loaders: vec!["fabric".to_owned()],
            ..Row::default()
        };
        assert_eq!(tagged.row_height(), ROW_HEIGHT_TAGGED);

        let headed = Row {
            section_kind: SectionKind::Commands,
            ..Row::default()
        };
        assert_eq!(headed.label_height(), LABEL_HEIGHT);
    }

    #[test]
    fn the_sites_have_stable_keys() {
        assert_eq!(Source::Modrinth.key(), "modrinth");
        assert_eq!(Source::CurseForge.key(), "curseforge");
    }

    #[test]
    fn reveal_leaves_a_visible_row_alone() {
        let span = Span {
            top: 100.0,
            height: ROW_HEIGHT,
        };
        let viewport = Viewport {
            offset: 0.0,
            height: 320.0,
        };

        assert_eq!(reveal(span, viewport), None);
    }

    #[test]
    fn reveal_scrolls_a_row_below_the_edge_by_its_slack() {
        let span = Span {
            top: 400.0,
            height: ROW_HEIGHT,
        };
        let viewport = Viewport {
            offset: 0.0,
            height: 320.0,
        };

        // 440 is the row's bottom; it lands 8px above the viewport's own bottom.
        assert_eq!(reveal(span, viewport), Some(440.0 + REVEAL_SLACK - 320.0));
    }

    #[test]
    fn reveal_scrolls_a_row_above_the_edge_and_stops_at_the_top() {
        let viewport = Viewport {
            offset: 128.0,
            height: 320.0,
        };

        assert_eq!(
            reveal(
                Span {
                    top: 80.0,
                    height: ROW_HEIGHT
                },
                viewport
            ),
            Some(80.0 - REVEAL_SLACK)
        );
        assert_eq!(
            reveal(
                Span {
                    top: 4.0,
                    height: ROW_HEIGHT
                },
                viewport
            ),
            Some(0.0)
        );
    }
}
