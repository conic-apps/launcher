// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The first-run wizard: a mauve header, a step card and a bottom button bar.
//!
//! Which step is mounted lags the requested one by an 80ms beat ([`StepSwap`]);
//! the screen turns the beat into a [`Task`]. The header, body and footer
//! animate through [`Animate`], and the body scrolls through [`ScrollView`] so a
//! step taller than its card stays reachable.

pub mod account;
pub mod controller;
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

use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::graphics::Tokens;
use crate::graphics::widgets::containers::slide_transition::SlideTransition;
use crate::graphics::widgets::{AccountKind, AppIcon, ScrollView};
use crate::overlays::account_add::{LoginProgress, MicrosoftView, Service, YggdrasilView};

use iced::alignment::Vertical;
use iced::animation::Easing;
use iced::widget::{Animate, Position, Space, column, container, row, text};
use iced::{Alignment, Border, Color, Element, Length, Padding, Subscription, Task};

use crate::screens::Message as AppMessage;
use crate::shared::Shared;

use pointer_fill::PointerFill;
use setup_storage::{PickStorage, SetupStorage};
use step_swap::StepSwap;

static REOPEN_SENDER: OnceLock<futures::channel::mpsc::UnboundedSender<()>> = OnceLock::new();
static REOPEN_RECEIVER: Mutex<Option<futures::channel::mpsc::UnboundedReceiver<()>>> =
    Mutex::new(None);

fn reopen_sender() -> &'static futures::channel::mpsc::UnboundedSender<()> {
    REOPEN_SENDER.get_or_init(|| {
        let (sender, receiver) = futures::channel::mpsc::unbounded();

        if let Ok(mut slot) = REOPEN_RECEIVER.lock() {
            *slot = Some(receiver);
        }

        sender
    })
}

/// Posts the "return to setup" click, which the subscription picks up as a
/// `Reopen` message.
pub(crate) fn request_reopen() {
    let _ = reopen_sender().unbounded_send(());
}

/// The "return to setup" notice's click: it posts once and the subscription
/// reopens the wizard.
pub fn reopen_subscription() -> Subscription<crate::screens::Message> {
    Subscription::run(|| {
        // Create the channel before taking its receiver: the builder runs at
        // startup, before the first reminder exists, and a receiver created
        // later would never be polled.
        let _ = reopen_sender();
        let receiver = REOPEN_RECEIVER.lock().ok().and_then(|mut slot| slot.take());

        futures::stream::unfold(receiver, |state| async move {
            let mut receiver = state?;
            futures::StreamExt::next(&mut receiver).await?;

            Some((
                crate::screens::Message::Wizard(crate::screens::setup::controller::Message::Reopen),
                Some(receiver),
            ))
        })
    })
}

const HEADER_HEIGHT: f32 = 76.0;
const HEADER_WRAPPER_EXTRA: f32 = 8.0;
const HEADER_INSET: f32 = 100.0;
const BODY_INSET: f32 = 186.0;
#[allow(dead_code)]
const BODY_BOTTOM_RESERVE: f32 = 176.0;
const BODY_TOP_GAP: f32 = 16.0;
const BODY_EXTRA_BOTTOM: f32 = 28.0;
const HEADER_HIDDEN: f32 = 118.0;
const FOOTER_DROP: f32 = 100.0;
const BODY_PADDING_TOP: f32 = 24.0;
const BODY_PADDING_LEFT: f32 = 36.0;
const BODY_RADIUS: f32 = 12.0;
const BODY_ALPHA: f32 = 0.9;
const HEADER_ALPHA: f32 = 0.2;
const HEADER_TEXT_INSET: f32 = 32.0;
const TITLE_SIZE: f32 = 16.0;
const SUBTITLE_SIZE: f32 = 12.0;
const SUBTITLE_TOP: f32 = 36.0;
const HEADER_TEXT_ALPHA: f32 = 0.9;

const CLOSE_SIZE: f32 = 20.0;
const CLOSE_TOP: f32 = 16.0;
const CLOSE_INSET: f32 = 32.0;
const CLOSE_GLYPH_SIZE: f32 = 16.0;

const FOOTER_HEIGHT: f32 = 48.0;
const FOOTER_PADDING: f32 = 16.0;
const FOOTER_BUTTON_HEIGHT: f32 = 40.0;
const FOOTER_OVERHANG: f32 = 8.0;
const FOOTER_BUTTON_GAP: f32 = 32.0;
const FOOTER_BUTTON_WIDTH: f32 = 200.0;
const FOOTER_ALPHA: f32 = 0.6;
fn footer_button_border() -> Border {
    Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: iced::border::Radius::new(8.0),
    }
}
const WASH_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 0x2f as f32 / 255.0);
const WASH_PRESSED: Color = Color::from_rgba(1.0, 1.0, 1.0, 0x6f as f32 / 255.0);
const FOOTER_LABEL_SIZE: f32 = 13.0;
const FOOTER_ICON_SIZE: f32 = 20.0;
const FOOTER_ICON_GAP: f32 = 4.0;

/// The steps the wizard walks, in order. [`Step::Storage`] is dropped from the
/// list once answered, so a reopened wizard does not ask again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Language,
    Storage,
    Palette,
    AddAccount,
    JavaSettings,
    LaunchOptions,
    ImportInstances,
}

/// The half of the 80/16ms step beat that just elapsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beat {
    /// The outgoing step played out.
    Leave,
    /// The arriving step reached its rest.
    Enter,
}

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The footer's Back button.
    Back,
    /// The footer's forward button, which finishes the wizard on the last step.
    Next,
    /// The header's close button, which skips the wizard.
    Close,
    /// One half of the step beat elapsed.
    Beat(Beat),
    /// The language step's tile was clicked.
    Language(String),
    /// A storage row asked for the folder chooser.
    PickStorage(PickStorage),
    /// The palette step toggled "follow system".
    FollowSystem(bool),
    /// The palette step chose a flavour.
    Theme(crate::graphics::theme::Flavor),
    /// A row of the Java step's settings.
    Jvm(crate::overlays::settings::jvm::Message),
    /// A row of the launch-options step's settings.
    Game(crate::overlays::settings::game::Message),
    /// The add-account step's own messages, mapped unchanged.
    AccountAdd(setup_account_add::Message),
    /// The import step asked for an instance on the latest release.
    CreateRelease,
    /// …and on the latest snapshot.
    CreateSnapshot,
}

/// The wizard.
pub struct SetupScreen {
    steps: Vec<Step>,
    /// The step the user asked for, which `swap` follows.
    wanted: usize,
    /// The mounted step and slide state, one beat behind `wanted`.
    swap: StepSwap<Step>,
    /// The language the step marks as selected.
    language: String,
    /// The paths the storage rows print.
    launcher_location: String,
    minecraft_location: String,
    instances_location: String,
    follow_system: bool,
    jvm_auto_install_supported: bool,
    storage_configured: bool,
    /// The import step's state.
    import: ImportState,
    /// The add-account step's projected state.
    account: AccountAddData,
    /// The formatted game launch fields the launch-options step prints.
    launch_width: String,
    launch_height: String,
    max_memory: String,
    /// The Java step's scanned runtimes.
    java_runtimes: Vec<crate::overlays::settings::jvm::JavaRuntime>,
    java_scanning: bool,
    java_scan_error: String,
    /// The four theme previews, decoded once per screen.
    theme_previews: [Option<iced::widget::image::Handle>; 4],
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
            swap: StepSwap::new(Step::Language),
            language: String::new(),
            launcher_location: String::new(),
            minecraft_location: String::new(),
            instances_location: String::new(),
            follow_system: false,
            jvm_auto_install_supported: false,
            storage_configured: false,
            import: ImportState::default(),
            account: AccountAddData::default(),
            launch_width: String::new(),
            launch_height: String::new(),
            max_memory: String::new(),
            java_runtimes: Vec::new(),
            java_scanning: false,
            java_scan_error: String::new(),
            theme_previews: [
                Some(iced::widget::image::Handle::from_bytes(
                    crate::assets::images::THEME_LATTE,
                )),
                Some(iced::widget::image::Handle::from_bytes(
                    crate::assets::images::THEME_FRAPPE,
                )),
                Some(iced::widget::image::Handle::from_bytes(
                    crate::assets::images::THEME_MACCHIATO,
                )),
                Some(iced::widget::image::Handle::from_bytes(
                    crate::assets::images::THEME_MOCHA,
                )),
            ],
        };

        screen.seed(data);
        screen.steps = screen.rebuild_steps();
        screen.swap = StepSwap::new(screen.step());

        screen
    }

    /// Re-seeds what the steps print, keeping the step the user is standing on and
    /// the beat it is in.
    ///
    /// A language tile, a storage chooser and an import button can change while
    /// the wizard is open, so rebuilding the screen for one of them would restart
    /// the current step.
    #[allow(dead_code)] // the wizard's controller calls it
    pub fn set_data(&mut self, data: WizardData) {
        if self.seed(data) {
            // `storage_configured` is whether the storage step is in the list at
            // all, so it is the one value whose change moves the requested step.
            self.steps = self.rebuild_steps();
            self.wanted = self.wanted.min(self.steps.len().saturating_sub(1));
            self.swap = StepSwap::new(self.step());
        }
    }

    /// Starts a fresh visit: the first step, with the data Rust knows filled in.
    pub fn restart(&mut self, data: WizardData) {
        self.seed(data);
        self.steps = self.rebuild_steps();
        self.wanted = 0;
        self.swap = StepSwap::new(self.step());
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
        self.account = data.account;
        self.launch_width = data.launch_width;
        self.launch_height = data.launch_height;
        self.max_memory = data.max_memory;
        self.java_runtimes = data.java_runtimes;
        self.java_scanning = data.java_scanning;
        self.java_scan_error = data.java_scan_error;

        let moved = self.storage_configured != data.storage_configured;
        self.storage_configured = data.storage_configured;

        moved
    }

    /// The initial step, and the list rebuilt whenever the storage configuration
    /// changes.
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

    /// The step the state asks for, clamped to the list.
    fn step_at(&self, index: usize) -> Option<Step> {
        self.steps.get(index).copied()
    }

    /// `wanted` as a step.
    fn step(&self) -> Step {
        self.step_at(self.wanted)
            .or_else(|| self.steps.first().copied())
            .unwrap_or(Step::Language)
    }

    /// What the forward button reads, keyed on the next step because the
    /// optional storage step shifts every index behind it.
    pub fn next_label(&self) -> &'static str {
        if self.wanted == 0 {
            return crate::localization::setup::setup_view::let_s_get_started();
        }

        if self.wanted + 1 >= self.steps.len() {
            return crate::localization::setup::setup_view::finish();
        }

        match self.step_at(self.wanted + 1) {
            Some(Step::Palette) => crate::localization::setup::setup_view::next_color_scheme(),
            Some(Step::AddAccount) => crate::localization::setup::setup_view::next_add_account(),
            Some(Step::JavaSettings) => {
                crate::localization::setup::setup_view::next_java_settings()
            }
            Some(Step::LaunchOptions) => {
                crate::localization::setup::setup_view::next_launch_options()
            }
            Some(Step::ImportInstances) => {
                crate::localization::setup::setup_view::next_import_instances()
            }
            _ => crate::localization::music::music_player_overlay::next(),
        }
    }

    /// The mounted step, for the caller that has to know which one is on screen
    /// (the add-account host's teardown reads it).
    pub fn shown(&self) -> Step {
        self.steps
            .iter()
            .copied()
            .find(|step| *step == self.swap.shown())
            .unwrap_or_else(|| self.step())
    }

    /// Asks for `index` and starts the beat, unless it is already requested.
    fn goto_step(&mut self, index: usize, towards_left: bool) -> Task<Message> {
        if index >= self.steps.len() || index == self.wanted {
            return Task::none();
        }

        self.wanted = index;

        let direction = if towards_left {
            crate::graphics::widgets::containers::slide_transition::Direction::Left
        } else {
            crate::graphics::widgets::containers::slide_transition::Direction::Right
        };

        match self.swap.go(self.step(), direction) {
            Some(duration) => Task::perform(sleep(duration), |()| Message::Beat(Beat::Leave)),
            None => Task::none(),
        }
    }

    pub fn update(&mut self, message: Message, _shared: &mut Shared) -> Task<AppMessage> {
        match message {
            Message::Back => {
                let next = self.wanted.saturating_sub(1);

                self.goto_step(next, false).map(AppMessage::Setup)
            }
            Message::Next if self.wanted + 1 < self.steps.len() => {
                let next = self.wanted + 1;

                self.goto_step(next, true).map(AppMessage::Setup)
            }
            // The last step: committing the storage choice writes the config and
            // the bootstrap file and can restart the process, none of which a
            // screen may do, so the shell routes this press there.
            Message::Next => Task::none(),
            // Closing skips the wizard: Rust keeps its defaults.
            Message::Close => Task::none(),
            Message::Beat(Beat::Leave) => match self.swap.leave_elapsed(self.step()) {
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
            Message::Theme(_) | Message::Jvm(_) | Message::Game(_) => Task::none(),
            Message::CreateRelease | Message::CreateSnapshot => Task::none(),
        }
    }

    /// The step the user asked for, which may still be playing the outgoing
    /// beat before it is mounted.
    pub fn requested(&self) -> Step {
        self.step()
    }

    /// Whether the mounted step is the add-account step.
    pub fn is_add_account_shown(&self) -> bool {
        self.shown() == Step::AddAccount
    }

    /// Whether the wizard is on its first step, where Back skips the wizard.
    pub fn is_first_step(&self) -> bool {
        self.wanted == 0
    }

    /// Whether the forward button is on the last step and therefore finishes the
    /// wizard.
    pub fn is_last_step(&self) -> bool {
        self.wanted + 1 >= self.steps.len()
    }

    pub fn view<'v>(&'v self, shared: &'v Shared) -> Element<'v, AppMessage> {
        let tokens = shared.tokens;
        let shown = self.motion_shown(shared);

        let header = Animate::new(self.header(tokens), if shown { 1.0 } else { 0.0 })
            .translate((0.0, -HEADER_HIDDEN), (0.0, 0.0))
            .enter_duration(Duration::from_millis(330))
            .leave_duration(Duration::from_millis(150))
            .leave_delay(Duration::from_millis(90))
            .easing(Easing::Custom(setup_curve));

        let body = Animate::new(self.body(shared), if shown { 1.0 } else { 0.0 })
            .opacity(0.0, 1.0)
            .scale(0.9, 1.0)
            .enter_duration(Duration::from_millis(330))
            .enter_delay(Duration::from_millis(60))
            .leave_duration(Duration::from_millis(150))
            .leave_delay(Duration::from_millis(30))
            .easing(Easing::Custom(setup_curve));

        let footer = Animate::new(self.footer(tokens), if shown { 1.0 } else { 0.0 })
            .translate((0.0, FOOTER_DROP), (0.0, 0.0))
            .enter_duration(Duration::from_millis(330))
            .enter_delay(Duration::from_millis(90))
            .leave_duration(Duration::from_millis(150))
            .easing(Easing::Custom(setup_curve));

        column![header, body, footer]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Whether the wizard is at rest, or held at its start values while the
    /// swap's first frame plays.
    fn motion_shown(&self, shared: &Shared) -> bool {
        use crate::screens::Screen;
        use crate::screens::TransitionStage;

        if shared.navigation.current == Screen::Setup {
            shared.navigation.stage != TransitionStage::Starting
        } else if shared.navigation.leaving == Some(Screen::Setup) {
            shared.navigation.stage == TransitionStage::Starting
        } else {
            true
        }
    }

    /// The mauve band the screen opens with, and the 8px of `base` under it.
    fn header(&self, tokens: Tokens) -> Element<'_, AppMessage> {
        let muted = with_alpha(tokens.default_text_color, HEADER_TEXT_ALPHA);

        let title = container(
            text(crate::localization::setup::setup_view::first_run_setup())
                .size(TITLE_SIZE)
                .font(tokens.body_font())
                .color(muted)
                .line_height(1.0),
        )
        .height(Length::Fixed(SUBTITLE_TOP - CLOSE_TOP))
        .align_y(Vertical::Top);

        let titles = column![
            title,
            text(
                crate::localization::setup::setup_view::customize_conic_launcher_to_suit_your_preferences()
            )
            .size(SUBTITLE_SIZE)
            .font(tokens.body_font())
            .color(muted)
            .line_height(1.0),
        ]
        .spacing(0.0)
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
                    .align_y(Vertical::Top)
                    .padding(Padding {
                        top: CLOSE_TOP,
                        bottom: 0.0,
                        left: HEADER_TEXT_INSET,
                        right: 0.0,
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
        .clip(true)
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

        let wrapper = container(band)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                bottom: HEADER_WRAPPER_EXTRA,
                left: 0.0,
                right: 0.0,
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

        container(wrapper)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                bottom: 0.0,
                left: HEADER_INSET / 2.0,
                right: HEADER_INSET / 2.0,
            })
            .into()
    }

    /// The step card, inset from the window and placed under the header wrapper.
    fn body<'v>(&'v self, shared: &'v Shared) -> Element<'v, AppMessage> {
        let tokens = shared.tokens;
        let content = self.step_body(shared);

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
        .clip(true)
        .style(move |_| container::Style {
            background: Some(with_alpha(tokens.base, BODY_ALPHA).into()),
            border: Border {
                radius: iced::border::Radius::new(BODY_RADIUS),
                ..Border::default()
            },
            ..container::Style::default()
        });

        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: BODY_TOP_GAP,
                bottom: BODY_EXTRA_BOTTOM,
                left: BODY_INSET / 2.0,
                right: BODY_INSET / 2.0,
            })
            .into()
    }

    /// The seven steps, each wrapped in the slide it plays.
    fn step_body<'v>(&'v self, shared: &'v Shared) -> Element<'v, AppMessage> {
        // The slide plays on the mounted step, not the requested one: an element
        // created and finished in the same frame has nothing to animate from.
        let phase = self.swap.phase();
        let shown = self.shown();
        let slide = SlideTransition::new(self.mounted_step(shared))
            .phase(phase)
            .direction(self.swap.direction())
            .key(step_key(shown));

        slide.into()
    }

    /// The mounted step, drawn.
    fn mounted_step<'v>(&'v self, shared: &'v Shared) -> Element<'v, AppMessage> {
        let tokens = shared.tokens;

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
            Step::Palette => {
                let selected = if self.follow_system {
                    shared.tokens.flavor
                } else {
                    crate::graphics::theme::Flavor::from_name(&shared.config.appearance.theme)
                };

                setup_theme::SetupTheme::new()
                    .follow_system(self.follow_system)
                    .selected_theme(selected)
                    .previews(self.theme_previews.clone())
                    .view(tokens)
                    .map(|message| match message {
                        setup_theme::Message::FollowSystem(follow_system) => {
                            Message::FollowSystem(follow_system)
                        }
                        setup_theme::Message::Theme(theme) => Message::Theme(theme),
                    })
                    .map(AppMessage::Setup)
            }
            Step::AddAccount => {
                let account = &self.account;
                let select_enabled = account.microsoft.view != MicrosoftView::Processing;
                let microsoft = setup_account_add_microsoft::SetupAccountAddMicrosoft::new(
                    account.microsoft.view,
                )
                .progress(account.microsoft.progress)
                .error(&account.microsoft.error)
                .user_code(&account.microsoft.user_code)
                .verification_uri(&account.microsoft.verification_uri)
                .expires_in(account.microsoft.expires_in)
                .copied(account.microsoft.copied)
                .copied_code(account.microsoft.copied_code)
                .auth_code_login_url(&account.microsoft.auth_code_login_url)
                .swap(&account.microsoft.swap);
                let yggdrasil = setup_account_add_yggdrasil::SetupAccountAddYggdrasil::new()
                    .view_state(account.yggdrasil.view)
                    .api_root(&account.yggdrasil.api_root)
                    .username(&account.yggdrasil.username)
                    .password(&account.yggdrasil.password)
                    .error(&account.yggdrasil.error)
                    .server_name(&account.yggdrasil.server_name)
                    .profiles(&account.yggdrasil.profiles)
                    .can_submit(account.yggdrasil.can_submit)
                    .has_selection(account.yggdrasil.has_selection);
                let offline = setup_account_add_offline::SetupAccountAddOffline::new()
                    .username(&account.offline.username)
                    .uuid(&account.offline.uuid)
                    .advanced(account.offline.advanced)
                    .uuid_invalid(account.offline.uuid_invalid)
                    .can_submit(account.offline.can_submit);

                let add = setup_account_add::SetupAccountAdd::new(account.service)
                    .select_enabled(select_enabled)
                    .swap(&account.swap)
                    .microsoft(microsoft)
                    .yggdrasil(yggdrasil)
                    .offline(offline);

                setup_add_account::SetupAddAccount::new(add)
                    .has_account(account.has_account)
                    .name(&account.account_name)
                    .kind(account.account_kind)
                    .avatar(account.account_avatar.clone())
                    .view(tokens)
                    .map(|message| match message {
                        setup_add_account::Message::AccountAdd(message) => {
                            Message::AccountAdd(message)
                        }
                    })
                    .map(AppMessage::Setup)
            }
            Step::JavaSettings => setup_java_settings::SetupJavaSettings::new()
                .auto_install_supported(self.jvm_auto_install_supported)
                .prefer_mojang_java(shared.config.prefer_mojang_java)
                .scanning(self.java_scanning)
                .scan_error(&self.java_scan_error)
                .runtimes(&self.java_runtimes)
                .view(tokens)
                .map(|message| match message {
                    setup_java_settings::Message::Jvm(message) => Message::Jvm(message),
                })
                .map(AppMessage::Setup),
            Step::LaunchOptions => {
                let launch = &shared.config.launch;
                let config = crate::overlays::settings::game::GameConfig {
                    launch_width: &self.launch_width,
                    launch_height: &self.launch_height,
                    launch_fullscreen: launch.fullscreen,
                    quit_after_launch: launch.quit_app_after_launch,
                    auto_memory: launch.auto_memory,
                    max_memory: &self.max_memory,
                    gc: launch.gc,
                    extra_jvm_args: &launch.extra_jvm_args,
                    extra_mc_args: &launch.extra_mc_args,
                    extra_class_paths: &launch.extra_class_paths,
                    before_launch: &launch.execute_before_launch,
                    wrap_command: &launch.wrap_command,
                    after_launch: &launch.execute_after_launch,
                    ignore_invalid_certs: launch.ignore_invalid_minecraft_certificates,
                    ignore_patch_discrepancies: launch.ignore_patch_discrepancies,
                    skip_file_check: launch.skip_check_files,
                };

                setup_launch_options::SetupLaunchOptions::new(config)
                    .view(tokens)
                    .map(|message| match message {
                        setup_launch_options::Message::Game(message) => Message::Game(message),
                    })
                    .map(AppMessage::Setup)
            }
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
        let back = FooterButton::new(tokens, crate::localization::setup::setup_view::back())
            .icon("chevron-back")
            .fill(tokens.blue)
            .width(Some(FOOTER_BUTTON_WIDTH))
            .on_press(Message::Back);

        let next = FooterButton::new(tokens, self.next_label())
            .fill(tokens.mauve)
            .fill_width()
            .on_press(Message::Next);

        let buttons = container(
            row![
                back.view(),
                Space::new().width(Length::Fixed(FOOTER_BUTTON_GAP)),
                next.view()
            ]
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_BUTTON_HEIGHT)),
        )
        .width(Length::Fill)
        .height(Length::Fixed(FOOTER_BUTTON_HEIGHT))
        .padding(Padding {
            top: 0.0,
            bottom: 0.0,
            left: FOOTER_PADDING,
            right: FOOTER_PADDING,
        });

        container(Position::new(buttons, 0.0, -FOOTER_OVERHANG).height(FOOTER_BUTTON_HEIGHT))
            .width(Length::Fill)
            .height(Length::Fixed(FOOTER_HEIGHT))
            .style(move |_| container::Style {
                background: Some(with_alpha(tokens.surface_0, FOOTER_ALPHA).into()),
                ..container::Style::default()
            })
            .into()
    }
}

/// What the import step's two buttons print while the Mojang manifest is
/// fetched and the instance is written.
#[derive(Debug, Clone, Default)]
pub struct ImportState {
    pub creating_release: bool,
    pub creating_snapshot: bool,
    /// Never cleared, so a failed attempt stays red for the rest of the session.
    pub release_error: bool,
    pub snapshot_error: bool,
    /// The version the instance is on, the button's label once it has, or empty.
    pub created_release: String,
    pub created_snapshot: String,
}

/// The add-account step's Microsoft screen.
#[derive(Debug, Clone)]
pub struct MicrosoftData {
    pub view: MicrosoftView,
    pub progress: Option<LoginProgress>,
    pub error: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: i32,
    pub copied: bool,
    pub copied_code: bool,
    pub auth_code_login_url: String,
    /// The state actually mounted, one 80ms beat behind `view`.
    pub swap: StepSwap<MicrosoftView>,
}

impl Default for MicrosoftData {
    fn default() -> Self {
        Self {
            view: MicrosoftView::AuthCode,
            progress: None,
            error: String::new(),
            user_code: String::new(),
            verification_uri: String::new(),
            expires_in: 0,
            copied: false,
            copied_code: false,
            auth_code_login_url: String::new(),
            swap: StepSwap::new(MicrosoftView::AuthCode),
        }
    }
}

/// The add-account step's Yggdrasil screen.
#[derive(Debug, Clone)]
pub struct YggdrasilData {
    pub view: YggdrasilView,
    pub api_root: String,
    pub username: String,
    pub password: String,
    pub error: String,
    pub server_name: String,
    pub can_submit: bool,
    pub has_selection: bool,
    pub profiles: Vec<setup_account_add_yggdrasil::Profile>,
}

impl Default for YggdrasilData {
    fn default() -> Self {
        Self {
            view: YggdrasilView::Form,
            api_root: String::new(),
            username: String::new(),
            password: String::new(),
            error: String::new(),
            server_name: String::new(),
            can_submit: false,
            has_selection: false,
            profiles: Vec::new(),
        }
    }
}

/// The add-account step's offline screen.
#[derive(Debug, Clone)]
pub struct OfflineData {
    pub username: String,
    pub uuid: String,
    pub advanced: bool,
    pub uuid_invalid: bool,
    pub can_submit: bool,
}

impl Default for OfflineData {
    fn default() -> Self {
        Self {
            username: String::new(),
            uuid: ::account::get_uuid_from_username("").to_string(),
            advanced: false,
            uuid_invalid: false,
            can_submit: false,
        }
    }
}

/// The add-account step's whole projection, including the profile card once an
/// account exists.
#[derive(Debug, Clone)]
pub struct AccountAddData {
    pub service: Service,
    /// The mounted service, one 80ms beat behind `service`.
    pub swap: StepSwap<Service>,
    pub microsoft: MicrosoftData,
    pub yggdrasil: YggdrasilData,
    pub offline: OfflineData,
    /// The added card's state.
    pub has_account: bool,
    pub account_name: String,
    pub account_kind: AccountKind,
    pub account_avatar: Option<iced::widget::image::Handle>,
}

impl Default for AccountAddData {
    fn default() -> Self {
        Self {
            service: Service::Microsoft,
            swap: StepSwap::new(Service::Microsoft),
            microsoft: MicrosoftData::default(),
            yggdrasil: YggdrasilData::default(),
            offline: OfflineData::default(),
            has_account: false,
            account_name: String::new(),
            account_kind: AccountKind::default(),
            account_avatar: None,
        }
    }
}

/// What the wizard prints, so a reopened wizard shows the answers already given.
#[derive(Debug, Clone, Default)]
pub struct WizardData {
    pub language: String,
    pub launcher_location: String,
    pub minecraft_location: String,
    pub instances_location: String,
    pub follow_system: bool,
    /// A platform fact: x86-64 or arm64 on Windows and macOS, x86-64 only on
    /// Linux.
    pub jvm_auto_install_supported: bool,
    /// A `locations.toml` marked `initialized`.
    pub storage_configured: bool,
    pub import: ImportState,
    pub account: AccountAddData,
    /// The launch-options step's formatted numeric fields.
    pub launch_width: String,
    pub launch_height: String,
    pub max_memory: String,
    pub java_runtimes: Vec<crate::overlays::settings::jvm::JavaRuntime>,
    pub java_scanning: bool,
    pub java_scan_error: String,
}

/// A stable identity for each step, so the slide resets when the mounted step
/// changes rather than carrying the outgoing step's offset into the incoming one.
const fn step_key(step: Step) -> u64 {
    match step {
        Step::Language => 1,
        Step::Storage => 2,
        Step::Palette => 3,
        Step::AddAccount => 4,
        Step::JavaSettings => 5,
        Step::LaunchOptions => 6,
        Step::ImportInstances => 7,
    }
}

/// The footer button: a coloured bar with an optional back chevron and an
/// inverse-coloured label.
struct FooterButton<'a> {
    tokens: Tokens,
    text: &'a str,
    icon: Option<&'a str>,
    fill: Color,
    width: Option<f32>,
    stretch: bool,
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
            stretch: false,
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

    fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    fn fill_width(mut self) -> Self {
        self.stretch = true;
        self.width = None;
        self
    }

    fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(AppMessage::Setup(message));
        self
    }

    fn view(self) -> Element<'a, AppMessage> {
        let label = self.tokens.text_inverse;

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
            if self.stretch {
                Length::Fill
            } else {
                Length::Fixed(self.width.unwrap_or(FOOTER_BUTTON_WIDTH))
            },
            FOOTER_BUTTON_HEIGHT,
        )
        .rest(self.fill)
        .hover(self.fill)
        .press(self.fill)
        .wash(WASH_HOVER, WASH_PRESSED)
        .border(footer_button_border());

        if let Some(message) = self.on_press {
            button = button.on_press(message);
        }

        Element::new(button)
    }
}

fn setup_curve(x: f32) -> f32 {
    iced::animation::cubic_bezier(0.215, 0.61, 0.355, 1.0, x)
}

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
    use crate::shared::Shared;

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
    fn a_reopened_wizard_starts_again_at_the_first_step() {
        let mut step = screen(WizardData {
            storage_configured: true,
            ..WizardData::default()
        });
        step.wanted = step.steps.len() - 1;

        step.restart(WizardData {
            storage_configured: true,
            ..WizardData::default()
        });

        assert_eq!(step.requested(), Step::Language);
        assert_eq!(step.shown(), Step::Language);
    }

    #[test]
    fn moving_onto_the_last_step_only_requests_it() {
        let mut shared = Shared::new(config::Config::default());
        let mut step = screen(WizardData {
            storage_configured: true,
            ..WizardData::default()
        });
        step.wanted = step.steps.len() - 2;
        step.swap = super::step_swap::StepSwap::new(Step::LaunchOptions);

        let _ = step.update(super::Message::Next, &mut shared);

        assert_eq!(step.shown(), Step::LaunchOptions);
        assert_eq!(step.requested(), Step::ImportInstances);
        assert!(step.is_last_step());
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
