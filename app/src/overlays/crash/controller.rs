// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/crash/` and `globals/crash.slint`: the crash overlay — the report
//! a game that died abnormally leaves behind, the notice it posts, and the
//! combined report the panel's one button writes.
//!
//! The Slint controller read the launch crate's session events, logged the crash,
//! posted a `GameCrashed` notice whose click raised the overlay, and wrote one
//! report with everything a helper needs. Nothing of that is a widget, so all of
//! it is here; [`CrashBinding`] owns one [`Crash`] projection of a
//! [`CrashReport`], rebuilt when the overlay is raised.
//!
//! # What the Slint controller did, and where each becomes
//!
//! * `setup`'s `on_close` and `on_open_report` — [`Message::Close`] and
//!   [`Message::OpenReport`], the two things the layer reports.
//! * `show`, which wrote twenty `CrashState` properties — `Crash::show`, the
//!   same writes against the projection. `exit-code` is kept apart from the
//!   panel's `exit-code-number`/`exit-kind` because the `.slint` kept it apart:
//!   the panel builds its own sentence through `CrashText.exit-line`, and the
//!   combined report carries the raw line.
//! * `setup`'s `sessions::observe` — [`CrashBinding::crashed`]. The one
//!   subscriber to `launch::running` is `crate::services::accounts`'s subscription, so
//!   the shell hands each event to both areas, which is what the Slint
//!   `observe` registry fanned out to. The log line stays with the crash: it is
//!   logged when the crash is posted, not when the report is opened.
//! * `reason_items`, `detail_lines`, `expand_tabs` and `log_line_kind` —
//!   [`Crash::reason_items`], [`Crash::detail_lines`], [`expand_tabs`] and
//!   [`log_line_kind`]. `CrashText`'s own pure functions (`summary`,
//!   `reason-line`, `exit-line`, `exit-kind`, `line-color`, `line-italic`) are
//!   `crash_panel`'s, since the panel is their only caller.
//! * `format_reasons`, the untranslated `RULE: fields` list the report carries —
//!   [`format_reasons`].
//! * `open_report`, which wrote the combined report into the launcher's log
//!   directory and opened it — [`Crash::open_report`], the same two steps with
//!   the same two failures logged.
//!
//! # What is the caller's
//!
//! * The notice. `notifications::send(ui, notice)` posted it into the Slint
//!   global; here the centre is `crate::services::notifications::Notifications`, so
//!   [`CrashBinding::crashed`] returns the notice and the shell pushes it.
//! * The click. `NoticeAction` is a `Box<dyn FnOnce() + Send>`, which cannot
//!   produce a message, so the closure it builds only leaves the report in
//!   [`CrashBinding::clicked`]; the shell calls [`CrashBinding::activated`]
//!   right after routing a notification activation, which raises the overlay if
//!   the click left one.
//! * The exit animation. `CrashRoot` records it as its caller's: the container
//!   slides in over 800ms and out over 500ms with four tinted sheets ahead of
//!   it, and iced has no subtree transform, so the layer is at its resting place
//!   and appears and disappears with `visible`.
//!
//! # Gaps
//!
//! * **The panel's two row lists.** `CrashPanel::reason_items` and
//!   `detail_lines` take `&'a [CrashReason<'a>]` / `&'a [CrashLogLine<'a>]` — a
//!   *borrowed array* of rows whose own fields are borrowed. [`Crash`] owns its
//!   strings (the report's text is not `'static`), so the array can only be
//!   built per frame, and a `view` cannot return an element borrowing a local —
//!   `E0515`. The same wall stands in front of every `iced-ui` overlay that
//!   takes a row slice (`Pagination::pages`, `FilterPanel::chips`,
//!   `AccountSummary::others`, `MultiplayerManager::players`); the app layer's
//!   own components already take the rows by value (`QuickJoinPanel::worlds`),
//!   which is the shape this needs. Until the component owns its rows,
//!   [`Crash::reason_items`] and [`Crash::detail_lines`] are the bridge, and
//!   [`CrashBinding`] keeps the overlay's `visible`/`instance-name` half.
//! * **The entrance and the exit.** See above: `CrashRoot` appears and
//!   disappears rather than travelling, and `disappeared` — the callback that
//!   unmounts the layer once the exit has been drawn — has no counterpart, since
//!   nothing animates.
//! * **A translated summary.** `CrashText.summary` translated the one cause the
//!   launcher knows; `crash_panel::summary` hands the catalogue's source back
//!   unchanged, so until the i18n runtime is used from the panel the game's own
//!   English text is what a translated build shows.
//! * **The report's own `details`.** Only the combined report reads them; the
//!   panel draws [`Crash::detail_lines`]. They are kept because dropping them
//!   would drop a section of the file the user is asked to send.

// The shell that routes these messages is the composition root, which has not
// wired the controllers yet; the allow goes away with the last area.
#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use crate::overlays::crash::crash_panel::{CrashLogLine, CrashReason};
use iced::Task;
use launch::crash::{CrashReport, Reason};
use launch::running::SessionEvent;
use shared::notification::{Notice, NoticeKind};

/// Tabs become spaces: Slint skips a control character's glyph but keeps the
/// advance of the missing glyph it was shaped as, which is no tab stop.
const TAB_WIDTH: usize = 4;

/// `CrashText.reason`: the manual-debug rule repeats the summary the report
/// already showed, so its row is the one the panel is not given.
const DEBUG_CRASH: &str = "DEBUG_CRASH";

/// `CrashState`, projected: what the panel draws and what the combined report is
/// written from.
///
/// A field that is not here is one neither the panel nor the report reads.
/// `mono-family` is not one: Slint needed it named at runtime, and iced's
/// [`Tokens::mono_font`](crate::graphics::Tokens::mono_font) already resolves the
/// embedded face.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Crash {
    /// `visible`: up until the layer is dismissed.
    pub visible: bool,
    /// `instance-name`.
    pub instance_name: String,
    /// `loader`, empty for vanilla.
    pub loader: String,
    /// `minecraft-version`.
    pub minecraft_version: String,
    /// `launcher-version`.
    pub launcher_version: String,
    /// `allocated-memory`, formatted.
    pub allocated_memory: String,
    /// `total-memory`, formatted, or `--` when the platform could not report it.
    pub total_memory: String,
    /// `java-version`, or `--` when the report has none.
    pub java_version: String,
    /// `summary`: one line naming the crash.
    pub summary: String,
    /// `exit-code`: the raw exit line, which only the combined report carries.
    pub exit_code: String,
    /// `exit-code-number`, empty when the platform reported none.
    pub exit_code_number: String,
    /// `exit-kind`, which the panel translates.
    pub exit_kind: String,
    /// `reasons`: the matched rules as `RULE: fields` lines, untranslated, which
    /// is what the combined report is read for.
    pub reasons: String,
    /// `reason-items`: the same matches as rows, so the panel can name each rule
    /// without parsing the line back apart.
    pub reason_items: Vec<ReasonRow>,
    /// `keywords`, comma-separated.
    pub keywords: String,
    /// `report-path`: the game's own report, empty when it wrote none.
    pub report_path: String,
    /// `details`: the crash report or the log tail, kept for the combined report.
    pub details: String,
    /// `detail-lines`: the same text split into rows and tagged by colour.
    pub detail_lines: Vec<LogLineRow>,
    /// `game-console`: the captured stdout and stderr before the crash.
    pub game_console: String,
    /// `game-log`: the tail of `logs/latest.log`.
    pub game_log: String,
}

/// One `CrashReason` row, with its two strings owned: the report's rules are not
/// `'static`, and the row outlives the frame the projection was built in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReasonRow {
    /// `rule`, e.g. `"OUT_OF_MEMORY"`.
    pub rule: String,
    /// `fields`: the captured groups, empty strings dropped, joined by a comma.
    pub fields: String,
}

/// One `CrashLogLine` row, with its text owned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogLineRow {
    /// `text`, with its tabs expanded.
    pub text: String,
    /// `kind`, which decides the colour and the italic face.
    pub kind: &'static str,
}

impl Crash {
    /// `show`: writes the report into the projection and raises the overlay.
    ///
    /// The two memory fields are formatted here rather than in the panel because
    /// the `.slint` formatted them in Rust: Slint cannot print a fixed number of
    /// decimals.
    pub fn show(&mut self, report: &CrashReport) {
        self.instance_name.clone_from(&report.instance_name);
        self.loader.clone_from(&report.loader);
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
        self.exit_kind = report.exit_type.as_str().to_owned();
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

    /// `close`: hides the overlay, keeping the report it holds so the same crash
    /// can be reopened from its notice while the notice is still up.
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
            .loader(self.loader.clone())
            .minecraft_version(self.minecraft_version.clone())
            .launcher_version(self.launcher_version.clone())
            .allocated_memory(self.allocated_memory.clone())
            .total_memory(self.total_memory.clone())
            .java_version(self.java_version.clone())
            .summary(self.summary.clone())
            .exit_code_number(self.exit_code_number.clone())
            .exit_kind(self.exit_kind.clone())
            .reason_items(self.reason_items())
            .keywords(self.keywords.clone())
            .detail_lines(self.detail_lines());

        let body = panel.view(tokens);

        OverlayPanel::new(tokens, body)
            .window_size(window_size)
            .panel_visible(self.visible)
            .panel_background(tokens.base)
            .on_closed(Message::Close)
            .view()
    }

    /// `CrashState.reason-items`, as the panel's rows.
    ///
    /// The panel owns them now, so a caller can build it and hand the element on
    /// without keeping the store alive.
    pub fn reason_items(&self) -> Vec<CrashReason> {
        self.reason_items
            .iter()
            .map(|row| CrashReason {
                rule: row.rule.clone(),
                fields: row.fields.clone(),
            })
            .collect()
    }

    /// `CrashState.detail-lines`, as the panel's borrowed rows.
    pub fn detail_lines(&self) -> Vec<CrashLogLine> {
        self.detail_lines
            .iter()
            .map(|row| CrashLogLine {
                text: row.text.clone(),
                kind: row.kind.to_owned(),
            })
            .collect()
    }

    /// `open-report`: writes one report with everything a helper needs and opens
    /// it.
    ///
    /// Opening the game's own report alone would throw away what led to it, so
    /// the file carries the diagnosis, both logs and the collected details. A
    /// failure to write is logged and returns; a failure to open is only warned
    /// about, because the file the message names is already there.
    pub fn open_report(&self) {
        let source = crate::usecases::crash_report::Source {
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

        let file = match crate::usecases::crash_report::write(&directory, &source) {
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
    /// `close`: a press on the strip beside the panel.
    Close,
    /// `open-report`: the panel's one button.
    OpenReport,
}

/// The overlay's own state and the two things that reach out of it.
///
/// The report the panel draws lives here; the notice a crash posts and the
/// report its click leaves behind are the edge. `NoticeAction` runs on whatever
/// thread the centre activates it on and cannot produce a message, so the
/// click's only way back is a slot the shell drains — see this module's gaps.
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
fn log_line_kind(line: &str) -> &'static str {
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
        return "plain";
    }
    if trimmed.starts_with("at ") || (trimmed.starts_with("... ") && trimmed.ends_with(" more")) {
        return "stack";
    }
    if trimmed.starts_with("Caused by:") {
        return "caused";
    }
    if trimmed.starts_with("Suppressed:") || trimmed.starts_with("//") {
        return "muted";
    }
    if trimmed.starts_with("----")
        || trimmed.starts_with("#@!@#")
        || trimmed.starts_with("Description:")
        || trimmed.starts_with("Time:")
        || trimmed.starts_with("Stacktrace:")
        || trimmed.starts_with("-- ")
    {
        return "header";
    }
    if trimmed.contains("/ERROR]") || trimmed.contains("[ERROR]") || trimmed.contains("| ERROR") {
        return "error";
    }
    if trimmed.contains("/WARN]") || trimmed.contains("[WARN]") || trimmed.contains("| WARN") {
        return "warning";
    }
    if trimmed.contains("/INFO]") || trimmed.contains("[INFO]") || trimmed.contains("| INFO") {
        return "info";
    }
    if trimmed.contains("/DEBUG]") || trimmed.contains("[DEBUG]") || trimmed.contains("| DEBUG") {
        return "debug";
    }
    if trimmed.contains("/TRACE]") || trimmed.contains("[TRACE]") || trimmed.contains("| TRACE") {
        return "trace";
    }
    if trimmed.contains("Exception") || trimmed.contains("Error") {
        return "error";
    }

    "plain"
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
            "stack"
        );
        assert_eq!(log_line_kind("... 3 more"), "stack");
    }

    #[test]
    fn log_levels_and_exceptions_get_their_own_colours() {
        assert_eq!(
            log_line_kind("[12:00:00] [Render thread/ERROR]: boom"),
            "error"
        );
        assert_eq!(log_line_kind("[12:00:00] [main/WARN]: careful"), "warning");
        assert_eq!(log_line_kind("[12:00:00] [main/INFO]: hello"), "info");
        assert_eq!(
            log_line_kind("java.lang.NullPointerException: boom"),
            "error"
        );
        assert_eq!(log_line_kind("Caused by: java.io.IOException"), "caused");
        assert_eq!(
            log_line_kind("Description: Manually triggered debug crash"),
            "header"
        );
        assert_eq!(log_line_kind("ordinary message"), "plain");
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
        assert_eq!(crash.allocated_memory, "4.00 GB");
        assert_eq!(crash.total_memory, "8.00 GB");
        assert_eq!(crash.java_version, "21");
        assert_eq!(crash.exit_code, "exit code: 1 (APPLICATION_ERROR)");
        assert_eq!(crash.exit_code_number, "1");
        assert_eq!(crash.exit_kind, "APPLICATION_ERROR");
        assert_eq!(crash.keywords, "OutOfMemoryError, heap");
        assert_eq!(crash.report_path, "/tmp/crash-2026-01-01.txt");
        assert_eq!(crash.detail_lines.len(), 2);
        assert_eq!(
            crash.detail_lines[1].text,
            "    at net.minecraft.Main.main(Main.java:1)"
        );
        assert_eq!(crash.detail_lines[1].kind, "stack");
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
        assert_eq!(lines[0].kind, "header");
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
