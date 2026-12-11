// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/setup-screen.slint`: the first-run wizard — a mauve header, a step
//! card, and a bottom button bar.
//!
//! The `.slint` keeps its wizard state in six private properties and two `Timer`s
//! out of `SetupWizardState`'s reach, because which step is *mounted* lags the one
//! that was *asked for* by an 80ms beat. That machine is
//! `StepSwap`, shared with the add-account
//! step, and this screen is what turns the beat it reports into a
//! `Task`.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `opacity` and `transform-scale` on the body card (0.9 to 1.0 and 90% to 100%
//!   over 330ms, `cubic-bezier(0.215, 0.61, 0.355, 1)`), the header's `y` slide
//!   (-118px over 330ms in, 150ms and 90ms late out) and the footer's 100px drop:
//!   iced applies neither to a subtree, so the swept values are drawn at rest and
//!   the screen appears and disappears at once. The durations above are the
//!   `.slint`'s, kept here for whoever owns the shell's screen swap.
//! * `ScreenMotion.phase("setup")`'s enter and leave halves: the shell owns the
//!   screen-level motion, and a screen that animated itself could not be
//!   sequenced with the one it is replacing.
//! * `clip: true` on the body card, which cuts a step taller than the card. The
//!   [`ScrollView`] is what scrolls it instead, so the cut is not missed.
//! * `FocusManager.clear()` on the close press: iced moves focus by an operation
//!   on a widget id, and the wizard's fields are the steps' own.
//! * `TouchArea`'s hover and press washes animate over 100ms and `ease`; the
//!   `PointerFill` stand-in holds the
//!   colours but not the interpolation.

#[allow(dead_code)] // the add-account flow owns it
pub mod pointer_fill;
#[allow(dead_code)] // the add-account flow owns its messages
pub mod setup_account_add;
#[allow(dead_code)] // the add-account flow owns its messages
pub mod setup_account_add_microsoft;
#[allow(dead_code)] // the add-account flow owns its messages
pub mod setup_account_add_offline;
#[allow(dead_code)] // the add-account flow owns its messages
pub mod setup_account_add_select;
#[allow(dead_code)] // the add-account flow owns its messages
pub mod setup_account_add_yggdrasil;
#[allow(dead_code)] // the add-account flow owns its messages
pub mod setup_add_account;
#[allow(dead_code)] // the manifest fetch behind it is the caller's
pub mod setup_import_instances;
pub mod setup_java_settings;
#[allow(dead_code)] // the app that drives it is not wired yet
pub mod setup_language;
pub mod setup_launch_options;
pub mod setup_storage;
pub mod setup_theme;
pub mod step_swap;
#[allow(dead_code)] // a step composes it; no screen does yet
pub mod wizard_text;

use std::time::Duration;

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::graphics::components::slide_transition::SlideTransition;
use crate::iced_frontend::graphics::components::{AppIcon, ScrollView};

use iced::alignment::Vertical;
use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Border, Color, Element, Length, Padding, Task};

use crate::iced_frontend::app::Message as AppMessage;
use crate::iced_frontend::shared::Shared;

use pointer_fill::PointerFill;
use setup_storage::{PickStorage, SetupStorage};
use step_swap::StepSwap;

/// The header band's `height`, with 8px of plain `base` under it.
const HEADER_HEIGHT: f32 = 76.0;
/// The `8px` the wrapper adds below the band, which is what the card is placed
/// against.
const HEADER_WRAPPER_EXTRA: f32 = 8.0;
/// `header-inset: 100px` — the wrapper is this much narrower than the window,
/// half of it on each side.
const HEADER_INSET: f32 = 100.0;
/// `body-inset: 186px`, likewise.
const BODY_INSET: f32 = 186.0;
/// `body-height: root.height - 176px`: the window minus the header band and the
/// 76px bottom area. [`SetupScreen::body`] lets the column take the remaining
/// height instead, which is the same number without measuring the window.
#[allow(dead_code)]
const BODY_BOTTOM_RESERVE: f32 = 176.0;
/// The card's `y`: the wrapper's height plus 16px.
const BODY_TOP_GAP: f32 = 16.0;
/// `content-column`'s padding.
const BODY_PADDING_TOP: f32 = 24.0;
const BODY_PADDING_LEFT: f32 = 36.0;
/// The card's `border-radius`.
const BODY_RADIUS: f32 = 12.0;
/// `background: Theme.base.with-alpha(0.9)`.
const BODY_ALPHA: f32 = 0.9;
/// The header's `background: Theme.mauve.with-alpha(0.2)`, which is also its
/// `border-color`.
const HEADER_ALPHA: f32 = 0.2;
/// The two `Text` lines' inset from the band's top-left.
const HEADER_TEXT_INSET: f32 = 32.0;
const TITLE_SIZE: f32 = 16.0;
const SUBTITLE_SIZE: f32 = 12.0;
const SUBTITLE_TOP: f32 = 36.0;
/// `default-text-color.transparentize(0.1)`.
const HEADER_TEXT_ALPHA: f32 = 0.9;

/// The close button: a 20px box 16px from the band's top and 32px from its right
/// edge, with a 16px `xmark` inset by 2px.
const CLOSE_SIZE: f32 = 20.0;
const CLOSE_TOP: f32 = 16.0;
const CLOSE_INSET: f32 = 32.0;
const CLOSE_GLYPH_SIZE: f32 = 16.0;

/// The footer bar and the two 40px buttons positioned into it: 8px above the
/// bar's top edge, 16px from its sides, 32px apart.
const FOOTER_HEIGHT: f32 = 48.0;
const FOOTER_PADDING: f32 = 16.0;
const FOOTER_BUTTON_HEIGHT: f32 = 40.0;
const FOOTER_BUTTON_GAP: f32 = 32.0;
const FOOTER_BUTTON_WIDTH: f32 = 200.0;
/// `background: Theme.surface-0.with-alpha(0.6)`.
const FOOTER_ALPHA: f32 = 0.6;
/// `border-radius: 8px` on a footer button.
fn footer_button_border() -> Border {
    Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: iced::border::Radius::new(8.0),
    }
}
/// The wash the `.slint` draws *over* the fill rather than mixing into it.
const WASH_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0x2f as f32 / 255.0);
const WASH_PRESSED: Color = Color::from_rgba(1.0, 1.0, 1.0, 0x6f as f32 / 255.0);
/// `opacity: root.disabled ? 0.7 : 1.0`, multiplied into the colours a `view`
/// can reach because it cannot dim a subtree.
const DISABLED_ALPHA: f32 = 0.7;
/// A footer button's label and the icon's 4px gap.
const FOOTER_LABEL_SIZE: f32 = 13.0;
const FOOTER_ICON_SIZE: f32 = 20.0;
const FOOTER_ICON_GAP: f32 = 4.0;

/// The steps the wizard walks, in order. [`Step::Storage`] is dropped from the
/// list once the machine has answered it, so a reopened wizard does not ask
/// again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// `"language"`.
    Language,
    /// `"storage"`.
    Storage,
    /// `"palette"`.
    Palette,
    /// `"add-account"`.
    AddAccount,
    /// `"java-settings"`.
    JavaSettings,
    /// `"launch-options"`.
    LaunchOptions,
    /// `"import-instances"`.
    ImportInstances,
}

impl Step {
    /// The name the `.slint` keeps in its `[string] phases` list.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Language => "language",
            Self::Storage => "storage",
            Self::Palette => "palette",
            Self::AddAccount => "add-account",
            Self::JavaSettings => "java-settings",
            Self::LaunchOptions => "launch-options",
            Self::ImportInstances => "import-instances",
        }
    }
}

/// The half of the 80/16ms step beat that just elapsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beat {
    /// `leave-timer`: the outgoing step played out.
    Leave,
    /// `enter-timer`: the arriving step reached its rest.
    Enter,
}

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `FooterButton` "Back".
    Back,
    /// `FooterButton` `next-label`, which finishes the wizard on the last step.
    Next,
    /// The header's `close`, which skips the wizard.
    Close,
    /// One half of the step beat elapsed.
    Beat(Beat),
    /// The language step's tile was clicked.
    Language(String),
    /// A storage row asked for the folder chooser.
    PickStorage(PickStorage),
    /// The palette step toggled "follow system".
    FollowSystem(bool),
    /// The add-account step's own messages, mapped unchanged.
    AccountAdd(setup_account_add::Message),
    /// The import step asked for an instance on the latest release.
    CreateRelease,
    /// …and on the latest snapshot.
    CreateSnapshot,
}

/// The wizard.
pub struct SetupScreen {
    /// `phases`, with the storage step dropped once it is answered.
    steps: Vec<Step>,
    /// `wanted`: the step the user asked for, which `swap` follows.
    wanted: usize,
    /// `shown`, `direction`, the two armed flags and `arrive-phase`, one beat
    /// behind `wanted`.
    swap: StepSwap,
    /// `AppConfig.language`, the tile the language step marks as selected.
    language: String,
    /// `AppConfig.launcher-location` / `minecraft-location` /
    /// `instances-location`, which the storage rows print.
    launcher_location: String,
    minecraft_location: String,
    instances_location: String,
    /// `AppConfig.appearance.theme-follow-system`.
    follow_system: bool,
    /// `SetupWizardState.jvm-auto-install-supported`.
    jvm_auto_install_supported: bool,
    /// `SetupWizardState.storage-configured`.
    storage_configured: bool,
    /// `SetupWizardState.creating-release` and its four siblings, which the
    /// import step's two buttons print.
    import: ImportState,
    /// `AccountAddState.auth-service` and what the select step shows.
    account_service: String,
    /// `AccountAddState`'s inner swap: the mounted service, one beat behind the
    /// chosen one.
    account_swap: StepSwap,
}

impl SetupScreen {
    /// The wizard at its defaults: every step unanswered, the machine's Java
    /// answer taken from `jvm_auto_install_supported`, and the language the
    /// catalogue is in.
    pub fn new(shared: &Shared) -> Self {
        Self::with_data(shared, WizardData::default())
    }

    /// The wizard with what Rust knows filled in. Everything stays editable by
    /// the composition root through [`Self::set_data`], because a wizard
    /// reopened after a language change must not print the old language.
    pub fn with_data(_shared: &Shared, data: WizardData) -> Self {
        let mut screen = Self {
            steps: Vec::new(),
            wanted: 0,
            swap: StepSwap::new(""),
            language: String::new(),
            launcher_location: String::new(),
            minecraft_location: String::new(),
            instances_location: String::new(),
            follow_system: false,
            jvm_auto_install_supported: false,
            storage_configured: false,
            import: ImportState::default(),
            account_service: "microsoft".to_owned(),
            account_swap: StepSwap::new("microsoft"),
        };

        screen.seed(data);
        screen.steps = screen.rebuild_steps();
        screen.swap = StepSwap::new(screen.step().name());

        screen
    }

    /// Re-seeds what the steps print, keeping the step the user is standing on and
    /// the beat it is in.
    ///
    /// Three of these values move while the wizard is open — a language tile
    /// writes `AppConfig.language`, a storage row's chooser answers, and the
    /// import step's two buttons report while they run — so rebuilding the screen
    /// for one of them would restart the step it is on.
    #[allow(dead_code)] // the wizard's binding is what calls it
    pub fn set_data(&mut self, data: WizardData) {
        if self.seed(data) {
            // `storage_configured` is whether the storage step is in the list at
            // all, so it is the one value whose change moves the requested step.
            self.steps = self.rebuild_steps();
            self.wanted = self.wanted.min(self.steps.len().saturating_sub(1));
            self.swap = StepSwap::new(self.step().name());
        }
    }

    /// Takes `data`, and answers whether it moved the step list.
    fn seed(&mut self, data: WizardData) -> bool {
        self.language = data.language;
        self.launcher_location = data.launcher_location;
        self.minecraft_location = data.minecraft_location;
        self.instances_location = data.instances_location;
        self.follow_system = data.follow_system;
        self.jvm_auto_install_supported = data.jvm_auto_install_supported;
        self.import = data.import;

        let moved = self.storage_configured != data.storage_configured;
        self.storage_configured = data.storage_configured;

        moved
    }

    /// `init => { root.shown = root.phases[0] }` and the `phases` list the
    /// `.slint` rebuilds whenever `storage-configured` changes.
    fn rebuild_steps(&self) -> Vec<Step> {
        let mut steps = vec![Step::Language];

        if !self.storage_configured {
            steps.push(Step::Storage);
        }

        steps.extend([
            Step::Palette,
            Step::AddAccount,
            Step::JavaSettings,
            Step::LaunchOptions,
            Step::ImportInstances,
        ]);

        steps
    }

    /// The step the state asks for, clamped to the list the `.slint` builds.
    fn step_at(&self, index: usize) -> Option<Step> {
        self.steps.get(index).copied()
    }

    /// `wanted` as a step.
    fn step(&self) -> Step {
        self.step_at(self.wanted)
            .or_else(|| self.steps.first().copied())
            .unwrap_or(Step::Language)
    }

    /// `next-label`: what the forward button reads, keyed on the *next* step
    /// because the optional storage step shifts every index behind it.
    pub fn next_label(&self) -> &'static str {
        if self.wanted == 0 {
            return crate::iced_frontend::i18n::tr("SetupView", "Let's get started!");
        }

        if self.wanted + 1 >= self.steps.len() {
            return crate::iced_frontend::i18n::tr("SetupView", "Finish");
        }

        match self.step_at(self.wanted + 1) {
            Some(Step::Palette) => {
                crate::iced_frontend::i18n::tr("SetupView", "Next (Color scheme)")
            }
            Some(Step::AddAccount) => {
                crate::iced_frontend::i18n::tr("SetupView", "Next (Add account)")
            }
            Some(Step::JavaSettings) => {
                crate::iced_frontend::i18n::tr("SetupView", "Next (Java settings)")
            }
            Some(Step::LaunchOptions) => {
                crate::iced_frontend::i18n::tr("SetupView", "Next (Launch options)")
            }
            Some(Step::ImportInstances) => {
                crate::iced_frontend::i18n::tr("SetupView", "Next (Import instances)")
            }
            _ => crate::iced_frontend::i18n::tr("MusicPlayerOverlay", "Next"),
        }
    }

    /// The mounted step, for the caller that has to know which one is on screen
    /// (the add-account host's teardown reads it).
    pub fn shown(&self) -> Step {
        self.steps
            .iter()
            .copied()
            .find(|step| step.name() == self.swap.shown())
            .unwrap_or_else(|| self.step())
    }

    /// `goto-step`: asks for `index` and starts the beat, unless it is the step
    /// already asked for.
    fn goto_step(&mut self, index: usize, towards_left: bool) -> Task<Message> {
        if index >= self.steps.len() || index == self.wanted {
            return Task::none();
        }

        self.wanted = index;

        let direction = if towards_left {
            crate::iced_frontend::graphics::components::slide_transition::Direction::Left
        } else {
            crate::iced_frontend::graphics::components::slide_transition::Direction::Right
        };

        match self.swap.go(self.step().name(), direction) {
            Some(duration) => Task::perform(sleep(duration), |()| Message::Beat(Beat::Leave)),
            None => Task::none(),
        }
    }

    /// What leaving the add-account step has to do in the caller: the wizard's
    /// copy of the flow has no "Cancel", so this is the only teardown left, and
    /// without it the browser flow's loopback listener outlives the screen.
    #[allow(dead_code)] // the host that tears itself down is not wired yet
    pub fn leaves_add_account_host(&self, next: usize) -> bool {
        self.shown() == Step::AddAccount && self.step_at(next) != Some(Step::AddAccount)
    }

    pub fn update(&mut self, message: Message, _shared: &mut Shared) -> Task<AppMessage> {
        match message {
            Message::Back => {
                let next = self.wanted.saturating_sub(1);

                self.goto_step(next, false)
                    .map(AppMessage::Setup)
                    .chain(self.leaving_teardown(next))
            }
            Message::Next if self.wanted + 1 < self.steps.len() => {
                let next = self.wanted + 1;

                self.goto_step(next, true)
                    .map(AppMessage::Setup)
                    .chain(self.leaving_teardown(next))
            }
            // The last step: the wizard's two ways out are
            // `bindings::setup`'s `Finish` and `Skip`. Committing the storage
            // choice writes the config and the bootstrap file and can restart the
            // process, none of which a screen may do, so the press is republished
            // unchanged and the shell routes it there.
            Message::Next => Task::none(),
            // Closing skips the wizard: Rust keeps its defaults.
            Message::Close => Task::none(),
            Message::Beat(Beat::Leave) => match self.swap.leave_elapsed(self.step().name()) {
                Some(duration) => Task::perform(sleep(duration), |()| Message::Beat(Beat::Enter))
                    .map(AppMessage::Setup),
                None => Task::none(),
            },
            Message::Beat(Beat::Enter) => {
                self.swap.enter_elapsed();

                Task::none()
            }
            Message::Language(language) => {
                self.language = language;

                Task::none()
            }
            Message::PickStorage(_which) => {
                // The row only prints the path it was given; Rust applies the
                // choice when the wizard finishes.
                Task::none()
            }
            Message::FollowSystem(follow_system) => {
                self.follow_system = follow_system;

                Task::none()
            }
            Message::AccountAdd(_message) => Task::none(),
            Message::CreateRelease | Message::CreateSnapshot => Task::none(),
        }
    }

    /// Nothing to tear down yet: the add-account host is the caller's, and the
    /// task it owes arrives with the flow that owns it.
    fn leaving_teardown(&self, _next: usize) -> Task<AppMessage> {
        Task::none()
    }

    pub fn view(&self, shared: &Shared) -> Element<'_, AppMessage> {
        let tokens = shared.tokens;

        column![self.header(tokens), self.body(tokens), self.footer(tokens),]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// The mauve band the screen opens with, and the 8px of `base` under it.
    fn header(&self, tokens: Tokens) -> Element<'_, AppMessage> {
        let muted = with_alpha(tokens.default_text_color, HEADER_TEXT_ALPHA);

        let titles = column![
            text(tr(
                SETUP_VIEW,
                crate::iced_frontend::i18n::tr("SetupView", "First-run setup")
            ))
            .size(TITLE_SIZE)
            .font(tokens.body_font())
            .color(muted),
            text(tr(
                SETUP_VIEW,
                crate::iced_frontend::i18n::tr(
                    "SetupView",
                    "Customize Conic Launcher to suit your preferences"
                )
            ))
            .size(SUBTITLE_SIZE)
            .font(tokens.body_font())
            .color(muted),
        ]
        .spacing(SUBTITLE_TOP - TITLE_SIZE)
        .align_x(Alignment::Start);

        let glyph: Element<'_, AppMessage> = AppIcon::new(tokens, "xmark")
            .size(CLOSE_GLYPH_SIZE)
            .color(muted)
            .view();

        let close: Element<'_, AppMessage> = container(glyph)
            .width(Length::Fixed(CLOSE_SIZE))
            .height(Length::Fixed(CLOSE_SIZE))
            .align_x(Alignment::Center)
            .align_y(Vertical::Center)
            .into();

        let close = PointerFill::new(close)
            .size(CLOSE_SIZE, CLOSE_SIZE)
            .rest(Color::TRANSPARENT)
            .wash(with_alpha(tokens.mauve, 0.4), with_alpha(tokens.mauve, 0.5))
            .border(Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: iced::border::Radius::new(CLOSE_SIZE / 2.0),
            })
            .on_press(AppMessage::Setup(Message::Close));

        let band = container(
            row![
                container(titles)
                    .width(Length::Fill)
                    .align_y(Vertical::Center)
                    .padding(Padding {
                        top: CLOSE_TOP,
                        bottom: 0.0,
                        left: HEADER_TEXT_INSET,
                        right: CLOSE_INSET,
                    }),
                container(close).width(Length::Shrink).padding(Padding {
                    top: CLOSE_TOP,
                    bottom: 0.0,
                    left: 0.0,
                    right: CLOSE_INSET,
                }),
            ]
            .align_y(Vertical::Top),
        )
        .width(Length::Fill)
        .height(Length::Fixed(HEADER_HEIGHT))
        .style(move |_| container::Style {
            background: Some(with_alpha(tokens.mauve, HEADER_ALPHA).into()),
            border: Border {
                color: with_alpha(tokens.mauve, HEADER_ALPHA),
                width: 1.0,
                radius: iced::border::Radius {
                    top_left: 0.0,
                    top_right: 0.0,
                    bottom_right: BODY_RADIUS,
                    bottom_left: BODY_RADIUS,
                },
            },
            ..container::Style::default()
        });

        // The wrapper is `root.width - 100px` wide and carries 8px of plain
        // `base` below the band, which is what the card is placed against.
        let wrapper = container(band)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                bottom: HEADER_WRAPPER_EXTRA,
                left: HEADER_INSET / 2.0,
                right: HEADER_INSET / 2.0,
            })
            .style(move |_| container::Style {
                background: Some(tokens.base.into()),
                border: Border {
                    radius: iced::border::Radius {
                        top_left: 0.0,
                        top_right: 0.0,
                        bottom_right: BODY_RADIUS,
                        bottom_left: BODY_RADIUS,
                    },
                    ..Border::default()
                },
                ..container::Style::default()
            });

        Element::new(wrapper)
    }

    /// The step card: `body-inset` narrower than the window, `BODY_TOP_GAP`
    /// under the header wrapper, and `body-height` tall.
    fn body(&self, tokens: Tokens) -> Element<'_, AppMessage> {
        let content = self.step_body(tokens);

        let card = container(
            ScrollView::new(
                tokens,
                container(content).width(Length::Fill).padding(Padding {
                    top: BODY_PADDING_TOP,
                    bottom: BODY_PADDING_TOP,
                    left: BODY_PADDING_LEFT,
                    right: BODY_PADDING_LEFT,
                }),
            )
            .view(),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: BODY_TOP_GAP,
            bottom: 0.0,
            left: BODY_INSET / 2.0,
            right: BODY_INSET / 2.0,
        })
        .style(move |_| container::Style {
            background: Some(with_alpha(tokens.base, BODY_ALPHA).into()),
            border: Border {
                radius: iced::border::Radius::new(BODY_RADIUS),
                ..Border::default()
            },
            ..container::Style::default()
        });

        Element::new(card)
    }

    /// The `.slint`'s seven `if root.shown == …` arms, wrapped in the slide each
    /// one plays.
    fn step_body(&self, tokens: Tokens) -> Element<'_, AppMessage> {
        // The slide plays on the mounted step, not the requested one: an element
        // created and finished in the same frame has nothing to animate from.
        let phase = self.swap.phase();
        let slide = SlideTransition::new(self.mounted_step(tokens))
            .phase(phase)
            .direction(self.swap.direction());

        slide.into()
    }

    /// The mounted step, drawn.
    fn mounted_step(&self, tokens: Tokens) -> Element<'_, AppMessage> {
        match self.shown() {
            Step::Language => setup_language::SetupLanguage::new(&self.language)
                .view(tokens)
                .map(|message| match message {
                    setup_language::Message::Selected(code) => Message::Language(code),
                })
                .map(AppMessage::Setup),
            Step::Storage => SetupStorage::new()
                .launcher_location(&self.launcher_location)
                .minecraft_location(&self.minecraft_location)
                .instances_location(&self.instances_location)
                .view(tokens)
                .map(|message| match message {
                    setup_storage::Message::Pick(which) => Message::PickStorage(which),
                })
                .map(AppMessage::Setup),
            Step::Palette => setup_theme::SetupTheme::new()
                .follow_system(self.follow_system)
                .view(tokens)
                .map(|message| match message {
                    setup_theme::Message::FollowSystem(follow_system) => {
                        Message::FollowSystem(follow_system)
                    }
                })
                .map(AppMessage::Setup),
            Step::AddAccount => setup_add_account::SetupAddAccount::new(
                setup_account_add::SetupAccountAdd::new(&self.account_service)
                    .swap(&self.account_swap),
            )
            .view(tokens)
            .map(|message| match message {
                setup_add_account::Message::AccountAdd(message) => Message::AccountAdd(message),
            })
            .map(AppMessage::Setup),
            Step::JavaSettings => setup_java_settings::SetupJavaSettings::new()
                .auto_install_supported(self.jvm_auto_install_supported)
                .view(tokens)
                .map(|_message| Message::Next)
                .map(AppMessage::Setup),
            Step::LaunchOptions => setup_launch_options::SetupLaunchOptions::new()
                .view(tokens)
                .map(|_message| Message::Next)
                .map(AppMessage::Setup),
            Step::ImportInstances => setup_import_instances::SetupImportInstances::new()
                .creating_release(self.import.creating_release)
                .creating_snapshot(self.import.creating_snapshot)
                .release_error(self.import.release_error)
                .snapshot_error(self.import.snapshot_error)
                .created_release(&self.import.created_release)
                .created_snapshot(&self.import.created_snapshot)
                .view(tokens)
                .map(|message| match message {
                    setup_import_instances::Message::CreateRelease => Message::CreateRelease,
                    setup_import_instances::Message::CreateSnapshot => Message::CreateSnapshot,
                })
                .map(AppMessage::Setup),
        }
    }

    /// The 48px bar the two buttons ride in.
    fn footer(&self, tokens: Tokens) -> Element<'_, AppMessage> {
        let back = FooterButton::new(
            tokens,
            tr(
                SETUP_VIEW,
                crate::iced_frontend::i18n::tr("SetupView", "Back"),
            ),
        )
        .icon("chevron-back")
        .fill(tokens.blue)
        .width(FOOTER_BUTTON_WIDTH)
        .disabled(self.wanted == 0)
        .on_press(Message::Back);

        let next = FooterButton::new(tokens, tr(SETUP_VIEW, self.next_label()))
            .fill(tokens.mauve)
            .width(FOOTER_BUTTON_WIDTH)
            .on_press(Message::Next);

        container(
            row![
                back.view(),
                Space::new().width(Length::Fixed(FOOTER_BUTTON_GAP)),
                next.view()
            ]
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_BUTTON_HEIGHT))
            .padding(Padding {
                top: 0.0,
                bottom: 0.0,
                left: FOOTER_PADDING,
                right: FOOTER_PADDING,
            }),
        )
        .width(Length::Fill)
        .height(Length::Fixed(FOOTER_HEIGHT))
        .padding(Padding {
            // `y: 16px - 24px`: the 40px buttons sit 8px above the bar's top edge.
            top: FOOTER_PADDING - (FOOTER_HEIGHT - FOOTER_BUTTON_HEIGHT) / 2.0,
            bottom: 0.0,
            left: 0.0,
            right: 0.0,
        })
        .style(move |_| container::Style {
            background: Some(with_alpha(tokens.surface_0, FOOTER_ALPHA).into()),
            ..container::Style::default()
        })
        .into()
    }
}

/// What the import step's two buttons print: `SetupWizardState`'s five flags,
/// which Rust sets while it fetches the Mojang manifest and writes the
/// `instance.toml`.
#[derive(Debug, Clone, Default)]
pub struct ImportState {
    /// `creating-release`.
    pub creating_release: bool,
    /// `creating-snapshot`.
    pub creating_snapshot: bool,
    /// `release-error`: never cleared, so a failed attempt stays red for the rest
    /// of the session.
    pub release_error: bool,
    /// `snapshot-error`.
    pub snapshot_error: bool,
    /// `created-release`: the version the instance is on, the button's label once
    /// it has, or empty.
    pub created_release: String,
    /// `created-snapshot`.
    pub created_snapshot: String,
}

/// What Rust knows that the wizard prints, so a reopened wizard shows the
/// answers already given. Every field is a `SetupWizardState` property or an
/// `AppConfig` one.
#[derive(Debug, Clone, Default)]
pub struct WizardData {
    /// `AppConfig.language`.
    pub language: String,
    /// `AppConfig.launcher-location`.
    pub launcher_location: String,
    /// `AppConfig.minecraft-location`.
    pub minecraft_location: String,
    /// `AppConfig.instances-location`.
    pub instances_location: String,
    /// `AppConfig.appearance.theme-follow-system`.
    pub follow_system: bool,
    /// `SetupWizardState.jvm-auto-install-supported`, a platform fact: x86-64 or
    /// arm64 on Windows and macOS, x86-64 only on Linux.
    pub jvm_auto_install_supported: bool,
    /// `SetupWizardState.storage-configured`: a `locations.toml` marked
    /// `initialized`.
    pub storage_configured: bool,
    /// The import step's five flags.
    pub import: ImportState,
}

/// `screens/setup-screen.slint`'s private `FooterButton`: a 40px bar of `blue`
/// or `mauve` with a wash over it, an optional `chevron-back`, and the
/// `text-inverse` label.
struct FooterButton<'a> {
    tokens: Tokens,
    text: &'a str,
    icon: Option<&'a str>,
    fill: Color,
    width: Option<f32>,
    disabled: bool,
    on_press: Option<AppMessage>,
}

impl<'a> FooterButton<'a> {
    fn new(tokens: Tokens, text: &'a str) -> Self {
        Self {
            tokens,
            text,
            icon: None,
            fill: tokens.blue,
            width: None,
            disabled: false,
            on_press: None,
        }
    }

    fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    fn fill(mut self, fill: Color) -> Self {
        self.fill = fill;
        self
    }

    fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(AppMessage::Setup(message));
        self
    }

    fn view(self) -> Element<'a, AppMessage> {
        let alpha = if self.disabled { DISABLED_ALPHA } else { 1.0 };
        let label = with_alpha(self.tokens.text_inverse, alpha);

        let mut content = row![].spacing(FOOTER_ICON_GAP).align_y(Vertical::Center);

        if let Some(icon) = self.icon {
            content = content.push(
                AppIcon::new(self.tokens, icon)
                    .size(FOOTER_ICON_SIZE)
                    .color(label)
                    .view(),
            );
        }

        content = content.push(
            text(self.text)
                .size(FOOTER_LABEL_SIZE)
                .font(self.tokens.body_font())
                .color(label),
        );

        let mut button = PointerFill::new(
            container(content)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Vertical::Center),
        )
        .size(
            self.width.unwrap_or(FOOTER_BUTTON_WIDTH),
            FOOTER_BUTTON_HEIGHT,
        )
        .rest(with_alpha(self.fill, alpha))
        .hover(with_alpha(self.fill, alpha))
        .press(with_alpha(self.fill, alpha))
        .wash(WASH_HOVER, WASH_PRESSED)
        .border(footer_button_border());

        if let Some(message) = self.on_press.filter(|_| !self.disabled) {
            button = button.on_press(message);
        }

        Element::new(button)
    }
}

/// The `.slint` file's translation domain.
const SETUP_VIEW: &str = "SetupView";

/// The message ids in the catalogue for this screen. A step's own text travels
/// as a property, so what the screen itself prints is this list.
fn tr(_domain: &'static str, message: &'static str) -> &'static str {
    message
}

/// `Theme.<color>.with-alpha(α)`.
fn with_alpha(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

/// One `Task` that reports back when a beat elapses.
async fn sleep(duration: Duration) {
    tokio::time::sleep(duration).await;
}

#[cfg(test)]
mod tests {
    use super::{SetupScreen, Step, WizardData};
    use crate::iced_frontend::shared::Shared;

    fn screen(data: WizardData) -> SetupScreen {
        let shared = Shared::new(config::Config::default());

        SetupScreen::with_data(&shared, data)
    }

    #[test]
    fn the_storage_step_is_dropped_once_answered() {
        let unanswered = screen(WizardData::default());
        assert_eq!(unanswered.steps[1], Step::Storage);

        let answered = screen(WizardData {
            storage_configured: true,
            ..WizardData::default()
        });
        assert_eq!(answered.steps[1], Step::Palette);
    }

    #[test]
    fn the_first_step_asks_to_get_started() {
        assert_eq!(
            screen(WizardData::default()).next_label(),
            "Let's get started!"
        );
    }

    #[test]
    fn the_labels_name_the_step_behind_the_optional_storage_one() {
        let mut without_storage = screen(WizardData {
            storage_configured: true,
            ..WizardData::default()
        });
        // The storage step is gone, so the step behind "language" is the
        // palette — and the label names the step after *that* one.
        assert_eq!(without_storage.steps[1], Step::Palette);
        without_storage.wanted = 1;
        assert_eq!(without_storage.next_label(), "Next (Add account)");

        let mut with_storage = screen(WizardData::default());
        with_storage.wanted = 1;
        assert_eq!(with_storage.next_label(), "Next (Color scheme)");
    }

    #[test]
    fn the_last_step_offers_to_finish() {
        let mut finished = screen(WizardData::default());
        finished.wanted = finished.steps.len() - 1;
        assert_eq!(finished.next_label(), "Finish");
    }

    #[test]
    fn the_mounted_step_follows_the_requested_one_at_rest() {
        let mut step = screen(WizardData {
            storage_configured: true,
            ..WizardData::default()
        });
        step.wanted = 2;

        // At rest the swap holds what `with_data` mounted, so the screen reports
        // the requested step only once the beat has played.
        assert_eq!(step.shown(), Step::Language);
    }
}
