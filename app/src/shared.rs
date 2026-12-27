// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! What every screen may read and the few things they may write.
//!
//! A screen's `view` gets `&Shared` and its `update` gets `&mut self` plus
//! `&mut Shared`, so a screen cannot reach another screen's state — the compiler
//! refuses it. Every value a screen legitimately needs must therefore appear in
//! this struct, which is what keeps the surface honest.
//!
//! # Feature controllers
//!
//! Each controller lives beside the screen, overlay or service it drives under
//! `screens/`, `overlays/` or `services/`, given `&mut Shared` and the surface it
//! fills. A controller writes into a field here or into a surface's own state,
//! and the `view` renders from it; only what is given a `&mut Shared` can write.
#![allow(dead_code)]

use crate::graphics::Tokens;

use super::localization::Lang;
use crate::screens::navigation::Navigation;
use crate::services::accounts::{Accounts, Sessions};
use crate::services::music::Music;

/// State more than one screen reads.
pub struct Shared {
    /// The window's size in logical units.
    ///
    /// An iced widget is handed limits rather than its own `width`/`height`, and
    /// one that must state a size — a scrollable whose parent only offers `Fill`
    /// resolves to nothing — takes it from here.
    pub window_size: iced::Size,
    /// The persisted settings.
    pub config: config::Config,
    /// The bundled catalogue the i18n runtime loads (`"zh_TW"`), which is not
    /// always the configured key: `CONIC_LOCALE` and the system locale can make
    /// the two differ.
    pub locale: &'static str,
    /// The resolved theme.
    pub tokens: Tokens,
    /// The language the interface is drawn in. The strings themselves live in
    /// `crate::localization`, one module per interface area.
    pub i18n: Lang,
    /// The current screen and the one being left, which the transitions animate
    /// between.
    pub navigation: Navigation,
    /// The downloads and installs the footer and the notification centre report.
    pub tasks: TaskState,
    /// The confirmation dialog that is up, if any.
    pub dialogs: Dialogs,
    /// The generic pointer tooltip and the one that follows a truncated
    /// description.
    pub tooltips: Tooltips,
    /// The window drag and controls state, which the chrome reads and the
    /// platform writes.
    pub window: WindowState,
    /// The account list projected for every surface.
    pub accounts: Accounts,
    /// The live launch sessions, which the game screen reads.
    pub sessions: Sessions,
    /// The background player's playlist, transport and bar levels.
    pub music: Music,
    /// The launch screen's projected data.
    pub launch: crate::screens::launch::LaunchData,
    /// The instance list's rows and current-instance summary, projected once per
    /// update rather than per frame.
    pub game: crate::screens::game::GameData,
}

impl Shared {
    /// The state the loaded config seeds: the theme its appearance resolves to,
    /// and the catalogue its language names.
    pub fn new(config: config::Config) -> Self {
        let tokens = crate::services::config::tokens_for(&config);
        let locale = crate::services::config::select_locale(config.language.as_deref());
        // The components that cannot be handed a language read the active one, so
        // it is set here, once, before any element is built.
        let i18n = Lang::parse(locale).unwrap_or_default();
        super::localization::set_active(i18n);

        Self {
            window_size: iced::Size::new(840.0, 532.0),
            config,
            locale,
            tokens,
            i18n,
            navigation: Navigation::default(),
            tasks: TaskState::default(),
            dialogs: Dialogs::default(),
            tooltips: Tooltips::default(),
            window: WindowState::default(),
            accounts: Accounts::default(),
            sessions: Sessions::default(),
            music: Music::default(),
            launch: crate::screens::launch::LaunchData::default(),
            game: crate::screens::game::GameData::default(),
        }
    }

    /// Loads the catalogue for the language `config` stores, which is what the
    /// start-up call and a press on the settings' language picker both are.
    ///
    /// `language` is the configured code; empty follows the system, and a code
    /// with no catalogue reads English.
    pub fn set_language(&mut self, language: &str) {
        let lang = super::localization::resolve(language);
        self.locale = lang.locale();
        self.i18n = lang;
        super::localization::set_active(lang);
    }
}

/// The one task surface the footer, the notification centre and the instance
/// summary all read.
#[derive(Debug, Clone, Default)]
pub struct TaskState {
    pub active: bool,
    /// The tasks, in the order they were started.
    pub items: Vec<TaskItem>,
    /// One preview per newly started task; the centre's row stays when a preview
    /// goes, which is why the two lists hold copies rather than shared indices.
    pub previews: Vec<TaskItem>,
}

impl TaskState {
    /// Whether any task is still running, which is what the footer's spinner and
    /// the quit confirmation read.
    pub fn running(&self) -> bool {
        self.items.iter().any(|item| item.running)
    }
}

/// One task row.
///
/// The projection resolves the task's description into `title` and `detail` once
/// rather than leaving every reader to do it.
#[derive(Debug, Clone, Default)]
pub struct TaskItem {
    /// The id a cancel reports.
    pub id: u64,
    pub title: String,
    pub detail: String,
    /// An `AppIcon` name.
    pub icon: &'static str,
    pub value: f32,
    /// Zero means the task has no measure and the bar scans instead.
    pub max: f32,
    /// The bar scans instead of filling.
    pub indeterminate: bool,
    /// Submitted but not started, so nothing has been written yet.
    pub queued: bool,
    /// A stop was asked for and has not landed.
    pub cancelling: bool,
    /// A preview on its way out; the centre's row of the same task is not
    /// closing.
    pub closing: bool,
    /// A finished task keeps its row until it is dropped.
    pub running: bool,
    /// The row turns red and stays.
    pub failed: bool,
}

/// The visible dialog, as one value: a dialog that is up is not a set of booleans
/// but one choice.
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

    /// Raises the quit confirmation and answers whether it was already up.
    pub fn confirm_quit(&mut self) -> bool {
        let already = self.open == Some(Dialog::ConfirmQuitApp);
        self.open = Some(Dialog::ConfirmQuitApp);

        already
    }

    pub fn close(&mut self) {
        self.open = None;
    }
}

/// The dialogs the shell can raise, one value each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    ConfirmQuitApp,
    ConfirmStopGame,
    ConfirmCancelTask,
    ConfirmDeleteInstance,
    ConfirmWarning,
    RestartRequired,
    LaunchErrors,
    Licenses,
    CreateInstance,
    AccountAdd,
    DeleteInstance,
    DeleteSave,
    DeleteAccount,
    InstanceImport,
    ModInstall,
}

/// The generic pointer tooltip and the one that follows a truncated description.
#[derive(Debug, Clone, Default)]
pub struct Tooltips {
    /// The pointer tooltip, or `None` when the pointer is on nothing that has one.
    pub generic: Option<Tooltip>,
    /// The panel that explains a description cut short.
    pub description: Option<DescriptionTooltip>,
}

/// One tooltip.
#[derive(Debug, Clone, Default)]
pub struct Tooltip {
    pub text: String,
    /// The position in window coordinates.
    pub position: (f32, f32),
    /// Whether the tooltip is a description's long form.
    pub over_description: bool,
}

/// The description tooltip's own state.
#[derive(Debug, Clone, Default)]
pub struct DescriptionTooltip {
    pub text: String,
    pub over_description: bool,
    /// Keeps the panel up while the pointer is inside it.
    pub panel_hovered: bool,
}

/// The window drag and the window controls' state.
#[derive(Debug, Clone, Default)]
pub struct WindowState {
    /// Cached native window id so drags and resizes dispatch synchronously.
    pub id: Option<iced::window::Id>,
    /// A press on the chrome is dragging the window.
    pub dragging: bool,
    /// Pushed from the platform: macOS hides the traffic lights in fullscreen.
    pub fullscreen: bool,
    /// Tracks whether the window is maximized so Linux drops its rounded
    /// corners and resize border while maximized.
    pub maximized: bool,
    /// Filled only on Windows.
    pub controls_inset: f32,
    /// The hovered and pressed control, in the platform's numbering.
    pub control_hovered: i32,
    pub control_pressed: i32,
}

#[cfg(test)]
mod tests {
    use super::{Dialog, Dialogs, TaskItem, TaskState};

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
