// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `dialogs/instance-import.slint`: the confirmation before an instance is
//! imported.
//!
//! The panel opens as soon as the source is read, so the name can be set while
//! the file list resolves; a list that failed to resolve is shown instead, and
//! confirming then means "import anyway".
//!
//! The `.slint` sizes the panel to the three states — 400px failed, 500px with
//! files, 340px otherwise — and the port passes that height to [`Dialog`], which
//! is where the eased resize is a gap.
//!
//! The API's own `error-message` is bounded to four lines with `overflow: elide`.
//! iced has no ellipsis, so the port keeps the four-line box and lets the text be
//! clipped there.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{Space, column, container, row, text};
use iced::{Background, Border, Color, Element, Length, alignment};

use super::Dialog;
use crate::iced_frontend::graphics::components::{AppIcon, Button, Input, Loading, ScrollView};
use crate::iced_frontend::graphics::theme::Tokens;

/// `dialog-width: 520px`.
const WIDTH: f32 = 520.0;
/// The three `dialog-height`s: no files, a file list, a failed read.
const HEIGHT_EMPTY: f32 = 340.0;
const HEIGHT_FILES: f32 = 500.0;
const HEIGHT_FAILED: f32 = 400.0;

/// The root `VerticalLayout`: `padding: 8px; spacing: 12px`.
const PADDING: f32 = 8.0;
const SPACING: f32 = 12.0;

/// The header row.
const HEADER_HEIGHT: f32 = 50.0;
const HEADER_SPACING: f32 = 16.0;
const ICON_SIZE: f32 = 50.0;
const TITLE_SPACING: f32 = 4.0;
const TITLE_SIZE: f32 = 17.0;
const SUBTITLE_SIZE: f32 = 13.0;

/// The file list's box: `surface-0`, a 6px radius, 8px of padding and a 4px gap
/// between two names.
const LIST_RADIUS: f32 = 6.0;
const LIST_PADDING: f32 = 8.0;
const LIST_SPACING: f32 = 4.0;

/// The state blocks' `spacing` and their three text sizes.
const BLOCK_SPACING: f32 = 6.0;
const BLOCK_TITLE_SIZE: f32 = 13.0;
const BLOCK_DETAIL_SIZE: f32 = 12.0;
const BLOCK_MESSAGE_SIZE: f32 = 11.0;

/// The gap between the two equally stretched buttons.
const BUTTON_GAP: f32 = 8.0;
const BUTTON_RADIUS: f32 = 4.0;

/// The checking row.
const CHECKING_SPACING: f32 = 8.0;
const CHECKING_SPINNER: f32 = 16.0;

/// `transparentize`d labels: the `.slint` writes `transparentize(t)`, which is
/// this alpha.
const LABEL: f32 = 0.9;
const MUTED: f32 = 0.65;
const FAINT: f32 = 0.75;
const DETAIL: f32 = 0.5;

/// This dialog's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `instance-name`, with the name the field now holds.
    InstanceName(String),
    /// `cancel()`.
    Cancel,
    /// `retry()`.
    Retry,
    /// `confirm()`.
    Confirm,
}

/// "Import this instance".
pub struct InstanceImportDialog<'a> {
    visible: bool,
    importing_instance: bool,
    import_title: &'a str,
    install_title: &'a str,
    source_name: &'a str,
    minecraft_version: &'a str,
    has_loader: bool,
    loader_type: &'a str,
    loader_version: &'a str,
    instance_name_label: &'a str,
    instance_name: &'a str,
    checking: bool,
    checking_text: &'a str,
    failed: bool,
    error_title: &'a str,
    error_detail: &'a str,
    error_message: &'a str,
    files: &'a [String],
    warning_title: &'a str,
    warning_detail: &'a str,
    cancel_text: &'a str,
    retry_text: &'a str,
    import_anyway_text: &'a str,
    import_text: &'a str,
    install_anyway_text: &'a str,
    install_text: &'a str,
}

impl<'a> InstanceImportDialog<'a> {
    /// Every property empty, with nothing resolved yet.
    pub fn new() -> Self {
        Self {
            visible: false,
            importing_instance: false,
            import_title: "",
            install_title: "",
            source_name: "",
            minecraft_version: "",
            has_loader: false,
            loader_type: "",
            loader_version: "",
            instance_name_label: "",
            instance_name: "",
            checking: false,
            checking_text: "",
            failed: false,
            error_title: "",
            error_detail: "",
            error_message: "",
            files: &[],
            warning_title: "",
            warning_detail: "",
            cancel_text: "",
            retry_text: "",
            import_anyway_text: "",
            import_text: "",
            install_anyway_text: "",
            install_text: "",
        }
    }

    /// `InstanceImportState.visible`.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// `importing-instance`: whether the source is imported or installed.
    pub fn importing_instance(mut self, importing: bool) -> Self {
        self.importing_instance = importing;
        self
    }

    /// `import-title`.
    pub fn import_title(mut self, title: &'a str) -> Self {
        self.import_title = title;
        self
    }

    /// `install-title`.
    pub fn install_title(mut self, title: &'a str) -> Self {
        self.install_title = title;
        self
    }

    /// `source-name`.
    pub fn source_name(mut self, name: &'a str) -> Self {
        self.source_name = name;
        self
    }

    /// `minecraft-version`.
    pub fn minecraft_version(mut self, version: &'a str) -> Self {
        self.minecraft_version = version;
        self
    }

    /// `has-loader`: whether the second version label is drawn.
    pub fn has_loader(mut self, has_loader: bool) -> Self {
        self.has_loader = has_loader;
        self
    }

    /// `loader-type`.
    pub fn loader_type(mut self, loader_type: &'a str) -> Self {
        self.loader_type = loader_type;
        self
    }

    /// `loader-version`.
    pub fn loader_version(mut self, version: &'a str) -> Self {
        self.loader_version = version;
        self
    }

    /// `instance-name-label`.
    pub fn instance_name_label(mut self, label: &'a str) -> Self {
        self.instance_name_label = label;
        self
    }

    /// `instance-name`.
    pub fn instance_name(mut self, name: &'a str) -> Self {
        self.instance_name = name;
        self
    }

    /// `checking`: the read is still resolving.
    pub fn checking(mut self, checking: bool) -> Self {
        self.checking = checking;
        self
    }

    /// `checking-text`.
    pub fn checking_text(mut self, checking_text: &'a str) -> Self {
        self.checking_text = checking_text;
        self
    }

    /// `failed`: the source could not be read.
    pub fn failed(mut self, failed: bool) -> Self {
        self.failed = failed;
        self
    }

    /// `error-title`.
    pub fn error_title(mut self, title: &'a str) -> Self {
        self.error_title = title;
        self
    }

    /// `error-detail`.
    pub fn error_detail(mut self, detail: &'a str) -> Self {
        self.error_detail = detail;
        self
    }

    /// `error-message`: the API's own words, bounded to four lines.
    pub fn error_message(mut self, message: &'a str) -> Self {
        self.error_message = message;
        self
    }

    /// `files`: the paths that could not be resolved.
    pub fn files(mut self, files: &'a [String]) -> Self {
        self.files = files;
        self
    }

    /// `warning-title`.
    pub fn warning_title(mut self, title: &'a str) -> Self {
        self.warning_title = title;
        self
    }

    /// `warning-detail`.
    pub fn warning_detail(mut self, detail: &'a str) -> Self {
        self.warning_detail = detail;
        self
    }

    /// `cancel-text`.
    pub fn cancel_text(mut self, text: &'a str) -> Self {
        self.cancel_text = text;
        self
    }

    /// `retry-text`.
    pub fn retry_text(mut self, text: &'a str) -> Self {
        self.retry_text = text;
        self
    }

    /// `import-anyway-text`, for an import whose files did not resolve.
    pub fn import_anyway_text(mut self, text: &'a str) -> Self {
        self.import_anyway_text = text;
        self
    }

    /// `import-text`.
    pub fn import_text(mut self, text: &'a str) -> Self {
        self.import_text = text;
        self
    }

    /// `install-anyway-text`, for an install whose files did not resolve.
    pub fn install_anyway_text(mut self, text: &'a str) -> Self {
        self.install_anyway_text = text;
        self
    }

    /// `install-text`.
    pub fn install_text(mut self, text: &'a str) -> Self {
        self.install_text = text;
        self
    }

    /// `dialog-height`, per the `.slint`'s three states.
    fn height(&self) -> f32 {
        if self.failed {
            HEIGHT_FAILED
        } else if self.files.is_empty() {
            HEIGHT_EMPTY
        } else {
            HEIGHT_FILES
        }
    }

    /// The confirm button's label: "import"/"install", "anyway" when files did
    /// not resolve.
    fn confirm_text(&self) -> &'a str {
        let anyway = !self.files.is_empty();

        match (self.importing_instance, anyway) {
            (true, true) => self.import_anyway_text,
            (true, false) => self.import_text,
            (false, true) => self.install_anyway_text,
            (false, false) => self.install_text,
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let label = fade(tokens.default_text_color, LABEL);
        let muted = fade(tokens.default_text_color, MUTED);

        let mut body = column![header(tokens, self)]
            .spacing(SPACING)
            .padding(PADDING)
            .width(Length::Fill)
            .height(Length::Fill);

        if self.checking {
            body = body.push(checking_row(tokens, self.checking_text));
        }

        if !self.checking && self.failed {
            body = body.push(
                column![
                    wrapped(self.error_title, BLOCK_TITLE_SIZE, label),
                    wrapped(self.error_detail, BLOCK_DETAIL_SIZE, muted),
                    // Bounded to four lines, and clipped rather than elided.
                    wrapped(
                        self.error_message,
                        BLOCK_MESSAGE_SIZE,
                        fade(tokens.default_text_color, DETAIL)
                    )
                    .height(Length::Fixed(BLOCK_MESSAGE_SIZE * 1.3 * 4.0)),
                ]
                .spacing(BLOCK_SPACING)
                .width(Length::Fill)
                .height(Length::Fill),
            );
        }

        if !self.checking && !self.failed && !self.files.is_empty() {
            body = body.push(
                column![
                    wrapped(self.warning_title, BLOCK_TITLE_SIZE, label),
                    wrapped(self.warning_detail, BLOCK_DETAIL_SIZE, muted),
                    file_list(tokens, self.files),
                ]
                .spacing(BLOCK_SPACING)
                .width(Length::Fill)
                .height(Length::Fill),
            );
        }

        // Keeps the buttons at the bottom when there is no list to stretch.
        if !self.failed && self.files.is_empty() && !self.checking {
            body = body.push(Space::new().height(Length::Fill));
        }

        body = body.push(buttons(tokens, self, WIDTH - PADDING * 2.0 - 2.0));

        Dialog::new(tokens, body)
            .dialog_visible(self.visible)
            .dialog_width(WIDTH)
            .dialog_height(self.height())
            .view()
    }
}

impl Default for InstanceImportDialog<'_> {
    fn default() -> Self {
        Self::new()
    }
}

fn header<'a>(tokens: Tokens, dialog: &InstanceImportDialog<'a>) -> Element<'a, Message> {
    let title = if dialog.importing_instance {
        dialog.import_title
    } else {
        dialog.install_title
    };

    let mut versions = row![
        text(format!("Minecraft {}", dialog.minecraft_version))
            .size(SUBTITLE_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, FAINT)),
    ]
    .spacing(HEADER_SPACING)
    .width(Length::Fill);

    if dialog.has_loader {
        versions = versions.push(
            text(format!("{} {}", dialog.loader_type, dialog.loader_version))
                .size(SUBTITLE_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, FAINT)),
        );
    }

    column![
        row![
            AppIcon::new(tokens, "package").size(ICON_SIZE).view(),
            column![
                wrapped(title, TITLE_SIZE, fade(tokens.default_text_color, LABEL))
                    .width(Length::Fill),
                wrapped(
                    dialog.source_name,
                    SUBTITLE_SIZE,
                    fade(tokens.default_text_color, MUTED)
                )
                .width(Length::Fill),
            ]
            .spacing(TITLE_SPACING)
            .width(Length::Fill),
        ]
        .spacing(HEADER_SPACING)
        .align_y(alignment::Vertical::Center)
        .height(Length::Fixed(HEADER_HEIGHT))
        .width(Length::Fill),
        versions,
        text(dialog.instance_name_label)
            .size(BLOCK_DETAIL_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, MUTED)),
        Input::new(tokens)
            .input_width(Length::Fill)
            .value(dialog.instance_name)
            .on_input(Message::InstanceName)
            .view(),
    ]
    .spacing(SPACING)
    .width(Length::Fill)
    .into()
}

fn checking_row<'a>(tokens: Tokens, checking_text: &'a str) -> Element<'a, Message> {
    row![
        Loading::new(tokens).size(CHECKING_SPINNER),
        text(checking_text)
            .size(BLOCK_DETAIL_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, MUTED)),
    ]
    .spacing(CHECKING_SPACING)
    .align_y(alignment::Vertical::Center)
    .into()
}

fn file_list<'a>(tokens: Tokens, files: &'a [String]) -> Element<'a, Message> {
    let mut lines = column![].spacing(LIST_SPACING).padding(LIST_PADDING);

    for file in files {
        lines = lines.push(wrapped(
            file,
            BLOCK_DETAIL_SIZE,
            fade(tokens.default_text_color, LABEL),
        ));
    }

    container(ScrollView::new(tokens, lines.width(Length::Fill)).view())
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(0)
        .style(move |_| container::Style {
            text_color: None,
            background: Some(Background::Color(tokens.surface_0)),
            border: Border {
                radius: LIST_RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// The two buttons share the row, which is what `horizontal-stretch: 1` does in
/// a panel of a fixed width.
fn buttons<'a>(
    tokens: Tokens,
    dialog: &InstanceImportDialog<'a>,
    content_width: f32,
) -> Element<'a, Message> {
    let width = (content_width - BUTTON_GAP) / 2.0;

    let mut row = row![
        Button::new(tokens, dialog.cancel_text)
            .width(width)
            .radius(BUTTON_RADIUS)
            .background(tokens.blue)
            .text_color(tokens.text_inverse)
            .on_press(Message::Cancel),
    ]
    .spacing(BUTTON_GAP)
    .width(Length::Fill);

    if dialog.failed {
        row = row.push(
            Button::new(tokens, dialog.retry_text)
                .width(width)
                .radius(BUTTON_RADIUS)
                .background(tokens.red)
                .text_color(tokens.text_inverse)
                .on_press(Message::Retry),
        );
    } else {
        row = row.push(
            Button::new(tokens, dialog.confirm_text())
                .width(width)
                .radius(BUTTON_RADIUS)
                .background(tokens.red)
                .text_color(tokens.text_inverse)
                .enabled(!dialog.checking)
                .on_press(Message::Confirm),
        );
    }

    row.into()
}

fn wrapped<'a>(text_value: &'a str, size: f32, color: Color) -> iced::widget::Text<'a> {
    text(text_value)
        .size(size)
        .color(color)
        .wrapping(Wrapping::Word)
        .line_height(LineHeight::Relative(1.3))
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{HEIGHT_EMPTY, HEIGHT_FAILED, HEIGHT_FILES, InstanceImportDialog, Message};
    use crate::iced_frontend::graphics::Tokens;

    fn height(dialog: &InstanceImportDialog<'_>) -> f32 {
        dialog.height()
    }

    #[test]
    fn the_panel_height_follows_the_three_states() {
        assert_eq!(height(&InstanceImportDialog::new()), HEIGHT_EMPTY);
        assert_eq!(
            height(&InstanceImportDialog::new().failed(true)),
            HEIGHT_FAILED
        );

        let files = ["a".to_owned()];
        assert_eq!(
            height(&InstanceImportDialog::new().files(&files)),
            HEIGHT_FILES
        );
    }

    #[test]
    fn the_confirm_label_follows_the_source_and_the_files() {
        // `Dialogs.importing-instance` defaults to false, so a dialog that says
        // nothing installs; only a source that is another launcher's instance
        // switches the wording to "import".
        let dialog = InstanceImportDialog::new()
            .import_text("import")
            .import_anyway_text("import anyway")
            .install_text("install")
            .install_anyway_text("install anyway");
        assert_eq!(dialog.confirm_text(), "install");

        let files = ["a".to_owned()];
        assert_eq!(dialog.files(&files).confirm_text(), "install anyway");

        let importing = InstanceImportDialog::new()
            .import_text("import")
            .import_anyway_text("import anyway")
            .importing_instance(true);
        assert_eq!(importing.confirm_text(), "import");
        assert_eq!(importing.files(&files).confirm_text(), "import anyway");
    }

    #[test]
    fn the_dialog_builds_while_hidden() {
        let element: Element<'_, Message, Theme, iced::Renderer> =
            InstanceImportDialog::new().view(Tokens::default());

        assert_eq!(element.as_widget().size_hint().width, iced::Length::Fill);
    }
}
