// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What every screen may read and the few things they may write.
//!
//! Slint's 55 globals were reachable from any component. Here a screen's `view`
//! gets `&Shared` and its `update` gets `&mut self` plus `&mut Shared`, so a
//! screen cannot reach another screen's state — the compiler refuses it. Every
//! global that a screen legitimately needs must therefore appear in this struct,
//! which is what keeps the surface honest as the screens land.
//!
//! `tools/iced-globals.tsv` is the ledger this struct answers to: it names, for
//! every `.slint` global, whether it becomes state here, a field of a screen or
//! overlay, a function, a constant, or another widget's own state. The rows that
//! say `shell` are the fields below; the rest stay with the surface that owns
//! them.
//!
//! # Feature controllers
//!
//! The Slint frontend bound each domain to the `.slint` globals through one
//! `setup(&ui, shared)` per area — twenty of them in `main.rs`. Each controller now
//! lives beside the screen, overlay or service it drives under `screens/`,
//! `overlays/` or `services/`, given `&mut Shared` and the surface it fills. A
//! `.slint` controller wrote into a global and the view read it back; a port
//! writes into a field here or into a surface's own state, and the `view` renders
//! from it — so a value that used to be reachable from anywhere is now only
//! reachable from what is given a `&mut Shared`.

// The controllers that fill and read this state are still being ported area by
// area; until each area lands, its fields here have no caller. The allow goes away
// with the last one.
#![allow(dead_code)]

use std::time::Duration;

use crate::graphics::Tokens;

use super::app::Screen;
use super::i18n::Lang;
use super::overlays::Shadow;
use crate::services::accounts::{Accounts, Sessions};
use crate::services::music::Music;

/// State more than one screen reads.
///
/// The fields below `navigation` are the feature controllers' to fill: the
/// modules that port the `.slint` controllers write them, and the surfaces that
/// read them are already ported.
pub struct Shared {
    /// The window's size in logical units.
    ///
    /// A `.slint` element reads its own `width`/`height`; an iced widget is handed
    /// limits instead, and one that must state a size — a scrollable whose parent
    /// only offers `Fill` resolves to nothing — takes it from here.
    pub window_size: iced::Size,
    /// `AppConfig`: the persisted settings, which the settings drawer writes field
    /// by field and every surface reads.
    pub config: config::Config,
    /// `AppConfig.language` as it is in effect: the bundled catalogue the i18n
    /// runtime loads (`"zh_TW"`), which is not always the configured key —
    /// `CONIC_LOCALE` and the system locale can make the two differ.
    pub locale: &'static str,
    /// The resolved theme. `Theme` in the `.slint` tree, minus the global.
    pub tokens: Tokens,
    /// The language the interface is drawn in. The strings themselves live in
    /// `crate::i18n`, one module per interface area.
    pub i18n: Lang,
    /// `Navigation`: the current screen and the one being left, which is what
    /// the transitions animate between.
    pub navigation: Navigation,
    /// `SettingsShell`: whether the drawer is open, and which section is scrolled
    /// to. It is not part of `Navigation` because the drawer opens over a screen
    /// without changing it.
    pub shell: SettingsShell,
    /// `OverlayShadow`: the two dims the app root draws.
    pub shadow: Shadow,
    /// `TaskState`: the downloads and installs the footer and the notification
    /// centre report.
    pub tasks: TaskState,
    /// `Dialogs`: at most one of the confirmation dialogs is up, and which one is
    /// a value rather than eight booleans.
    pub dialogs: Dialogs,
    /// `Dropdown`: the floating list a select opens, drawn above everything.
    pub dropdown: DropdownState,
    /// `TooltipState` and `DescriptionTooltip`: the generic pointer tooltip and
    /// the one that follows a truncated description.
    pub tooltips: Tooltips,
    /// `WindowDrag` and the window controls' own state, which the chrome reads and
    /// the platform writes.
    pub window: WindowState,
    /// `GameState.has-account`, `current-account-name`, `-kind` and `-avatar`, and
    /// what the account summary's cards draw: the store's list, projected.
    pub accounts: Accounts,
    /// The live launch sessions, which `sessions.slint`'s observers and the game
    /// screen read.
    pub sessions: Sessions,
    /// `MusicState`: the background player's playlist, transport and bar levels,
    /// and whether its card and playlist are open.
    pub music: Music,
    /// `CommandPaletteState`: the four modes, the rows they build, the query and
    /// the selection, and the search the debounce fires.
    pub palette: crate::overlays::command_palette::controller::CommandPalette,
    /// `LaunchState`, projected: what the launch screen draws.
    pub launch: crate::screens::launch::LaunchData,
    /// `GameState`, projected: the instance list's rows with their geometry and
    /// the current instance's summary. The game screen draws from here, which is
    /// what lets its controller produce the data once per update instead of per
    /// frame.
    pub game: crate::screens::game::GameData,
    /// `NewsState` and `NewsSearch`, minus the detail panel: the two feeds, the
    /// flow of cards over the active one, and the images they draw.
    pub news: crate::overlays::news::controller::News,
    /// The account page's own state: the cape faces, the launch graph and the
    /// recent-launch list, which the store does not carry.
    pub account_details: crate::overlays::account_details::controller::AccountDetailsPage,
    /// The world map's tile cache and render queue, which a save's detail page
    /// draws from.
    pub world_map: crate::overlays::content::world_map_data::WorldMapBinding,
    /// `CrashState`: the report a game that died abnormally left behind, which the
    /// crash overlay draws and its one button writes out.
    pub crash: crate::overlays::crash::controller::Crash,
}

impl Shared {
    /// The state the loaded config seeds: the theme its appearance resolves to,
    /// and the catalogue its language names.
    pub fn new(config: config::Config) -> Self {
        let tokens = super::tokens_for(&config);
        let locale = crate::services::config::select_locale(config.language.as_deref());
        // The components that cannot be handed a language read the active one, so
        // it is set here, once, before any element is built.
        let i18n = Lang::parse(locale).unwrap_or_default();
        super::i18n::set_active(i18n);

        Self {
            window_size: iced::Size::new(840.0, 532.0),
            config,
            locale,
            tokens,
            i18n,
            navigation: Navigation::default(),
            shell: SettingsShell::default(),
            shadow: Shadow::default(),
            tasks: TaskState::default(),
            dialogs: Dialogs::default(),
            dropdown: DropdownState::default(),
            tooltips: Tooltips::default(),
            window: WindowState::default(),
            accounts: Accounts::default(),
            sessions: Sessions::default(),
            music: Music::default(),
            palette: crate::overlays::command_palette::controller::CommandPalette::default(),
            launch: crate::screens::launch::LaunchData::default(),
            game: crate::screens::game::GameData::default(),
            news: crate::overlays::news::controller::News::default(),
            account_details:
                crate::overlays::account_details::controller::AccountDetailsPage::default(),
            world_map: crate::overlays::content::world_map_data::WorldMapBinding::new(),
            crash: crate::overlays::crash::controller::Crash::default(),
        }
    }

    /// Loads the catalogue for the language `config` stores, which is what the
    /// start-up call and a press on the settings' language picker both are.
    ///
    /// `language` is the configured code; empty follows the system, and a code
    /// with no catalogue reads English.
    pub fn set_language(&mut self, language: &str) {
        let lang = super::i18n::resolve(language);
        self.locale = lang.locale();
        self.i18n = lang;
        super::i18n::set_active(lang);
    }
}

/// `globals/navigation.slint`, as a value.
#[derive(Debug, Clone, Default)]
pub struct Navigation {
    pub current: Screen,
    /// The screen being left while a swap plays; `None` at rest.
    pub leaving: Option<Screen>,
    /// Whether the in-flight move is a `back`, for the directional animations.
    pub back: bool,
    /// `transition-stage`: `"starting"` holds a screen at its start values for one
    /// frame, `"running"` plays the swap, `"idle"` is at rest.
    pub stage: TransitionStage,
}

impl Navigation {
    /// `navigate`: leaving `launch` keeps `previous` alone, so back returns to
    /// wherever the launch was started from.
    pub fn navigate(&mut self, screen: Screen) {
        if self.current == screen {
            return;
        }

        self.leaving = Some(self.current);
        self.back = false;
        self.current = screen;
        self.stage = TransitionStage::Starting;
    }

    /// `escape`: back to the game screen, which is the `.slint`'s one binding for
    /// the key when no transient surface wants it.
    pub fn escape(&mut self) {
        // Set after `navigate`, which clears it: the flag describes the move it
        // just made.
        self.navigate(Screen::Game);
        self.back = self.leaving.is_some();
    }
}

/// `Navigation.transition-stage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransitionStage {
    /// `"starting"`: the arriving screen is at its start values and has not moved.
    Starting,
    /// `"running"`: the swap is playing.
    Running,
    /// `"idle"`: at rest, and a screen that is only kept mounted may unmount.
    #[default]
    Idle,
}

/// The two beats the `.slint` runs after a navigation: a 16ms frame so the
/// arriving screen is drawn once at its start, then the 250ms the exit is allowed.
pub const SETTLE: Duration = Duration::from_millis(16);
/// …and the second.
pub const SWAP: Duration = Duration::from_millis(250);

/// `globals/settings-shell.slint`.
#[derive(Debug, Clone, Default)]
pub struct SettingsShell {
    /// `overlay-open`.
    pub open: bool,
    /// `active-section`: the drawer's scroll-spy target.
    pub active_section: usize,
    /// `saved-section`, which the drawer restores when it reopens.
    pub saved_section: usize,
}

impl SettingsShell {
    /// `toggle-settings`: closing remembers where the drawer was, so reopening
    /// lands on the same section.
    pub fn toggle(&mut self) {
        if self.open {
            self.saved_section = self.active_section;
        } else {
            self.active_section = self.saved_section;
        }

        self.open = !self.open;
    }

    /// `open-settings`.
    pub fn open_settings(&mut self) {
        self.active_section = self.saved_section;
        self.open = true;
    }

    /// `close`.
    pub fn close(&mut self) {
        if self.open {
            self.saved_section = self.active_section;
        }

        self.open = false;
    }
}

/// `globals/tasks.slint`, as a value: the one task surface the footer, the
/// notification centre and the instance summary all read.
#[derive(Debug, Clone, Default)]
pub struct TaskState {
    /// `active`: whether a task is running at all.
    pub active: bool,
    /// The tasks, in the order they were started.
    pub items: Vec<TaskItem>,
    /// `toasts`: one preview per newly started task, until its deadline expires
    /// it or its task ends. The centre's own row stays when a preview goes, which
    /// is why the two lists hold copies rather than indices into one.
    pub previews: Vec<TaskItem>,
}

impl TaskState {
    /// Whether any task is still running, which is what the footer's spinner and
    /// the quit confirmation read.
    pub fn running(&self) -> bool {
        self.items.iter().any(|item| item.running)
    }
}

/// One `TaskItem`.
///
/// The `.slint` struct's `kind`, `subject`, `context` and `stage` are not here:
/// the card draws a sentence, so the projection resolves them into `title` and
/// `detail` once rather than leaving every reader to do it.
#[derive(Debug, Clone, Default)]
pub struct TaskItem {
    /// `id`, which is what a cancel reports.
    pub id: u64,
    /// `title`.
    pub title: String,
    /// `detail`.
    pub detail: String,
    /// `icon`, an `AppIcon` name.
    pub icon: &'static str,
    /// `value` over `max`.
    pub value: f32,
    /// `max`; zero means the task has no measure and the bar scans instead.
    pub max: f32,
    /// `indeterminate`: the bar scans instead of filling.
    pub indeterminate: bool,
    /// `queued`: submitted but not started, so nothing has been written yet.
    pub queued: bool,
    /// `cancelling`: a stop was asked for and has not landed.
    pub cancelling: bool,
    /// `closing`: a preview whose deadline passed or whose task ended, on its way
    /// out. The centre's row of the same task is not closing.
    pub closing: bool,
    /// `running`: a finished task keeps its row until it is dropped.
    pub running: bool,
    /// `failed`: the row turns red and stays.
    pub failed: bool,
}

/// `globals/dialogs.slint`'s visibility flags, as one value: the `.slint` had
/// eight `…-visible` booleans that are mutually exclusive in practice, and a
/// dialog that is up is not a set of booleans but one choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dialogs {
    /// Which dialog is up, if any.
    pub open: Option<Dialog>,
}

impl Dialogs {
    /// Whether a dialog covers the window, which is what the close flow asks
    /// before it quits.
    pub fn any(&self) -> bool {
        self.open.is_some()
    }

    /// `confirm-quit-app-visible`.
    pub fn confirm_quit(&mut self) -> bool {
        let already = self.open == Some(Dialog::ConfirmQuitApp);
        self.open = Some(Dialog::ConfirmQuitApp);

        already
    }

    /// `close`.
    pub fn close(&mut self) {
        self.open = None;
    }
}

/// The dialogs the `.slint` raised, one value each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    /// `Dialogs.confirm-quit-app-visible`.
    ConfirmQuitApp,
    /// `Dialogs.confirm-stop-game-visible`.
    ConfirmStopGame,
    /// `Dialogs.confirm-cancel-task-visible`.
    ConfirmCancelTask,
    /// `Dialogs.confirm-delete-instance-visible`.
    ConfirmDeleteInstance,
    /// `Dialogs.confirm-warning-visible`.
    ConfirmWarning,
    /// `Dialogs.restart-required-visible`.
    RestartRequired,
    /// `Dialogs.launch-errors-visible`.
    LaunchErrors,
    /// `Dialogs.licenses-visible`.
    Licenses,
    /// `CreateInstanceState.visible`.
    CreateInstance,
    /// `AccountAddState.visible`.
    AccountAdd,
    /// `DeleteInstanceState.visible`.
    DeleteInstance,
    /// `DeleteSaveState.visible`.
    DeleteSave,
    /// `DeleteAccountState.visible`.
    DeleteAccount,
    /// `InstanceImportState.visible`.
    InstanceImport,
    /// `ModInstallState.visible`.
    ModInstall,
}

/// `globals/dropdown.slint`: the floating list a `Select` opens.
///
/// It is app-wide because the list is drawn above everything — a settings row's
/// select cannot draw its own list, the `.slint` put it in its own overlay for
/// exactly that reason.
#[derive(Debug, Clone, Default)]
pub struct DropdownState {
    /// `Dropdown.open`.
    pub open: bool,
    /// `Dropdown.account-mode`: the list is the account picker, which adds its row.
    pub account_mode: bool,
    /// `Dropdown.options`.
    pub options: Vec<crate::graphics::widgets::controls::dropdown::DropdownOption>,
    /// `Dropdown.chosen`, so the list can mark the row in effect.
    pub current: String,
    /// `Dropdown.anchor-x`, `-y` and `-width`: where the row that opened it sits.
    pub anchor: (f32, f32, f32),
}

/// `globals/tooltip.slint` and `globals/description-tooltip`: the generic pointer
/// tooltip and the one that follows a truncated description.
#[derive(Debug, Clone, Default)]
pub struct Tooltips {
    /// `TooltipState`: the text and where the pointer put it, or `None` when the
    /// pointer is on nothing that has one.
    pub generic: Option<Tooltip>,
    /// `DescriptionTooltip`: the panel that explains a description that was cut
    /// short, and whether its own panel is hovered so it does not close.
    pub description: Option<DescriptionTooltip>,
}

/// One tooltip.
#[derive(Debug, Clone, Default)]
pub struct Tooltip {
    /// `text`.
    pub text: String,
    /// `x` and `y`, in window coordinates.
    pub position: (f32, f32),
    /// `over-description`: whether the tooltip is the description's long form.
    pub over_description: bool,
}

/// The description tooltip's own state.
#[derive(Debug, Clone, Default)]
pub struct DescriptionTooltip {
    /// `text`.
    pub text: String,
    /// `over-description`.
    pub over_description: bool,
    /// `PanelHovered`, which keeps it up while the pointer is inside it.
    pub panel_hovered: bool,
}

/// `globals/window-drag.slint` and the window controls' state.
#[derive(Debug, Clone, Default)]
pub struct WindowState {
    /// `WindowDrag.active`: a press on the chrome is dragging the window.
    pub dragging: bool,
    /// `window-fullscreen`, pushed from the platform: macOS hides the traffic
    /// lights there.
    pub fullscreen: bool,
    /// `window-controls-inset`, which only Windows fills.
    pub controls_inset: f32,
    /// `window-control-hovered` and `-pressed`, in the platform's numbering.
    pub control_hovered: i32,
    pub control_pressed: i32,
}

#[cfg(test)]
mod tests {
    use super::{Dialog, Dialogs, Navigation, SettingsShell, TaskItem, TaskState, TransitionStage};
    use crate::app::Screen;

    #[test]
    fn navigating_marks_a_starting_swap_and_remembers_the_one_being_left() {
        let mut navigation = Navigation {
            current: Screen::Setup,
            ..Navigation::default()
        };

        navigation.navigate(Screen::Game);

        assert_eq!(navigation.current, Screen::Game);
        assert_eq!(navigation.leaving, Some(Screen::Setup));
        assert_eq!(navigation.stage, TransitionStage::Starting);
    }

    #[test]
    fn navigating_to_the_screen_already_shown_leaves_the_swap_alone() {
        let mut navigation = Navigation::default();
        navigation.navigate(Screen::Game);

        assert_eq!(navigation.leaving, None);
        assert_eq!(navigation.stage, TransitionStage::Idle);
    }

    #[test]
    fn escape_returns_home_and_marks_the_move_as_a_back() {
        let mut navigation = Navigation {
            current: Screen::Launch,
            ..Navigation::default()
        };

        navigation.escape();

        assert_eq!(navigation.current, Screen::Game);
        assert!(navigation.back);
    }

    #[test]
    fn the_drawer_reopens_on_the_section_it_was_closed_on() {
        let mut shell = SettingsShell::default();
        shell.open_settings();
        shell.active_section = 4;
        shell.close();

        assert!(!shell.open);
        assert_eq!(shell.saved_section, 4);

        shell.toggle();

        assert!(shell.open);
        assert_eq!(shell.active_section, 4);
    }

    #[test]
    fn one_dialog_is_up_at_a_time() {
        let mut dialogs = Dialogs::default();

        assert!(!dialogs.any());
        dialogs.confirm_quit();
        assert_eq!(dialogs.open, Some(Dialog::ConfirmQuitApp));

        // A second raise of the same dialog is what the close flow reads to avoid
        // asking twice.
        assert!(dialogs.confirm_quit());
        dialogs.close();
        assert!(!dialogs.any());
    }

    #[test]
    fn a_task_state_reports_whether_anything_is_still_running() {
        let mut tasks = TaskState::default();
        assert!(!tasks.running());

        tasks.items.push(TaskItem {
            running: true,
            ..TaskItem::default()
        });
        assert!(tasks.running());

        tasks.items[0].running = false;
        assert!(!tasks.running());
    }
}
