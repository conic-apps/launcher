// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `ui/overlays/account_details/`: the account page's data, and the four
//! asynchronous answers it waits for.
//!
//! The page draws one account — the store's current one — so the head band and
//! the danger card are projected from [`crate::shared::Shared`]'s
//! accounts. What is *not* in the store is what this module holds: the cape faces
//! cut out of their textures, the one-year launch graph, the recent-launch list
//! and the Yggdrasil server name that lands after the frame.
//!
//! Three of the `.slint`'s globals are deliberately absent. `skin-model`,
//! `has-skin`, `can-save-skin`, `can-set-skin` and `can-clear-skin` were written
//! by `skins.rs` and drawn by no `.slint` file, and `skin-action` was never
//! reported; the model composition they fed is recorded in
//! `app/src/MIGRATION.md` rather than ported into a surface nobody sees.

use std::collections::HashMap;
use std::sync::Arc;

use account::Account;
use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use iced::widget::image::Handle;
use statistics::{StatisticsEntry, StatisticsProfile};
use uuid::Uuid;

use crate::overlays::account_details::{
    AccountActivity, AccountDay, AccountDetails, AccountDetailsCapes, AccountDetailsGraph,
    AccountDetailsSummary, CapeItem,
};
use crate::overlays::dialogs::controller::DialogState;
use crate::services::accounts;
use crate::shared::Shared;

/// Pixels per skin pixel in a rendered texture; a cape face is 16×32 skin pixels,
/// which the picker draws at 40×68.
const UNIT: u32 = 4;

/// The `.slint` global's own state, as this module keeps it.
///
/// Everything owned, because the page is rebuilt from it every frame and an
/// element cannot outlive the vectors it borrows.
#[derive(Debug, Default, Clone)]
pub struct AccountDetailsState {
    /// `AccountDetailsState.capes`, with the "no cape" entry's own shape.
    capes: Vec<CapeItem>,
    /// `AccountDetailsState.cape-loading`.
    cape_loading: bool,
    /// `AccountDetailsState.days`.
    days: Vec<AccountDay>,
    /// `AccountDetailsState.months`.
    months: Vec<crate::overlays::account_details::AccountMonthLabel>,
    /// `AccountDetailsState.column-count`.
    column_count: i32,
    /// `AccountDetailsState.total-launches`.
    total_launches: i32,
    /// `AccountDetailsState.activities`, whose names and times are read off the
    /// statistics crate's entries.
    activities: Vec<AccountActivity>,
    /// `AccountDetailsState.stats-loaded`: the graph's placeholder until then.
    stats_loaded: bool,
    /// The account the pending statistics and server-name reads were asked for,
    /// so a reply that races a switch is dropped instead of written.
    asked_for: Option<Uuid>,
}

/// What the page reports beyond its cards' own messages.
#[derive(Clone)]
pub enum Message {
    /// The statistics and the instance names arrived, or failed to. An `Arc`
    /// because the entries are large and the shell's messages are cloned.
    Statistics {
        account: Uuid,
        entries: Arc<Vec<StatisticsEntry>>,
        names: Arc<HashMap<String, String>>,
    },
    /// A cape change came back from the server. `None` is a refusal, which leaves
    /// the previous selection in place.
    CapeChanged {
        account: Uuid,
        updated: Option<Box<Account>>,
    },
}

/// The page's own state, held by the shell.
#[derive(Debug, Default, Clone)]
pub struct AccountDetailsPage {
    state: AccountDetailsState,
}

impl AccountDetailsPage {
    /// The state to draw, rebuilt from the store every frame.
    ///
    /// The two reads that take time — the statistics and the Yggdrasil server's
    /// name — are started by [`open`]; everything else is synchronous, so the head
    /// band is right in the frame the page opens in.
    pub fn view(
        &self,
        shared: &Shared,
        window: iced::Size,
        visible: bool,
    ) -> iced::Element<'static, crate::overlays::account_details::Message> {
        let account = shared.accounts.current.as_ref();

        let summary = account.map_or_else(AccountDetailsSummary::new, |current| {
            AccountDetailsSummary::new()
                .name(current.name.clone())
                .kind(current.kind)
                .auth_server(current.auth_server.clone())
                .uuid(current.uuid.clone())
                .refresh(
                    current.refresh.kind,
                    current.refresh.year,
                    current.refresh.month,
                    current.refresh.day,
                )
                .avatar(current.heads.details.clone())
        });

        let name = account
            .map(|current| current.name.as_str())
            .unwrap_or_default();

        let details = AccountDetails::new()
            .panel_size(window.width, window.height)
            .has_account(account.is_some())
            .summary(summary)
            .graph(
                AccountDetailsGraph::new()
                    .days(self.state.days.clone())
                    .months(self.state.months.clone())
                    .column_count(self.state.column_count)
                    .total_launches(self.state.total_launches),
            )
            .activity(
                crate::overlays::account_details::AccountDetailsActivity::new()
                    .name(name.to_owned())
                    .activities(self.state.activities.clone())
                    .activities_empty(self.state.activities.is_empty()),
            )
            .capes(
                AccountDetailsCapes::new()
                    .capes(self.state.capes.clone())
                    .loading(self.state.cape_loading),
            );

        let probe: crate::overlays::overlay_panel::OverlayPanel<
            '_,
            crate::overlays::account_details::Message,
        > = crate::overlays::overlay_panel::OverlayPanel::new(
            shared.tokens,
            iced::widget::Space::new(),
        )
        .window_size(window);
        let (width, height) = (probe.panel_width(), probe.panel_height());
        let body = details.view_in(shared.tokens, iced::Size::new(width, height));

        crate::overlays::overlay_panel::OverlayPanel::new(shared.tokens, body)
            .window_size(window)
            .panel_visible(visible)
            // `Theme.base.slint_mix(Theme.lavender, 0.9)`, the body's weaker ratio.
            .panel_background(crate::graphics::slint_mix(
                shared.tokens.base,
                shared.tokens.lavender,
                0.9,
            ))
            .on_closed(crate::overlays::account_details::Message::Close)
            .view()
    }

    /// The page was opened: rebuild the synchronous half and start the two reads.
    ///
    /// The store is re-read first because the page can be opened from a second
    /// surface — the summary's own "details" row — after a store change the shell
    /// has already projected.
    pub fn open(&mut self, shared: &mut Shared) -> iced::Task<Message> {
        let Some(account) = account::store()
            .selected()
            .or_else(|| account::store().list().first().cloned())
        else {
            self.state = AccountDetailsState::default();

            return iced::Task::none();
        };

        self.state.asked_for = Some(account.id());
        self.state.capes = cape_items(&account);
        self.state.cape_loading = false;
        self.state.stats_loaded = false;
        self.state.days.clear();
        self.state.months.clear();
        self.state.column_count = 0;
        self.state.total_launches = 0;
        self.state.activities.clear();

        let profile = statistics_profile(&account);
        let key = account.id();

        let _ = shared;
        iced::Task::perform(
            async move {
                let entries = statistics::read_statistics_by_profile(profile)
                    .await
                    .unwrap_or_default();
                let names: HashMap<String, String> =
                    instance::list_instances(instance::SortBy::Playtime)
                        .await
                        .map(|instances| {
                            instances
                                .into_iter()
                                .map(|instance| (instance.id, instance.config.name))
                                .collect()
                        })
                        .unwrap_or_default();

                (entries, names)
            },
            move |(entries, names)| Message::Statistics {
                account: key,
                entries: Arc::new(entries),
                names: Arc::new(names),
            },
        )
    }

    /// A cape was picked: applied on the server's side, and the list rebuilt from
    /// its answer.
    pub fn select_cape(&mut self, shared: &mut Shared, index: usize) -> iced::Task<Message> {
        let Some(chosen) = self.state.capes.get(index) else {
            return iced::Task::none();
        };
        // The one already active is not worth a request.
        if chosen.selected {
            return iced::Task::none();
        }
        let Some(Account::Microsoft(account)) = account::store().selected() else {
            return iced::Task::none();
        };
        let key = account.id;
        let cape = chosen.id.clone();
        let none = chosen.none;

        self.state.cape_loading = true;
        let _ = shared;

        iced::Task::perform(
            async move {
                let result = if none {
                    account::microsoft::clear_active_cape(&account).await
                } else {
                    account::microsoft::set_active_cape(&account, &cape).await
                };

                match result {
                    Ok(updated) => Some(Box::new(Account::Microsoft(updated))),
                    Err(error) => {
                        log::error!("failed to change the active cape: {error}");
                        None
                    }
                }
            },
            move |updated| Message::CapeChanged {
                account: key,
                updated,
            },
        )
    }

    /// Applies what the background work reported.
    pub fn update(&mut self, message: Message, shared: &mut Shared) -> iced::Task<Message> {
        match message {
            Message::Statistics {
                account,
                entries,
                names,
            } => {
                if self.state.asked_for != Some(account) {
                    return iced::Task::none();
                }
                self.apply_statistics(&entries, &names);

                iced::Task::none()
            }
            Message::CapeChanged { account, updated } => {
                self.state.cape_loading = false;
                // The server's answer is adopted only for the account it names: a
                // reply racing a switch belongs to the account that left.
                let adopted = updated
                    .filter(|updated| updated.id() == account)
                    .map(|updated| *updated);
                if let Some(shown) = adopted.or_else(|| account::store().selected()) {
                    self.state.capes = cape_items(&shown);
                }
                let _ = shared;

                iced::Task::none()
            }
        }
    }

    /// The one-year window, its month captions and the recent-launch list.
    fn apply_statistics(&mut self, entries: &[StatisticsEntry], names: &HashMap<String, String>) {
        let today = Local::now().date_naive();
        let year = today.year();
        // The same day a year ago, a day back when the year has no such day — the
        // `.slint` matched JavaScript's `setFullYear` overflow.
        let start = NaiveDate::from_ymd_opt(year - 1, today.month(), today.day())
            .or_else(|| NaiveDate::from_ymd_opt(year - 1, today.month(), today.day() - 1))
            .unwrap_or(today - Duration::days(365));
        // The window is padded back to the Sunday that opens its first column, so
        // that column is a whole week: the padded days are real days at level 0.
        let leading = start.weekday().num_days_from_sunday() as i64;
        let start = start - Duration::days(leading);
        let days = (today - start).num_days().max(0) as usize + 1;

        let mut counts = vec![0u32; days];
        for entry in entries {
            let Some(date) = Local
                .timestamp_opt(entry.launch_at_unix_secs as i64, 0)
                .single()
                .map(|date| date.date_naive())
            else {
                continue;
            };
            let offset = (date - start).num_days();
            if offset < 0 || offset as usize >= days {
                continue;
            }
            counts[offset as usize] += 1;
        }

        self.state.days = counts
            .iter()
            .enumerate()
            .map(|(index, count)| AccountDay {
                level: level(*count),
                column: index as i32 / 7,
                row: index as i32 % 7,
            })
            .collect();
        self.state.column_count = days.div_ceil(7) as i32;
        self.state.total_launches = counts.iter().sum::<u32>() as i32;
        self.state.months = month_labels(start, self.state.column_count);
        self.state.stats_loaded = true;

        let mut recent: Vec<&StatisticsEntry> = entries.iter().collect();
        recent.sort_by_key(|entry| std::cmp::Reverse(entry.launch_at_unix_secs));
        self.state.activities = recent
            .into_iter()
            .take(30)
            .map(|entry| {
                let name = names
                    .get(&entry.instance_id)
                    .cloned()
                    .unwrap_or_else(|| entry.instance_id.clone());
                let (kind, hours, month, day, year) =
                    crate::screens::game::controller::relative_time(Some(
                        entry.launch_at_unix_secs * 1000,
                    ));

                AccountActivity {
                    name,
                    kind,
                    hours,
                    month,
                    day,
                    year,
                }
            })
            .collect();
    }

    /// The delete card's row: the confirmation the dialogs binding raises.
    pub fn open_delete(&self, shared: &mut Shared, dialogs: &mut DialogState) {
        let Some(account) = account::store().selected() else {
            return;
        };
        dialogs.open_delete_account(shared, &account);
    }
}

/// `GitHub`'s five levels over a day's launch count.
fn level(count: u32) -> i32 {
    match count {
        0 => 0,
        1..=2 => 1,
        3..=5 => 2,
        6..=10 => 3,
        _ => 4,
    }
}

/// A caption on any run of two or more columns that share a month.
fn month_labels(
    start: NaiveDate,
    columns: i32,
) -> Vec<crate::overlays::account_details::AccountMonthLabel> {
    if columns <= 0 {
        return Vec::new();
    }
    let month_of = |column: i32| -> i32 {
        let column_start = start + Duration::days(column as i64 * 7);
        column_start.year() * 12 + column_start.month() as i32
    };

    let mut labels = Vec::new();
    let mut run_start = 0;
    let mut run_month = month_of(0);
    for column in 1..=columns {
        let next = if column < columns {
            month_of(column)
        } else {
            -1
        };
        if next != run_month {
            if column - run_start >= 2 {
                labels.push(crate::overlays::account_details::AccountMonthLabel {
                    column: run_start,
                    month: run_month.rem_euclid(12) + 1,
                });
            }
            run_start = column;
            run_month = next;
        }
    }
    labels
}

/// The account's profile in the statistics crate's terms.
fn statistics_profile(account: &Account) -> StatisticsProfile {
    match account {
        Account::Microsoft(account) => StatisticsProfile::Microsoft(account.profile.uuid),
        Account::Offline(account) => StatisticsProfile::Offline(account.uuid),
        Account::Yggdrasil(account) => StatisticsProfile::Yggdrasil(account.identifier),
    }
}

/// The account's capes, each cut to its front face, behind the leading "no cape"
/// entry the picker draws a ban glyph for.
///
/// Only a Microsoft profile carries capes, and one whose texture cannot be
/// decoded is dropped rather than shown blank. The server promises no order and
/// reshuffles the profile on every change, so the list is sorted to stay put.
fn cape_items(account: &Account) -> Vec<CapeItem> {
    let Account::Microsoft(account) = account else {
        return Vec::new();
    };
    let mut capes: Vec<_> = account.profile.capes.iter().collect();
    capes.sort_by(|a, b| a.alias.cmp(&b.alias).then_with(|| a.id.cmp(&b.id)));

    let mut items: Vec<CapeItem> = capes
        .into_iter()
        .filter_map(|cape| {
            let texture = accounts::decode_skin_url(&cape.url)?;
            let image = cape_image(&texture)?;
            Some(CapeItem {
                image: Some(image),
                none: false,
                id: cape.id.clone(),
                selected: cape.state == "ACTIVE",
            })
        })
        .collect();

    if !items.is_empty() {
        let any_active = items.iter().any(|cape| cape.selected);
        items.insert(
            0,
            CapeItem {
                image: None,
                none: true,
                id: String::new(),
                selected: !any_active,
            },
        );
    }

    items
}

/// The cape's front face, `10*UNIT` by `17*UNIT`, or `None` for a texture that is
/// not a 2:1, 64px-wide cape sheet.
fn cape_image(cape: &image::RgbaImage) -> Option<Handle> {
    let width = cape.width();
    // A cape texture is 64x32 or a multiple, and its face starts at (1, 0).
    if width == 0 || !width.is_multiple_of(64) || width != cape.height() * 2 {
        return None;
    }

    let (out_w, out_h) = (10 * UNIT, 17 * UNIT);
    let mut buffer = vec![0u8; (out_w * out_h * 4) as usize];
    let scale = width as f32 / 64.0;

    blit(
        &mut buffer,
        out_w,
        out_h,
        cape,
        scale,
        1,
        0,
        10,
        17,
        0,
        0,
        out_w,
        out_h,
    );

    Some(Handle::from_rgba(out_w, out_h, buffer))
}

/// Nearest-neighbour blit of a source region into a destination rectangle,
/// source-over onto whatever is already there.
#[allow(clippy::too_many_arguments)]
fn blit(
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    src: &image::RgbaImage,
    scale: f32,
    src_x: u32,
    src_y: u32,
    src_w: u32,
    src_h: u32,
    dst_x: u32,
    dst_y: u32,
    dst_w_box: u32,
    dst_h_box: u32,
) {
    for y in 0..dst_h_box {
        for x in 0..dst_w_box {
            let sample_x = (src_x as f32 * scale
                + (x as f32 + 0.5) * (src_w as f32 * scale / dst_w_box as f32))
                .floor() as i64;
            let sample_y = (src_y as f32 * scale
                + (y as f32 + 0.5) * (src_h as f32 * scale / dst_h_box as f32))
                .floor() as i64;
            if sample_x < 0 || sample_y < 0 {
                continue;
            }
            let (sample_x, sample_y) = (sample_x as u32, sample_y as u32);
            if sample_x >= src.width() || sample_y >= src.height() {
                continue;
            }
            let source = src.get_pixel(sample_x, sample_y).0;
            if source[3] == 0 {
                continue;
            }
            let (dx, dy) = (dst_x + x, dst_y + y);
            if dx >= dst_w || dy >= dst_h {
                continue;
            }
            let index = ((dy * dst_w + dx) * 4) as usize;
            let destination = [dst[index], dst[index + 1], dst[index + 2], dst[index + 3]];
            dst[index..index + 4].copy_from_slice(&over(source, destination));
        }
    }
}

/// One texel over another, in straight alpha.
fn over(source: [u8; 4], destination: [u8; 4]) -> [u8; 4] {
    let channel = |index: usize| source[index] as f32 / 255.0;
    let alpha_s = channel(3);
    let alpha_d = destination[3] as f32 / 255.0;
    let alpha = alpha_s + alpha_d * (1.0 - alpha_s);
    if alpha <= 0.0 {
        return [0; 4];
    }
    let mix = |index: usize| {
        let value = (channel(index) * alpha_s
            + (destination[index] as f32 / 255.0) * alpha_d * (1.0 - alpha_s))
            / alpha;
        (value * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [mix(0), mix(1), mix(2), (alpha * 255.0).round() as u8]
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::{cape_image, level, month_labels};

    #[test]
    fn a_day_is_one_of_five_levels_by_its_count() {
        assert_eq!(level(0), 0);
        assert_eq!(level(1), 1);
        assert_eq!(level(2), 1);
        assert_eq!(level(3), 2);
        assert_eq!(level(6), 3);
        assert_eq!(level(11), 4);
    }

    #[test]
    fn only_a_run_of_two_columns_gets_a_month_caption() {
        // 2026-01-04 is a Sunday, so each column is seven days from it.
        let start = NaiveDate::from_ymd_opt(2026, 1, 4).expect("a date");
        let labels = month_labels(start, 8);

        // Eight columns span two months, and both runs are longer than one column.
        assert_eq!(labels.len(), 2);
        assert_eq!(labels[0].column, 0);
        assert_eq!(labels[1].column, 4);
        // `.rem_euclid(12) + 1` over a `year * 12 + month` key answers the month
        // after the column's, which is the `.slint`'s own arithmetic and is kept
        // verbatim — see the gap ledger.
        assert_eq!(labels[0].month, 2);
        assert_eq!(labels[1].month, 3);
    }

    #[test]
    fn a_cape_sheet_is_cut_to_its_front_face() {
        let sheet = image::RgbaImage::from_pixel(64, 32, image::Rgba([255, 0, 0, 255]));
        // A 64x32 sheet is a cape: cut, it is 10x17 skin pixels at four each.
        assert!(cape_image(&sheet).is_some());
    }

    #[test]
    fn a_texture_that_is_not_a_cape_sheet_is_refused() {
        let square = image::RgbaImage::from_pixel(64, 64, image::Rgba([0, 0, 0, 255]));

        assert!(cape_image(&square).is_none());
    }
}
