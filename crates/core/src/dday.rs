//! D-day. 남은 시간이 아니라 달력의 날 수로 센다: 오늘 밤 23:59 마감도, 내일 0시 1분 마감도 날짜가 다르면 하루 차이다.

use crate::date::Date;

/// `now`의 날짜에서 `target`의 날짜까지 남은 날 수. 같은 날이면 0, 지났으면 음수.
pub fn days_until(now: i64, target: i64, offset_seconds: i32) -> i64 {
    Date::from_epoch_seconds(target, offset_seconds).to_days()
        - Date::from_epoch_seconds(now, offset_seconds).to_days()
}

/// 화면에 적는 글자. 당일은 `D-DAY`, 남았으면 `D-3`, 지났으면 없다.
pub fn label(days: i64) -> Option<String> {
    match days {
        0 => Some("D-DAY".to_owned()),
        days if days > 0 => Some(format!("D-{days}")),
        _ => None,
    }
}

/// 남은 시간. 24시간을 넘으면 날 수, 이하면 시간과 분으로 센다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Countdown {
    /// 24시간 넘게 남았다: 달력의 날 수(`D-6`).
    Days(i64),
    /// 1시간 이상 24시간 이하(`4시간 19분 후`).
    Hours { hours: i64, minutes: i64 },
    /// 1시간 미만(`35분 후`). 그 분이 됐으면 0이다.
    Minutes(i64),
}

/// `now`에서 `target`까지 남은 시간. 초는 버리고 분으로 센다(17:00 마감은 17:00:59까지 `0분`이다).
/// 그 분이 지났으면 없다.
pub fn countdown(now: i64, target: i64, offset_seconds: i32) -> Option<Countdown> {
    let left = target.div_euclid(60) - now.div_euclid(60);
    match left {
        left if left < 0 => None,
        left if left > 24 * 60 => Some(Countdown::Days(days_until(now, target, offset_seconds))),
        left if left >= 60 => Some(Countdown::Hours {
            hours: left / 60,
            minutes: left % 60,
        }),
        left => Some(Countdown::Minutes(left)),
    }
}

impl Countdown {
    /// 남은 분. 날 수로 세는 경우(24시간 초과)는 없다.
    pub fn minutes_left(self) -> Option<i64> {
        match self {
            Countdown::Days(_) => None,
            Countdown::Hours { hours, minutes } => Some(hours * 60 + minutes),
            Countdown::Minutes(minutes) => Some(minutes),
        }
    }

    /// 화면에 적는 글자: `D-6` · `4시간 19분 후` · `4시간 후` · `35분 후`.
    pub fn text(self) -> String {
        match self {
            Countdown::Days(days) => format!("D-{days}"),
            Countdown::Hours { hours, minutes: 0 } => format!("{hours}시간 후"),
            Countdown::Hours { hours, minutes } => format!("{hours}시간 {minutes}분 후"),
            Countdown::Minutes(minutes) => format!("{minutes}분 후"),
        }
    }

    /// 화면 읽기에 넘기는 글자. `subject`는 `마감` · `시작`이다: `마감까지 6일` · `마감까지 4시간 19분` · `곧 마감`.
    pub fn spoken(self, subject: &str) -> String {
        match self {
            Countdown::Days(days) => format!("{subject}까지 {days}일"),
            Countdown::Hours { hours, minutes: 0 } => format!("{subject}까지 {hours}시간"),
            Countdown::Hours { hours, minutes } => {
                format!("{subject}까지 {hours}시간 {minutes}분")
            }
            Countdown::Minutes(0) => format!("곧 {subject}"),
            Countdown::Minutes(minutes) => format!("{subject}까지 {minutes}분"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::KST_OFFSET_SECONDS;

    /// 한국 시간의 그 날짜 · 시 · 분
    fn kst(year: i32, month: u8, day: u8, hour: i64, minute: i64) -> i64 {
        Date::new(year, month, day).unwrap().to_days() * 86_400 + hour * 3_600 + minute * 60
            - i64::from(KST_OFFSET_SECONDS)
    }

    #[test]
    fn counts_calendar_days_in_korean_time() {
        let now = kst(2026, 12, 18, 23, 50);
        assert_eq!(
            days_until(now, kst(2026, 12, 18, 23, 59), KST_OFFSET_SECONDS),
            0
        );
        assert_eq!(
            days_until(now, kst(2026, 12, 19, 0, 1), KST_OFFSET_SECONDS),
            1
        );
        assert_eq!(
            days_until(now, kst(2026, 12, 22, 23, 30), KST_OFFSET_SECONDS),
            4
        );
        assert_eq!(
            days_until(now, kst(2026, 12, 17, 9, 0), KST_OFFSET_SECONDS),
            -1
        );
    }

    #[test]
    fn countdown_by_minutes_and_calendar_days() {
        let now = kst(2026, 11, 16, 12, 41);
        let at = |target| countdown(now + 59, target, KST_OFFSET_SECONDS).map(Countdown::text);
        assert_eq!(at(kst(2026, 11, 24, 23, 59)).as_deref(), Some("D-8"));
        // 24시간 1분은 날 수, 딱 24시간은 시간
        assert_eq!(at(kst(2026, 11, 17, 12, 42)).as_deref(), Some("D-1"));
        assert_eq!(at(kst(2026, 11, 17, 12, 41)).as_deref(), Some("24시간 후"));
        assert_eq!(
            at(kst(2026, 11, 16, 17, 0)).as_deref(),
            Some("4시간 19분 후")
        );
        assert_eq!(at(kst(2026, 11, 16, 16, 41)).as_deref(), Some("4시간 후"));
        assert_eq!(at(kst(2026, 11, 16, 13, 41)).as_deref(), Some("1시간 후"));
        assert_eq!(at(kst(2026, 11, 16, 13, 16)).as_deref(), Some("35분 후"));
        // 마감 분은 그 분이 끝날 때까지 0분, 지나면 없다
        assert_eq!(at(kst(2026, 11, 16, 12, 41)).as_deref(), Some("0분 후"));
        assert_eq!(at(kst(2026, 11, 16, 12, 40)), None);
    }

    #[test]
    fn countdown_days_follow_the_korean_calendar() {
        // 23:50에서 이틀 뒤 00:10까지는 24시간 20분이지만 달력으로는 이틀이다
        let now = kst(2026, 11, 16, 23, 50);
        assert_eq!(
            countdown(now, kst(2026, 11, 18, 0, 10), KST_OFFSET_SECONDS),
            Some(Countdown::Days(2))
        );
    }

    #[test]
    fn countdown_spoken() {
        assert_eq!(Countdown::Days(6).spoken("마감"), "마감까지 6일");
        assert_eq!(
            Countdown::Hours {
                hours: 4,
                minutes: 19
            }
            .spoken("시작"),
            "시작까지 4시간 19분"
        );
        assert_eq!(
            Countdown::Hours {
                hours: 4,
                minutes: 0
            }
            .spoken("마감"),
            "마감까지 4시간"
        );
        assert_eq!(Countdown::Minutes(35).spoken("마감"), "마감까지 35분");
        assert_eq!(Countdown::Minutes(0).spoken("마감"), "곧 마감");
        assert_eq!(Countdown::Minutes(35).minutes_left(), Some(35));
        assert_eq!(Countdown::Days(6).minutes_left(), None);
    }

    #[test]
    fn labels() {
        assert_eq!(label(0).as_deref(), Some("D-DAY"));
        assert_eq!(label(4).as_deref(), Some("D-4"));
        assert_eq!(label(-1), None);
    }
}
