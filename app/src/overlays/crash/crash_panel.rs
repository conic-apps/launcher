// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The crash report — the instance card, the runtime facts, the analysis and
//! the log tail.
//!
//! Every value the panel draws is a builder here. The report scrolls as one
//! panel, with the log as a content-sized card inside it.

use std::borrow::Cow;

use iced::widget::{column, container, row, text};

use iced::{Alignment, Background, Border, Color, Element, Font, Length, Padding, font};
use launch::crash::ExitType;

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::display::instance_card::InstanceCard;
use crate::graphics::widgets::{HeaderBar, ModLoaderKind};
use crate::localization::crash::crash_text;
use crate::localization::crash::crash_view;

const HEADER_ICON: &str = "warning";

const BODY_PADDING: f32 = 32.0;
const BODY_SPACING: f32 = 14.0;

const META_PADDING: Padding = Padding {
    top: 2.0,
    right: 4.0,
    bottom: 2.0,
    left: 4.0,
};
const META_SPACING: f32 = 2.0;
const META_LABEL_SIZE: f32 = 12.0;
const META_VALUE_SIZE: f32 = 15.0;

const META_LABEL_ALPHA: f32 = 0.8;

const LABEL_ALPHA: f32 = 0.9;

const EXIT_ALPHA: f32 = 0.6;

const SEPARATOR_WIDTH: f32 = 17.0;
const SEPARATOR_HEIGHT: f32 = 26.0;
const SEPARATOR_INSET: f32 = 8.0;
const SEPARATOR_LINE: f32 = 1.0;

const SUMMARY_SIZE: f32 = 15.0;
const EXIT_SIZE: f32 = 12.0;
const KEYWORDS_SIZE: f32 = 12.0;

const REASONS_SPACING: f32 = 3.0;
const REASON_SIZE: f32 = 12.0;

const LOG_SIZE: f32 = 11.0;

const LOG_RADIUS: f32 = 8.0;
const LOG_BORDER_ALPHA: f32 = 0.55;
const LOG_BACKGROUND_ALPHA: f32 = 0.72;
const LOG_PADDING: f32 = 12.0;

/// The syntax class of one line of a crash report or log.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LogLineKind {
    #[default]
    Plain,
    Stack,
    Caused,
    Muted,
    Header,
    Error,
    Warning,
    Info,
    Debug,
    Trace,
}

/// One crash-analysis match: its rule code and the fields it captured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashReason {
    pub rule: String,
    pub fields: String,
}

/// One row of the detail log: a line and the colour it deserves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashLogLine {
    pub text: String,
    pub kind: LogLineKind,
}

/// The crash report's panel.
#[derive(Debug, Default)]
pub struct CrashPanel {
    instance_name: String,
    loader: ModLoaderKind,
    minecraft_version: String,
    launcher_version: String,
    allocated_memory: String,
    total_memory: String,
    java_version: String,
    summary: String,
    exit_code_number: String,
    exit_kind: Option<ExitType>,
    reason_items: Vec<CrashReason>,
    keywords: String,
    detail_lines: Vec<CrashLogLine>,
}

impl CrashPanel {
    pub fn new() -> Self {
        Self::default()
    }

    /// The crashed instance's card.
    pub fn instance_name(mut self, instance_name: impl Into<String>) -> Self {
        self.instance_name = instance_name.into();
        self
    }

    /// The instance's mod loader.
    pub fn loader(mut self, loader: ModLoaderKind) -> Self {
        self.loader = loader;
        self
    }

    pub fn minecraft_version(mut self, minecraft_version: impl Into<String>) -> Self {
        self.minecraft_version = minecraft_version.into();
        self
    }

    pub fn launcher_version(mut self, launcher_version: impl Into<String>) -> Self {
        self.launcher_version = launcher_version.into();
        self
    }

    /// Shown against `total_memory`.
    pub fn allocated_memory(mut self, allocated_memory: impl Into<String>) -> Self {
        self.allocated_memory = allocated_memory.into();
        self
    }

    pub fn total_memory(mut self, total_memory: impl Into<String>) -> Self {
        self.total_memory = total_memory.into();
        self
    }

    pub fn java_version(mut self, java_version: impl Into<String>) -> Self {
        self.java_version = java_version.into();
        self
    }

    /// One line naming the crash.
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    pub fn exit_code_number(mut self, exit_code_number: impl Into<String>) -> Self {
        self.exit_code_number = exit_code_number.into();
        self
    }

    /// The exit kind; absent draws no exit line at all.
    pub fn exit_kind(mut self, exit_kind: ExitType) -> Self {
        self.exit_kind = Some(exit_kind);
        self
    }

    pub fn reason_items(mut self, reason_items: Vec<CrashReason>) -> Self {
        self.reason_items = reason_items;
        self
    }

    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }

    pub fn detail_lines(mut self, detail_lines: Vec<CrashLogLine>) -> Self {
        self.detail_lines = detail_lines;
        self
    }

    pub fn view<Message: Clone + 'static>(self, tokens: Tokens) -> Element<'static, Message> {
        let instance = InstanceCard::new(tokens)
            .name(self.instance_name.clone())
            .loader(self.loader)
            .minecraft_version(self.minecraft_version.clone())
            .version_always(true);

        let memory = format!("{} / {}", self.allocated_memory, self.total_memory);

        let mut body = column![instance.view()]
            .spacing(BODY_SPACING)
            .width(Length::Fill);

        body = body.push(
            row![
                MetaColumn::new(
                    crash_text::launcher_version(),
                    self.launcher_version.clone()
                )
                .view(tokens),
                MetaSeparator::new().view::<Message>(tokens),
                MetaColumn::new(crash_text::heap_ram(), memory).view(tokens),
                MetaSeparator::new().view::<Message>(tokens),
                MetaColumn::new(crash_text::java_version(), self.java_version.clone()).view(tokens),
            ]
            .spacing(0)
            .align_y(Alignment::Center)
            .width(Length::Shrink),
        );

        body = body.push(
            text(summary(&self.summary).to_owned())
                .size(SUMMARY_SIZE)
                .font(tokens.body_font())
                .wrapping(iced::widget::text::Wrapping::Word)
                .color(fade(tokens.default_text_color, LABEL_ALPHA)),
        );

        if let Some(exit_kind) = self.exit_kind {
            body = body.push(
                text(exit_line(&self.exit_code_number, exit_kind))
                    .size(EXIT_SIZE)
                    .font(tokens.body_font())
                    .wrapping(iced::widget::text::Wrapping::Word)
                    .color(fade(tokens.default_text_color, EXIT_ALPHA)),
            );
        }

        if !self.reason_items.is_empty() {
            let mut reasons = column![].spacing(REASONS_SPACING).width(Length::Fill);

            for item in &self.reason_items {
                reasons = reasons.push(
                    text(reason_line(&item.rule, &item.fields))
                        .size(REASON_SIZE)
                        .font(tokens.body_font())
                        .wrapping(iced::widget::text::Wrapping::Word)
                        .color(tokens.peach),
                );
            }

            body = body.push(reasons);
        }

        if !self.keywords.is_empty() {
            body = body.push(
                text(format!(
                    "{} {}",
                    crash_view::suspicious_keywords(),
                    self.keywords
                ))
                .size(KEYWORDS_SIZE)
                .font(tokens.body_font())
                .wrapping(iced::widget::text::Wrapping::Word)
                .color(tokens.default_text_color),
            );
        }

        body = body.push(self.view_log(tokens));

        let content = container(body).padding(BODY_PADDING).width(Length::Fill);

        let scrolling = column![
            HeaderBar::new(tokens, crash_view::crash_report())
                .icon(HEADER_ICON)
                .view(),
            content,
        ]
        .width(Length::Fill);

        ScrollView::new(tokens, scrolling).view()
    }

    fn view_log<Message: 'static>(self, tokens: Tokens) -> Element<'static, Message> {
        let mut lines = column![].spacing(0).width(Length::Fill);

        for line in self.detail_lines {
            lines = lines.push(LogLine::new(line).view(tokens));
        }

        container(lines)
            .width(Length::Fill)
            .padding(LOG_PADDING)
            .style(move |_| container::Style {
                background: Some(Background::Color(fade(tokens.crust, LOG_BACKGROUND_ALPHA))),
                border: Border {
                    color: fade(tokens.surface_0, LOG_BORDER_ALPHA),
                    width: 1.0,
                    radius: LOG_RADIUS.into(),
                },
                ..container::Style::default()
            })
            .into()
    }
}

/// A runtime fact's label/value pair.
#[derive(Debug, Clone)]
struct MetaColumn<'a> {
    label: Cow<'a, str>,
    value: Cow<'a, str>,
}

impl<'a> MetaColumn<'a> {
    fn new(
        label: impl Into<std::borrow::Cow<'a, str>>,
        value: impl Into<std::borrow::Cow<'a, str>>,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }

    fn view<Message: 'a>(self, tokens: Tokens) -> Element<'a, Message> {
        column![
            text(self.label.clone())
                .size(META_LABEL_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, META_LABEL_ALPHA)),
            text(self.value.clone())
                .size(META_VALUE_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA)),
        ]
        .spacing(META_SPACING)
        .padding(META_PADDING)
        .width(Length::Shrink)
        .into()
    }
}

/// A hairline between two meta columns.
#[derive(Debug, Clone, Copy)]
struct MetaSeparator;

impl MetaSeparator {
    fn new() -> Self {
        Self
    }

    fn view<'a, Message: 'a>(&self, tokens: Tokens) -> Element<'a, Message> {
        container(
            container(
                iced::widget::Space::new()
                    .width(Length::Fixed(SEPARATOR_LINE))
                    .height(Length::Fixed(SEPARATOR_HEIGHT)),
            )
            .padding(Padding::ZERO.left(SEPARATOR_INSET))
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_2)),
                ..container::Style::default()
            }),
        )
        .width(Length::Fixed(SEPARATOR_WIDTH))
        .height(Length::Fixed(SEPARATOR_HEIGHT))
        .into()
    }
}

/// One line of the report tail in the monospace face.
struct LogLine {
    line: CrashLogLine,
}

impl LogLine {
    fn new(line: CrashLogLine) -> Self {
        Self { line }
    }

    fn view<Message>(self, tokens: Tokens) -> Element<'static, Message> {
        // An empty line still takes a row.
        let content = if self.line.text.is_empty() {
            " ".to_owned()
        } else {
            self.line.text
        };

        let font = if line_italic(self.line.kind) {
            Font {
                style: font::Style::Italic,
                ..tokens.mono_font()
            }
        } else {
            tokens.mono_font()
        };

        text(content)
            .size(LOG_SIZE)
            .font(font)
            .wrapping(iced::widget::text::Wrapping::Word)
            .color(line_color(tokens, self.line.kind))
            .width(Length::Fill)
            .into()
    }
}

/// The game's own description.
pub fn summary(source: &str) -> &str {
    source
}

/// The exit kind is kept apart from the code so the sentence and the kind's name
/// can both be translated.
pub fn exit_line(code: &str, kind: ExitType) -> String {
    if code.is_empty() {
        crate::localization::fill(
            crate::localization::crash::crash_text::exit(),
            &[&exit_kind(kind)],
        )
    } else {
        crate::localization::fill(
            crate::localization::crash::crash_text::exit_code(),
            &[&code, &exit_kind(kind)],
        )
    }
}

fn exit_kind(kind: ExitType) -> &'static str {
    match kind {
        ExitType::JvmError => crate::localization::crash::crash_text::jvm_error(),
        ExitType::ApplicationError => crate::localization::crash::crash_text::application_error(),
        ExitType::Sigkill => crate::localization::crash::crash_text::killed_by_the_system(),
        ExitType::Interrupted => crate::localization::crash::crash_text::interrupted(),
        ExitType::Normal => crate::localization::crash::crash_text::normal_exit(),
    }
}

/// One analysis rule, with the fields it captured when it captured any.
pub fn reason_line(rule: &str, fields: &str) -> String {
    if fields.is_empty() {
        reason(rule).to_owned()
    } else {
        format!("{}: {fields}", reason(rule))
    }
}

/// A crash-analysis rule, named the way a reader can act on it.
pub fn reason(rule: &str) -> &str {
    match rule {
        "OPENJ9" => crate::localization::crash::crash_text::openj9_is_not_supported(),
        "NEED_JDK11" => crate::localization::crash::crash_text::java_11_is_required(),
        "TOO_OLD_JAVA" => crate::localization::crash::crash_text::java_is_too_old(),
        "JVM_32BIT" => crate::localization::crash::crash_text::n_32_bit_java_memory_limit(),
        "GL_OPERATION_FAILURE" => crate::localization::crash::crash_text::opengl_operation_failed(),
        "OPENGL_NOT_SUPPORTED" => crate::localization::crash::crash_text::opengl_is_not_supported(),
        "GRAPHICS_DRIVER" => crate::localization::crash::crash_text::graphics_driver_problem(),
        "MACOS_FAILED_TO_FIND_SERVICE_PORT_FOR_DISPLAY" => {
            crate::localization::crash::crash_text::opengl_window_failed_to_start()
        }
        "OUT_OF_MEMORY" => crate::localization::crash::crash_text::out_of_memory(),
        "MEMORY_EXCEEDED" => crate::localization::crash::crash_text::memory_exhausted(),
        "RESOLUTION_TOO_HIGH" => {
            crate::localization::crash::crash_text::texture_pack_resolution_too_high()
        }
        "JDK_9" => crate::localization::crash::crash_text::java_version_is_too_new(),
        "MAC_JDK_8U261" => crate::localization::crash::crash_text::macos_java_incompatibility(),
        "FILE_CHANGED" => crate::localization::crash::crash_text::game_files_changed(),
        "NO_SUCH_METHOD_ERROR" => crate::localization::crash::crash_text::missing_method_in_a_mod(),
        "NO_CLASS_DEF_FOUND_ERROR" => {
            crate::localization::crash::crash_text::missing_class_in_a_mod()
        }
        "ILLEGAL_ACCESS_ERROR" => crate::localization::crash::crash_text::illegal_access_in_a_mod(),
        "DUPLICATED_MOD" => crate::localization::crash::crash_text::duplicate_mods(),
        "MOD_RESOLUTION" => crate::localization::crash::crash_text::mod_dependency_problem(),
        "FORGEMOD_RESOLUTION" => {
            crate::localization::crash::crash_text::forge_mod_dependency_problem()
        }
        "FORGE_FOUND_DUPLICATE_MODS" => {
            crate::localization::crash::crash_text::duplicate_forge_mods()
        }
        "MOD_RESOLUTION_CONFLICT" => crate::localization::crash::crash_text::conflicting_mods(),
        "MOD_RESOLUTION_MISSING" => {
            crate::localization::crash::crash_text::missing_mod_dependency()
        }
        "MOD_RESOLUTION_MISSING_MINECRAFT" => {
            crate::localization::crash::crash_text::mod_needs_another_minecraft_version()
        }
        "MOD_RESOLUTION_COLLECTION" => {
            crate::localization::crash::crash_text::mod_collection_cannot_be_resolved()
        }
        "FILE_ALREADY_EXISTS" => crate::localization::crash::crash_text::file_already_exists(),
        "LOADING_CRASHED_FORGE" => {
            crate::localization::crash::crash_text::forge_mod_failed_to_load()
        }
        "BOOTSTRAP_FAILED" => crate::localization::crash::crash_text::mod_failed_to_start(),
        "LOADING_CRASHED_FABRIC" => {
            crate::localization::crash::crash_text::fabric_mod_failed_to_load()
        }
        "FABRIC_VERSION_0_12" => {
            crate::localization::crash::crash_text::fabric_loader_0_12_incompatibility()
        }
        "MODLAUNCHER_8" => crate::localization::crash::crash_text::forge_and_java_incompatibility(),
        "DEBUG_CRASH" => crate::localization::crash::crash_text::manually_triggered_debug_crash(),
        "CONFIG" => crate::localization::crash::crash_text::mod_config_could_not_be_read(),
        "FABRIC_WARNINGS" => crate::localization::crash::crash_text::fabric_mod_warnings(),
        "ENTITY" => crate::localization::crash::crash_text::entity_caused_the_crash(),
        "BLOCK" => crate::localization::crash::crash_text::block_caused_the_crash(),
        "UNSATISFIED_LINK_ERROR" => {
            crate::localization::crash::crash_text::missing_native_library()
        }
        "OPTIFINE_IS_NOT_COMPATIBLE_WITH_FORGE" => {
            crate::localization::crash::crash_text::optifine_is_incompatible_with_forge()
        }
        "MOD_FILES_ARE_DECOMPRESSED" => {
            crate::localization::crash::crash_text::mod_jar_was_extracted()
        }
        "OPTIFINE_CAUSES_THE_WORLD_TO_FAIL_TO_LOAD" => {
            crate::localization::crash::crash_text::optifine_prevents_world_loading()
        }
        "TOO_MANY_MODS_LEAD_TO_EXCEEDING_THE_ID_LIMIT" => {
            crate::localization::crash::crash_text::too_many_mods_id_limit()
        }
        "MODMIXIN_FAILURE" => crate::localization::crash::crash_text::mixin_injection_failed(),
        "MIXIN_APPLY_MOD_FAILED" => {
            crate::localization::crash::crash_text::mixin_could_not_be_applied()
        }
        "FORGE_ERROR" => crate::localization::crash::crash_text::forge_reported_an_error(),
        "MOD_RESOLUTION0" => crate::localization::crash::crash_text::mod_loading_problem(),
        "FORGE_REPEAT_INSTALLATION" => {
            crate::localization::crash::crash_text::forge_installed_twice()
        }
        "OPTIFINE_REPEAT_INSTALLATION" => {
            crate::localization::crash::crash_text::optifine_installed_twice()
        }
        "JAVA_VERSION_IS_TOO_HIGH" => crate::localization::crash::crash_text::java_is_too_new(),
        "INSTALL_MIXINBOOTSTRAP" => {
            crate::localization::crash::crash_text::mixinbootstrap_is_missing()
        }
        "MOD_NAME" => crate::localization::crash::crash_text::invalid_mod_filename(),
        "INCOMPLETE_FORGE_INSTALLATION" => {
            crate::localization::crash::crash_text::incomplete_forge_installation()
        }
        "NIGHT_CONFIG_FIXES" => crate::localization::crash::crash_text::night_config_error(),
        "SHADERS_MOD" => {
            crate::localization::crash::crash_text::shaders_mod_conflicts_with_optifine()
        }
        "MOD_FOREST_OPTIFINE" => {
            crate::localization::crash::crash_text::forest_mod_conflicts_with_optifine()
        }
        "PERFORMANT_FOREST_OPTIFINE" => {
            crate::localization::crash::crash_text::performant_conflicts_with_optifine()
        }
        "TWILIGHT_FOREST_OPTIFINE" => {
            crate::localization::crash::crash_text::twilight_forest_conflicts_with_optifine()
        }
        "JADE_FOREST_OPTIFINE" => {
            crate::localization::crash::crash_text::jade_conflicts_with_optifine()
        }
        "NEOFORGE_FOREST_OPTIFINE" => {
            crate::localization::crash::crash_text::neoforge_rejects_optifine()
        }
        "RTSS_FOREST_SODIUM" => {
            crate::localization::crash::crash_text::rtss_conflicts_with_sodium()
        }
        other => other,
    }
}

/// The colour a report line is drawn in.
pub fn line_color(tokens: Tokens, kind: LogLineKind) -> Color {
    match kind {
        LogLineKind::Error => tokens.red,
        LogLineKind::Warning => tokens.yellow,
        LogLineKind::Info => tokens.blue,
        LogLineKind::Debug => tokens.overlay_2,
        LogLineKind::Trace | LogLineKind::Stack => tokens.overlay_1,
        LogLineKind::Caused => tokens.peach,
        LogLineKind::Header => tokens.mauve,
        LogLineKind::Muted => tokens.overlay_0,
        LogLineKind::Plain => fade(tokens.default_text_color, LABEL_ALPHA),
    }
}

/// A stack frame is set in italic.
pub fn line_italic(kind: LogLineKind) -> bool {
    kind == LogLineKind::Stack
}

/// No per-widget opacity in iced: each colour carries the alpha instead.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::Element;

    use launch::crash::ExitType;

    use super::{
        CrashLogLine, CrashPanel, CrashReason, LogLineKind, exit_line, line_italic, reason,
        reason_line, summary,
    };
    use crate::graphics::theme::{Flavor, Tokens};
    use crate::graphics::widgets::ModLoaderKind;

    #[test]
    fn a_known_rule_is_named_and_an_unknown_one_is_left_as_it_came() {
        assert_eq!(reason("OPENJ9"), "OpenJ9 is not supported");
        assert_eq!(reason("SOMETHING_NEW"), "SOMETHING_NEW");
        assert_eq!(reason_line("OUT_OF_MEMORY", ""), "Out of memory");
        assert_eq!(
            reason_line("OUT_OF_MEMORY", "heap 2048M"),
            "Out of memory: heap 2048M"
        );
    }

    #[test]
    fn the_exit_line_keeps_the_code_and_the_kind_apart() {
        assert_eq!(
            exit_line("", ExitType::Sigkill),
            "Exit: killed by the system"
        );
        assert_eq!(
            exit_line("1", ExitType::ApplicationError),
            "Exit code: 1 (application error)"
        );
        assert_eq!(exit_line("", ExitType::Normal), "Exit: normal exit");
    }

    #[test]
    fn only_the_debug_summary_is_translated() {
        assert_eq!(
            summary("Manually triggered debug crash"),
            "Manually triggered debug crash"
        );
        assert_eq!(
            summary("Something the game wrote"),
            "Something the game wrote"
        );
    }

    #[test]
    fn a_stack_frame_is_the_only_italic_line() {
        assert!(line_italic(LogLineKind::Stack));
        assert!(!line_italic(LogLineKind::Error));
    }

    #[test]
    fn the_report_builds_with_and_without_its_optional_blocks() {
        let tokens = Tokens::new(Flavor::Mocha, false);
        let reasons = [CrashReason {
            rule: "OUT_OF_MEMORY".to_owned(),
            fields: "".to_owned(),
        }];
        let lines = [CrashLogLine {
            text: "java.lang.OutOfMemoryError".to_owned(),
            kind: LogLineKind::Error,
        }];

        let full = CrashPanel::new()
            .instance_name("New World")
            .loader(ModLoaderKind::Fabric)
            .minecraft_version("1.20.1")
            .launcher_version("3.0.0")
            .allocated_memory("4G")
            .total_memory("8G")
            .java_version("21")
            .summary("Out of memory")
            .exit_code_number("1")
            .exit_kind(ExitType::ApplicationError)
            .reason_items(reasons.to_vec())
            .keywords("OutOfMemoryError")
            .detail_lines(lines.to_vec());
        let element: Element<'_, ()> = full.view(tokens);
        assert!(element.as_widget().size_hint().height != iced::Length::Fixed(0.0));

        let bare = CrashPanel::new();
        let element: Element<'_, ()> = bare.view(tokens);
        assert!(element.as_widget().size_hint().width == iced::Length::Fill);
    }
}
