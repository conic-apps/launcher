// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Human-readable formatting shared by the screens.

use chrono::{DateTime, Datelike, Local, TimeZone};

/// A coarse relative-time bucket for a Unix millisecond timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RelativeTime {
    JustNow,
    HoursAgo(i32),
    Yesterday,
    MonthDay { month: i32, day: i32 },
    YearMonthDay { month: i32, day: i32, year: i32 },
    Never,
}

/// Classifies a Unix millisecond timestamp against `now`.
pub(crate) fn relative_time_at(timestamp: Option<u64>, now: DateTime<Local>) -> RelativeTime {
    let Some(date) =
        timestamp.and_then(|timestamp| Local.timestamp_millis_opt(timestamp as i64).single())
    else {
        return RelativeTime::Never;
    };

    if date.date_naive() == now.date_naive() {
        let hours = (now - date).num_hours().max(0);
        if hours < 1 {
            return RelativeTime::JustNow;
        }
        return RelativeTime::HoursAgo(hours as i32);
    }
    if date.date_naive() == now.date_naive() - chrono::Duration::days(1) {
        return RelativeTime::Yesterday;
    }
    if date.year() == now.year() {
        return RelativeTime::MonthDay {
            month: date.month() as i32,
            day: date.day() as i32,
        };
    }

    RelativeTime::YearMonthDay {
        month: date.month() as i32,
        day: date.day() as i32,
        year: date.year(),
    }
}

/// Classifies a Unix millisecond timestamp against [`Local::now`].
pub(crate) fn relative_time(timestamp: Option<u64>) -> RelativeTime {
    relative_time_at(timestamp, Local::now())
}

/// `value` as a byte size: 1024-based units, two decimals, a bare `B` below a
/// kibibyte.
pub(crate) fn bytes(value: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if value < 1024 {
        return format!("{value} B");
    }
    let mut scaled = value as f64 / 1024.0;
    let mut unit = 0;
    while scaled >= 1024.0 && unit < UNITS.len() - 1 {
        scaled /= 1024.0;
        unit += 1;
    }
    format!("{scaled:.2} {}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::bytes;

    #[test]
    fn below_a_kibibyte_is_plain_bytes() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(1023), "1023 B");
    }

    #[test]
    fn scales_through_the_binary_units() {
        assert_eq!(bytes(1024), "1.00 KB");
        assert_eq!(bytes(1024 * 1024), "1.00 MB");
        assert_eq!(bytes(1024 * 1024 * 1024), "1.00 GB");
        assert_eq!(bytes(1024_u64.pow(4)), "1.00 TB");
    }

    #[test]
    fn stops_at_the_largest_unit() {
        assert_eq!(bytes(1024_u64.pow(5)), "1024.00 TB");
    }
}
