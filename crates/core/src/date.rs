//! 날짜. 시각은 1970-01-01T00:00:00Z부터의 초(`i64`)로 주고받고, 날짜는 한국 시간으로 본다.

/// 한국 시간(UTC+9). 서머타임이 없어 고정 값이다.
pub const KST_OFFSET_SECONDS: i32 = 9 * 3600;

const SECONDS_PER_DAY: i64 = 86_400;

/// 달력의 하루(그레고리력).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// 요일. 한 주는 월요일에 시작한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

impl Weekday {
    const ALL: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];

    /// 월요일을 0으로 센 순서.
    pub fn index(self) -> u8 {
        self as u8
    }

    /// 한 글자 이름: `월`
    pub fn korean(self) -> &'static str {
        ["월", "화", "수", "목", "금", "토", "일"][self as usize]
    }
}

impl Date {
    /// 실제로 있는 날짜일 때만 만든다(2월 30일은 `None`).
    pub fn new(year: i32, month: u8, day: u8) -> Option<Date> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        Some(Date { year, month, day })
    }

    /// 1970-01-01을 0으로 센 날 수.
    pub fn to_days(self) -> i64 {
        // Howard Hinnant의 days_from_civil
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// `to_days`의 반대.
    pub fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Date { year, month, day }
    }

    /// 시각이 속한 날짜. `offset_seconds`는 그 지역의 UTC 차이다(한국은 `KST_OFFSET_SECONDS`).
    pub fn from_epoch_seconds(seconds: i64, offset_seconds: i32) -> Date {
        Date::from_days((seconds + i64::from(offset_seconds)).div_euclid(SECONDS_PER_DAY))
    }

    pub fn weekday(self) -> Weekday {
        // 1970-01-01은 목요일
        Weekday::ALL[(self.to_days() + 3).rem_euclid(7) as usize]
    }

    pub fn add_days(self, days: i64) -> Date {
        Date::from_days(self.to_days() + days)
    }

    /// 그 지역(`offset_seconds`)의 벽시계로 그날 `hour`시 `minute`분인 시각.
    pub fn to_epoch_seconds(self, hour: u8, minute: u8, offset_seconds: i32) -> i64 {
        self.to_days() * SECONDS_PER_DAY + i64::from(hour) * 3_600 + i64::from(minute) * 60
            - i64::from(offset_seconds)
    }

    /// `11월 19일`. `this_year`와 해가 다르면 앞에 `2027년 `을 붙인다.
    pub fn korean_day(self, this_year: i32) -> String {
        let text = format!("{}월 {}일", self.month, self.day);
        if self.year == this_year {
            text
        } else {
            format!("{}년 {text}", self.year)
        }
    }

    /// `12월 1일 (화)`. `this_year`와 해가 다르면 `2027년 1월 5일 (화)`.
    pub fn korean_with_weekday(self, this_year: i32) -> String {
        format!(
            "{} ({})",
            self.korean_day(this_year),
            self.weekday().korean()
        )
    }

    /// `목요일`
    pub fn korean_weekday(self) -> String {
        format!("{}요일", self.weekday().korean())
    }

    /// `YYYY-MM-DD`
    pub fn to_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// `YYYY-MM-DD`만 읽는다.
    pub fn parse_iso(text: &str) -> Option<Date> {
        let mut parts = text.split('-');
        let year = parts.next()?;
        let month = parts.next()?;
        let day = parts.next()?;
        if parts.next().is_some() || year.len() != 4 || month.len() != 2 || day.len() != 2 {
            return None;
        }
        Date::new(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?)
    }
}

fn is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if is_leap(year) => 29,
        _ => 28,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u8, d: u8) -> Date {
        Date::new(y, m, d).unwrap()
    }

    #[test]
    fn epoch_is_day_zero_and_a_thursday() {
        assert_eq!(date(1970, 1, 1).to_days(), 0);
        assert_eq!(date(1970, 1, 1).weekday(), Weekday::Thu);
    }

    #[test]
    fn known_weekdays() {
        assert_eq!(date(2026, 11, 16).weekday(), Weekday::Mon);
        assert_eq!(date(2026, 12, 2).weekday(), Weekday::Wed);
        assert_eq!(date(2027, 3, 2).weekday(), Weekday::Tue);
    }

    #[test]
    fn days_round_trip_across_leap_years() {
        for days in [-800_000, -1, 0, 59, 60, 19_000, 20_774, 800_000] {
            assert_eq!(Date::from_days(days).to_days(), days);
        }
        assert_eq!(date(2028, 2, 28).add_days(1), date(2028, 2, 29));
        assert_eq!(date(2027, 2, 28).add_days(1), date(2027, 3, 1));
    }

    #[test]
    fn rejects_dates_that_do_not_exist() {
        assert_eq!(Date::new(2027, 2, 29), None);
        assert_eq!(Date::new(2026, 13, 1), None);
        assert_eq!(Date::new(2026, 4, 31), None);
        assert_eq!(Date::new(2026, 4, 0), None);
    }

    #[test]
    fn korean_date_of_an_instant() {
        // 2026-11-15T15:00:00Z = 2026-11-16T00:00:00+09:00
        let midnight_kst = date(2026, 11, 16).to_days() * 86_400 - 9 * 3600;
        assert_eq!(
            Date::from_epoch_seconds(midnight_kst, KST_OFFSET_SECONDS),
            date(2026, 11, 16)
        );
        assert_eq!(
            Date::from_epoch_seconds(midnight_kst - 1, KST_OFFSET_SECONDS),
            date(2026, 11, 15)
        );
    }

    #[test]
    fn korean_text() {
        assert_eq!(date(2026, 11, 19).korean_day(2026), "11월 19일");
        assert_eq!(date(2026, 12, 1).korean_with_weekday(2026), "12월 1일 (화)");
        assert_eq!(
            date(2027, 1, 5).korean_with_weekday(2026),
            "2027년 1월 5일 (화)"
        );
        assert_eq!(date(2026, 11, 19).korean_weekday(), "목요일");
        assert_eq!(date(2026, 11, 22).korean_weekday(), "일요일");
    }

    #[test]
    fn wall_clock_instant() {
        // 2026-11-16T00:00+09:00 = 2026-11-15T15:00Z
        let seconds = date(2026, 11, 16).to_epoch_seconds(0, 0, KST_OFFSET_SECONDS);
        assert_eq!(seconds, date(2026, 11, 15).to_days() * 86_400 + 15 * 3_600);
        assert_eq!(
            Date::from_epoch_seconds(seconds, KST_OFFSET_SECONDS),
            date(2026, 11, 16)
        );
    }

    #[test]
    fn iso_text() {
        assert_eq!(date(2026, 3, 9).to_iso(), "2026-03-09");
        assert_eq!(Date::parse_iso("2026-03-09"), Some(date(2026, 3, 9)));
        assert_eq!(Date::parse_iso("2026-3-9"), None);
        assert_eq!(Date::parse_iso("2026-02-30"), None);
        assert_eq!(Date::parse_iso("2026-03-09T00:00"), None);
    }
}
