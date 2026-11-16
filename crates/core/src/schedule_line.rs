//! 활동 목록 행의 일정 줄. 문구까지 여기서 정한다: 웹 · iOS · Android가 같은 글자를 쓰도록.
//!
//! - 발견 · 검색 결과(날짜 소제목이 없는 목록): `모집 마감 D-8`, `모집 시작 12월 1일 (화) D-15`
//! - 홈 · 전체 목록(날짜 소제목 아래): `모집 17:00 마감`, `모집 00:00 시작`
//!
//! 모집 구분은 서버가 준 값을 그대로 받는다. 날짜와 시각은 서울 기준이고, 시각을 모르는 마감은 23:59,
//! 시작은 00:00으로 본다.

use crate::date::{Date, KST_OFFSET_SECONDS};
use crate::dday::{self, Countdown};
use crate::moment::{Fill, Moment};
use crate::recruitment::RecruitmentStatus;

/// 줄의 종류. 색이나 아이콘을 가를 때 쓴다(글자는 `label`에 있다).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// 모집 중이고 마감을 안다.
    Closing,
    /// 모집 중이고 마감을 모른다.
    Open,
    /// 모집 예정이고 시작을 안다.
    Opening,
    /// 모집 예정이고 시작을 모른다.
    Upcoming,
    /// 모집이 끝났고 활동 기간도 끝났다.
    Ended,
    /// 모집이 끝났다(활동은 진행 중이거나 앞두고 있다).
    Closed,
}

/// 일정 줄 하나. 화면은 `label`(굵게) · `value` · `remaining`(강조)을 차례로 놓는다.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleLine {
    pub kind: LineKind,
    /// 굵게 쓰는 이름: `모집 마감` · `모집 중` · `모집 시작` · `모집 예정` · `모집` · `활동 종료`
    pub label: String,
    /// 이름 뒤의 값: 발견 목록은 시작 날짜(`12월 1일 (화)`), 홈 목록은 시각(`17:00 마감`).
    pub value: Option<String>,
    /// 남은 날 · 시간: `D-8` · `4시간 19분 후` · `35분 후`. 발견 목록에만 있다.
    pub remaining: Option<String>,
    /// 화면 읽기에 넘기는 한 줄: `모집 마감, 마감까지 8일`
    pub spoken: String,
    /// 남은 분. 24시간 이하로 남았을 때만 있다(화면을 다시 그릴 때를 정하는 데 쓴다).
    pub minutes_left: Option<i64>,
}

/// 날짜 소제목: `11월 19일` + `목요일`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayHeading {
    /// `11월 19일`. 올해가 아니면 `2027년 1월 8일`.
    pub day: String,
    /// `목요일`
    pub weekday: String,
    /// 둘을 이은 글: `11월 19일 목요일`
    pub text: String,
}

/// 발견 · 검색 결과처럼 날짜 소제목이 없는 목록의 일정 줄.
///
/// - 모집 중: `모집 마감` + `D-8`. 마감을 모르면 `모집 중`.
/// - 모집 예정: `모집 시작` + `12월 1일 (화)` + `D-15`. 시작을 모르면 `모집 예정`.
/// - 모집이 끝났으면 `feed_line`과 같다.
///
/// 남은 시간은 24시간을 넘으면 서울 달력의 날 수, 이하면 `4시간 19분 후`(분이 0이면 `4시간 후`),
/// 1시간 미만이면 `35분 후`, 그 분이 됐으면 `0분 후`, 지났으면 쓰지 않는다.
pub fn discover_line(
    status: RecruitmentStatus,
    from: Option<Moment>,
    to: Option<Moment>,
    period_end: Option<Date>,
    now: i64,
) -> Option<ScheduleLine> {
    match status {
        RecruitmentStatus::Open => Some(match to {
            Some(to) => counted(LineKind::Closing, "모집 마감", None, "마감", {
                dday::countdown(now, to.epoch_seconds(Fill::End), KST_OFFSET_SECONDS)
            }),
            None => plain(LineKind::Open, "모집 중"),
        }),
        RecruitmentStatus::Upcoming => Some(match from {
            Some(from) => counted(
                LineKind::Opening,
                "모집 시작",
                Some(from.date.korean_with_weekday(today(now).year)),
                "시작",
                dday::countdown(now, from.epoch_seconds(Fill::Start), KST_OFFSET_SECONDS),
            ),
            None => plain(LineKind::Upcoming, "모집 예정"),
        }),
        RecruitmentStatus::Closed => closed_line(to, period_end, now),
    }
}

/// 홈 · 전체 목록처럼 날짜 소제목 아래에 놓이는 행의 일정 줄. 날짜는 소제목에 있어 시각만 쓴다.
///
/// - 모집 중: `모집` + `17:00 마감`. 마감을 모르면 줄이 없다.
/// - 모집 예정: `모집` + `00:00 시작`. 시작을 모르면 줄이 없다.
/// - 모집이 끝났으면 활동 기간의 끝(`period_end`)이 오늘보다 앞일 때 `활동 종료`, 아니고 모집 마감을 알면
///   `모집 마감`, 둘 다 아니면 줄이 없다.
pub fn feed_line(
    status: RecruitmentStatus,
    from: Option<Moment>,
    to: Option<Moment>,
    period_end: Option<Date>,
    now: i64,
) -> Option<ScheduleLine> {
    let (kind, value) = match status {
        RecruitmentStatus::Open => (
            LineKind::Closing,
            format!("{} 마감", to?.time_or(Fill::End).text()),
        ),
        RecruitmentStatus::Upcoming => (
            LineKind::Opening,
            format!("{} 시작", from?.time_or(Fill::Start).text()),
        ),
        RecruitmentStatus::Closed => return closed_line(to, period_end, now),
    };
    Some(ScheduleLine {
        kind,
        label: "모집".to_owned(),
        spoken: format!("모집 {value}"),
        value: Some(value),
        remaining: None,
        minutes_left: None,
    })
}

/// 날짜 소제목. 올해(`now`의 서울 날짜의 해)가 아니면 앞에 해를 붙인다.
pub fn day_heading(day: Date, now: i64) -> DayHeading {
    let date = day.korean_day(today(now).year);
    let weekday = day.korean_weekday();
    DayHeading {
        text: format!("{date} {weekday}"),
        day: date,
        weekday,
    }
}

/// 날짜를 줄 안에 쓰는 글: `12월 1일 (화)`. 올해가 아니면 `2027년 1월 5일 (화)`.
pub fn date_text(day: Date, now: i64) -> String {
    day.korean_with_weekday(today(now).year)
}

fn today(now: i64) -> Date {
    Date::from_epoch_seconds(now, KST_OFFSET_SECONDS)
}

fn closed_line(to: Option<Moment>, period_end: Option<Date>, now: i64) -> Option<ScheduleLine> {
    if period_end.is_some_and(|end| end < today(now)) {
        Some(plain(LineKind::Ended, "활동 종료"))
    } else if to.is_some() {
        Some(plain(LineKind::Closed, "모집 마감"))
    } else {
        None
    }
}

fn plain(kind: LineKind, label: &str) -> ScheduleLine {
    ScheduleLine {
        kind,
        label: label.to_owned(),
        value: None,
        remaining: None,
        spoken: label.to_owned(),
        minutes_left: None,
    }
}

fn counted(
    kind: LineKind,
    label: &str,
    value: Option<String>,
    subject: &str,
    countdown: Option<Countdown>,
) -> ScheduleLine {
    let name = match &value {
        Some(value) => format!("{label} {value}"),
        None => label.to_owned(),
    };
    ScheduleLine {
        kind,
        label: label.to_owned(),
        spoken: match countdown {
            Some(countdown) => format!("{name}, {}", countdown.spoken(subject)),
            None => name,
        },
        value,
        remaining: countdown.map(Countdown::text),
        minutes_left: countdown.and_then(Countdown::minutes_left),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moment::ClockTime;
    use RecruitmentStatus::{Closed, Open, Upcoming};

    fn day(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    fn on(year: i32, month: u8, d: u8) -> Option<Moment> {
        Some(Moment {
            date: day(year, month, d),
            time: None,
        })
    }

    fn at(year: i32, month: u8, d: u8, hour: u8, minute: u8) -> Option<Moment> {
        Some(Moment {
            date: day(year, month, d),
            time: ClockTime::new(hour, minute),
        })
    }

    /// 서울의 2026-11-16(월) 그 시각
    fn now(hour: u8, minute: u8) -> i64 {
        day(2026, 11, 16).to_epoch_seconds(hour, minute, KST_OFFSET_SECONDS) + 30
    }

    /// `이름|값|남은 시간`
    fn shown(line: Option<ScheduleLine>) -> String {
        let line = line.unwrap();
        [Some(line.label), line.value, line.remaining]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("|")
    }

    #[test]
    fn discover_open_counts_to_the_deadline() {
        let line = discover_line(Open, None, on(2026, 11, 24), None, now(12, 41));
        assert_eq!(shown(line.clone()), "모집 마감|D-8");
        let line = line.unwrap();
        assert_eq!(line.kind, LineKind::Closing);
        assert_eq!(line.spoken, "모집 마감, 마감까지 8일");
        assert_eq!(line.minutes_left, None);

        let open = discover_line(Open, None, None, None, now(12, 41)).unwrap();
        assert_eq!(
            (open.kind, open.label.as_str()),
            (LineKind::Open, "모집 중")
        );
        assert_eq!(open.spoken, "모집 중");
    }

    #[test]
    fn discover_upcoming_shows_the_start_date() {
        let line = discover_line(Upcoming, on(2026, 12, 1), None, None, now(12, 41));
        assert_eq!(shown(line.clone()), "모집 시작|12월 1일 (화)|D-15");
        assert_eq!(
            line.unwrap().spoken,
            "모집 시작 12월 1일 (화), 시작까지 15일"
        );
        let next_year = discover_line(Upcoming, on(2027, 1, 5), None, None, now(12, 41));
        assert_eq!(shown(next_year), "모집 시작|2027년 1월 5일 (화)|D-50");
        let unknown = discover_line(Upcoming, None, on(2026, 12, 20), None, now(12, 41));
        assert_eq!(shown(unknown), "모집 예정");
    }

    #[test]
    fn discover_within_a_day_counts_hours_and_minutes() {
        let open = |to| discover_line(Open, None, to, None, now(12, 41));
        assert_eq!(
            shown(open(at(2026, 11, 16, 17, 0))),
            "모집 마감|4시간 19분 후"
        );
        assert_eq!(shown(open(at(2026, 11, 16, 16, 41))), "모집 마감|4시간 후");
        assert_eq!(shown(open(at(2026, 11, 16, 13, 16))), "모집 마감|35분 후");
        // 시각을 모르는 마감은 23:59
        assert_eq!(shown(open(on(2026, 11, 16))), "모집 마감|11시간 18분 후");
        // 내일 12:41은 딱 24시간, 12:42부터 날 수
        assert_eq!(shown(open(at(2026, 11, 17, 12, 41))), "모집 마감|24시간 후");
        assert_eq!(shown(open(at(2026, 11, 17, 12, 42))), "모집 마감|D-1");
        // 마감 분은 0분, 지난 마감(늦은 응답)은 남은 시간을 쓰지 않는다
        let last = open(at(2026, 11, 16, 12, 41)).unwrap();
        assert_eq!(last.remaining.as_deref(), Some("0분 후"));
        assert_eq!(last.minutes_left, Some(0));
        assert_eq!(last.spoken, "모집 마감, 곧 마감");
        assert_eq!(shown(open(at(2026, 11, 16, 12, 40))), "모집 마감");

        // 시각을 모르는 시작은 00:00
        let upcoming = discover_line(Upcoming, on(2026, 11, 17), None, None, now(12, 41));
        assert_eq!(shown(upcoming), "모집 시작|11월 17일 (화)|11시간 19분 후");
    }

    #[test]
    fn feed_shows_only_the_time() {
        let n = now(12, 41);
        let line = feed_line(Open, None, at(2026, 11, 19, 17, 0), None, n);
        assert_eq!(shown(line.clone()), "모집|17:00 마감");
        assert_eq!(line.unwrap().spoken, "모집 17:00 마감");
        let filled = feed_line(Open, None, on(2026, 11, 19), None, n);
        assert_eq!(shown(filled), "모집|23:59 마감");
        let upcoming = feed_line(Upcoming, on(2026, 12, 1), None, None, n);
        assert_eq!(shown(upcoming), "모집|00:00 시작");
        assert_eq!(feed_line(Open, on(2026, 11, 1), None, None, n), None);
        assert_eq!(feed_line(Upcoming, None, on(2026, 12, 1), None, n), None);
    }

    #[test]
    fn closed_says_ended_only_after_the_period() {
        let n = now(12, 41);
        let to = on(2026, 11, 1);
        for line in [feed_line, discover_line] {
            let ended = line(Closed, None, to, Some(day(2026, 11, 15)), n).unwrap();
            assert_eq!(
                (ended.kind, ended.label.as_str()),
                (LineKind::Ended, "활동 종료")
            );
            // 오늘 끝나는 활동은 아직 끝나지 않았다
            let running = line(Closed, None, to, Some(day(2026, 11, 16)), n).unwrap();
            assert_eq!(
                (running.kind, running.label.as_str()),
                (LineKind::Closed, "모집 마감")
            );
            assert_eq!(line(Closed, on(2026, 10, 1), None, None, n), None);
        }
    }

    #[test]
    fn day_heading_text() {
        let heading = day_heading(day(2026, 11, 19), now(12, 41));
        assert_eq!(heading.day, "11월 19일");
        assert_eq!(heading.weekday, "목요일");
        assert_eq!(heading.text, "11월 19일 목요일");
        assert_eq!(
            day_heading(day(2027, 1, 8), now(12, 41)).text,
            "2027년 1월 8일 금요일"
        );
        assert_eq!(date_text(day(2026, 12, 1), now(12, 41)), "12월 1일 (화)");
    }

    #[test]
    fn this_year_follows_the_korean_calendar() {
        // 2026-12-31T15:00Z는 서울의 2027-01-01 00:00
        let new_year = day(2027, 1, 1).to_epoch_seconds(0, 0, KST_OFFSET_SECONDS);
        assert_eq!(date_text(day(2027, 1, 5), new_year), "1월 5일 (화)");
        assert_eq!(
            date_text(day(2027, 1, 5), new_year - 1),
            "2027년 1월 5일 (화)"
        );
    }
}
