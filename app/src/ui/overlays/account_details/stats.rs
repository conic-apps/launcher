// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The graph and the activity list: the one-year contribution window, the month
//! captions and the last thirty launches. Built from the statistics crate's entries
//! on the event loop, because Slint has no date arithmetic to lay the grid out.

use std::collections::HashMap;

use chrono::{Datelike, Duration, Local, NaiveDate, TimeZone};
use slint::{ComponentHandle, ModelRc, VecModel};

use account::Account;
use statistics::{StatisticsEntry, StatisticsProfile};

use crate::slint_backend::{
    AccountActivity, AccountDay, AccountDetailsState, AccountMonthLabel, App,
};
use crate::ui::services::report::report;

fn statistics_profile(account: &Account) -> StatisticsProfile {
    match account {
        Account::Microsoft(account) => StatisticsProfile::Microsoft(account.profile.uuid),
        Account::Offline(account) => StatisticsProfile::Offline(account.uuid),
        Account::Yggdrasil(account) => StatisticsProfile::Yggdrasil(account.identifier),
    }
}

pub(super) fn fetch(ui: &App, account: &Account) {
    let profile = statistics_profile(account);
    let key = account.id().to_string();
    let weak = ui.as_weak();
    crate::support::runtime::spawn(async move {
        let entries = statistics::read_statistics_by_profile(profile)
            .await
            .unwrap_or_default();
        let names: HashMap<String, String> = instance::list_instances(instance::SortBy::Playtime)
            .await
            .map(|instances| {
                instances
                    .into_iter()
                    .map(|instance| (instance.id, instance.config.name))
                    .collect()
            })
            .unwrap_or_default();
        report(&weak, move |ui| {
            if ui.global::<AccountDetailsState>().get_viewed_key().as_str() != key.as_str() {
                return;
            }
            apply(&ui, &entries, &names);
        });
    });
}

/// Builds the one-year contribution window, the month captions and the recent
/// activity rows.
fn apply(ui: &App, entries: &[StatisticsEntry], names: &HashMap<String, String>) {
    let state = ui.global::<AccountDetailsState>();

    let today = Local::now().date_naive();
    let year = today.year();
    // The same month/day a year ago, a day back when the month has no such day
    // (Feb 29), matching JavaScript's `setFullYear` overflow.
    let start = NaiveDate::from_ymd_opt(year - 1, today.month(), today.day())
        .or_else(|| NaiveDate::from_ymd_opt(year - 1, today.month(), today.day() - 1))
        .unwrap_or(today - Duration::days(365));
    // Pad the window back to the Sunday that opens the first column, so that
    // column is a full week rather than the one to six days the year boundary
    // happens to leave. GitHub does the same: the padded days are real days of
    // the window at level 0, not blank cells.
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

    let cells: Vec<AccountDay> = counts
        .iter()
        .enumerate()
        .map(|(index, count)| AccountDay {
            level: level(*count),
            column: index as i32 / 7,
            row: index as i32 % 7,
        })
        .collect();

    let column_count = days.div_ceil(7) as i32;

    state.set_total_launches(counts.iter().sum::<u32>() as i32);
    state.set_column_count(column_count);
    state.set_days(ModelRc::new(VecModel::from(cells)));
    state.set_months(ModelRc::new(VecModel::from(month_labels(
        start,
        column_count,
    ))));
    state.set_stats_loaded(true);

    let mut recent: Vec<&StatisticsEntry> = entries.iter().collect();
    recent.sort_by_key(|entry| std::cmp::Reverse(entry.launch_at_unix_secs));
    let activities: Vec<AccountActivity> = recent
        .into_iter()
        .take(30)
        .map(|entry| {
            let name = names
                .get(&entry.instance_id)
                .cloned()
                .unwrap_or_else(|| entry.instance_id.clone());
            let time =
                crate::ui::screens::game::relative_time(Some(entry.launch_at_unix_secs * 1000));
            AccountActivity {
                name: name.into(),
                kind: time.kind.into(),
                hours: time.hours,
                month: time.month,
                day: time.day,
                year: time.year,
            }
        })
        .collect();
    state.set_activities_empty(activities.is_empty());
    state.set_activities(ModelRc::new(VecModel::from(activities)));
}

fn level(count: u32) -> i32 {
    match count {
        0 => 0,
        1..=2 => 1,
        3..=5 => 2,
        6..=10 => 3,
        _ => 4,
    }
}

/// The month captions: a label on any run of two or more columns that share a
/// month.
fn month_labels(start: NaiveDate, columns: i32) -> Vec<AccountMonthLabel> {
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
                labels.push(AccountMonthLabel {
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
