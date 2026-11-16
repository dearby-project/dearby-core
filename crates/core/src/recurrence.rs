//! 반복 규칙(`02-states-policies.md` "반복 일정", "쉬는 날과 보강").
//!
//! 규칙은 주기(매주 · 격주), 요일, 반복 기간으로 일정이 열리는 날짜를 정한다. 쉬는 날은 건너뛴다.
//! 매일 모이는 것은 "매주, 모든 요일"로 나타내고, 매월 주기는 두지 않는다.

use crate::date::{Date, Weekday};

/// 규칙 하나가 만드는 일정의 상한.
pub const MAX_SESSIONS: usize = 200;

/// 주기.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interval {
    /// 매주
    Weekly,
    /// 격주. 반복 기간이 시작하는 주를 첫 주로 센다.
    Biweekly,
}

/// 쉬는 날. 하루면 시작과 끝이 같다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayOff {
    pub from: Date,
    pub to: Date,
}

impl DayOff {
    fn covers(&self, date: Date) -> bool {
        self.from <= date && date <= self.to
    }
}

/// 반복 규칙에서 날짜를 정하는 부분.
#[derive(Clone, Debug)]
pub struct Rule {
    pub interval: Interval,
    pub weekdays: Vec<Weekday>,
    /// 반복 기간의 첫날과 마지막 날(둘 다 포함).
    pub starts_on: Date,
    pub ends_on: Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleError {
    /// 요일을 하나도 고르지 않았다.
    NoWeekdays,
    /// 반복 기간의 끝이 시작보다 앞이다.
    EndBeforeStart,
    /// 일정이 `MAX_SESSIONS`개를 넘는다.
    TooManySessions,
}

impl Rule {
    /// 일정이 열리는 날짜를 이른 순서로 돌려준다. 쉬는 날에 걸린 날짜는 빠진다.
    ///
    /// 상한은 쉬는 날을 뺀 뒤의 개수로 본다.
    pub fn dates(&self, days_off: &[DayOff]) -> Result<Vec<Date>, RuleError> {
        if self.weekdays.is_empty() {
            return Err(RuleError::NoWeekdays);
        }
        if self.ends_on < self.starts_on {
            return Err(RuleError::EndBeforeStart);
        }
        // 반복 기간이 시작하는 주의 월요일. 격주는 이 주부터 한 주 걸러 센다
        let first_monday = self.starts_on.to_days() - i64::from(self.starts_on.weekday().index());
        let last = self.ends_on.to_days();
        let mut dates = Vec::new();
        for day in self.starts_on.to_days()..=last {
            let date = Date::from_days(day);
            if !self.weekdays.contains(&date.weekday()) {
                continue;
            }
            let week = (day - first_monday) / 7;
            if self.interval == Interval::Biweekly && week % 2 == 1 {
                continue;
            }
            if days_off.iter().any(|off| off.covers(date)) {
                continue;
            }
            if dates.len() == MAX_SESSIONS {
                return Err(RuleError::TooManySessions);
            }
            dates.push(date);
        }
        Ok(dates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: i32, m: u8, d: u8) -> Date {
        Date::new(y, m, d).unwrap()
    }

    fn iso(dates: &[Date]) -> Vec<String> {
        dates.iter().map(|date| date.to_iso()).collect()
    }

    #[test]
    fn weekly_on_one_weekday() {
        // 스터디 시안: 매주 수 22:00, 12월 2일부터
        let rule = Rule {
            interval: Interval::Weekly,
            weekdays: vec![Weekday::Wed],
            starts_on: date(2026, 12, 2),
            ends_on: date(2026, 12, 31),
        };
        assert_eq!(
            iso(&rule.dates(&[]).unwrap()),
            [
                "2026-12-02",
                "2026-12-09",
                "2026-12-16",
                "2026-12-23",
                "2026-12-30"
            ]
        );
    }

    #[test]
    fn days_off_are_skipped() {
        let rule = Rule {
            interval: Interval::Weekly,
            weekdays: vec![Weekday::Wed],
            starts_on: date(2026, 12, 2),
            ends_on: date(2026, 12, 31),
        };
        let year_end = DayOff {
            from: date(2026, 12, 28),
            to: date(2027, 1, 1),
        };
        assert_eq!(
            iso(&rule.dates(&[year_end]).unwrap()),
            ["2026-12-02", "2026-12-09", "2026-12-16", "2026-12-23"]
        );
    }

    #[test]
    fn every_weekday_is_daily() {
        let rule = Rule {
            interval: Interval::Weekly,
            weekdays: vec![
                Weekday::Mon,
                Weekday::Tue,
                Weekday::Wed,
                Weekday::Thu,
                Weekday::Fri,
            ],
            starts_on: date(2027, 3, 2),
            ends_on: date(2027, 3, 12),
        };
        // 3월 2일은 화요일. 주말만 빠진다
        assert_eq!(rule.dates(&[]).unwrap().len(), 9);
    }

    #[test]
    fn biweekly_counts_from_the_week_the_period_starts() {
        let rule = Rule {
            interval: Interval::Biweekly,
            weekdays: vec![Weekday::Mon, Weekday::Thu],
            // 목요일에 시작: 그 주의 월요일은 기간 밖이라 빠지고, 다음 주는 건너뛴다
            starts_on: date(2026, 12, 3),
            ends_on: date(2026, 12, 31),
        };
        assert_eq!(
            iso(&rule.dates(&[]).unwrap()),
            [
                "2026-12-03",
                "2026-12-14",
                "2026-12-17",
                "2026-12-28",
                "2026-12-31"
            ]
        );
    }

    #[test]
    fn rejects_bad_rules() {
        let rule = Rule {
            interval: Interval::Weekly,
            weekdays: vec![],
            starts_on: date(2026, 12, 2),
            ends_on: date(2026, 12, 31),
        };
        assert_eq!(rule.dates(&[]), Err(RuleError::NoWeekdays));
        let rule = Rule {
            weekdays: vec![Weekday::Wed],
            ends_on: date(2026, 12, 1),
            ..rule
        };
        assert_eq!(rule.dates(&[]), Err(RuleError::EndBeforeStart));
    }

    #[test]
    fn limit_is_two_hundred_sessions() {
        let every_day = vec![
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ];
        let rule = Rule {
            interval: Interval::Weekly,
            weekdays: every_day,
            starts_on: date(2027, 1, 1),
            ends_on: date(2027, 1, 1).add_days(199),
        };
        assert_eq!(rule.dates(&[]).unwrap().len(), 200);
        let longer = Rule {
            ends_on: rule.ends_on.add_days(1),
            ..rule.clone()
        };
        assert_eq!(longer.dates(&[]), Err(RuleError::TooManySessions));
        // 쉬는 날을 빼서 200개 안이면 된다
        let off = DayOff {
            from: date(2027, 1, 1),
            to: date(2027, 1, 1),
        };
        assert_eq!(longer.dates(&[off]).unwrap().len(), 200);
    }
}
