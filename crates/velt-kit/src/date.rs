//! Kalender-Mathematik ohne Abhängigkeiten (proleptischer gregorianischer Kalender).
//!
//! Umrechnung Tag ⇄ Datum nach Howard Hinnants `days_from_civil`/`civil_from_days`
//! – exakt, ohne Schleifen, für jedes Jahr.

use std::time::UNIX_EPOCH;

/// Kalenderdatum (Jahr, Monat 1–12, Tag 1–31).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

const MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];
const WEEKDAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

/// Deutscher Monatsname (1 = Januar).
#[deprecated(since = "0.2.2", note = "German only – use `month_label(month)`, which follows the UI language")]
pub fn month_name(month: u8) -> &'static str {
    MONTHS[(month.clamp(1, 12) - 1) as usize]
}

/// Kurzer deutscher Wochentag (0 = Montag … 6 = Sonntag).
#[deprecated(since = "0.2.2", note = "German only – use `weekday_label(weekday)`, which follows the UI language")]
pub fn weekday_short(weekday: u8) -> &'static str {
    WEEKDAYS[(weekday % 7) as usize]
}

/// Monatsname in der Sprache der Oberfläche (1 = Januar).
pub fn month_label(month: u8) -> String {
    crate::tr(&format!("kit.month.{}", month.clamp(1, 12)))
}

/// Kurzer Wochentag in der Sprache der Oberfläche (0 = Montag … 6 = Sonntag).
pub fn weekday_label(weekday: u8) -> String {
    crate::tr(&format!("kit.weekday.{}", weekday % 7))
}

impl Date {
    /// Geprüftes Datum (`None` bei z. B. 31. Februar).
    pub fn new(year: i32, month: u8, day: u8) -> Option<Date> {
        if !(1..=12).contains(&month) || day == 0 || day > Date::days_in_month(year, month) {
            return None;
        }
        Some(Date { year, month, day })
    }

    /// Datum mit Klemmung auf gültige Werte (Tag 31 im April → 30.).
    pub fn ymd(year: i32, month: u8, day: u8) -> Date {
        let month = month.clamp(1, 12);
        let day = day.clamp(1, Date::days_in_month(year, month));
        Date { year, month, day }
    }

    /// Heutiges Datum (UTC – `std` kennt keine Zeitzonen).
    pub fn today() -> Date {
        // Virtuelle Uhr in `velt::testing`: dort ist „heute“ fest (reproduzierbare Tests).
        let secs = velt_core::clock::system_now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        Date::from_days(secs.div_euclid(86_400))
    }

    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    pub fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Date::is_leap_year(year) => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// Tage seit 1970-01-01 (negativ davor).
    pub fn to_days(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Datum aus Tagen seit 1970-01-01.
    pub fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + if month <= 2 { 1 } else { 0 }) as i32;
        Date { year, month, day }
    }

    /// Wochentag: 0 = Montag … 6 = Sonntag (ISO-8601).
    pub fn weekday(self) -> u8 {
        // 1970-01-01 war ein Donnerstag (= 3).
        (self.to_days() + 3).rem_euclid(7) as u8
    }

    pub fn add_days(self, n: i64) -> Date {
        Date::from_days(self.to_days() + n)
    }

    /// Monate addieren; der Tag wird auf das Monatsende geklemmt (31.01. + 1 → 28./29.02.).
    pub fn add_months(self, n: i32) -> Date {
        let idx = self.year * 12 + (self.month as i32 - 1) + n;
        let year = idx.div_euclid(12);
        let month = (idx.rem_euclid(12) + 1) as u8;
        Date::ymd(year, month, self.day)
    }

    pub fn first_of_month(self) -> Date {
        Date { day: 1, ..self }
    }

    pub fn same_month(self, o: Date) -> bool {
        self.year == o.year && self.month == o.month
    }

    /// 42 Tage (6 Wochen, Montag zuerst) für ein Monatsraster.
    pub fn month_grid(year: i32, month: u8) -> [Date; 42] {
        let first = Date::ymd(year, month, 1);
        let start = first.add_days(-(first.weekday() as i64));
        let base = start.to_days();
        std::array::from_fn(|i| Date::from_days(base + i as i64))
    }

    /// Langform in der Sprache der Oberfläche: „9. Dezember 2026“ / „December 9, 2026“.
    pub fn format_long(self) -> String {
        velt_ui::i18n::fill(
            &crate::tr("date.long"),
            &[("day", self.day.to_string()), ("month", month_label(self.month)), ("year", self.year.to_string())],
        )
    }

    /// Kurzform in der Sprache der Oberfläche: „09.12.2026“ / „12/09/2026“.
    pub fn format_short(self) -> String {
        velt_ui::i18n::fill(
            &crate::tr("date.short"),
            &[
                ("day", format!("{:02}", self.day)),
                ("month", format!("{:02}", self.month)),
                ("year", self.year.to_string()),
            ],
        )
    }

    /// „2026-12-09“ (ISO-8601).
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.format_short())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_roundtrip_and_epoch() {
        assert_eq!(Date::ymd(1970, 1, 1).to_days(), 0);
        assert_eq!(Date::from_days(0), Date::ymd(1970, 1, 1));
        assert_eq!(Date::ymd(2000, 3, 1).to_days(), 11_017);
        assert_eq!(Date::from_days(-1), Date::ymd(1969, 12, 31));
        for d in (-800_000..800_000).step_by(997) {
            assert_eq!(Date::from_days(d).to_days(), d);
        }
    }

    #[test]
    fn leap_years_and_month_lengths() {
        assert!(Date::is_leap_year(2000));
        assert!(!Date::is_leap_year(1900));
        assert!(Date::is_leap_year(2024));
        assert_eq!(Date::days_in_month(2024, 2), 29);
        assert_eq!(Date::days_in_month(2026, 2), 28);
        assert_eq!(Date::days_in_month(2026, 4), 30);
        assert!(Date::new(2026, 2, 29).is_none());
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(2026, 13, 1).is_none());
    }

    #[test]
    fn weekdays() {
        assert_eq!(Date::ymd(1970, 1, 1).weekday(), 3); // Donnerstag
        assert_eq!(Date::ymd(2026, 12, 9).weekday(), 2); // Mittwoch
        assert_eq!(Date::ymd(2024, 2, 29).weekday(), 3); // Donnerstag
        assert_eq!(Date::ymd(1969, 12, 29).weekday(), 0); // Montag
    }

    #[test]
    fn month_arithmetic_clamps() {
        assert_eq!(Date::ymd(2026, 1, 31).add_months(1), Date::ymd(2026, 2, 28));
        assert_eq!(Date::ymd(2024, 1, 31).add_months(1), Date::ymd(2024, 2, 29));
        assert_eq!(Date::ymd(2026, 12, 15).add_months(1), Date::ymd(2027, 1, 15));
        assert_eq!(Date::ymd(2026, 1, 15).add_months(-1), Date::ymd(2025, 12, 15));
        assert_eq!(Date::ymd(2026, 12, 31).add_days(1), Date::ymd(2027, 1, 1));
    }

    #[test]
    fn grid_starts_on_monday_and_covers_month() {
        let g = Date::month_grid(2026, 12);
        assert_eq!(g[0].weekday(), 0);
        assert_eq!(g[0], Date::ymd(2026, 11, 30));
        assert!(g.contains(&Date::ymd(2026, 12, 31)));
        assert!(g.windows(2).all(|w| w[1].to_days() - w[0].to_days() == 1));
    }

    #[test]
    fn formatting() {
        let d = Date::ymd(2026, 3, 7);
        velt_ui::i18n::set_locale("de-DE");
        assert_eq!(d.format_long(), "7. März 2026");
        assert_eq!(d.format_short(), "07.03.2026");
        assert_eq!(d.iso(), "2026-03-07");
        assert_eq!(month_label(3), "März");
        assert_eq!(weekday_label(2), "Mi");
        velt_ui::i18n::set_locale("en-US");
        assert_eq!(d.format_long(), "March 7, 2026");
        assert_eq!(d.format_short(), "03/07/2026");
        assert_eq!(month_label(3), "March");
        assert_eq!(weekday_label(2), "Wed");
        // App-Texte haben Vorrang vor den eingebauten Katalogen.
        velt_ui::i18n::add_translations("en", &[("kit.month.3", "März")]);
        assert_eq!(month_label(3), "März");
    }
}
