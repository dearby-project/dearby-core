//! 진행 예정 · 진행 중 · 지난 항목(`02-states-policies.md`). 날짜로 계산하는 구분이다.

use crate::date::Date;

/// 진행 구분.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// 진행 예정: 시작 전.
    Upcoming,
    /// 진행 중: 시작과 종료 사이.
    Ongoing,
    /// 지난 항목: 종료 후.
    Past,
}

/// 이벤트와 일정처럼 시작 · 종료 일시가 있는 것의 진행 구분.
pub fn of_instants(starts_at: i64, ends_at: i64, now: i64) -> Progress {
    if now < starts_at {
        Progress::Upcoming
    } else if now <= ends_at {
        Progress::Ongoing
    } else {
        Progress::Past
    }
}

/// 프로그램처럼 시작일 · 종료일이 있는 것의 진행 구분. 종료일 당일은 진행 중이다.
pub fn of_dates(starts_on: Date, ends_on: Date, today: Date) -> Progress {
    if today < starts_on {
        Progress::Upcoming
    } else if today <= ends_on {
        Progress::Ongoing
    } else {
        Progress::Past
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instants() {
        assert_eq!(of_instants(100, 200, 99), Progress::Upcoming);
        assert_eq!(of_instants(100, 200, 100), Progress::Ongoing);
        assert_eq!(of_instants(100, 200, 200), Progress::Ongoing);
        assert_eq!(of_instants(100, 200, 201), Progress::Past);
    }

    #[test]
    fn dates_include_the_last_day() {
        let start = Date::new(2027, 3, 2).unwrap();
        let end = Date::new(2027, 8, 18).unwrap();
        assert_eq!(of_dates(start, end, start.add_days(-1)), Progress::Upcoming);
        assert_eq!(of_dates(start, end, start), Progress::Ongoing);
        assert_eq!(of_dates(start, end, end), Progress::Ongoing);
        assert_eq!(of_dates(start, end, end.add_days(1)), Progress::Past);
    }
}
