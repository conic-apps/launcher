// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The instance list's right-click menu, opened
//! where the card was right-clicked.
//!
//! Mounted at the app root, because the list's viewport clips its rows and the
//! menu has to open over the summary and the scrollbar. Every item acts on
//! [`InstanceMenuOverlay::target`], so opening the menu never changes the
//! selection; only "Instance settings" switches to it first, which is the
//! caller's: this reports [`Message::InstanceSettings`] and the caller selects
//! the instance and opens the overlay.
//!
//! What iced cannot express here:
//!
//! * The 200ms reveal — a clipped viewport growing from the anchor with the panel
//!   kept at its final size behind it, faded by `panel-opacity` — is
//!   [`crate::graphics::widgets::Reveal`], which clips the band as it grows and
//!   fades what is in it as one picture. The caller keeps the layer mounted for
//!   the closing half, since iced unmounts an element the moment its layer stops
//!   asking for it.
//! * `MenuRow`'s hover and press fills (`surface-0` / `surface-1`). A ported
//!   `container` does not track the pointer, so a row reports its press and keeps
//!   its resting fill.
//! * The dismiss area's `scroll-event => accept`, which keeps a wheel over the
//!   dim from scrolling the screen below. iced's `mouse_area` reports no wheel.

use iced::widget::{Space, column, container, mouse_area, opaque, row, text};
use iced::{
    Background, Border, Color, Element, Length, Padding, Pixels, Shadow, Vector, alignment,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::AppIcon;
use crate::graphics::widgets::Reveal;

/// `menu-width: 224px`.
const MENU_WIDTH: f32 = 224.0;

/// The rows box: `padding: 6px; spacing: 2px`.
const ROWS_PADDING: f32 = 6.0;
const ROWS_SPACING: f32 = 2.0;

/// `MenuRow`'s `height: 30px`, its 10px padding and its 10px gap, the 16px glyph
/// and the 13px label.
const ROW_HEIGHT: f32 = 30.0;
const ROW_PADDING: f32 = 10.0;
const ROW_SPACING: f32 = 10.0;
const ICON_SIZE: f32 = 16.0;
const LABEL_SIZE: f32 = 13.0;

/// The separator before the red item: `height: 1px`.
const SEPARATOR_HEIGHT: f32 = 1.0;

/// `panel.border-width: 1px`.
const BORDER_WIDTH: f32 = 1.0;

/// `drop-shadow-color: #4500611d`, `drop-shadow-blur: 10px`.
const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 69.0 / 255.0);
const SHADOW_BLUR: f32 = 10.0;

/// The window edge the menu keeps clear before it flips.
const EDGE: f32 = 16.0;
/// The gap the panel keeps from the window's own edge.
const WINDOW_MARGIN: f32 = 8.0;

/// `transparentize(0.1)` on a row's label.
const LABEL_ALPHA: f32 = 0.9;

fn launch() -> &'static str {
    crate::i18n::command_palette::command_text::launch()
}
fn stop() -> &'static str {
    crate::i18n::game::instance_summary::stop()
}
fn download() -> &'static str {
    crate::i18n::game::detail_pill::download()
}
fn cancel() -> &'static str {
    crate::i18n::account::account_add_microsoft::cancel()
}

fn instance_settings() -> &'static str {
    crate::i18n::instance_settings::instance_settings::instance_settings()
}
fn add_to_favorites() -> &'static str {
    crate::i18n::game::detail_body::add_to_favorites()
}
fn remove_from_favorites() -> &'static str {
    crate::i18n::game::detail_body::remove_from_favorites()
}
fn open_folder() -> &'static str {
    crate::i18n::game::instance_summary::open_instance_folder()
}
fn repair() -> &'static str {
    crate::i18n::instance_settings::instance_settings::repair_install()
}
fn delete() -> &'static str {
    crate::i18n::instance_settings::instance_settings::delete_instance()
}

/// What the instance is doing, which decides the primary row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryKind {
    /// `InstanceMenu.task != "idle"`.
    Cancel,
    /// `InstanceMenu.running`.
    Stop,
    /// `InstanceMenu.installed`.
    Launch,
    /// Neither installed nor running.
    Download,
}

impl PrimaryKind {
    const fn icon(self) -> &'static str {
        match self {
            Self::Cancel | Self::Stop => "xmark",
            Self::Download => "download",
            Self::Launch => "play",
        }
    }
}

/// The instance's right-click menu.
#[derive(Debug, Clone, PartialEq)]
pub struct InstanceMenuOverlay {
    target: String,
    task: String,
    running: bool,
    installed: bool,
    starred: bool,
    visible: bool,
    anchor_x: f32,
    anchor_y: f32,
    window_width: f32,
    window_height: f32,
    launch_label: String,
    stop_label: String,
    download_label: String,
    cancel_label: String,
    settings_label: String,
    add_favorite_label: String,
    remove_favorite_label: String,
    open_folder_label: String,
    repair_label: String,
    delete_label: String,
}

impl InstanceMenuOverlay {
    /// The defaults: idle, not running, not installed, not starred,
    /// closed at the origin, with the source labels.
    pub fn new() -> Self {
        Self {
            target: String::new(),
            task: "idle".to_owned(),
            running: false,
            installed: false,
            starred: false,
            visible: false,
            anchor_x: 0.0,
            anchor_y: 0.0,
            window_width: 0.0,
            window_height: 0.0,
            launch_label: launch().to_owned(),
            stop_label: stop().to_owned(),
            download_label: download().to_owned(),
            cancel_label: cancel().to_owned(),
            settings_label: instance_settings().to_owned(),
            add_favorite_label: add_to_favorites().to_owned(),
            remove_favorite_label: remove_from_favorites().to_owned(),
            open_folder_label: open_folder().to_owned(),
            repair_label: repair().to_owned(),
            delete_label: delete().to_owned(),
        }
    }

    /// `InstanceMenu.target`: the instance every item acts on.
    pub fn target(mut self, target: impl Into<String>) -> Self {
        self.target = target.into();
        self
    }

    /// `InstanceMenu.task`: `"idle"` unless a task is running.
    pub fn task(mut self, task: impl Into<String>) -> Self {
        self.task = task.into();
        self
    }

    /// `InstanceMenu.running`.
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// `InstanceMenu.installed`.
    pub fn installed(mut self, installed: bool) -> Self {
        self.installed = installed;
        self
    }

    /// `InstanceMenu.starred`, which names the favourites row.
    pub fn starred(mut self, starred: bool) -> Self {
        self.starred = starred;
        self
    }

    /// `InstanceMenu.visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `InstanceMenu.anchor-x` and `anchor-y`: where the card was right-clicked.
    pub fn anchor(mut self, x: f32, y: f32) -> Self {
        self.anchor_x = x;
        self.anchor_y = y;
        self
    }

    /// The window the menu is placed in.
    pub fn window(mut self, width: f32, height: f32) -> Self {
        self.window_width = width;
        self.window_height = height;
        self
    }

    /// `primary-text` for a installing or updating instance.
    pub fn launch_label(mut self, label: impl Into<String>) -> Self {
        self.launch_label = label.into();
        self
    }

    /// `primary-text` while the game runs.
    pub fn stop_label(mut self, label: impl Into<String>) -> Self {
        self.stop_label = label.into();
        self
    }

    /// `primary-text` for an instance that is not installed yet.
    pub fn download_label(mut self, label: impl Into<String>) -> Self {
        self.download_label = label.into();
        self
    }

    /// `primary-text` while a task runs.
    pub fn cancel_label(mut self, label: impl Into<String>) -> Self {
        self.cancel_label = label.into();
        self
    }

    /// The "Instance settings" row.
    pub fn settings_label(mut self, label: impl Into<String>) -> Self {
        self.settings_label = label.into();
        self
    }

    /// The favourites row while the instance is starred.
    pub fn remove_favorite_label(mut self, label: impl Into<String>) -> Self {
        self.remove_favorite_label = label.into();
        self
    }

    /// The favourites row while it is not.
    pub fn add_favorite_label(mut self, label: impl Into<String>) -> Self {
        self.add_favorite_label = label.into();
        self
    }

    /// The "Open instance folder" row.
    pub fn open_folder_label(mut self, label: impl Into<String>) -> Self {
        self.open_folder_label = label.into();
        self
    }

    /// The "Repair install" row.
    pub fn repair_label(mut self, label: impl Into<String>) -> Self {
        self.repair_label = label.into();
        self
    }

    /// The red "Delete instance" row.
    pub fn delete_label(mut self, label: impl Into<String>) -> Self {
        self.delete_label = label.into();
        self
    }

    /// `primary-kind`.
    pub fn primary_kind(&self) -> PrimaryKind {
        if self.task != "idle" {
            PrimaryKind::Cancel
        } else if self.running {
            PrimaryKind::Stop
        } else if self.installed {
            PrimaryKind::Launch
        } else {
            PrimaryKind::Download
        }
    }

    /// `primary-text`.
    pub fn primary_text(&self) -> &str {
        match self.primary_kind() {
            PrimaryKind::Cancel => &self.cancel_label,
            PrimaryKind::Stop => &self.stop_label,
            PrimaryKind::Download => &self.download_label,
            PrimaryKind::Launch => &self.launch_label,
        }
    }

    /// `natural-height`: six 30px rows, the 1px separator and the padding and
    /// gaps around them.
    pub fn natural_height(&self) -> f32 {
        ROWS_PADDING * 2.0
            + ROW_HEIGHT * 6.0
            + ROWS_SPACING * 6.0
            + SEPARATOR_HEIGHT
            + BORDER_WIDTH * 2.0
    }

    /// `flip-x`: the menu would break the window's 16px edge, so it grows left of
    /// the pointer.
    pub fn flip_x(&self) -> bool {
        self.anchor_x + MENU_WIDTH + EDGE > self.window_width
    }

    /// `flip-y`: the same upwards.
    pub fn flip_y(&self) -> bool {
        self.anchor_y + self.natural_height() + EDGE > self.window_height
    }

    /// `panel-x`: the horizontal placement, clamped to keep an 8px margin.
    pub fn panel_x(&self) -> f32 {
        let x = if self.flip_x() {
            self.anchor_x - MENU_WIDTH
        } else {
            self.anchor_x
        };
        clamp(
            x,
            WINDOW_MARGIN,
            (self.window_width - MENU_WIDTH - WINDOW_MARGIN).max(WINDOW_MARGIN),
        )
    }

    /// `panel-y`.
    pub fn panel_y(&self) -> f32 {
        let y = if self.flip_y() {
            self.anchor_y - self.natural_height()
        } else {
            self.anchor_y
        };
        clamp(
            y,
            WINDOW_MARGIN,
            (self.window_height - self.natural_height() - WINDOW_MARGIN).max(WINDOW_MARGIN),
        )
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let primary_ink = match self.primary_kind() {
            PrimaryKind::Download => tokens.blue,
            PrimaryKind::Cancel | PrimaryKind::Stop => tokens.mauve,
            PrimaryKind::Launch => tokens.green,
        };

        let favourite_label = if self.starred {
            self.remove_favorite_label.as_str()
        } else {
            self.add_favorite_label.as_str()
        };
        let favourite_icon = if self.starred { "star" } else { "star-outline" };

        let border = tokens.controllers_border;
        let separator: Element<'static, Message> = container(Space::new().width(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fixed(SEPARATOR_HEIGHT))
            .style(move |_: &iced::Theme| container::Style {
                background: Some(Background::Color(border)),
                ..container::Style::default()
            })
            .into();

        let primary_text = self.primary_text().to_owned();
        let settings_label = self.settings_label.clone();
        let favourite_label = favourite_label.to_owned();
        let open_folder_label = self.open_folder_label.clone();
        let repair_label = self.repair_label.clone();
        let delete_label = self.delete_label.clone();

        let rows = column![
            menu_row(
                tokens,
                self.primary_kind().icon().to_owned(),
                primary_text,
                primary_ink,
                Message::Primary,
            ),
            menu_row(
                tokens,
                "settings".to_owned(),
                settings_label,
                default_ink(tokens),
                Message::InstanceSettings,
            ),
            menu_row(
                tokens,
                favourite_icon.to_owned(),
                favourite_label,
                default_ink(tokens),
                Message::ToggleStarred,
            ),
            menu_row(
                tokens,
                "folder-outline".to_owned(),
                open_folder_label,
                default_ink(tokens),
                Message::OpenFolder,
            ),
            menu_row(
                tokens,
                "build".to_owned(),
                repair_label,
                default_ink(tokens),
                Message::RepairInstall,
            ),
            separator,
            menu_row(
                tokens,
                "trash".to_owned(),
                delete_label,
                tokens.red,
                Message::DeleteInstance,
            ),
        ]
        .spacing(ROWS_SPACING)
        .padding(ROWS_PADDING);

        let panel = container(rows)
            .width(Length::Fixed(MENU_WIDTH))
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

        // The clipped viewport growing from the anchor: `panel` stays at its final
        // size behind it and the band is pinned to the bottom edge when the panel
        // grew upwards.
        let panel: Element<'static, Message> = panel.into();
        // The shadow follows the revealed band, cast from its own box rather than
        // from inside the clipped viewport.
        let revealed: Element<'static, Message> = opaque(
            Reveal::new(panel, self.visible)
                .flip_y(self.flip_y())
                .shadow(
                    Shadow {
                        color: SHADOW,
                        offset: Vector::ZERO,
                        blur_radius: SHADOW_BLUR,
                    },
                    tokens.dialog_border_radius,
                ),
        );

        // Any press outside the panel dismisses it; the press itself is swallowed
        // so it does not reach the screen below.
        let dismiss = mouse_area(
            container(revealed)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(alignment::Horizontal::Left)
                .align_y(alignment::Vertical::Top)
                .padding(Padding {
                    top: self.panel_y(),
                    right: 0.0,
                    bottom: 0.0,
                    left: self.panel_x(),
                }),
        )
        .on_press(Message::Close);

        opaque(container(dismiss).width(Length::Fill).height(Length::Fill))
    }
}

impl Default for InstanceMenuOverlay {
    fn default() -> Self {
        Self::new()
    }
}

/// `InstanceMenuOverlay`'s callbacks, the `InstanceMenu.close()` every row runs
/// included as [`Message::Close`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// The primary row: cancel, stop, download or launch, by [`PrimaryKind`].
    Primary,
    /// The settings row: the instance is selected and its settings opened.
    InstanceSettings,
    /// The favourites row.
    ToggleStarred,
    /// The instance's own directory is opened.
    OpenFolder,
    /// The install is checked and repaired.
    RepairInstall,
    /// The delete prompt is raised.
    DeleteInstance,
    /// A press outside the panel.
    Close,
}

fn default_ink(tokens: Tokens) -> Color {
    fade(tokens.default_text_color, LABEL_ALPHA)
}

fn menu_row(
    tokens: Tokens,
    icon: String,
    label: String,
    ink: Color,
    message: Message,
) -> Element<'static, Message> {
    let radius = tokens.controllers_border_radius;

    let content = row![
        AppIcon::new(tokens, icon).size(ICON_SIZE).color(ink),
        text(label)
            .size(Pixels(LABEL_SIZE))
            .font(tokens.body_font())
            .color(ink)
            .width(Length::Fill),
    ]
    .spacing(ROW_SPACING)
    .padding(Padding {
        top: 0.0,
        right: ROW_PADDING,
        bottom: 0.0,
        left: ROW_PADDING,
    })
    .height(Length::Fixed(ROW_HEIGHT))
    .align_y(alignment::Vertical::Center);

    mouse_area(
        container(content)
            .width(Length::Fill)
            .height(Length::Fixed(ROW_HEIGHT))
            .style(move |_| container::Style {
                border: Border {
                    radius: radius.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
    )
    .on_press(message)
    .into()
}

fn clamp(value: f32, min: f32, max: f32) -> f32 {
    value.max(min).min(max)
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::screens::Message as ScreenMessage;
use crate::screens::Screens;
use crate::shell::Message as ShellMessage;
use iced::Task;

use crate::screens::game::controller::open_instance_folder;

impl Overlays {
    /// The instance list's context menu.
    ///
    /// Every row is a press the game screen already names — the summary's pill,
    /// the drawer, the star, the folder, the repair and the delete dialog — so this
    /// is a translation, not new behaviour.
    /// Closes the menu over the 200ms its reveal takes to shrink back.
    pub(crate) fn close_instance_menu(
        &mut self,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.instance_menu.begin_close();

        Task::perform(
            async {
                std::thread::sleep(std::time::Duration::from_millis(220));
            },
            |()| ShellMessage::Overlays(OverlayMessage::InstanceMenuSettled),
        )
    }

    pub(crate) fn instance_menu_message(
        &mut self,
        message: crate::overlays::instance_menu::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::instance_menu::Message as Menu;

        // Every item acts on the card the menu was raised over: a right-click
        // does not select it, so the current instance is only the fallback.
        let key = self
            .instance_menu
            .key
            .clone()
            .or_else(|| cx.screens.game_binding.list.current_id().map(str::to_owned));

        match message {
            Menu::Close => self.close_instance_menu(cx),
            Menu::Primary => {
                let task = match key {
                    Some(key) => self.menu_primary(&key, cx),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(cx), task])
            }
            // `Instance settings` is the one item that switches the selection: the
            // drawer edits the game screen's current instance.
            Menu::InstanceSettings => {
                let task = match key {
                    Some(key) => {
                        cx.screens.game_binding.list.select(&key);

                        Task::batch([
                            cx.screens.refresh_quick_join(),
                            cx.screens.push_background_instance(),
                            crate::overlays::instance_settings::controller::InstanceSettings::open(
                                &key,
                            )
                            .map(|inner| {
                                ShellMessage::Overlays(OverlayMessage::InstanceSettings(inner))
                            }),
                        ])
                    }
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(cx), task])
            }
            Menu::ToggleStarred => {
                let task = match key {
                    Some(key) => self.toggle_starred(&key, cx),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(cx), task])
            }
            Menu::OpenFolder => {
                if let Some(key) = &key {
                    open_instance_folder(key);
                }

                self.close_instance_menu(cx)
            }
            Menu::RepairInstall => {
                log::debug!(target: "app", "the menu asked to repair the install");

                self.close_instance_menu(cx)
            }
            Menu::DeleteInstance => {
                let task = match key {
                    Some(id) => Task::perform(
                        async move { instance::get_instance_by_id(&id).await },
                        |instance| {
                            ShellMessage::Overlays(OverlayMessage::OpenDeleteInstance(
                                instance.map(Box::new),
                            ))
                        },
                    ),
                    None => Task::none(),
                };

                Task::batch([self.close_instance_menu(cx), task])
            }
        }
    }

    /// The instance menu's first row, which follows the state the menu named:
    /// stop asks first, download and launch are the same flow, and cancel drops a
    /// running task.
    pub(crate) fn menu_primary(
        &mut self,
        key: &str,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let Some(instance) = cx
            .screens
            .game_binding
            .list
            .instances()
            .iter()
            .find(|instance| instance.id == key)
            .cloned()
        else {
            return Task::none();
        };

        if cx
            .shared
            .sessions
            .running
            .iter()
            .any(|s| s.id == instance.id)
        {
            self.dialogs.raise_stop_game(&mut *cx.shared, &instance.id);

            return Task::none();
        }

        if let Some(task) = cx
            .services
            .centre
            .active_on(shared::task::TaskKind::GameInstall, &instance.id)
        {
            return self.cancel_task(task.id, cx);
        }

        if !instance.installed {
            return self.start_install(instance, cx);
        }

        Task::done(ShellMessage::Screens(ScreenMessage::LaunchFlow(
            crate::screens::launch::controller::Message::Request(instance.id),
        )))
    }

    /// `toggle-starred` on one instance: the "starred" group is the marker, so
    /// the write is the group list and the listing is re-read after it.
    pub(crate) fn toggle_starred(
        &mut self,
        key: &str,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let Some(instance) = cx
            .screens
            .game_binding
            .list
            .instances()
            .iter()
            .find(|instance| instance.id == key)
            .cloned()
        else {
            return Task::none();
        };

        let mut config = instance.config.clone();
        let mut groups = config.group.clone().unwrap_or_default();
        if instance.is_starred() {
            groups.retain(|group| group != "starred");
        } else {
            groups.push("starred".to_owned());
        }
        config.group = Some(groups);
        let id = instance.id;
        let sort = cx.screens.game_binding.list.sort();

        Task::perform(
            async move {
                if let Err(error) = instance::update_instance(config, &id).await {
                    log::error!(target: "app", "failed to update instance: {error}");
                    return Vec::new();
                }

                instance::list_instances(sort).await.unwrap_or_default()
            },
            |instances| {
                ShellMessage::Screens(ScreenMessage::Instances(std::sync::Arc::new(instances)))
            },
        )
    }

    pub(crate) fn instance_menu_settled(
        &mut self,
        _cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        self.instance_menu.settled();

        Task::none()
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{InstanceMenuOverlay, Message, PrimaryKind};
    use crate::graphics::Tokens;

    #[test]
    fn the_primary_row_follows_the_task_then_the_game_then_the_install() {
        let idle = InstanceMenuOverlay::new().installed(true);
        assert_eq!(idle.primary_kind(), PrimaryKind::Launch);
        assert_eq!(idle.primary_text(), "Launch");

        let running = InstanceMenuOverlay::new().installed(true).running(true);
        assert_eq!(running.primary_kind(), PrimaryKind::Stop);

        let downloading = InstanceMenuOverlay::new();
        assert_eq!(downloading.primary_kind(), PrimaryKind::Download);

        let busy = InstanceMenuOverlay::new().installed(true).task("install");
        assert_eq!(busy.primary_kind(), PrimaryKind::Cancel);
    }

    #[test]
    fn the_menu_flips_left_and_up_at_the_windows_edge_and_stays_inside_it() {
        let inside = InstanceMenuOverlay::new()
            .anchor(100.0, 100.0)
            .window(1_000.0, 800.0);
        assert!(!inside.flip_x());
        assert_eq!(inside.panel_x(), 100.0);
        assert_eq!(inside.panel_y(), 100.0);

        let corner = InstanceMenuOverlay::new()
            .anchor(900.0, 700.0)
            .window(1_000.0, 800.0);
        assert!(corner.flip_x());
        assert!(corner.flip_y());
        assert_eq!(corner.panel_x(), 900.0 - 224.0);
        assert_eq!(corner.panel_y(), 700.0 - corner.natural_height());
    }

    #[test]
    fn the_menu_covers_the_window_it_is_placed_in() {
        let menu = InstanceMenuOverlay::new();
        let view: Element<'_, Message, Theme> = menu.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
        assert_eq!(view.as_widget().size_hint().height, Length::Fill);
    }

    #[test]
    fn the_natural_height_covers_six_rows_a_separator_and_the_border() {
        let menu = InstanceMenuOverlay::new();
        assert_eq!(
            menu.natural_height(),
            6.0 * 30.0 + 6.0 * 2.0 + 1.0 + 12.0 + 2.0
        );
    }
}
