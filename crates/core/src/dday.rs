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
    fn labels() {
        assert_eq!(label(0).as_deref(), Some("D-DAY"));
        assert_eq!(label(4).as_deref(), Some("D-4"));
        assert_eq!(label(-1), None);
    }
}
