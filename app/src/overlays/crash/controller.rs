// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The crash overlay — the report a game that died abnormally leaves behind, the
//! notice it posts, and the combined report the panel's button writes.
//!
//! [`CrashBinding::crashed`] handles a session event, logs the crash, and returns
//! a notice whose click leaves the report in a slot the shell drains through
//! [`CrashBinding::activated`]. `NoticeAction` cannot produce a message, so the
//! shell calls `activated` right after routing a notification activation.
//!
//! The exit animation belongs to the layer's caller: iced has no subtree
//! transform, so the overlay appears and disappears at its resting place.

#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use crate::graphics::widgets::ModLoaderKind;
use crate::overlays::crash::crash_panel::{CrashLogLine, CrashReason, LogLineKind};
use iced::Task;
use launch::crash::{CrashReport, ExitType, Reason};
use launch::running::SessionEvent;
use shared::notification::{Notice, NoticeKind};

/// Tabs become spaces: a tab stop four columns wide.
const TAB_WIDTH: usize = 4;

/// The manual-debug rule repeats the summary the report already showed, so its
/// row is omitted from the panel.
const DEBUG_CRASH: &str = "DEBUG_CRASH";

/// The crash projection: what the panel draws and what the combined report is
/// written from.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Crash {
    /// Whether the overlay is up.
    pub visible: bool,
    pub instance_name: String,
    /// The instance's mod loader.
    pub loader: ModLoaderKind,
    pub minecraft_version: String,
    pub launcher_version: String,
    pub allocated_memory: String,
    /// Formatted, or `--` when the platform could not report it.
    pub total_memory: String,
    /// Or `--` when the report has none.
    pub java_version: String,
    /// One line naming the crash.
    pub summary: String,
    /// The raw exit line, which only the combined report carries.
    pub exit_code: String,
    /// Empty when the platform reported none.
    pub exit_code_number: String,
    /// How the process ended.
    pub exit_kind: Option<ExitType>,
    /// The matched rules as `RULE: fields` lines, untranslated, for the combined
    /// report.
    pub reasons: String,
    /// The same matches as rows, so the panel can name each rule separately.
    pub reason_items: Vec<ReasonRow>,
    /// Comma-separated.
    pub keywords: String,
    /// The game's own report, empty when it wrote none.
    pub report_path: String,
    /// The crash report or the log tail, kept for the combined report.
    pub details: String,
    /// The same text split into rows and tagged by colour.
    pub detail_lines: Vec<LogLineRow>,
    /// The captured stdout and stderr before the crash.
    pub game_console: String,
    /// The tail of `logs/latest.log`.
    pub game_log: String,
}

/// One analysis rule row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasonRow {
    pub rule: String,
    pub fields: String,
}

/// One log row with its text owned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLineRow {
    /// The line's text, with tabs expanded.
    pub text: String,
    /// The line's syntax class.
    pub kind: LogLineKind,
}

impl Crash {
    /// Writes the report into the projection and raises the overlay.
    ///
    /// The two memory fields are formatted here rather than in the panel because
    /// they are formatted with a fixed number of decimals.
    pub fn show(&mut self, report: &CrashReport) {
        self.instance_name.clone_from(&report.instance_name);
        self.loader = ModLoaderKind::from_name(&report.loader);
        self.minecraft_version.clone_from(&report.minecraft_version);
        self.launcher_version.clone_from(&report.launcher_version);
        self.allocated_memory =
            crate::support::formatting::bytes(report.allocated_memory_mb as u64 * 1024 * 1024);
        self.total_memory = if report.total_memory_bytes == 0 {
            "--".to_owned()
        } else {
            crate::support::formatting::bytes(report.total_memory_bytes)
        };
        self.java_version = if report.java_version.is_empty() {
            "--".to_owned()
        } else {
            report.java_version.clone()
        };
        self.summary.clone_from(&report.summary);
        self.exit_code = match report.exit_code {
            Some(code) => format!("exit code: {code} ({})", report.exit_type.as_str()),
            None => report.exit_type.as_str().to_owned(),
        };
        self.exit_code_number = report
            .exit_code
            .map(|code| code.to_string())
            .unwrap_or_default();
        self.exit_kind = Some(report.exit_type);
        self.reasons = format_reasons(&report.reasons);
        self.reason_items = reason_rows(&report.reasons);
        self.keywords = report.keywords.join(", ");
        self.report_path = report.report_path.clone().unwrap_or_default();
        self.details.clone_from(&report.details);
        self.detail_lines = detail_lines(&report.details);
        self.game_console.clone_from(&report.console_log);
        self.game_log.clone_from(&report.game_log);
        self.visible = true;
    }

    /// Hides the overlay while keeping its report, so the same crash can be
    /// reopened from its notice.
    pub fn close(&mut self) {
        self.visible = false;
    }

    /// The crash prompt, as the overlay layer mounts it.
    ///
    /// Every field the panel draws is already projected into `Crash`; this only
    /// joins the rows and the report's lines to it.
    pub fn view(
        &self,
        tokens: crate::graphics::theme::Tokens,
        window_size: iced::Size,
    ) -> iced::Element<'static, Message> {
        use crate::overlays::crash::crash_panel::CrashPanel;
        use crate::overlays::overlay_panel::OverlayPanel;

        let panel = CrashPanel::new()
            .instance_name(self.instance_name.clone())
            .loader(self.loader)
            .minecraft_version(self.minecraft_version.clone())
            .launcher_version(self.launcher_version.clone())
            .allocated_memory(self.allocated_memory.clone())
            .total_memory(self.total_memory.clone())
            .java_version(self.java_version.clone())
            .summary(self.summary.clone())
            .exit_code_number(self.exit_code_number.clone())
            .reason_items(self.reason_items())
            .keywords(self.keywords.clone())
            .detail_lines(self.detail_lines());
        let panel = match self.exit_kind {
            Some(exit_kind) => panel.exit_kind(exit_kind),
            None => panel,
        };

        let body = panel.view(tokens);

        OverlayPanel::new(tokens, body)
            .window_size(window_size)
            .panel_visible(self.visible)
            .panel_background(tokens.base)
            .on_closed(Message::Close)
            .view()
    }

    /// The panel's reason rows.
    pub fn reason_items(&self) -> Vec<CrashReason> {
        self.reason_items
            .iter()
            .map(|row| CrashReason {
                rule: row.rule.clone(),
                fields: row.fields.clone(),
            })
            .collect()
    }

    /// The panel's log rows.
    pub fn detail_lines(&self) -> Vec<CrashLogLine> {
        self.detail_lines
            .iter()
            .map(|row| CrashLogLine {
                text: row.text.clone(),
                kind: row.kind.to_owned(),
            })
            .collect()
    }

    /// Writes one combined report and opens it.
    ///
    /// Opening the game's own report alone would throw away what led to it, so
    /// the file carries the diagnosis, both logs and the collected details. A
    /// failure to write is logged and returns; a failure to open is only warned
    /// about, because the file the message names is already there.
    pub fn open_report(&self) {
        let source = crate::overlays::crash::report::Source {
            instance_name: self.instance_name.clone(),
            summary: self.summary.clone(),
            exit: self.exit_code.clone(),
            report_path: self.report_path.clone(),
            reasons: self.reasons.clone(),
            keywords: self.keywords.clone(),
            details: self.details.clone(),
            game_console: self.game_console.clone(),
            game_log: self.game_log.clone(),
        };
        let directory = storage::LOCATIONS.launcher.logs.clone();

        let file = match crate::overlays::crash::report::write(&directory, &source) {
            Ok(file) => file,
            Err(error) => {
                log::error!(
                    "could not write the crash report in {}: {error}",
                    directory.display()
                );
                return;
            }
        };

        if let Err(error) = open::that_detached(&file) {
            log::warn!(
                "could not open the crash report at {}: {error}",
                file.display()
            );
        }
    }
}

/// The layer's two calls, as the panel and the root report them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// A press on the strip beside the panel.
    Close,
    /// The panel's one button.
    OpenReport,
}

/// The overlay's own state and the two things that reach out of it.
///
/// `NoticeAction` cannot produce a message, so the click leaves its report in a
/// slot the shell drains through [`CrashBinding::activated`].
#[derive(Clone, Default)]
pub struct CrashBinding {
    crash: Crash,
    clicked: Arc<Mutex<Option<CrashReport>>>,
}

impl CrashBinding {
    /// The binding with no crash waiting to be raised.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the overlay is up.
    pub fn is_visible(&self) -> bool {
        self.crash.visible
    }

    /// The overlay layer.
    pub fn view(
        &self,
        tokens: crate::graphics::theme::Tokens,
        window_size: iced::Size,
    ) -> iced::Element<'static, Message> {
        self.crash.view(tokens, window_size)
    }

    /// The two calls the layer reports.
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Close => self.crash.close(),
            Message::OpenReport => self.crash.open_report(),
        }

        Task::none()
    }

    /// One event off the launch crate's session stream.
    ///
    /// A session that exited normally reports `None`. A crash is logged here —
    /// the line that says an instance crashed and where to look is what a
    /// support log is read for — and its notice is returned for the centre.
    pub fn crashed(&mut self, event: &SessionEvent) -> Option<Notice> {
        let SessionEvent::Exited {
            crash: Some(crash), ..
        } = event
        else {
            return None;
        };
        let crash = crash.as_ref().clone();

        log::error!(
            "'{}' crashed: {} ({}){}",
            crash.instance_name,
            crash.summary,
            crash.exit_type.as_str(),
            match crash.report_path {
                Some(ref path) => format!(" — report at {path}"),
                None => String::new(),
            }
        );

        let clicked = Arc::clone(&self.clicked);
        let raised = crash.clone();

        Some(
            Notice::new(NoticeKind::GameCrashed)
                .with_arg(crash.instance_name.clone())
                .on_click(move || {
                    // A poisoned lock only means a previous click panicked while
                    // holding it, and the report it left is still the one the
                    // user asked for.
                    if let Ok(mut slot) = clicked.lock() {
                        *slot = Some(raised.clone());
                    }
                }),
        )
    }

    /// Whether the last routed notification activation was the crash notice, and
    /// if so the overlay it raises.
    ///
    /// The shell calls this right after the notification centre has run an
    /// activation: it is the click's only route back to the event loop.
    pub fn activated(&mut self) -> bool {
        let clicked = self.clicked.lock().ok().and_then(|mut slot| slot.take());

        let Some(crash) = clicked else {
            return false;
        };

        self.crash.show(&crash);

        true
    }
}

/// The matched rules as rows, with their captured fields flattened.
fn reason_rows(reasons: &[Reason]) -> Vec<ReasonRow> {
    reasons
        .iter()
        .filter(|reason| reason.rule != DEBUG_CRASH)
        .map(|reason| ReasonRow {
            rule: reason.rule.to_owned(),
            fields: joined_fields(reason),
        })
        .collect()
}

/// Renders each rule as one line with the fields it captured, for the report the
/// user sends: the rule names stay as the analyzer wrote them, so a report is
/// read the same way in every language.
fn format_reasons(reasons: &[Reason]) -> String {
    reasons
        .iter()
        .map(|reason| {
            let fields = joined_fields(reason);
            if fields.is_empty() {
                reason.rule.to_owned()
            } else {
                format!("{}: {fields}", reason.rule)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A rule's captured groups, empty ones dropped, in the rule's own order.
fn joined_fields(reason: &Reason) -> String {
    reason
        .fields
        .iter()
        .filter(|field| !field.is_empty())
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Splits the crash text into rows and tags each with the colour to draw it in.
fn detail_lines(details: &str) -> Vec<LogLineRow> {
    details
        .lines()
        .map(|line| LogLineRow {
            text: expand_tabs(line),
            kind: log_line_kind(line),
        })
        .collect()
}

/// Expands tabs to the next [`TAB_WIDTH`] column, so indentations in a crash
/// report stay aligned in the panel.
fn expand_tabs(line: &str) -> String {
    if !line.contains('\t') {
        return line.to_owned();
    }

    let mut expanded = String::with_capacity(line.len());
    let mut column = 0;
    for character in line.chars() {
        if character == '\t' {
            let spaces = TAB_WIDTH - column % TAB_WIDTH;
            expanded.extend(std::iter::repeat_n(' ', spaces));
            column += spaces;
        } else {
            expanded.push(character);
            column += 1;
        }
    }

    expanded
}

/// The syntax class of one line of a Minecraft log or crash report.
///
/// Stack frames come first: they are the bulk of a report and the one thing that
/// must stay out of the way, which is why they are drawn in italic grey.
fn log_line_kind(line: &str) -> LogLineKind {
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
        return LogLineKind::Plain;
    }
    if trimmed.starts_with("at ") || (trimmed.starts_with("... ") && trimmed.ends_with(" more")) {
        return LogLineKind::Stack;
    }
    if trimmed.starts_with("Caused by:") {
        return LogLineKind::Caused;
    }
    if trimmed.starts_with("Suppressed:") || trimmed.starts_with("//") {
        return LogLineKind::Muted;
    }
    if trimmed.starts_with("----")
        || trimmed.starts_with("#@!@#")
        || trimmed.starts_with("Description:")
        || trimmed.starts_with("Time:")
        || trimmed.starts_with("Stacktrace:")
        || trimmed.starts_with("-- ")
    {
        return LogLineKind::Header;
    }
    if trimmed.contains("/ERROR]") || trimmed.contains("[ERROR]") || trimmed.contains("| ERROR") {
        return LogLineKind::Error;
    }
    if trimmed.contains("/WARN]") || trimmed.contains("[WARN]") || trimmed.contains("| WARN") {
        return LogLineKind::Warning;
    }
    if trimmed.contains("/INFO]") || trimmed.contains("[INFO]") || trimmed.contains("| INFO") {
        return LogLineKind::Info;
    }
    if trimmed.contains("/DEBUG]") || trimmed.contains("[DEBUG]") || trimmed.contains("| DEBUG") {
        return LogLineKind::Debug;
    }
    if trimmed.contains("/TRACE]") || trimmed.contains("[TRACE]") || trimmed.contains("| TRACE") {
        return LogLineKind::Trace;
    }
    if trimmed.contains("Exception") || trimmed.contains("Error") {
        return LogLineKind::Error;
    }

    LogLineKind::Plain
}

#[cfg(test)]
mod tests {
    use launch::crash::ExitType;
    use launch::running::RunningInstance;

    use super::*;

    fn report() -> CrashReport {
        CrashReport {
            instance_id: "w84".to_owned(),
            instance_name: "New World".to_owned(),
            loader: "fabric".to_owned(),
            minecraft_version: "1.20.1".to_owned(),
            launcher_version: "3.0.0".to_owned(),
            allocated_memory_mb: 4096,
            total_memory_bytes: 8 * 1024 * 1024 * 1024,
            java_version: "21".to_owned(),
            exit_type: ExitType::ApplicationError,
            exit_code: Some(1),
            summary: "java.lang.OutOfMemoryError: Java heap space".to_owned(),
            details: "Description: boom\n\tat net.minecraft.Main.main(Main.java:1)".to_owned(),
            console_log: "console".to_owned(),
            game_log: "latest.log".to_owned(),
            report_path: Some("/tmp/crash-2026-01-01.txt".to_owned()),
            reasons: vec![Reason {
                rule: "OUT_OF_MEMORY",
                fields: vec!["4096M".to_owned()],
            }],
            keywords: vec!["OutOfMemoryError".to_owned(), "heap".to_owned()],
        }
    }

    fn instance() -> RunningInstance {
        RunningInstance {
            id: "w84".to_owned(),
            name: "New World".to_owned(),
            pid: 7,
        }
    }

    #[test]
    fn stack_frames_are_the_quiet_italic_lines() {
        assert_eq!(
            log_line_kind("\tat net.minecraft.Main.main(Main.java:1)"),
            LogLineKind::Stack
        );
        assert_eq!(log_line_kind("... 3 more"), LogLineKind::Stack);
    }

    #[test]
    fn log_levels_and_exceptions_get_their_own_colours() {
        assert_eq!(
            log_line_kind("[12:00:00] [Render thread/ERROR]: boom"),
            LogLineKind::Error
        );
        assert_eq!(
            log_line_kind("[12:00:00] [main/WARN]: careful"),
            LogLineKind::Warning
        );
        assert_eq!(
            log_line_kind("[12:00:00] [main/INFO]: hello"),
            LogLineKind::Info
        );
        assert_eq!(
            log_line_kind("java.lang.NullPointerException: boom"),
            LogLineKind::Error
        );
        assert_eq!(
            log_line_kind("Caused by: java.io.IOException"),
            LogLineKind::Caused
        );
        assert_eq!(
            log_line_kind("Description: Manually triggered debug crash"),
            LogLineKind::Header
        );
        assert_eq!(log_line_kind("ordinary message"), LogLineKind::Plain);
    }

    #[test]
    fn tabs_are_expanded_to_the_next_tab_stop() {
        assert_eq!(
            expand_tabs("\tat net.minecraft.Main.main"),
            "    at net.minecraft.Main.main"
        );
        assert_eq!(expand_tabs("ab\tcd"), "ab  cd");
        assert_eq!(expand_tabs("abcd\te"), "abcd    e");
        assert_eq!(expand_tabs("plain"), "plain");
    }

    #[test]
    fn the_manual_debug_rule_is_not_drawn_twice() {
        assert!(
            reason_rows(&[Reason {
                rule: DEBUG_CRASH,
                fields: Vec::new(),
            }])
            .is_empty()
        );
    }

    #[test]
    fn reasons_keep_their_fields_as_one_row() {
        let rows = reason_rows(&[Reason {
            rule: "TOO_OLD_JAVA",
            fields: vec!["61".to_owned(), String::new(), "extra".to_owned()],
        }]);

        assert_eq!(rows[0].rule, "TOO_OLD_JAVA");
        assert_eq!(rows[0].fields, "61, extra");
    }

    #[test]
    fn the_report_carries_every_rule_with_its_fields() {
        let reasons = format_reasons(&[
            Reason {
                rule: "OUT_OF_MEMORY",
                fields: vec!["4096M".to_owned()],
            },
            Reason {
                rule: "DEBUG_CRASH",
                fields: Vec::new(),
            },
        ]);

        assert_eq!(reasons, "OUT_OF_MEMORY: 4096M\nDEBUG_CRASH");
    }

    #[test]
    fn showing_a_report_formats_the_two_memory_fields_and_the_exit_line() {
        let mut crash = Crash::default();
        crash.show(&report());

        assert!(crash.visible);
        assert_eq!(crash.instance_name, "New World");
        assert_eq!(crash.loader, ModLoaderKind::Fabric);
        assert_eq!(crash.allocated_memory, "4.00 GB");
        assert_eq!(crash.total_memory, "8.00 GB");
        assert_eq!(crash.java_version, "21");
        assert_eq!(crash.exit_code, "exit code: 1 (APPLICATION_ERROR)");
        assert_eq!(crash.exit_code_number, "1");
        assert_eq!(crash.exit_kind, Some(ExitType::ApplicationError));
        assert_eq!(crash.keywords, "OutOfMemoryError, heap");
        assert_eq!(crash.report_path, "/tmp/crash-2026-01-01.txt");
        assert_eq!(crash.detail_lines.len(), 2);
        assert_eq!(
            crash.detail_lines[1].text,
            "    at net.minecraft.Main.main(Main.java:1)"
        );
        assert_eq!(crash.detail_lines[1].kind, LogLineKind::Stack);
    }

    #[test]
    fn a_platform_that_reports_no_memory_or_java_draws_a_dash() {
        let mut crash = Crash::default();
        crash.show(&CrashReport {
            total_memory_bytes: 0,
            java_version: String::new(),
            exit_code: None,
            report_path: None,
            ..report()
        });

        assert_eq!(crash.total_memory, "--");
        assert_eq!(crash.java_version, "--");
        // No code, so the report's line is the kind alone and the panel draws it
        // as an exit without a code.
        assert_eq!(crash.exit_code, "APPLICATION_ERROR");
        assert_eq!(crash.exit_code_number, "");
        assert_eq!(crash.report_path, "");
    }

    #[test]
    fn closing_keeps_the_report_for_the_notice_that_raised_it() {
        let mut crash = Crash::default();
        crash.show(&report());

        crash.close();

        assert!(!crash.visible);
        assert_eq!(crash.instance_name, "New World");
    }

    #[test]
    fn the_panels_rows_borrow_the_projection() {
        let mut crash = Crash::default();
        crash.show(&report());

        let reasons = crash.reason_items();
        let lines = crash.detail_lines();

        assert_eq!(reasons[0].rule, "OUT_OF_MEMORY");
        assert_eq!(reasons[0].fields, "4096M");
        assert_eq!(lines[0].kind, LogLineKind::Header);
    }

    #[test]
    fn a_normal_exit_posts_no_notice() {
        let mut binding = CrashBinding::new();

        assert!(
            binding
                .crashed(&SessionEvent::Exited {
                    instance: instance(),
                    abnormal: false,
                    crash: None,
                })
                .is_none()
        );
        assert!(!binding.activated());
        assert!(!binding.crash.visible);
    }

    #[test]
    fn a_crash_posts_the_notice_and_its_click_raises_the_overlay() {
        let mut binding = CrashBinding::new();

        let notice = binding
            .crashed(&SessionEvent::Exited {
                instance: instance(),
                abnormal: true,
                crash: Some(Box::new(report())),
            })
            .expect("a crash posts a notice");

        assert_eq!(notice.kind, NoticeKind::GameCrashed);
        assert_eq!(notice.args, vec!["New World".to_owned()]);
        // The overlay is not up until the notice is clicked.
        assert!(!binding.crash.visible);
        assert!(!binding.activated());

        // The centre runs the action when the notice is activated.
        (notice.action.expect("the notice is clickable"))();

        assert!(binding.activated());
        assert!(binding.crash.visible);
        assert_eq!(binding.crash.instance_name, "New World");

        // The slot is drained, so a second activation raises nothing again.
        assert!(!binding.activated());
    }

    #[test]
    fn the_layers_close_call_hides_the_overlay() {
        let mut binding = CrashBinding::new();
        binding.crash.show(&report());

        let _ = binding.update(Message::Close);

        assert!(!binding.crash.visible);
    }
}
