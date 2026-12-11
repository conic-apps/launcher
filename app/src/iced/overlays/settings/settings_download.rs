// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-download.slint`: concurrent downloads, the speed ladder
//! and the system proxy.
//!
//! The speed cap is one control, not two: the last rung of [`SPEED_STEPS`] is
//! `0`, so "unlimited" is a position on the ladder rather than a separate
//! switch. [`speed_index`] maps a stored rate back onto a rung and
//! [`speed_label`] renders it in the largest unit that keeps it whole; both are
//! `pure function`s in the `.slint` and plain functions here, so the caller can
//! use them to read the same rate back.
//!
//! The `.slint` mirrors `AppConfig.max-download-speed` into a private `speed-step`
//! property because `changed` cannot take a qualified name. The port keeps the
//! same pair as fields, recomputed whenever a new config arrives.
//!
//! `@tr()` strings are the catalogue's source text, which is what the iced
//! frontend draws until an i18n runtime is chosen (`MIGRATION.md`, open
//! decisions).

use crate::iced_frontend::i18n::tr;

use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

use crate::iced_frontend::graphics::components::{SettingGroup, SettingItem, SliderBar, Switch};
use crate::iced_frontend::graphics::theme::Tokens;

/// The section's `padding-left`/`padding-right` and its `spacing: 16px`.
const SECTION_INSET: f32 = 8.0;
const SECTION_SPACING: f32 = 16.0;

/// The rungs sit four times apart rather than evenly: the useful range spans
/// orders of magnitude, and an even track would spend most of its length on
/// rates nobody picks. The trailing `0` lifts the cap.
pub const SPEED_STEPS: [i32; 9] = [
    2048, 8192, 32768, 131072, 524288, 2097152, 8388608, 33554432, 0,
];

/// The rung that lifts the cap.
pub const UNLIMITED_STEP: usize = SPEED_STEPS.len() - 1;

/// `@tr("Download options")` and `@tr("Proxy")`.
fn download_options() -> &'static str {
    tr("SettingsDownload", "Download options")
}
fn proxy() -> &'static str {
    tr("SettingsDownload", "Proxy")
}

/// `@tr("Concurrent downloads")` and `@tr("Max download speed")`.
fn concurrent_downloads() -> &'static str {
    tr("SettingsDownload", "Concurrent downloads")
}
fn max_speed() -> &'static str {
    tr("SettingsDownload", "Max download speed")
}

/// `@tr("Unlimited")`.
fn unlimited() -> &'static str {
    tr("SettingsDownload", "Unlimited")
}

/// `@tr("Use system proxy (requires app restart)")`.
fn use_system_proxy() -> &'static str {
    tr(
        "SettingsDownload",
        "Use system proxy (requires app restart)",
    )
}

/// The rung a stored rate falls on, by geometric neighbour: a rate from before
/// the ladder existed lands on its nearest rung instead of at an end. A rate at
/// or above the top rung reads as unlimited, which is what the downloader does
/// with it anyway, and so does anything it cannot parse.
pub fn speed_index(value: &str) -> usize {
    let Ok(rate) = value.trim().parse::<f64>() else {
        return UNLIMITED_STEP;
    };
    if rate <= 0.0 {
        return UNLIMITED_STEP;
    }
    if rate < 4096.0 {
        return 0;
    }
    if rate < 16384.0 {
        return 1;
    }
    if rate < 65536.0 {
        return 2;
    }
    if rate < 262144.0 {
        return 3;
    }
    if rate < 1048576.0 {
        return 4;
    }
    if rate < 4194304.0 {
        return 5;
    }
    if rate < 16777216.0 {
        return 6;
    }
    7
}

/// A rung as the row reads it back, in the largest unit that keeps it whole.
pub fn speed_label(rate: i32) -> String {
    if rate >= 1048576 {
        return format!("{} MiB/s", (f64::from(rate) / 1048576.0).round() as i64);
    }
    if rate >= 1024 {
        return format!("{} KiB/s", (f64::from(rate) / 1024.0).round() as i64);
    }
    format!("{rate} B/s")
}

/// The `AppConfig` keys this section reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct DownloadConfig<'a> {
    pub concurrent_downloads: bool,
    /// `AppConfig.max-download-speed`, the stored bytes-per-second string.
    pub max_download_speed: &'a str,
    pub use_system_proxy: bool,
}

/// The download section of the settings drawer.
pub struct SettingsDownload<'a> {
    config: DownloadConfig<'a>,
    /// The thumb position, mirroring the stored rate in `AppConfig`.
    speed_step: usize,
}

impl<'a> SettingsDownload<'a> {
    pub fn new(config: DownloadConfig<'a>) -> Self {
        Self {
            config,
            speed_step: speed_index(config.max_download_speed),
        }
    }

    /// `AppConfig`, which the private `speed-step` is derived from.
    pub fn config(mut self, config: DownloadConfig<'a>) -> Self {
        self.config = config;
        self.speed_step = speed_index(config.max_download_speed);
        self
    }

    /// The rung the thumb sits on.
    pub fn speed_step(&self) -> usize {
        self.speed_step
    }

    /// The rung as the row and the slider's own label both read it.
    pub fn speed_readout(&self) -> String {
        if self.speed_step == UNLIMITED_STEP {
            unlimited().to_owned()
        } else {
            speed_label(SPEED_STEPS[self.speed_step])
        }
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        let concurrent = SettingItem::new(tokens, concurrent_downloads())
            .group_first(true)
            .trailing(
                Switch::new(tokens)
                    .checked(self.config.concurrent_downloads)
                    .on_toggle(Message::ConcurrentDownloads(
                        !self.config.concurrent_downloads,
                    )),
            );

        let readout = self.speed_readout();
        let speed = SettingItem::new(tokens, max_speed())
            .description(readout.clone())
            .group_last(true)
            .trailing(
                SliderBar::new(tokens, Message::MaxDownloadSpeed)
                    .min(0)
                    .max(UNLIMITED_STEP as i32)
                    .step(1)
                    .value(self.speed_step as i32)
                    .value_label(readout),
            );

        let options = SettingGroup::new(tokens, [concurrent, speed]).title(download_options());

        let proxy = SettingGroup::new(
            tokens,
            [SettingItem::new(tokens, use_system_proxy())
                .group_first(true)
                .group_last(true)
                .trailing(
                    Switch::new(tokens)
                        .checked(self.config.use_system_proxy)
                        .on_toggle(Message::UseSystemProxy(!self.config.use_system_proxy)),
                )],
        )
        .title(proxy());

        let rows = Column::new()
            .width(Length::Fill)
            .spacing(SECTION_SPACING)
            .push(Element::from(options))
            .push(Element::from(proxy));

        container(rows)
            .width(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: SECTION_INSET,
                bottom: 0.0,
                left: SECTION_INSET,
            })
            .into()
    }
}

/// `SettingsDownload`'s callbacks, each carrying the value the control is being
/// moved to. Every one of them is followed by `AppConfig.changed()`, which is
/// the caller's save.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    /// `Switch.toggled`: `AppConfig.concurrent-downloads`.
    ConcurrentDownloads(bool),
    /// `SliderBar.edited`: the new `AppConfig.max-download-speed`, in
    /// bytes per second, taken from [`SPEED_STEPS`].
    MaxDownloadSpeed(i32),
    /// `Switch.toggled`: `AppConfig.use-system-proxy`.
    UseSystemProxy(bool),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{
        DownloadConfig, Message, SettingsDownload, UNLIMITED_STEP, speed_index, speed_label,
    };
    use crate::iced_frontend::graphics::theme::Tokens;

    fn download(max_download_speed: &'static str) -> SettingsDownload<'static> {
        SettingsDownload::new(DownloadConfig {
            concurrent_downloads: true,
            max_download_speed,
            use_system_proxy: false,
        })
    }

    /// The section is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_section_fills_its_width() {
        let download = download("8388608");
        let section: Element<'_, Message> = download.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// A rung four times the one below it lands on that rung.
    #[test]
    fn a_stored_rate_falls_on_its_rung() {
        assert_eq!(speed_index("2048"), 0);
        assert_eq!(speed_index("5000"), 1);
        assert_eq!(speed_index("8388608"), 6);
    }

    /// A rate the ladder cannot place reads as unlimited, as does an absent one.
    #[test]
    fn an_unplaceable_rate_reads_as_unlimited() {
        assert_eq!(speed_index(""), UNLIMITED_STEP);
        assert_eq!(speed_index("fast"), UNLIMITED_STEP);
        assert_eq!(speed_index("0"), UNLIMITED_STEP);
        assert_eq!(speed_index("999999999"), 7);
        assert_eq!(speed_index("33554432"), 7);
    }

    /// The readout uses the largest unit that keeps the rate whole.
    #[test]
    fn a_rung_reads_back_in_its_largest_unit() {
        assert_eq!(speed_label(2048), "2 KiB/s");
        assert_eq!(speed_label(8388608), "8 MiB/s");
        assert_eq!(speed_label(512), "512 B/s");
        assert_eq!(download("0").speed_readout(), "Unlimited");
        assert_eq!(download("8388608").speed_readout(), "8 MiB/s");
    }
}
