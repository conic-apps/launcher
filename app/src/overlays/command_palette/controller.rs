// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Four modes over one list. The root mode
//! offers the five fixed commands and, when the query matches none, the instance
//! list; `launch-instance` offers the instances alone; `instance-actions` the five
//! operations of one instance; `search-online` whatever Modrinth or CurseForge
//! has for the keyword. Rows carry label *kinds* rather than translated text, so a
//! language change re-resolves them: [`command_palette`] resolves against the catalogue
//! in `Shared::i18n` every time the layer builds the overlay.
//!
//! [`CommandPalette`] is the projection, owned by the shell; its methods are its
//! acts:
//!
//! * `open` / `open_with` — the instance list is read on the runtime and the
//!   projection is reset when it lands, so opening does not wait on a read of
//!   every `instance.toml`: [`CommandPalette::open`] and [`Message::Instances`].
//! * `toggle`, `close`, `enter_mode`, `enter_instance_actions`, `back_to_root` —
//!   the same methods. The mode is one value and the way back is the root, which
//!   is one level deep; there is no stack to keep.
//! * `rebuild` / `publish` — the rows, their heights and offsets and the
//!   selection, rebuilt whenever the query, the mode or the results change and
//!   *not* when only icons land: [`CommandPalette::publish`].
//! * `attach_icons`, `apply_online_results` — [`CommandPalette::attach_icons`] and
//!   [`CommandPalette::apply_results`], each under the token that makes a late
//!   answer stale.
//! * `filtered`, `move_selection`, `select`, `push_selection`, `keyword`,
//!   `hover` — the same, except that `hover` is [`CommandPalette::key_of`]: the
//!   row the pointer is over is transient, so it is the layer's
//!   (`CommandPaletteOverlay::hovered_key`) and this module only says which key
//!   that is.
//! * `click` and `perform` — [`CommandPalette::click`] and
//!   [`CommandPalette::perform`], which return the [`Action`] they cannot carry
//!   out: the launch flow, the game screen's selection and open-content calls, the
//!   instance settings drawer and the content detail panels are other surfaces',
//!   and a `Message` has no way to hand one back to the shell. The acts that only
//!   need `Shared` — the two dialogs, the navigation — are performed here.
//! * `query_changed`, `reset_search` — [`CommandPalette::query_changed`] and the
//!   250ms debounce it arms.
//! * `run_search` — [`CommandPalette::search`], which settles the search's state
//!   and hands back the [`Request`] the update runs through `search.rs`.
//!
//! # What is the caller's
//!
//! * **The scroll into view.** [`reveal`] is that arithmetic and
//!   [`CommandPalette::selected_span`] is the row it acts on; the
//!   shell owns the list's offset and the task. [`CommandPalette::items_seq`]
//!   and `selected_seq` are the two beats it fires on.
//! * **The keys.** [`subscription`] maps them; the shell mounts it and leaves the
//!   open command palette's Escape, Enter and arrows to it.
//! * **The panel's phase machine**: the 16ms `starting` frame, the 150ms entrance,
//!   the 120ms leave and the 200ms `results-height` ease are the overlay's, next
//!   to the panel that draws them.
//! * **The shell's actions.** [`Action::LaunchInstance`],
//!   [`Action::InstanceCommand`] and [`Action::OpenProject`] come back to the
//!   shell: the launch flow, the game screen's selection and open-content calls,
//!   the instance settings drawer and the content detail panels are other
//!   surfaces'.
//!
//! # Gaps
//!
//! * **The app-wide Escape.** The command palette closes itself on its own Escape; the
//!   other surfaces' closes are still owed by the shell's escape.

use std::time::Duration;

use crate::overlays::command_palette::{CommandPaletteItem, CommandPaletteOverlay, EmptyKind};

use super::search;
use crate::overlays::content::controller::{cached_icon, resolve_icon, unknown_icon};
use crate::overlays::content::model::PendingImage;

use iced::keyboard::{Key, key};
use iced::widget::image::Handle;
use iced::{Subscription, Task};
use instance::{Instance, SortBy};

use crate::i18n::Lang;
use crate::screens::Navigation;
use crate::screens::Screen;
use crate::shared::{Dialog, Dialogs, Shared};

/// The search debounce: a keystroke restarts this deadline, and the search runs
/// when it elapses.
pub const SEARCH_DELAY: Duration = Duration::from_millis(250);

/// The page size one search asks for, which is `search.rs`'s to pass on.
pub const SEARCH_LIMIT: usize = 20;

/// How long one project icon may take before the row keeps the site's mark.
///
/// The shared client has no timeout of its own, so a CDN that accepts the
/// connection and then says nothing would hold the icon pass open indefinitely —
/// and with it the next search's. `search.rs`'s to apply.
pub const ICON_TIMEOUT: Duration = Duration::from_secs(10);

/// `.section-label`'s box plus 4px, so the heading does not sit flush on the row
/// under it.
pub const LABEL_HEIGHT: f32 = 23.0;

/// `.command-palette-item` with no loader tags: `padding: 8px 10px` around the 24px icon
/// box, which is taller than the 13px title line.
pub const ROW_HEIGHT: f32 = 40.0;

/// The same row with the tag line, whose `.item-main` is 30px.
pub const ROW_HEIGHT_TAGGED: f32 = 46.0;

/// `reveal-selected`'s 8px of slack past either edge.
const REVEAL_SLACK: f32 = 8.0;

/// The i18n context every string in this file resolves under.
const CONTEXT: &str = "CommandText";

/// The command palette's four modes, `CommandPaletteState.mode`.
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

impl Mode {
    /// The name the projection holds and the ported overlay reads.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Root => "root",
            Self::LaunchInstance => "launch-instance",
            Self::InstanceActions => "instance-actions",
            Self::SearchOnline => "search-online",
        }
    }

    /// The mode `kind` names, which is what an [`Action::EnterMode`] carries.
    /// Anything else is the root.
    pub const fn from_name(kind: &str) -> Self {
        match kind.as_bytes() {
            b"launch-instance" => Self::LaunchInstance,
            b"instance-actions" => Self::InstanceActions,
            b"search-online" => Self::SearchOnline,
            _ => Self::Root,
        }
    }
}

/// `CommandPaletteState.source`: which site `search-online` searches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    Modrinth,
    CurseForge,
}

impl Source {
    /// The name the projection holds, and the site a row's brand mark draws.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Modrinth => "modrinth",
            Self::CurseForge => "curseforge",
        }
    }

    /// The site `name` names, defaulting to Modrinth.
    pub const fn from_name(name: &str) -> Self {
        match name.as_bytes() {
            b"curseforge" => Self::CurseForge,
            _ => Self::Modrinth,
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
        id: String,
    },
}

/// Which of the instance summary's buttons an operation stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceCommandKind {
    Launch,
    Settings,
    /// What the game screen's open-content call takes: "saves" | "mods" |
    /// "resourcepacks".
    Content(&'static str),
}

/// One of the root mode's five commands.
///
/// `title` is the source string the *filter* matches against; the row shows
/// [`title`], the translated form of `title_kind`.
struct Command {
    key: &'static str,
    title_kind: &'static str,
    title: &'static str,
    icon: &'static str,
    has_children: bool,
    action: Action,
}

fn commands() -> [Command; 5] {
    [
        Command {
            key: "launch-instance",
            title_kind: "launch-instance",
            title: "Launch instance",
            icon: "play",
            has_children: true,
            action: Action::EnterMode {
                mode: Mode::LaunchInstance,
                source: Source::Modrinth,
            },
        },
        Command {
            key: "create-instance",
            title_kind: "create-instance",
            title: "Create instance",
            icon: "add",
            has_children: false,
            action: Action::CreateInstance,
        },
        Command {
            key: "add-account",
            title_kind: "add-account",
            title: "Add game profile",
            icon: "user-add",
            has_children: false,
            action: Action::AddAccount,
        },
        Command {
            key: "search-modrinth",
            title_kind: "search-modrinth",
            title: "Search on Modrinth",
            icon: "modrinth",
            has_children: true,
            action: Action::EnterMode {
                mode: Mode::SearchOnline,
                source: Source::Modrinth,
            },
        },
        Command {
            key: "search-curseforge",
            title_kind: "search-curseforge",
            title: "Search on CurseForge",
            icon: "curseforge",
            has_children: true,
            action: Action::EnterMode {
                mode: Mode::SearchOnline,
                source: Source::CurseForge,
            },
        },
    ]
}

/// One operation of an instance's sub-menu.
///
/// `title` is the source string the filter matches, like [`Command::title`]; the
/// row draws [`title`] of `title_kind`.
struct InstanceCommand {
    key: &'static str,
    title_kind: &'static str,
    title: &'static str,
    icon: &'static str,
    kind: InstanceCommandKind,
}

/// The five operations, in the order the sub-menu lists them.
fn instance_commands() -> [InstanceCommand; 5] {
    [
        InstanceCommand {
            key: "instance-launch",
            title_kind: "instance-launch",
            title: "Launch",
            icon: "play",
            kind: InstanceCommandKind::Launch,
        },
        InstanceCommand {
            key: "instance-settings",
            title_kind: "instance-settings",
            title: "Open settings",
            icon: "settings",
            kind: InstanceCommandKind::Settings,
        },
        InstanceCommand {
            key: "instance-saves",
            title_kind: "instance-saves",
            title: "Open saves list",
            icon: "save-outline",
            kind: InstanceCommandKind::Content("saves"),
        },
        InstanceCommand {
            key: "instance-mods",
            title_kind: "instance-mods",
            title: "Open mods list",
            icon: "extension-puzzle-outline",
            kind: InstanceCommandKind::Content("mods"),
        },
        InstanceCommand {
            key: "instance-resourcepacks",
            title_kind: "instance-resourcepacks",
            title: "Open resource packs list",
            icon: "folder-outline",
            kind: InstanceCommandKind::Content("resourcepacks"),
        },
    ]
}

/// A row as the projection keeps it, before [`Row::item`] resolves its text.
///
/// A title is a *kind* plus the source string, because a string resolved at push
/// time would not follow a language change.
#[derive(Debug, Clone, Default, PartialEq)]
struct Row {
    /// What a press reports and what the selection is compared against:
    /// `instance-<id>`, `modrinth-<id>`, `curseforge-<id>`, or a command's key.
    key: String,
    title: String,
    /// `""` for a title that is data (an instance's name, a project's), else the
    /// key of the command or operation it names.
    title_kind: &'static str,
    author: String,
    loaders: Vec<String>,
    subtitle: String,
    /// `""`, or the project type the subtitle names.
    subtitle_kind: &'static str,
    /// The `AppIcon` name, or the site an online result came from.
    icon: &'static str,
    /// Whether `icon` is a site mark rather than a glyph, which is inked
    /// differently.
    icon_is_brand: bool,
    /// The project's own icon URL; whether one landed is our broken state's test.
    icon_url: String,
    /// The bitmap the icon pass decoded, if any.
    icon_image: Option<Handle>,
    has_children: bool,
    /// `"open"` | `"launch"`, the footer hint's key.
    action_kind: &'static str,
    /// `""` | `"commands"` | `"instances"` | `"results"`, the heading's key.
    section_kind: &'static str,
    /// The row's offset from the top of the list, heading included.
    row_y: f32,
    action: Action,
}

impl Row {
    fn label_height(&self) -> f32 {
        if self.section_kind.is_empty() {
            0.0
        } else {
            LABEL_HEIGHT
        }
    }

    fn row_height(&self) -> f32 {
        if self.loaders.is_empty() {
            ROW_HEIGHT
        } else {
            ROW_HEIGHT_TAGGED
        }
    }

    /// Where the row sits in the list: its slot's top, and its own height.
    fn span(&self) -> Span {
        Span {
            top: self.row_y,
            height: self.row_height(),
        }
    }

    /// The ported row, with every key resolved against `lang`.
    fn item(&self, lang: Lang) -> CommandPaletteItem {
        let mut item = CommandPaletteItem::new(self.key.as_str())
            .title(title(lang, self.title_kind, &self.title))
            .title_kind(self.title_kind)
            .author(author(lang, &self.author))
            .loaders(self.loaders.clone())
            .subtitle(subtitle(lang, self.subtitle_kind, &self.subtitle))
            .subtitle_kind(self.subtitle_kind)
            .icon(self.icon)
            .icon_is_brand(self.icon_is_brand)
            // Drawn whenever the search returned a URL, whether or not the bitmap
            // arrived; the cached or unknown picture is the broken state.
            .has_icon_image(!self.icon_url.is_empty())
            .has_children(self.has_children)
            .row_height(self.row_height())
            .label_height(self.label_height())
            .section_kind(section(lang, self.section_kind));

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
    /// `""` when the site says nothing the command palette has a word for.
    pub subtitle_kind: &'static str,
    pub platform: Source,
    pub id: String,
}

impl RemoteResult {
    fn to_row(&self) -> Row {
        Row {
            key: self.key.clone(),
            title: self.title.clone(),
            author: self.author.clone(),
            loaders: self.loaders.clone(),
            subtitle_kind: self.subtitle_kind,
            // The site's own mark is used as the project icon when the search
            // returned none.
            icon: self.platform.name(),
            icon_is_brand: true,
            icon_url: self.icon_url.clone(),
            action_kind: "open",
            action: Action::OpenProject {
                platform: self.platform,
                id: self.id.clone(),
            },
            ..Row::default()
        }
    }
}

/// The instance an "instance-actions" sub-menu belongs to, and the name the
/// breadcrumb shows for it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Target {
    id: String,
    name: String,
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

/// The search a live debounce beat asks for, for its client to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The token the answer must come back under; [`CommandPalette::apply_results`]
    /// drops one for any other.
    pub token: u64,
    /// The trimmed query.
    pub keyword: String,
    pub source: Source,
}

/// `CommandPaletteState`, as the command palette's own value.
///
/// Everything here is either a projection of the domain or a choice the command palette
/// alone reads. The pointer's row and the list's scroll are not: both are
/// transient, so they stay with the layer that draws them.
#[derive(Clone, Default)]
pub struct CommandPalette {
    visible: bool,
    mode: Mode,
    source: Source,
    query: String,
    target: Option<Target>,
    /// The rows on screen, each carrying its heading's height and its offset.
    rows: Vec<Row>,
    /// The online search's rows, which the list draws while the mode is online.
    results: Vec<Row>,
    /// The instance list, read on the way in.
    instances: Vec<Instance>,
    selected: usize,
    /// The key of the selected row: the selection is *drawn* by key, so a list
    /// that changes under a stable index still marks the row it had.
    selected_key: String,
    /// Bumped whenever the selected key changes, which is when the layer reveals
    /// the row.
    selected_seq: u64,
    /// Bumped whenever the list is replaced, which is when the layer scrolls back
    /// to the top.
    items_seq: u64,
    searching: bool,
    error: bool,
    /// Bumped on every search, so an answer for a request the user has typed past
    /// is dropped.
    token: u64,
    /// The live debounce deadline: a beat carrying an older count is one a later
    /// keystroke overtook.
    beat: u64,
}

impl CommandPalette {
    /// `CommandPaletteState.visible`.
    pub fn visible(&self) -> bool {
        self.visible
    }

    /// `CommandPaletteState.mode`.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// `CommandPaletteState.source`.
    pub fn source(&self) -> Source {
        self.source
    }

    /// The field's text, untrimmed.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// The trimmed query — the keyword as a search takes it, and what
    /// `query-empty` answers.
    pub fn keyword(&self) -> &str {
        self.query.trim()
    }

    /// `CommandPaletteState.items`.
    fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// `items-content-height`: the rows laid out end to end, headings included.
    pub fn content_height(&self) -> f32 {
        self.rows
            .iter()
            .map(|row| row.label_height() + row.row_height())
            .sum()
    }

    /// `selected-key`, `""` when there is nothing to select.
    pub fn selected_key(&self) -> &str {
        &self.selected_key
    }

    /// `selected-action-kind`: `"open"`, `"launch"`, or `""`.
    pub fn selected_action_kind(&self) -> &'static str {
        self.rows
            .get(self.selected)
            .map_or("", |row| row.action_kind)
    }

    /// The index of the selected row.
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// `perform-selected`: acts on the selected row, handing back the part of
    /// the act another surface owns.
    pub fn perform_selected(
        &mut self,
        dialogs: &mut Dialogs,
        navigation: &mut Navigation,
    ) -> Option<Action> {
        let selected = self.selected;

        self.perform(dialogs, navigation, selected)
    }

    /// `selected-row-y` and `selected-row-height`, which [`reveal`] acts on.
    pub fn selected_span(&self) -> Option<Span> {
        self.rows.get(self.selected).map(Row::span)
    }

    /// Whether `token` is still the search the command palette is waiting for.
    pub fn accepts_token(&self, token: u64) -> bool {
        token == self.token
    }

    /// The overlay's `empty-kind` chain, from the projection's own fields.
    pub fn empty_kind(&self) -> EmptyKind {
        if self.mode == Mode::InstanceActions && self.rows.is_empty() {
            return EmptyKind::NoMatches;
        }
        if self.mode != Mode::SearchOnline {
            return EmptyKind::None;
        }
        if self.searching {
            return EmptyKind::Searching;
        }
        if self.keyword().is_empty() {
            return EmptyKind::TypeToSearch;
        }
        if self.error {
            return EmptyKind::Failed;
        }
        EmptyKind::None
    }

    /// The key of the row at `index`, which is what the pointer's row is drawn
    /// by. `CommandPaletteState.hover` published the same key; here it is the
    /// layer's to hold, because the pointer is not the selection.
    pub fn key_of(&self, index: usize) -> Option<&str> {
        self.rows.get(index).map(|row| row.key.as_str())
    }

    /// `online-searching`.
    pub fn searching(&self) -> bool {
        self.searching
    }

    /// `online-error`.
    pub fn error(&self) -> bool {
        self.error
    }

    /// `items-seq`: the list was replaced, so the layer scrolls it back to the top.
    pub fn items_seq(&self) -> u64 {
        self.items_seq
    }

    /// `selected-seq`: the selected key changed, so the layer reveals the row.
    pub fn selected_seq(&self) -> u64 {
        self.selected_seq
    }

    /// The instance the sub-menu belongs to, which the breadcrumb shows.
    pub fn target_name(&self) -> &str {
        self.target
            .as_ref()
            .map_or("", |target| target.name.as_str())
    }

    /// Opens the command palette: reads the instance list on the runtime, then resets the
    /// projection when it lands.
    pub fn open(&mut self) -> Task<Message> {
        // Read from the crate rather than borrowed from the game screen's rows,
        // which are the grouped, filtered model and not the instance list the
        // command palette filters. `list_instances` sorts by last played itself.
        Task::perform(
            async {
                instance::list_instances(SortBy::Playtime)
                    .await
                    .unwrap_or_default()
            },
            Message::Instances,
        )
    }

    /// The reset [`CommandPalette::open`] performs, for a list already read.
    pub fn open_with(&mut self, instances: Vec<Instance>) {
        self.instances = instances;
        self.mode = Mode::Root;
        self.source = Source::Modrinth;
        self.target = None;
        self.results.clear();
        self.searching = false;
        self.error = false;
        self.token += 1;
        self.beat += 1;
        self.query.clear();
        self.visible = true;
        self.publish(true);
    }

    /// `CommandPaletteState.close`.
    pub fn close(&mut self) {
        self.visible = false;
    }

    /// The `Ctrl`/`⌘` + `/` shortcut.
    pub fn toggle(&mut self) -> Task<Message> {
        if self.visible {
            self.close();

            Task::none()
        } else {
            self.open()
        }
    }

    /// Opens a sub-mode of the root: the way in and the way back are one level.
    pub fn enter_mode(&mut self, mode: Mode, source: Source) {
        self.target = None;
        self.set_mode(mode, source);
    }

    /// Opens one instance's five operations, in place of the row that was
    /// chosen. The instance is not selected here: that happens when one of the
    /// operations is chosen, so backing out leaves the game screen where it was.
    pub fn enter_instance_actions(&mut self, id: String, name: String) {
        self.selected = 0;
        self.target = Some(Target { id, name });
        self.set_mode(Mode::InstanceActions, Source::Modrinth);
    }

    /// `CommandPaletteState.back-to-root`, which Escape and Backspace reach
    /// outside the root mode.
    pub fn back_to_root(&mut self) {
        self.enter_mode(Mode::Root, self.source);
    }

    fn set_mode(&mut self, mode: Mode, source: Source) {
        self.mode = mode;
        self.source = source;
        self.reset_search();
        self.query.clear();
        self.beat += 1;
        self.publish(true);
    }

    /// The user typed: the selection goes back to the first row, an emptied query
    /// resets the results at once rather than 250ms later, and the deadline is
    /// armed.
    pub fn query_changed(&mut self, query: String) -> Task<Message> {
        self.query = query;
        self.selected = 0;

        if self.mode == Mode::SearchOnline && self.keyword().is_empty() {
            self.reset_search();
        }

        self.publish(true);
        self.arm()
    }

    /// `CommandPaletteState.clear-query`: empty the field and reset the results.
    pub fn clear_query(&mut self) -> Task<Message> {
        self.query_changed(String::new())
    }

    fn arm(&mut self) -> Task<Message> {
        self.beat += 1;
        let beat = self.beat;

        Task::perform(
            async move { tokio::time::sleep(SEARCH_DELAY).await },
            move |()| Message::Search(beat),
        )
    }

    /// `ArrowUp` (`-1`) and `ArrowDown` (`1`), wrapping at both ends.
    pub fn move_selection(&mut self, delta: i32) {
        let count = self.rows.len();
        if count == 0 {
            return;
        }

        let next = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
        self.select(next);
    }

    /// Moves the selection to `index`, ignoring one past the end.
    pub fn select(&mut self, index: usize) {
        if index >= self.rows.len() {
            return;
        }

        self.selected = index;
        self.push_selection();
    }

    /// A press on a row: the first moves the selection to it, the second opens it.
    /// Enter opens the selection outright, so the pointer and the keyboard reach
    /// the same row in the same two steps.
    pub fn click(
        &mut self,
        dialogs: &mut Dialogs,
        navigation: &mut Navigation,
        index: usize,
    ) -> Option<Action> {
        if index >= self.rows.len() {
            return None;
        }

        if self.selected != index {
            self.select(index);

            return None;
        }

        self.perform(dialogs, navigation, index)
    }

    /// `perform-selected`: acts on the row at `index`, and hands back the part of
    /// the act another surface owns.
    pub fn perform(
        &mut self,
        dialogs: &mut Dialogs,
        navigation: &mut Navigation,
        index: usize,
    ) -> Option<Action> {
        if index < self.rows.len() {
            self.select(index);
        }

        let action = self.rows.get(index).map(|row| row.action.clone())?;

        match action {
            Action::None => None,
            Action::EnterMode { mode, source } => {
                self.enter_mode(mode, source);

                None
            }
            Action::CreateInstance => {
                self.close();
                dialogs.open = Some(Dialog::CreateInstance);

                None
            }
            Action::AddAccount => {
                self.close();
                dialogs.open = Some(Dialog::AccountAdd);

                None
            }
            // The instance is selected *before* the command palette closes, so the screen
            // behind has already been told by the time the command palette is gone. Both
            // the selection and the launch are the game screen's and the launch
            // flow's.
            Action::LaunchInstance { .. } => {
                self.close();

                Some(action)
            }
            Action::EnterInstanceActions { id, name } => {
                self.enter_instance_actions(id, name);

                None
            }
            Action::InstanceCommand { ref kind, .. } => {
                self.close();
                // Every operation but launch is one of the game screen's buttons,
                // and the command palette opens from the title bar on every screen — so
                // bring that screen up before it reads its own state.
                if !matches!(kind, InstanceCommandKind::Launch) {
                    self.up_to_game(navigation);
                }

                Some(action)
            }
            Action::OpenProject { .. } => {
                self.close();
                // The detail panels are mounted by the game screen, so the screen
                // has to be there before the id is set.
                self.up_to_game(navigation);

                Some(action)
            }
        }
    }

    /// `Navigation.navigate("game")`, which the operations and the project rows
    /// have to do before an overlay reads the current instance.
    fn up_to_game(&self, navigation: &mut Navigation) {
        if navigation.current != Screen::Game {
            navigation.navigate(Screen::Game);
        }
    }

    fn push_selection(&mut self) {
        let key = self
            .rows
            .get(self.selected)
            .map(|row| row.key.clone())
            .unwrap_or_default();
        let moved = key != self.selected_key;

        self.selected_key = key;

        if moved {
            self.selected_seq += 1;
        }
    }

    /// Puts the rows on screen.
    ///
    /// `reset_scroll` is set when the query, mode or results change, but not when
    /// only icons land: re-running it there would throw the reader back to the
    /// top every time an image arrived.
    fn publish(&mut self, reset_scroll: bool) {
        let query = self.query.trim().to_lowercase();
        let mut rows = self.build(&query);

        // Each row's offset, and the height of the whole list, so the layer can
        // cap the results area and reveal the selection.
        let mut offset = 0.0;
        for row in &mut rows {
            row.row_y = offset;
            offset += row.label_height() + row.row_height();
        }

        self.rows = rows;

        if self.selected >= self.rows.len() {
            self.selected = 0;
        }

        if reset_scroll {
            self.items_seq += 1;
        }

        self.push_selection();
    }

    /// The rows the current mode and query make.
    fn build(&self, query: &str) -> Vec<Row> {
        match self.mode {
            Mode::LaunchInstance => self
                .filtered(query)
                .into_iter()
                .map(|instance| instance_row(instance, true))
                .collect(),
            Mode::InstanceActions => {
                let id = self.target.as_ref().map_or("", |target| target.id.as_str());

                instance_commands()
                    .iter()
                    .filter(|command| {
                        query.is_empty() || command.title.to_lowercase().contains(query)
                    })
                    .map(|command| instance_command_row(command, id))
                    .collect()
            }
            Mode::SearchOnline => self
                .results
                .iter()
                .cloned()
                .enumerate()
                .map(|(index, mut row)| {
                    // The heading belongs to the first row alone.
                    row.section_kind = if index == 0 { "results" } else { "" };
                    row
                })
                .collect(),
            Mode::Root => {
                // The commands whose title contains the query, or — when none of
                // them does — the instances. It matches the *source* string; the
                // row still shows the translation, resolved by `Row::item`.
                let commands = commands();
                let matched: Vec<&Command> = commands
                    .iter()
                    .filter(|command| {
                        query.is_empty() || command.title.to_lowercase().contains(query)
                    })
                    .collect();

                if matched.is_empty() {
                    self.filtered(query)
                        .into_iter()
                        .enumerate()
                        .map(|(index, instance)| {
                            let mut row = instance_row(instance, false);
                            row.section_kind = if index == 0 { "instances" } else { "" };
                            row
                        })
                        .collect()
                } else {
                    matched
                        .iter()
                        .enumerate()
                        .map(|(index, command)| command_row(command, index == 0))
                        .collect()
                }
            }
        }
    }

    /// The instances whose name, Minecraft version or loader contains the query,
    /// most recently played first. A never-played instance has no time, so it
    /// sorts last.
    fn filtered(&self, query: &str) -> Vec<&Instance> {
        let mut instances: Vec<&Instance> = self
            .instances
            .iter()
            .filter(|instance| {
                query.is_empty()
                    || [
                        instance.config.name.as_str(),
                        instance.config.runtime.minecraft.as_str(),
                        loader_name(instance).as_str(),
                    ]
                    .iter()
                    .any(|field| field.to_lowercase().contains(query))
            })
            .collect();

        instances.sort_by_key(|instance| std::cmp::Reverse(instance.last_played));
        instances
    }

    /// The icons the icon pass decoded, by their row in the results. The list is
    /// republished without a scroll reset: the rows did not move.
    pub fn attach_icons(&mut self, icons: Vec<(usize, Handle)>) {
        self.apply_icons(icons.into_iter().map(|(i, icon)| (i, Some(icon))).collect());
    }

    /// The decoded icons, including the fetches that produced nothing, which
    /// fall back to the cached or unknown picture.
    pub fn apply_icons(&mut self, icons: Vec<(usize, Option<Handle>)>) {
        for (index, icon) in icons {
            if let Some(row) = self.results.get_mut(index) {
                row.icon_image = icon;
            }
        }

        self.publish(false);
    }

    /// The 250ms beat landed: whether the request it makes is still the one the
    /// user is waiting for.
    ///
    /// The two site clients are `search.rs`'s port; this settles the state a live
    /// beat changes and hands back what it asks for.
    pub fn search(&mut self, beat: u64) -> Option<Request> {
        if beat != self.beat || self.mode != Mode::SearchOnline {
            return None;
        }

        let keyword = self.keyword().to_owned();
        if keyword.is_empty() {
            self.reset_search();

            return None;
        }

        self.token += 1;
        self.searching = true;
        self.error = false;

        Some(Request {
            token: self.token,
            keyword,
            source: self.source,
        })
    }

    /// Shows a landed search, unless the user has typed past it, before the answer
    /// becomes the list.
    pub fn apply_results(&mut self, token: u64, results: Vec<RemoteResult>, failed: bool) {
        if token != self.token {
            return;
        }

        self.results = results.iter().map(RemoteResult::to_row).collect();
        self.searching = false;
        self.error = failed;
        // The results changed, so the selection goes back to the first row.
        self.selected = 0;
        self.publish(true);
    }

    /// Clears the results, the spinner and the error, and makes every request in
    /// flight stale.
    fn reset_search(&mut self) {
        self.token += 1;
        self.results.clear();
        self.searching = false;
        self.error = false;
    }
}

/// One instance row: `launch` is the "launch instance" mode's, which launches
/// what it selects; the root mode's offers the instance's operations instead.
fn instance_row(instance: &Instance, launch: bool) -> Row {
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
        action_kind: if launch { "launch" } else { "open" },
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

fn command_row(command: &Command, first: bool) -> Row {
    Row {
        key: command.key.to_owned(),
        title: command.title.to_owned(),
        title_kind: command.title_kind,
        icon: command.icon,
        // A site mark is drawn from its own SVG and takes its ink from a
        // different variable; a glyph comes from the icon set.
        icon_is_brand: matches!(command.icon, "modrinth" | "curseforge"),
        has_children: command.has_children,
        action_kind: "open",
        section_kind: if first { "commands" } else { "" },
        action: command.action.clone(),
        ..Row::default()
    }
}

fn instance_command_row(command: &InstanceCommand, id: &str) -> Row {
    Row {
        key: command.key.to_owned(),
        title: command.title.to_owned(),
        title_kind: command.title_kind,
        icon: command.icon,
        action_kind: "open",
        action: Action::InstanceCommand {
            id: id.to_owned(),
            kind: command.kind,
        },
        ..Row::default()
    }
}

/// A row's subtitle: the project type's name, or the data the row already holds.
fn subtitle(lang: Lang, kind: &str, subtitle: &str) -> String {
    use crate::i18n::command_palette::command_text as text;

    match kind {
        "modpack" => text::modpack_in(lang),
        "resourcepack" => text::resource_pack_in(lang),
        "shader" => text::shader_in(lang),
        "mod" => text::mod_item_in(lang),
        _ => return subtitle.to_owned(),
    }
    .to_owned()
}

/// The mod loader type, or "vanilla" when there is none, as the instance filter
/// compares it.
fn loader_name(instance: &Instance) -> String {
    instance
        .config
        .runtime
        .mod_loader_type
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_else(|| "vanilla".to_owned())
}

/// The command palette's messages: the presses a surface reports, the keys a subscription
/// maps, and the two beats it waits for.
#[derive(Clone)]
pub enum Message {
    /// `Ctrl`/`⌘` + `/`, the app-wide binding whose handler is the command palette's.
    Toggle,
    /// The title bar opens the command palette.
    Open,
    /// The scrim, or a command that finishes its work.
    Close,
    /// The field's new value: the user typed.
    QueryChanged(String),
    /// Escape with text in the field.
    ClearQuery,
    /// Escape with an empty field, or Backspace on one, outside the root mode.
    BackToRoot,
    /// `ArrowUp` (`-1`) and `ArrowDown` (`1`).
    MoveSelection(i32),
    /// Backspace, which is the way out of a sub-mode only while the field is
    /// empty: with text in it the field edits and the command palette does nothing.
    Backspace,
    /// Escape: clear the query, leave the sub-mode, or close and go home.
    Escape,
    /// The 250ms debounce's beat, carrying the count that makes it current.
    Search(u64),
    /// A search answer, carrying the token the request went out under.
    Results {
        token: u64,
        results: Vec<RemoteResult>,
        failed: bool,
    },
    /// The project icons the results' icon pass decoded.
    Icons {
        token: u64,
        icons: Vec<(usize, Option<PendingImage>)>,
    },
    /// Enter, acting on the selected row.
    Submit,
    /// The instance list [`CommandPalette::open`] read.
    Instances(Vec<Instance>),
}

impl std::fmt::Debug for Message {
    /// `Instance` carries no `Debug` and the shell's messages are `Debug`, so its
    /// list is reported by its length.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Toggle => f.write_str("Toggle"),
            Self::Open => f.write_str(crate::i18n::command_palette::command_text::open()),
            Self::Close => f.write_str(crate::i18n::command_palette::command_text::close()),
            Self::QueryChanged(query) => f.debug_tuple("QueryChanged").field(query).finish(),
            Self::ClearQuery => f.write_str("ClearQuery"),
            Self::BackToRoot => f.write_str("BackToRoot"),
            Self::MoveSelection(delta) => f.debug_tuple("MoveSelection").field(delta).finish(),
            Self::Backspace => f.write_str("Backspace"),
            Self::Escape => f.write_str("Escape"),
            Self::Search(beat) => f.debug_tuple("Search").field(beat).finish(),
            Self::Results {
                token,
                results,
                failed,
            } => f
                .debug_struct("Results")
                .field("token", token)
                .field("results", &results.len())
                .field("failed", failed)
                .finish(),
            Self::Icons { token, icons } => f
                .debug_struct("Icons")
                .field("token", token)
                .field("icons", &icons.len())
                .finish(),
            Self::Submit => f.write_str("Submit"),
            Self::Instances(instances) => f
                .debug_tuple(crate::i18n::command_palette::command_text::instances())
                .field(&instances.len())
                .finish(),
        }
    }
}

/// Applies one of the command palette's messages.
///
/// The presses that reach another surface are not messages: [`CommandPalette::click`]
/// and [`CommandPalette::perform`] return the [`Action`] for the shell to carry
/// out, which a message has nowhere to put.
pub fn update(
    command_palette: &mut CommandPalette,
    shared: &mut Shared,
    message: Message,
) -> Task<Message> {
    match message {
        Message::Toggle => command_palette.toggle(),
        Message::Open => {
            if command_palette.visible() {
                Task::none()
            } else {
                command_palette.open()
            }
        }
        Message::Close => {
            command_palette.close();

            Task::none()
        }
        Message::QueryChanged(query) => {
            if query == command_palette.query() {
                // A Backspace on an empty field in a sub-mode arrives as the same
                // query; the field's own no-op edit must not republish the list.
                if query.is_empty()
                    && command_palette.visible()
                    && command_palette.mode() != Mode::Root
                {
                    command_palette.back_to_root();
                }
                return Task::none();
            }
            command_palette.query_changed(query)
        }
        Message::ClearQuery => command_palette.clear_query(),
        Message::Submit => Task::none(),
        Message::BackToRoot => {
            command_palette.back_to_root();

            Task::none()
        }
        // The arrows belong to the command palette only while it is up: at rest they move
        // the game screen's instance selection, which is the shell's binding.
        Message::MoveSelection(_) if !command_palette.visible() => Task::none(),
        Message::MoveSelection(delta) => {
            command_palette.move_selection(delta);

            Task::none()
        }
        Message::Backspace => {
            if command_palette.visible()
                && command_palette.keyword().is_empty()
                && command_palette.mode() != Mode::Root
            {
                command_palette.back_to_root();
            }

            Task::none()
        }
        Message::Escape => {
            if !command_palette.visible() {
                return Task::none();
            }

            if !command_palette.query().is_empty() {
                return command_palette.clear_query();
            }

            if command_palette.mode() != Mode::Root {
                command_palette.back_to_root();

                return Task::none();
            }

            // `Navigation.escape` closed every transient surface through its own
            // path, the command palette's included; that controller is not ported, so the
            // command palette closes itself here.
            command_palette.close();
            shared.navigation.escape();

            Task::none()
        }
        // The beat settles the search's state and asks the site client for its
        // answer.
        Message::Search(beat) => {
            let Some(request) = command_palette.search(beat) else {
                return Task::none();
            };
            let token = request.token;
            Task::perform(
                async move {
                    let search = match request.source {
                        Source::CurseForge => search::search_curseforge(&request.keyword).await,
                        Source::Modrinth => search::search_modrinth(&request.keyword).await,
                    };
                    match search {
                        Ok(results) => (token, results, false),
                        Err(error) => {
                            log::error!("command palette search failed: {error}");
                            (token, Vec::new(), true)
                        }
                    }
                },
                |(token, results, failed)| Message::Results {
                    token,
                    results,
                    failed,
                },
            )
        }
        Message::Results {
            token,
            results,
            failed,
        } => {
            if !command_palette.accepts_token(token) {
                return Task::none();
            }
            let wanted: Vec<(usize, String)> = results
                .iter()
                .enumerate()
                .filter(|(_, result)| !result.icon_url.is_empty())
                .map(|(index, result)| (index, result.icon_url.clone()))
                .collect();
            command_palette.apply_results(token, results, failed);
            if wanted.is_empty() {
                return Task::none();
            }
            Task::perform(search::fetch_icons(wanted), move |icons| Message::Icons {
                token,
                icons,
            })
        }
        Message::Icons { token, icons } => {
            if !command_palette.accepts_token(token) {
                return Task::none();
            }
            let icons = icons
                .into_iter()
                .map(|(index, image)| {
                    let handle = image.and_then(resolve_icon).or_else(unknown_icon);
                    (index, handle)
                })
                .collect();
            command_palette.apply_icons(icons);
            Task::none()
        }
        Message::Instances(instances) => {
            command_palette.open_with(instances);

            Task::none()
        }
    }
}

/// The command palette's keys, as a subscription.
///
/// `iced::keyboard`'s only subscription is `listen`, which reports the events no
/// widget captured — and the ported command palette input captures Escape and
/// Backspace while it has focus. `event::listen_with` is the same listener with
/// the captured events kept, so the keys below arrive whether the command palette
/// input has focus or not.
///
/// Enter is not here: the command palette input's own submit handles it, and
/// catching it twice would launch twice.
pub fn subscription() -> Subscription<Message> {
    iced::event::listen_with(on_key)
}

fn on_key(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) = event
    else {
        return None;
    };

    // The command key is the command key on macOS and control everywhere else,
    // which is iced's `command`.
    if modifiers.command() && key.as_ref() == Key::Character("/") {
        return Some(Message::Toggle);
    }

    match key.as_ref() {
        Key::Named(key::Named::Escape) => Some(Message::Escape),
        // A focused command palette input handles Backspace itself; the command palette only
        // sees keys the input left alone.
        Key::Named(key::Named::Backspace) if matches!(status, iced::event::Status::Ignored) => {
            Some(Message::Backspace)
        }
        Key::Named(key::Named::Enter) if matches!(status, iced::event::Status::Ignored) => {
            Some(Message::Submit)
        }
        Key::Named(key::Named::ArrowUp) => Some(Message::MoveSelection(-1)),
        Key::Named(key::Named::ArrowDown) => Some(Message::MoveSelection(1)),
        _ => None,
    }
}

/// `CommandText.title`: a row's title, resolved from the kind it carries.
fn title(lang: Lang, kind: &str, text: &str) -> String {
    use crate::i18n::command_palette::command_text as strings;

    let resolved = match kind {
        "launch-instance" => strings::launch_instance_in(lang),
        "create-instance" => strings::create_instance_in(lang),
        "add-account" => strings::add_game_profile_in(lang),
        "search-modrinth" => strings::search_on_modrinth_in(lang),
        "search-curseforge" => strings::search_on_curseforge_in(lang),
        "instance-launch" => strings::launch_in(lang),
        "instance-settings" => strings::open_settings_in(lang),
        "instance-saves" => strings::open_saves_list_in(lang),
        "instance-mods" => strings::open_mods_list_in(lang),
        "instance-resourcepacks" => strings::open_resource_packs_list_in(lang),
        _ => return text.to_owned(),
    };

    resolved.to_owned()
}

/// `CommandText.author`, the `by <name>` suffix of a project's title line.
fn author(lang: Lang, name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }

    crate::i18n::fill(
        crate::i18n::command_palette::command_text::by_in(lang),
        &[&name],
    )
}

/// `CommandText.section`: the heading above a section of results.
fn section(lang: Lang, kind: &str) -> String {
    use crate::i18n::command_palette::command_text as text;

    match kind {
        "instances" => text::instances_in(lang),
        "results" => text::search_results_in(lang),
        "commands" => text::commands_in(lang),
        _ => return String::new(),
    }
    .to_owned()
}

/// `CommandText.action`: the footer's hint for the selected row.
fn action(lang: Lang, kind: &str) -> String {
    use crate::i18n::command_palette::command_text as text;

    match kind {
        "launch" => text::launch_in(lang),
        "open" => text::open_in(lang),
        _ => return String::new(),
    }
    .to_owned()
}

/// `CommandText.placeholder`, which depends on the mode and, online, on the site.
fn placeholder(lang: Lang, mode: Mode, source: Source) -> String {
    use crate::i18n::command_palette::command_text as text;

    match mode {
        Mode::LaunchInstance => text::select_an_instance_to_launch_in(lang),
        Mode::InstanceActions => text::search_actions_in(lang),
        Mode::SearchOnline => match source {
            Source::CurseForge => text::search_on_curseforge_prompt_in(lang),
            Source::Modrinth => text::search_on_modrinth_prompt_in(lang),
        },
        Mode::Root => text::search_commands_or_instances_in(lang),
    }
    .to_owned()
}

/// `CommandText.breadcrumb`: the footer's left-hand label, which names the mode —
/// or, in an instance's sub-menu, the instance it will act on.
fn breadcrumb(lang: Lang, mode: Mode, source: Source, target: &str) -> String {
    use crate::i18n::command_palette::command_text as text;

    match mode {
        Mode::InstanceActions => target.to_owned(),
        Mode::LaunchInstance => text::launch_instance_in(lang).to_owned(),
        Mode::SearchOnline => match source {
            Source::CurseForge => text::search_on_curseforge_in(lang).to_owned(),
            Source::Modrinth => text::search_on_modrinth_in(lang).to_owned(),
        },
        Mode::Root => text::commands_in(lang).to_owned(),
    }
}

/// `CommandText.empty`: the line the empty list draws.
///
/// `kind` is the overlay's own answer, so the chain that picks it is not repeated
/// here.
fn empty(lang: Lang, kind: EmptyKind, source: Source) -> String {
    use crate::i18n::command_palette::command_text as text;

    match kind {
        EmptyKind::TypeToSearch => match source {
            // Name the site: only Enter performs a search, so do not promise that
            // a key does something here.
            Source::CurseForge => text::type_keywords_to_search_on_curseforge_in(lang),
            Source::Modrinth => text::type_keywords_to_search_on_modrinth_in(lang),
        },
        EmptyKind::Failed => text::search_failed_please_try_again_in(lang),
        EmptyKind::NoMatches | EmptyKind::None => text::no_matching_results_in(lang),
        EmptyKind::Searching => return String::new(),
    }
    .to_owned()
}

/// The overlay the layer draws, with every key resolved against the catalogue it
/// is given.
///
/// `hovered` is the row the pointer is over — the layer's own, since the pointer
/// is not the selection — and `window_width` is what
/// `width: max(600px, root.width - 500px)` needs, which a widget cannot measure.
pub fn command_palette(
    state: &CommandPalette,
    shared: &Shared,
    hovered: Option<usize>,
    window_width: f32,
) -> CommandPaletteOverlay {
    let lang = shared.i18n;
    let hovered = hovered
        .and_then(|index| state.key_of(index))
        .unwrap_or_default();

    let overlay = CommandPaletteOverlay::new()
        .visible(state.visible())
        .mode(state.mode().name())
        .query(state.query())
        .placeholder(placeholder(lang, state.mode(), state.source()))
        .breadcrumb(breadcrumb(
            lang,
            state.mode(),
            state.source(),
            state.target_name(),
        ))
        .back_hint(crate::i18n::command_palette::command_text::back_in(lang))
        .close_hint(crate::i18n::command_palette::command_text::close_in(lang))
        .action(action(lang, state.selected_action_kind()))
        .items(
            state
                .rows()
                .iter()
                .map(|row| row.item(lang))
                .collect::<Vec<_>>(),
        )
        .items_content_height(state.content_height())
        .selected_key(state.selected_key())
        .hovered_key(hovered)
        .selected_action_kind(state.selected_action_kind())
        .online_searching(state.searching())
        .online_error(state.error())
        .query_empty(state.keyword().is_empty())
        .window_width(window_width);

    // The empty state's kind is the overlay's chain, so its text is resolved once
    // the inputs above are in place.
    let empty_text = empty(lang, overlay.empty_kind(), state.source());

    overlay.empty_text(empty_text)
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::screens::Message as ScreenMessage;
use crate::screens::ScreenContext;
use crate::screens::Screens;
use crate::shell::Message as ShellMessage;

use iced::widget::scrollable::AbsoluteOffset;

/// The command palette input's focus, asked for when it opens and when an Escape
/// clears the query without closing it.
pub(crate) fn command_palette_focus() -> Task<ShellMessage> {
    iced::widget::operation::focus(iced::widget::Id::new(
        crate::overlays::command_palette::INPUT_ID,
    ))
}

/// Drops focus when the command palette closes, so the app-wide shortcuts see the keys
/// again while the closing layer is still mounted.
pub(crate) fn command_palette_unfocus() -> Task<ShellMessage> {
    iced::advanced::widget::operate(iced::advanced::widget::operation::focusable::unfocus())
}

impl Overlays {
    /// The command palette's own presses.
    pub(crate) fn command_palette_overlay_message(
        &mut self,
        message: crate::overlays::command_palette::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::command_palette::Message as Overlay;

        match message {
            Overlay::Submit => self.command_palette_submit(cx),
            Overlay::Press(index) => self.command_palette_click(index, cx),
            Overlay::Hover(index) => {
                self.command_palette_shell.hover = Some(index);

                Task::none()
            }
            Overlay::HoverOut(index) => {
                if self.command_palette_shell.hover == Some(index) {
                    self.command_palette_shell.hover = None;
                }

                Task::none()
            }
            Overlay::Scrolled(offset) => {
                self.command_palette_shell.scroll = offset.max(0.0);

                Task::none()
            }
            Overlay::Consumed => Task::none(),
            other => match crate::overlays::command_palette::binding_message(other) {
                Some(binding) => self.command_palette_message(binding, cx),
                None => Task::none(),
            },
        }
    }

    /// The command palette controller's own messages.
    pub(crate) fn command_palette_message(
        &mut self,
        inner: crate::overlays::command_palette::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::command_palette::controller::Message as CommandPalette;

        if matches!(inner, CommandPalette::Submit) {
            return self.command_palette_submit(cx);
        }

        let refocus = matches!(inner, CommandPalette::Escape | CommandPalette::ClearQuery);
        let task = crate::overlays::command_palette::controller::update(
            &mut self.command_palette,
            &mut *cx.shared,
            inner,
        )
        .map(|inner| ShellMessage::Overlays(OverlayMessage::CommandPalette(inner)));
        let after = self.command_palette_after_action(cx);
        let focus = if refocus && self.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([task, after, focus])
    }

    fn command_palette_submit(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        if !self.command_palette.visible() {
            return Task::none();
        }

        let action = self.command_palette_take_selected(cx);
        let apply = self.command_palette_action(action, cx);
        let after = self.command_palette_after_action(cx);
        let focus = if self.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn command_palette_click(
        &mut self,
        index: usize,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        if !self.command_palette.visible() {
            return Task::none();
        }

        let mut dialogs = cx.shared.dialogs;
        let mut navigation = cx.shared.navigation.clone();
        let action = self
            .command_palette
            .click(&mut dialogs, &mut navigation, index);
        cx.shared.dialogs = dialogs;
        cx.shared.navigation = navigation;

        let apply = self.command_palette_action(action, cx);
        let after = self.command_palette_after_action(cx);
        let focus = if self.command_palette.visible() {
            command_palette_focus()
        } else {
            Task::none()
        };

        Task::batch([apply, after, focus])
    }

    fn command_palette_take_selected(
        &mut self,
        cx: &mut OverlayContext<'_>,
    ) -> Option<crate::overlays::command_palette::controller::Action> {
        let mut dialogs = cx.shared.dialogs;
        let mut navigation = cx.shared.navigation.clone();
        let action = self
            .command_palette
            .perform_selected(&mut dialogs, &mut navigation);
        cx.shared.dialogs = dialogs;
        cx.shared.navigation = navigation;

        action
    }

    /// Carries out what a command palette action hands back to the shell.
    fn command_palette_action(
        &mut self,
        action: Option<crate::overlays::command_palette::controller::Action>,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::command_palette::controller::{Action, InstanceCommandKind};

        match action {
            None
            | Some(Action::None)
            | Some(Action::EnterMode { .. })
            | Some(Action::EnterInstanceActions { .. })
            | Some(Action::CreateInstance)
            | Some(Action::AddAccount) => Task::none(),
            Some(Action::LaunchInstance { id }) => {
                let select = {
                    let mut scx = ScreenContext {
                        shared: &mut *cx.shared,
                        overlays: &mut *self,
                        services: &mut *cx.services,
                    };
                    cx.screens.route_game(
                        crate::screens::game::Message::SelectInstance(id.clone()),
                        &mut scx,
                    )
                };
                let launch = Task::done(ShellMessage::Screens(ScreenMessage::LaunchFlow(
                    crate::screens::launch::controller::Message::Request(id),
                )));

                Task::batch([select, launch])
            }
            Some(Action::InstanceCommand { id, kind }) => {
                let select = {
                    let mut scx = ScreenContext {
                        shared: &mut *cx.shared,
                        overlays: &mut *self,
                        services: &mut *cx.services,
                    };
                    cx.screens.route_game(
                        crate::screens::game::Message::SelectInstance(id.clone()),
                        &mut scx,
                    )
                };
                let command = match kind {
                    InstanceCommandKind::Launch => {
                        Task::done(ShellMessage::Screens(ScreenMessage::LaunchFlow(
                            crate::screens::launch::controller::Message::Request(id),
                        )))
                    }
                    InstanceCommandKind::Settings => {
                        crate::overlays::instance_settings::controller::InstanceSettings::open(&id)
                            .map(|inner| {
                                ShellMessage::Overlays(OverlayMessage::InstanceSettings(inner))
                            })
                    }
                    InstanceCommandKind::Content(panel) => {
                        self.content_open = true;
                        let mut content = std::mem::take(&mut self.content);
                        let task = content.open(&mut *cx.shared, &id, panel);
                        self.content = content;

                        Task::batch([
                            task.map(|inner| {
                                ShellMessage::Overlays(OverlayMessage::Content(inner))
                            }),
                            Overlays::reset_content_scroll(panel),
                        ])
                    }
                };

                Task::batch([select, command])
            }
            Some(Action::OpenProject { platform, id }) => {
                self.content_open = true;
                let instance = cx
                    .screens
                    .game_binding
                    .list
                    .current_id()
                    .map(str::to_owned)
                    .unwrap_or_default();
                let mut content = std::mem::take(&mut self.content);
                let task = content.open_project_detail(&instance, platform.name(), &id);
                self.content = content;

                task.map(|inner| ShellMessage::Overlays(OverlayMessage::Content(inner)))
            }
        }
    }

    /// The add-account dialog flag is the shell's: the command palette's action closes
    /// itself and raises the flag, which this turns into the overlay's own open.
    fn command_palette_after_action(&mut self, cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        if cx.shared.dialogs.open == Some(crate::shared::Dialog::AccountAdd) {
            cx.shared.dialogs.close();

            self.open_account_add(cx)
        } else {
            Task::none()
        }
    }

    /// Scrolls the list back to the top when it is replaced, and reveals the
    /// selected row when the selection moved off screen.
    pub(crate) fn sync_palette(&mut self, _cx: &mut OverlayContext<'_>) -> Task<ShellMessage> {
        if !self.command_palette.visible() {
            self.command_palette_shell.hover = None;
            self.command_palette_shell.scroll = 0.0;

            return Task::none();
        }

        let items_seq = self.command_palette.items_seq();
        let selected_seq = self.command_palette.selected_seq();
        let mut tasks = Vec::new();

        if items_seq != self.command_palette_shell.seen_items_seq {
            self.command_palette_shell.seen_items_seq = items_seq;
            self.command_palette_shell.scroll = 0.0;
            self.command_palette_shell.hover = None;
            tasks.push(iced::widget::operation::scroll_to(
                iced::widget::Id::new(crate::overlays::command_palette::LIST_ID),
                AbsoluteOffset {
                    x: None,
                    y: Some(0.0),
                },
            ));
        }

        if selected_seq != self.command_palette_shell.seen_selected_seq {
            self.command_palette_shell.seen_selected_seq = selected_seq;

            if let Some(span) = self.command_palette.selected_span() {
                let empty_kind = self.command_palette.empty_kind();
                let height = crate::overlays::command_palette::results_viewport_height(
                    self.command_palette.content_height(),
                    empty_kind,
                );
                let viewport = crate::overlays::command_palette::controller::Viewport {
                    offset: self.command_palette_shell.scroll,
                    height,
                };

                if let Some(target) =
                    crate::overlays::command_palette::controller::reveal(span, viewport)
                {
                    self.command_palette_shell.scroll = target;
                    tasks.push(iced::widget::operation::scroll_to_animated(
                        iced::widget::Id::new(crate::overlays::command_palette::LIST_ID),
                        AbsoluteOffset {
                            x: None,
                            y: Some(target),
                        },
                    ));
                }
            }
        }

        Task::batch(tasks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lang() -> Lang {
        Lang::default()
    }

    fn instance(id: &str, name: &str) -> Instance {
        Instance {
            id: id.to_owned(),
            config: instance::InstanceConfig::new(name, "1.21"),
            ..Instance::default()
        }
    }

    fn opened(instances: Vec<Instance>) -> CommandPalette {
        let mut command_palette = CommandPalette::default();
        command_palette.open_with(instances);

        command_palette
    }

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    fn keys(command_palette: &CommandPalette) -> Vec<&str> {
        command_palette
            .rows()
            .iter()
            .map(|row| row.key.as_str())
            .collect()
    }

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
            section_kind: "commands",
            ..Row::default()
        };
        assert_eq!(headed.label_height(), LABEL_HEIGHT);
    }

    #[test]
    fn the_mode_and_site_names_round_trip() {
        for mode in [
            Mode::Root,
            Mode::LaunchInstance,
            Mode::InstanceActions,
            Mode::SearchOnline,
        ] {
            assert_eq!(Mode::from_name(mode.name()), mode);
        }

        assert_eq!(Source::from_name("curseforge"), Source::CurseForge);
        // Anything else is the default.
        assert_eq!(Source::from_name(""), Source::Modrinth);
        assert_eq!(Mode::from_name("nonsense"), Mode::Root);
    }

    #[test]
    fn the_root_mode_offers_the_five_commands() {
        let command_palette = opened(vec![instance("abc", "World")]);

        assert_eq!(command_palette.mode(), Mode::Root);
        assert_eq!(
            keys(&command_palette),
            [
                "launch-instance",
                "create-instance",
                "add-account",
                "search-modrinth",
                "search-curseforge",
            ]
        );
        // The heading belongs to the first row alone.
        assert_eq!(command_palette.rows()[0].section_kind, "commands");
        assert_eq!(command_palette.rows()[1].section_kind, "");
        assert_eq!(command_palette.selected_key(), "launch-instance");
    }

    #[test]
    fn a_query_the_commands_do_not_match_falls_through_to_the_instances() {
        let mut command_palette = opened(vec![instance("abc", "World"), instance("def", "Nether")]);

        let _ = command_palette.query_changed("world".to_owned());

        assert_eq!(keys(&command_palette), ["instance-abc"]);
        assert_eq!(command_palette.rows()[0].section_kind, "instances");
        assert_eq!(command_palette.rows()[0].action_kind, "open");
        assert!(matches!(
            command_palette.rows()[0].action,
            Action::EnterInstanceActions { ref id, ref name } if id == "abc" && name == "World"
        ));
    }

    #[test]
    fn an_instance_matches_on_its_loader_as_well_as_its_name() {
        let instance = Instance {
            id: "abc".to_owned(),
            config: instance::InstanceConfig {
                runtime: instance::InstanceRuntime {
                    mod_loader_type: Some(instance::ModLoaderType::Fabric),
                    ..instance::InstanceRuntime::default()
                },
                ..instance::InstanceConfig::new("World", "1.21")
            },
            ..Instance::default()
        };
        let mut command_palette = opened(vec![instance]);

        let _ = command_palette.query_changed("fabric".to_owned());

        assert_eq!(keys(&command_palette), ["instance-abc"]);
    }

    #[test]
    fn the_launch_mode_lists_the_instances_alone() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::LaunchInstance, Source::Modrinth);

        assert_eq!(command_palette.mode(), Mode::LaunchInstance);
        assert_eq!(keys(&command_palette), ["instance-abc"]);
        assert_eq!(command_palette.rows()[0].action_kind, "launch");
        assert!(!command_palette.rows()[0].has_children);
        assert!(matches!(
            command_palette.rows()[0].action,
            Action::LaunchInstance { ref id } if id == "abc"
        ));
    }

    #[test]
    fn an_instance_sub_menu_offers_its_five_operations() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());

        assert_eq!(command_palette.mode(), Mode::InstanceActions);
        assert_eq!(command_palette.target_name(), "World");
        assert_eq!(instance_commands().len(), 5);
        assert_eq!(command_palette.rows().len(), 5);

        for (row, command) in command_palette.rows().iter().zip(&instance_commands()) {
            assert_eq!(row.key, command.key);
            assert_eq!(row.action_kind, "open");
            assert!(matches!(
                row.action,
                Action::InstanceCommand { ref id, .. } if id == "abc"
            ));
        }
    }

    #[test]
    fn the_sub_menu_filters_its_operations() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());

        let _ = command_palette.query_changed("mods".to_owned());

        assert_eq!(keys(&command_palette), ["instance-mods"]);
    }

    #[test]
    fn back_to_root_empties_the_query_and_forgets_the_instance() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());

        command_palette.back_to_root();

        assert_eq!(command_palette.mode(), Mode::Root);
        assert_eq!(command_palette.query(), "");
        assert_eq!(command_palette.target_name(), "");
    }

    #[test]
    fn the_selection_wraps_at_both_ends() {
        let mut command_palette = opened(Vec::new());

        assert_eq!(command_palette.selected_key(), "launch-instance");

        command_palette.move_selection(-1);
        assert_eq!(command_palette.selected_key(), "search-curseforge");

        command_palette.move_selection(1);
        assert_eq!(command_palette.selected_key(), "launch-instance");
    }

    #[test]
    fn the_selection_sequence_only_moves_with_the_key() {
        let mut command_palette = opened(Vec::new());
        let at_rest = command_palette.selected_seq();

        command_palette.select(0);
        assert_eq!(command_palette.selected_seq(), at_rest);

        command_palette.move_selection(1);
        assert_eq!(command_palette.selected_seq(), at_rest + 1);

        // The same key reached through the list's own moves is not a move.
        command_palette.move_selection(-1);
        let moved = command_palette.selected_seq();
        command_palette.select(0);
        assert_eq!(command_palette.selected_seq(), moved);
    }

    #[test]
    fn a_replaced_list_asks_the_layer_to_scroll_back_to_the_top() {
        let mut command_palette = opened(Vec::new());
        let at_rest = command_palette.items_seq();

        let _ = command_palette.query_changed("launch".to_owned());
        let typed = command_palette.items_seq();
        assert!(typed > at_rest);

        // Only the icons landing must not move the list.
        command_palette.attach_icons(Vec::new());
        assert_eq!(command_palette.items_seq(), typed);
    }

    #[test]
    fn the_content_height_sums_headings_and_rows() {
        let mut command_palette = opened(Vec::new());
        let _ = command_palette.query_changed(String::new());

        // Five commands, the first of them headed.
        assert_eq!(
            command_palette.content_height(),
            LABEL_HEIGHT + ROW_HEIGHT * 5.0
        );

        let mut tagged = opened(Vec::new());
        tagged.enter_mode(Mode::SearchOnline, Source::Modrinth);
        tagged.apply_results(
            tagged.token,
            vec![RemoteResult {
                key: "modrinth-1".to_owned(),
                title: "Sodium".to_owned(),
                author: "jellysquid".to_owned(),
                icon_url: String::new(),
                loaders: vec!["fabric".to_owned()],
                subtitle_kind: "mod",
                platform: Source::Modrinth,
                id: "1".to_owned(),
            }],
            false,
        );

        assert_eq!(tagged.content_height(), LABEL_HEIGHT + ROW_HEIGHT_TAGGED);
    }

    #[test]
    fn root_instance_rows_open_the_action_menu() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::Root, Source::Modrinth);

        // The root mode shows the commands while they match; a query none of them
        // matches is what reveals the instances.
        let _ = command_palette.query_changed("world".to_owned());

        assert_eq!(command_palette.rows()[0].action_kind, "open");
        assert!(command_palette.rows()[0].has_children);
        assert!(matches!(
            command_palette.rows()[0].action,
            Action::EnterInstanceActions { ref id, ref name }
                if id == "abc" && name == "World"
        ));
    }

    #[test]
    fn a_dialog_command_closes_the_palette_and_raises_the_dialog() {
        let mut command_palette = opened(Vec::new());
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation::default();

        // `create-instance` is the second command.
        let action = command_palette.perform(&mut dialogs, &mut navigation, 1);

        assert!(action.is_none());
        assert!(!command_palette.visible());
        assert_eq!(dialogs.open, Some(Dialog::CreateInstance));
    }

    #[test]
    fn a_launch_row_is_reported_to_the_shell() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::LaunchInstance, Source::Modrinth);
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation::default();

        let action = command_palette.perform(&mut dialogs, &mut navigation, 0);

        assert!(!command_palette.visible());
        assert_eq!(
            action,
            Some(Action::LaunchInstance {
                id: "abc".to_owned()
            })
        );
    }

    #[test]
    fn an_instance_operation_brings_the_game_screen_up_first() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());
        // The settings operation, which is the game screen's own button.
        command_palette.select(1);
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation {
            current: Screen::Setup,
            ..Navigation::default()
        };

        let action = command_palette.perform(&mut dialogs, &mut navigation, 1);

        assert_eq!(navigation.current, Screen::Game);
        assert!(matches!(
            action,
            Some(Action::InstanceCommand {
                kind: InstanceCommandKind::Settings,
                ..
            })
        ));
    }

    #[test]
    fn launch_does_not_move_the_screen_because_the_launch_flow_does() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation {
            current: Screen::Setup,
            ..Navigation::default()
        };

        command_palette.perform(&mut dialogs, &mut navigation, 0);

        assert_eq!(navigation.current, Screen::Setup);
    }

    #[test]
    fn a_press_selects_and_a_second_press_opens() {
        let mut command_palette = opened(Vec::new());
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation::default();

        assert!(
            command_palette
                .click(&mut dialogs, &mut navigation, 1)
                .is_none()
        );
        assert_eq!(command_palette.selected_key(), "create-instance");

        let action = command_palette.click(&mut dialogs, &mut navigation, 1);

        assert!(action.is_none());
        assert_eq!(dialogs.open, Some(Dialog::CreateInstance));
    }

    #[test]
    fn escape_empties_the_query_before_it_leaves_the_mode() {
        let mut shared = shared();
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());

        let _ = update(&mut command_palette, &mut shared, Message::Escape);

        assert_eq!(command_palette.query(), "");
        assert_eq!(command_palette.mode(), Mode::SearchOnline);

        let _ = update(&mut command_palette, &mut shared, Message::Escape);

        assert_eq!(command_palette.mode(), Mode::Root);
        assert!(command_palette.visible());
    }

    #[test]
    fn escape_at_the_root_closes_and_goes_home() {
        let mut shared = shared();
        shared.navigation.current = Screen::Launch;
        let mut command_palette = opened(Vec::new());

        let _ = update(&mut command_palette, &mut shared, Message::Escape);

        assert!(!command_palette.visible());
        assert_eq!(shared.navigation.current, Screen::Game);
    }

    #[test]
    fn backspace_leaves_a_sub_mode_only_while_the_field_is_empty() {
        let mut shared = shared();
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::LaunchInstance, Source::Modrinth);

        let _ = command_palette.query_changed("world".to_owned());
        let _ = update(&mut command_palette, &mut shared, Message::Backspace);
        assert_eq!(command_palette.mode(), Mode::LaunchInstance);

        let _ = command_palette.query_changed(String::new());
        let _ = update(&mut command_palette, &mut shared, Message::Backspace);
        assert_eq!(command_palette.mode(), Mode::Root);
    }

    #[test]
    fn the_arrows_are_the_palettes_only_while_it_is_up() {
        let mut shared = shared();
        let mut command_palette = opened(Vec::new());
        command_palette.close();

        let _ = update(&mut command_palette, &mut shared, Message::MoveSelection(1));

        assert_eq!(command_palette.selected_key(), "launch-instance");
    }

    #[test]
    fn a_live_beat_asks_for_the_search_and_a_stale_one_does_not() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());

        // A beat a later keystroke overtook.
        assert_eq!(command_palette.search(command_palette.beat - 1), None);
        assert!(!command_palette.searching());

        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        assert_eq!(request.keyword, "sodium");
        assert_eq!(request.source, Source::Modrinth);
        assert!(command_palette.searching());
    }

    #[test]
    fn the_beat_is_noop_outside_the_online_mode() {
        let mut command_palette = opened(Vec::new());
        let _ = command_palette.query_changed("launch".to_owned());

        assert_eq!(command_palette.search(command_palette.beat), None);
        assert!(!command_palette.searching());
    }

    #[test]
    fn an_answer_to_a_request_nobody_waits_for_is_dropped() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());
        let first = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        // The user types on and the next beat searches for the newer keyword, so
        // the first request's answer is one nobody waits for any more.
        let _ = command_palette.query_changed("lithium".to_owned());
        let second = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");
        assert_ne!(first.token, second.token);

        command_palette.apply_results(first.token, vec![remote("sodium")], false);

        assert!(command_palette.searching());
        assert!(command_palette.rows().is_empty());

        command_palette.apply_results(second.token, vec![remote("lithium")], false);

        assert_eq!(keys(&command_palette), ["modrinth-lithium"]);
    }

    fn remote(title: &str) -> RemoteResult {
        RemoteResult {
            key: format!("modrinth-{title}"),
            title: title.to_owned(),
            author: "author".to_owned(),
            icon_url: String::new(),
            loaders: Vec::new(),
            subtitle_kind: "mod",
            platform: Source::Modrinth,
            id: title.to_owned(),
        }
    }

    #[test]
    fn a_landed_search_becomes_the_list_and_the_selection_returns_to_the_top() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("s".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        command_palette.apply_results(
            request.token,
            vec![remote("sodium"), remote("shader")],
            false,
        );

        assert_eq!(
            keys(&command_palette),
            ["modrinth-sodium", "modrinth-shader"]
        );
        assert_eq!(command_palette.rows()[0].section_kind, "results");
        assert_eq!(command_palette.rows()[1].section_kind, "");
        assert_eq!(command_palette.selected_key(), "modrinth-sodium");
        assert!(!command_palette.searching());
    }

    #[test]
    fn a_failed_search_keeps_its_error() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        command_palette.apply_results(request.token, Vec::new(), true);

        assert!(command_palette.error());
        assert!(!command_palette.searching());
    }

    #[test]
    fn an_emptied_query_resets_the_search_at_once() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");
        command_palette.apply_results(request.token, vec![remote("sodium")], false);

        let _ = command_palette.query_changed(String::new());

        assert!(!command_palette.searching());
        assert!(command_palette.rows().is_empty());
    }

    #[test]
    fn icons_land_without_moving_the_list() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("s".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");
        let mut result = remote("sodium");
        result.icon_url = "https://example.invalid/sodium.png".to_owned();
        command_palette.apply_results(request.token, vec![result], false);
        let typed = command_palette.items_seq();

        command_palette.attach_icons(vec![(0, Handle::from_bytes(vec![0u8; 4]))]);

        assert_eq!(command_palette.items_seq(), typed);
        assert!(command_palette.rows()[0].icon_image.is_some());
        // A URL is what the row is drawn broken on, whether or not the bitmap
        // arrived.
        assert!(!command_palette.rows()[0].icon_url.is_empty());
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

    #[test]
    fn the_strings_follow_the_mode_and_the_site() {
        let lang = lang();

        assert_eq!(
            placeholder(lang, Mode::Root, Source::Modrinth),
            "Search commands or instances…"
        );
        assert_eq!(
            placeholder(lang, Mode::SearchOnline, Source::CurseForge),
            "Search on CurseForge…"
        );
        assert_eq!(
            breadcrumb(lang, Mode::InstanceActions, Source::Modrinth, "World"),
            "World"
        );
        assert_eq!(
            breadcrumb(lang, Mode::SearchOnline, Source::Modrinth, ""),
            "Search on Modrinth"
        );
        assert_eq!(
            empty(lang, EmptyKind::TypeToSearch, Source::Modrinth),
            "Type keywords to search on Modrinth"
        );
        assert_eq!(
            empty(lang, EmptyKind::Failed, Source::Modrinth),
            "Search failed, please try again"
        );
        assert_eq!(
            title(lang, "add-account", "Add game profile"),
            "Add game profile"
        );
        // A data title is drawn as it came.
        assert_eq!(title(lang, "", "World"), "World");
        assert_eq!(author(lang, "jellysquid"), "by jellysquid");
        assert_eq!(author(lang, ""), "");
        assert_eq!(section(lang, "commands"), "Commands");
        assert_eq!(section(lang, ""), "");
        assert_eq!(action(lang, "launch"), "Launch");
        assert_eq!(action(lang, ""), "");
    }

    #[test]
    fn the_overlay_is_built_from_the_projection() {
        let shared = shared();
        let mut command_palette = opened(vec![instance("abc", "World")]);

        // The overlay keeps its fields to itself, so what a test can check is that
        // every mode builds one and that it answers the empty state's chain from
        // the inputs above.
        let overlay = super::command_palette(&command_palette, &shared, None, 840.0);
        assert_eq!(overlay.empty_kind(), EmptyKind::None);

        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let overlay = super::command_palette(&command_palette, &shared, None, 840.0);
        assert_eq!(overlay.empty_kind(), EmptyKind::TypeToSearch);

        // The pointer's row is drawn by key; off the rows there is none.
        assert_eq!(command_palette.key_of(0), None);
        assert_eq!(command_palette.key_of(99), None);
    }

    #[test]
    fn the_subscription_maps_the_keys_the_palette_owns() {
        let escape = key_event(
            Key::Named(key::Named::Escape),
            iced::keyboard::Modifiers::default(),
        );
        assert!(matches!(escape, Some(Message::Escape)));

        let down = key_event(
            Key::Named(key::Named::ArrowDown),
            iced::keyboard::Modifiers::default(),
        );
        assert!(matches!(down, Some(Message::MoveSelection(1))));

        let backspace = key_event(
            Key::Named(key::Named::Backspace),
            iced::keyboard::Modifiers::default(),
        );
        assert!(matches!(backspace, Some(Message::Backspace)));

        let toggle = key_event(
            Key::Character("/".into()),
            iced::keyboard::Modifiers::COMMAND,
        );
        assert!(matches!(toggle, Some(Message::Toggle)));

        // A plain `/` is typing, not the shortcut.
        let typed = key_event(
            Key::Character("/".into()),
            iced::keyboard::Modifiers::default(),
        );
        assert!(typed.is_none());
    }

    fn key_event(key: Key, modifiers: iced::keyboard::Modifiers) -> Option<Message> {
        on_key(
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
                location: iced::keyboard::Location::Standard,
                modifiers,
                text: None,
                repeat: false,
            }),
            iced::event::Status::Ignored,
            iced::window::Id::unique(),
        )
    }
}
