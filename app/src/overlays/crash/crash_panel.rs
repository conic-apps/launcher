// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `overlays/crash/crash-panel.slint`: the crash report — the instance card, the
//! runtime facts, the analysis and the log tail.
//!
//! `CrashState` is the caller's: every value the `.slint` file reads from it is a
//! builder here, and the two pure functions the panel needs from `CrashText` live
//! in this module, because it is their only caller. The strings they return are
//! the table's own source strings.
//!
//! Three things the port does not carry, none of them the panel's own:
//!
//! * `panel-width`/`panel-height` are the shell's. `OverlayPanel` sizes its
//!   container to the window less 150px and hands the children their box; this
//!   panel fills whatever box it is given.
//! * `CrashState.mono-family` names the embedded monospace face at runtime — a
//!   Slint limitation the port does not share, because [`Tokens::mono_font`]
//!   already resolves it.
//! * `@tr()` resolution follows the language change in Slint; here the source
//!   string is fixed until the i18n runtime lands.
//!
//! The report scrolls as one panel: the log is a content-sized card inside the
//! scroller, not a second scroller.

use std::borrow::Cow;

use iced::widget::{column, container, row, text};

use iced::{Alignment, Background, Border, Color, Element, Font, Length, Padding, font};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::HeaderBar;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::display::instance_card::InstanceCard;

/// The header's `icon: "warning"` and `title`.
const HEADER_ICON: &str = "warning";
fn header_title() -> &'static str {
    crate::i18n::crash::crash_view::crash_report()
}

/// `CrashView`'s three meta labels and the keywords lead-in.
fn launcher_version() -> &'static str {
    crate::i18n::crash::crash_text::launcher_version()
}
fn heap() -> &'static str {
    crate::i18n::crash::crash_text::heap_ram()
}
fn java_version() -> &'static str {
    crate::i18n::crash::crash_text::java_version()
}
fn keywords() -> &'static str {
    crate::i18n::crash::crash_view::suspicious_keywords()
}

/// `body { padding: 32px; spacing: 14px }`.
const BODY_PADDING: f32 = 32.0;
const BODY_SPACING: f32 = 14.0;

/// A meta column's text box: `padding: 2px 4px`, `spacing: 2px`, and its two
/// font sizes.
const META_PADDING: Padding = Padding {
    top: 2.0,
    right: 4.0,
    bottom: 2.0,
    left: 4.0,
};
const META_SPACING: f32 = 2.0;
const META_LABEL_SIZE: f32 = 12.0;
const META_VALUE_SIZE: f32 = 15.0;

/// `Theme.default-text-color.with-alpha(0.8)` on a meta label.
const META_LABEL_ALPHA: f32 = 0.8;

/// `transparentize(0.1)`: the meta values, the summary and a log line's own
/// fallback colour.
const LABEL_ALPHA: f32 = 0.9;

/// The exit line's `transparentize(0.4)`.
const EXIT_ALPHA: f32 = 0.6;

/// `MetaSeparator`: 17×26, with a 1px line at `x: 8px`.
const SEPARATOR_WIDTH: f32 = 17.0;
const SEPARATOR_HEIGHT: f32 = 26.0;
const SEPARATOR_INSET: f32 = 8.0;
const SEPARATOR_LINE: f32 = 1.0;

/// The summary's `font-size: 15px`, the exit line's 12px and the keyword line's
/// 12px.
const SUMMARY_SIZE: f32 = 15.0;
const EXIT_SIZE: f32 = 12.0;
const KEYWORDS_SIZE: f32 = 12.0;

/// The reasons' `spacing: 3px`, at 12px.
const REASONS_SPACING: f32 = 3.0;
const REASON_SIZE: f32 = 12.0;

/// `LogLine`'s `font-size: 11px`.
const LOG_SIZE: f32 = 11.0;

/// The log card: `border-radius: 8px`, a 1px `surface-0` hairline at 0.55, a
/// `crust` fill at 0.72 and `padding: 12px`.
const LOG_RADIUS: f32 = 8.0;
const LOG_BORDER_ALPHA: f32 = 0.55;
const LOG_BACKGROUND_ALPHA: f32 = 0.72;
const LOG_PADDING: f32 = 12.0;

/// One crash-analysis match: `CrashReason.rule` and the fields it captured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashReason {
    pub rule: String,
    pub fields: String,
}

/// One row of `CrashState.detail-lines`: a line and the colour it deserves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashLogLine {
    pub text: String,
    /// `error`, `warning`, `info`, `debug`, `trace`, `stack`, `caused`, `header`,
    /// `muted`, or anything else for the plain text colour.
    pub kind: String,
}

/// The crash report's panel.
#[derive(Debug, Default)]
pub struct CrashPanel {
    instance_name: String,
    loader: String,
    minecraft_version: String,
    launcher_version: String,
    allocated_memory: String,
    total_memory: String,
    java_version: String,
    summary: String,
    exit_code_number: String,
    exit_kind: String,
    reason_items: Vec<CrashReason>,
    keywords: String,
    detail_lines: Vec<CrashLogLine>,
}

impl CrashPanel {
    pub fn new() -> Self {
        Self::default()
    }

    /// `CrashState.instance-name`: the crashed instance's card.
    pub fn instance_name(mut self, instance_name: impl Into<String>) -> Self {
        self.instance_name = instance_name.into();
        self
    }

    /// `CrashState.loader`: the instance's mod loader, empty for vanilla.
    pub fn loader(mut self, loader: impl Into<String>) -> Self {
        self.loader = loader.into();
        self
    }

    /// `CrashState.minecraft-version`.
    pub fn minecraft_version(mut self, minecraft_version: impl Into<String>) -> Self {
        self.minecraft_version = minecraft_version.into();
        self
    }

    /// `CrashState.launcher-version`.
    pub fn launcher_version(mut self, launcher_version: impl Into<String>) -> Self {
        self.launcher_version = launcher_version.into();
        self
    }

    /// `CrashState.allocated-memory`, shown against `total_memory`.
    pub fn allocated_memory(mut self, allocated_memory: impl Into<String>) -> Self {
        self.allocated_memory = allocated_memory.into();
        self
    }

    /// `CrashState.total-memory`.
    pub fn total_memory(mut self, total_memory: impl Into<String>) -> Self {
        self.total_memory = total_memory.into();
        self
    }

    /// `CrashState.java-version`.
    pub fn java_version(mut self, java_version: impl Into<String>) -> Self {
        self.java_version = java_version.into();
        self
    }

    /// `CrashState.summary`: one line naming the crash.
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    /// `CrashState.exit-code-number`.
    pub fn exit_code_number(mut self, exit_code_number: impl Into<String>) -> Self {
        self.exit_code_number = exit_code_number.into();
        self
    }

    /// `CrashState.exit-kind`: empty draws no exit line at all.
    pub fn exit_kind(mut self, exit_kind: impl Into<String>) -> Self {
        self.exit_kind = exit_kind.into();
        self
    }

    /// `CrashState.reason-items`.
    pub fn reason_items(mut self, reason_items: Vec<CrashReason>) -> Self {
        self.reason_items = reason_items;
        self
    }

    /// `CrashState.keywords`.
    pub fn keywords(mut self, keywords: impl Into<String>) -> Self {
        self.keywords = keywords.into();
        self
    }

    /// `CrashState.detail-lines`.
    pub fn detail_lines(mut self, detail_lines: Vec<CrashLogLine>) -> Self {
        self.detail_lines = detail_lines;
        self
    }

    pub fn view<Message: Clone + 'static>(&self, tokens: Tokens) -> Element<'_, Message> {
        let instance = InstanceCard::new(tokens)
            .name(&self.instance_name)
            .loader(&self.loader)
            .minecraft_version(&self.minecraft_version)
            .version_always(true);

        let memory = format!(
            "{} / {}",
            self.allocated_memory.clone(),
            self.total_memory.clone()
        );

        let mut body = column![instance.view()]
            .spacing(BODY_SPACING)
            .width(Length::Fill);

        body = body.push(
            row![
                MetaColumn::new(launcher_version(), &self.launcher_version).view(tokens),
                MetaSeparator::new().view::<Message>(tokens),
                MetaColumn::new(heap(), memory).view(tokens),
                MetaSeparator::new().view::<Message>(tokens),
                MetaColumn::new(java_version(), &self.java_version).view(tokens),
            ]
            .spacing(0)
            .align_y(Alignment::Center)
            .width(Length::Shrink),
        );

        body = body.push(
            text(summary(&self.summary))
                .size(SUMMARY_SIZE)
                .font(tokens.body_font())
                .wrapping(iced::widget::text::Wrapping::Word)
                .color(fade(tokens.default_text_color, LABEL_ALPHA)),
        );

        if !self.exit_kind.is_empty() {
            body = body.push(
                text(exit_line(&self.exit_code_number, &self.exit_kind))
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
                text(format!("{} {}", keywords(), self.keywords.clone()))
                    .size(KEYWORDS_SIZE)
                    .font(tokens.body_font())
                    .wrapping(iced::widget::text::Wrapping::Word)
                    .color(tokens.default_text_color),
            );
        }

        body = body.push(self.view_log(tokens));

        let content = container(body).padding(BODY_PADDING).width(Length::Fill);

        let scrolling = column![
            HeaderBar::new(tokens, header_title())
                .icon(HEADER_ICON)
                .view(),
            content,
        ]
        .width(Length::Fill);

        ScrollView::new(tokens, scrolling).view()
    }

    /// `log-card`: every line stacked at its own height, so the card grows with
    /// the report.
    fn view_log<Message: 'static>(&self, tokens: Tokens) -> Element<'_, Message> {
        let mut lines = column![].spacing(0).width(Length::Fill);

        for line in &self.detail_lines {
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

/// The runtime facts' label/value pair, `MetaColumn`.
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

/// `MetaSeparator`: a hairline between two meta columns.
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

/// `LogLine`: one line of the report tail, in the monospace face and the colour
/// its kind deserves.
struct LogLine<'a> {
    line: &'a CrashLogLine,
}

impl<'a> LogLine<'a> {
    fn new(line: &'a CrashLogLine) -> Self {
        Self { line }
    }

    fn view<Message>(&self, tokens: Tokens) -> Element<'a, Message> {
        // An empty line still takes a row; Slint's `Text` needs a glyph to
        // measure, and a space is what it was given.
        let content: std::borrow::Cow<'_, str> = if self.line.text.is_empty() {
            std::borrow::Cow::Borrowed(" ")
        } else {
            std::borrow::Cow::Borrowed(self.line.text.as_str())
        };

        let font = if line_italic(&self.line.kind) {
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
            .color(line_color(tokens, &self.line.kind))
            .width(Length::Fill)
            .into()
    }
}

/// `CrashText.summary`: the game's own description, translated when it names a
/// cause the launcher knows.
pub fn summary(source: &str) -> &str {
    // The `.slint` translates this one cause; the port still hands the source
    // back unchanged, so translating it is owed.
    source
}

/// `CrashText.exit-line`: the exit kind is kept apart from the code so the
/// sentence and the kind's name can both be translated.
pub fn exit_line(code: &str, kind: &str) -> String {
    if code.is_empty() {
        crate::i18n::crash::crash_text::exit().replace("{}", exit_kind(kind))
    } else {
        format!("Exit code: {code} ({})", exit_kind(kind))
    }
}

/// `CrashText.exit-kind`.
pub fn exit_kind(kind: &str) -> &str {
    match kind {
        "JVM_ERROR" => crate::i18n::crash::crash_text::jvm_error(),
        "APPLICATION_ERROR" => crate::i18n::crash::crash_text::application_error(),
        "SIGKILL" => crate::i18n::crash::crash_text::killed_by_the_system(),
        "INTERRUPTED" => crate::i18n::crash::crash_text::interrupted(),
        "NORMAL" => crate::i18n::crash::crash_text::normal_exit(),
        other => other,
    }
}

/// `CrashText.reason-line`: one analysis rule, with the fields it captured when
/// it captured any.
pub fn reason_line(rule: &str, fields: &str) -> String {
    if fields.is_empty() {
        reason(rule).to_owned()
    } else {
        format!("{}: {fields}", reason(rule))
    }
}

/// `CrashText.reason`: a crashed-launcher analysis rule, named the way a reader
/// can act on it.
pub fn reason(rule: &str) -> &str {
    match rule {
        "OPENJ9" => crate::i18n::crash::crash_text::openj9_is_not_supported(),
        "NEED_JDK11" => crate::i18n::crash::crash_text::java_11_is_required(),
        "TOO_OLD_JAVA" => crate::i18n::crash::crash_text::java_is_too_old(),
        "JVM_32BIT" => crate::i18n::crash::crash_text::n_32_bit_java_memory_limit(),
        "GL_OPERATION_FAILURE" => crate::i18n::crash::crash_text::opengl_operation_failed(),
        "OPENGL_NOT_SUPPORTED" => crate::i18n::crash::crash_text::opengl_is_not_supported(),
        "GRAPHICS_DRIVER" => crate::i18n::crash::crash_text::graphics_driver_problem(),
        "MACOS_FAILED_TO_FIND_SERVICE_PORT_FOR_DISPLAY" => {
            crate::i18n::crash::crash_text::opengl_window_failed_to_start()
        }
        "OUT_OF_MEMORY" => crate::i18n::crash::crash_text::out_of_memory(),
        "MEMORY_EXCEEDED" => crate::i18n::crash::crash_text::memory_exhausted(),
        "RESOLUTION_TOO_HIGH" => crate::i18n::crash::crash_text::texture_pack_resolution_too_high(),
        "JDK_9" => crate::i18n::crash::crash_text::java_version_is_too_new(),
        "MAC_JDK_8U261" => crate::i18n::crash::crash_text::macos_java_incompatibility(),
        "FILE_CHANGED" => crate::i18n::crash::crash_text::game_files_changed(),
        "NO_SUCH_METHOD_ERROR" => crate::i18n::crash::crash_text::missing_method_in_a_mod(),
        "NO_CLASS_DEF_FOUND_ERROR" => crate::i18n::crash::crash_text::missing_class_in_a_mod(),
        "ILLEGAL_ACCESS_ERROR" => crate::i18n::crash::crash_text::illegal_access_in_a_mod(),
        "DUPLICATED_MOD" => crate::i18n::crash::crash_text::duplicate_mods(),
        "MOD_RESOLUTION" => crate::i18n::crash::crash_text::mod_dependency_problem(),
        "FORGEMOD_RESOLUTION" => crate::i18n::crash::crash_text::forge_mod_dependency_problem(),
        "FORGE_FOUND_DUPLICATE_MODS" => crate::i18n::crash::crash_text::duplicate_forge_mods(),
        "MOD_RESOLUTION_CONFLICT" => crate::i18n::crash::crash_text::conflicting_mods(),
        "MOD_RESOLUTION_MISSING" => crate::i18n::crash::crash_text::missing_mod_dependency(),
        "MOD_RESOLUTION_MISSING_MINECRAFT" => {
            crate::i18n::crash::crash_text::mod_needs_another_minecraft_version()
        }
        "MOD_RESOLUTION_COLLECTION" => {
            crate::i18n::crash::crash_text::mod_collection_cannot_be_resolved()
        }
        "FILE_ALREADY_EXISTS" => crate::i18n::crash::crash_text::file_already_exists(),
        "LOADING_CRASHED_FORGE" => crate::i18n::crash::crash_text::forge_mod_failed_to_load(),
        "BOOTSTRAP_FAILED" => crate::i18n::crash::crash_text::mod_failed_to_start(),
        "LOADING_CRASHED_FABRIC" => crate::i18n::crash::crash_text::fabric_mod_failed_to_load(),
        "FABRIC_VERSION_0_12" => {
            crate::i18n::crash::crash_text::fabric_loader_0_12_incompatibility()
        }
        "MODLAUNCHER_8" => crate::i18n::crash::crash_text::forge_and_java_incompatibility(),
        "DEBUG_CRASH" => crate::i18n::crash::crash_text::manually_triggered_debug_crash(),
        "CONFIG" => crate::i18n::crash::crash_text::mod_config_could_not_be_read(),
        "FABRIC_WARNINGS" => crate::i18n::crash::crash_text::fabric_mod_warnings(),
        "ENTITY" => crate::i18n::crash::crash_text::entity_caused_the_crash(),
        "BLOCK" => crate::i18n::crash::crash_text::block_caused_the_crash(),
        "UNSATISFIED_LINK_ERROR" => crate::i18n::crash::crash_text::missing_native_library(),
        "OPTIFINE_IS_NOT_COMPATIBLE_WITH_FORGE" => {
            crate::i18n::crash::crash_text::optifine_is_incompatible_with_forge()
        }
        "MOD_FILES_ARE_DECOMPRESSED" => crate::i18n::crash::crash_text::mod_jar_was_extracted(),
        "OPTIFINE_CAUSES_THE_WORLD_TO_FAIL_TO_LOAD" => {
            crate::i18n::crash::crash_text::optifine_prevents_world_loading()
        }
        "TOO_MANY_MODS_LEAD_TO_EXCEEDING_THE_ID_LIMIT" => {
            crate::i18n::crash::crash_text::too_many_mods_id_limit()
        }
        "MODMIXIN_FAILURE" => crate::i18n::crash::crash_text::mixin_injection_failed(),
        "MIXIN_APPLY_MOD_FAILED" => crate::i18n::crash::crash_text::mixin_could_not_be_applied(),
        "FORGE_ERROR" => crate::i18n::crash::crash_text::forge_reported_an_error(),
        "MOD_RESOLUTION0" => crate::i18n::crash::crash_text::mod_loading_problem(),
        "FORGE_REPEAT_INSTALLATION" => crate::i18n::crash::crash_text::forge_installed_twice(),
        "OPTIFINE_REPEAT_INSTALLATION" => {
            crate::i18n::crash::crash_text::optifine_installed_twice()
        }
        "JAVA_VERSION_IS_TOO_HIGH" => crate::i18n::crash::crash_text::java_is_too_new(),
        "INSTALL_MIXINBOOTSTRAP" => crate::i18n::crash::crash_text::mixinbootstrap_is_missing(),
        "MOD_NAME" => crate::i18n::crash::crash_text::invalid_mod_filename(),
        "INCOMPLETE_FORGE_INSTALLATION" => {
            crate::i18n::crash::crash_text::incomplete_forge_installation()
        }
        "NIGHT_CONFIG_FIXES" => crate::i18n::crash::crash_text::night_config_error(),
        "SHADERS_MOD" => crate::i18n::crash::crash_text::shaders_mod_conflicts_with_optifine(),
        "MOD_FOREST_OPTIFINE" => {
            crate::i18n::crash::crash_text::forest_mod_conflicts_with_optifine()
        }
        "PERFORMANT_FOREST_OPTIFINE" => {
            crate::i18n::crash::crash_text::performant_conflicts_with_optifine()
        }
        "TWILIGHT_FOREST_OPTIFINE" => {
            crate::i18n::crash::crash_text::twilight_forest_conflicts_with_optifine()
        }
        "JADE_FOREST_OPTIFINE" => crate::i18n::crash::crash_text::jade_conflicts_with_optifine(),
        "NEOFORGE_FOREST_OPTIFINE" => crate::i18n::crash::crash_text::neoforge_rejects_optifine(),
        "RTSS_FOREST_SODIUM" => crate::i18n::crash::crash_text::rtss_conflicts_with_sodium(),
        other => other,
    }
}

/// `CrashText.line-color`: the colour a report line is drawn in.
pub fn line_color(tokens: Tokens, kind: &str) -> Color {
    match kind {
        "error" => tokens.red,
        "warning" => tokens.yellow,
        "info" => tokens.blue,
        "debug" => tokens.overlay_2,
        "trace" | "stack" => tokens.overlay_1,
        "caused" => tokens.peach,
        "header" => tokens.mauve,
        "muted" => tokens.overlay_0,
        _ => fade(tokens.default_text_color, LABEL_ALPHA),
    }
}

/// `CrashText.line-italic`: a stack frame is set in italic.
pub fn line_italic(kind: &str) -> bool {
    kind == "stack"
}

/// No per-widget opacity in iced: each colour carries the alpha instead.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::Element;

    use super::{
        CrashLogLine, CrashPanel, CrashReason, exit_line, line_italic, reason, reason_line, summary,
    };
    use crate::graphics::theme::{Flavor, Tokens};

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
        assert_eq!(exit_line("", "SIGKILL"), "Exit: killed by the system");
        assert_eq!(
            exit_line("1", "APPLICATION_ERROR"),
            "Exit code: 1 (application error)"
        );
        assert_eq!(exit_line("", "WHATEVER"), "Exit: WHATEVER");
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
        assert!(line_italic("stack"));
        assert!(!line_italic("error"));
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
            kind: "error".to_owned(),
        }];

        let full = CrashPanel::new()
            .instance_name("New World")
            .loader("fabric")
            .minecraft_version("1.20.1")
            .launcher_version("3.0.0")
            .allocated_memory("4G")
            .total_memory("8G")
            .java_version("21")
            .summary("Out of memory")
            .exit_code_number("1")
            .exit_kind("APPLICATION_ERROR")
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
