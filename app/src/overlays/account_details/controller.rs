// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The account page's data and the asynchronous answers it waits for.
//!
//! The page draws the store's current account, so the head band is projected from
//! [`crate::shared::Shared`]'s accounts. What the store does not hold lives here:
//! the cape faces cut out of their textures and the one-year launch graph with
//! its recent-launch list.

use std::collections::HashMap;
use std::sync::Arc;

use account::Account;
use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use iced::widget::image::Handle;
use statistics::{StatisticsEntry, StatisticsProfile};
use uuid::Uuid;

use crate::graphics::widgets::display::player_skin;
use crate::overlays::account_details::{
    AccountActivity, AccountDay, AccountDetails, AccountDetailsCapes, AccountDetailsGraph,
    AccountDetailsSummary, ActivityKind, CapeItem,
};
use crate::overlays::dialogs::controller::DialogState;
use crate::shared::Shared;

/// The overlay's own state.
///
/// Owned, because the page is rebuilt from it every frame and an element cannot
/// outlive the vectors it borrows.
#[derive(Debug, Default, Clone)]
pub struct AccountDetailsState {
    capes: Vec<CapeItem>,
    cape_loading: bool,
    days: Vec<AccountDay>,
    months: Vec<crate::overlays::account_details::AccountMonthLabel>,
    column_count: i32,
    total_launches: i32,
    activities: Vec<AccountActivity>,
    /// Whether the graph has real data rather than its placeholder.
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
            // `Theme.base.color_mix(Theme.lavender, 0.9)`, the body's weaker ratio.
            .panel_background(crate::graphics::color_mix(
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
        // The same day a year ago, or a day back when the year has no such day.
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
                let time = crate::screens::game::controller::relative_time(Some(
                    entry.launch_at_unix_secs * 1000,
                ));
                let (kind, hours, month, day, year) = match time {
                    crate::screens::game::RelativeTime::Never => (ActivityKind::Never, 0, 0, 0, 0),
                    crate::screens::game::RelativeTime::JustNow => {
                        (ActivityKind::JustNow, 0, 0, 0, 0)
                    }
                    crate::screens::game::RelativeTime::HoursAgo(hours) => {
                        (ActivityKind::HoursAgo, hours, 0, 0, 0)
                    }
                    crate::screens::game::RelativeTime::Yesterday => {
                        (ActivityKind::Yesterday, 0, 0, 0, 0)
                    }
                    crate::screens::game::RelativeTime::MonthDay { month, day } => {
                        (ActivityKind::MonthDay, 0, month, day, 0)
                    }
                    crate::screens::game::RelativeTime::YearMonthDay { month, day, year } => {
                        (ActivityKind::YearMonthDay, 0, month, day, year)
                    }
                };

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

    /// The delete card's row: raises the delete confirmation.
    pub fn open_delete(&self, shared: &mut Shared, dialogs: &mut DialogState) {
        let Some(account) = account::store().selected() else {
            return;
        };
        dialogs.open_delete_account(shared, &account);
    }
}

/// Five levels over a day's launch count.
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
            let image = player_skin::cape_front(&cape.url)?;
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

use crate::overlays::state::Message as OverlayMessage;
use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::shell::Message as ShellMessage;
use iced::Task;

impl Overlays {
    /// The account page.
    ///
    /// The page draws the account it was opened on; the dialog controller owns the
    /// delete confirmation.
    pub(crate) fn account_details(
        &mut self,
        message: crate::overlays::account_details::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::account_details::Message as Page;

        match message {
            Page::Close => {
                self.account_panels.details_open = false;

                Task::none()
            }
            Page::Capes(
                crate::overlays::account_details::account_details_capes::Message::SelectCape(index),
            ) => {
                let task = self
                    .account_panels
                    .details
                    .select_cape(&mut *cx.shared, index);

                task.map(|inner| ShellMessage::Overlays(OverlayMessage::Details(inner)))
            }
            // The danger card raises the confirmation; the dialogs controller owns
            // the removal, and the page re-reads the store afterwards.
            Page::Danger(
                crate::overlays::account_details::account_details_danger::Message::Delete,
            ) => {
                self.account_panels.details_open = false;

                self.account_panels
                    .details
                    .open_delete(&mut *cx.shared, &mut self.dialogs);

                Task::none()
            }
            Page::Empty(
                crate::overlays::account_details::account_details_empty::Message::AddAccount,
            ) => self.open_account_add(cx),
            Page::Graph(never) => match never {},
            Page::Activity(never) => match never {},
        }
    }

    pub(crate) fn details_message(
        &mut self,
        inner: crate::overlays::account_details::controller::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        let task = self.account_panels.details.update(inner, &mut *cx.shared);

        task.map(|inner| ShellMessage::Overlays(OverlayMessage::Details(inner)))
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::{level, month_labels};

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
        assert_eq!(labels[0].month, 2);
        assert_eq!(labels[1].month, 3);
    }
}
