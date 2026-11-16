//! `dearby-core`를 웹(TypeScript)에서 부르는 연결. 자바스크립트에 맞춰 시각은 초(숫자),
//! 날짜는 `YYYY-MM-DD` 글자, 구분은 글자로 주고받는다.
//!
//! 여기에는 규칙을 두지 않는다. 값을 코어의 모양으로 바꿔 넘기고 결과를 돌려주기만 한다.

use dearby_core::{
    dday, handle, progress, recruitment, recurrence, Date, Weekday, KST_OFFSET_SECONDS,
};
use wasm_bindgen::prelude::*;

/// 지금의 모집 구분: `UPCOMING`(모집 예정) · `OPEN`(모집 중) · `CLOSED`(모집 마감).
/// 비울 수 있는 값은 `undefined`로 넘긴다.
#[wasm_bindgen(js_name = recruitmentStatus)]
pub fn recruitment_status(
    opens_at: Option<f64>,
    closes_at: Option<f64>,
    starts_at: f64,
    capacity: Option<u32>,
    confirmed: u32,
    now: f64,
) -> String {
    let status = recruitment::Recruitment {
        opens_at: opens_at.map(seconds),
        closes_at: closes_at.map(seconds),
        starts_at: seconds(starts_at),
        capacity,
        confirmed,
    }
    .status(seconds(now));
    match status {
        recruitment::RecruitmentStatus::Upcoming => "UPCOMING",
        recruitment::RecruitmentStatus::Open => "OPEN",
        recruitment::RecruitmentStatus::Closed => "CLOSED",
    }
    .to_owned()
}

/// 시작 · 종료 일시가 있는 것의 진행 구분: `UPCOMING` · `ONGOING` · `PAST`.
#[wasm_bindgen(js_name = progressOf)]
pub fn progress_of(starts_at: f64, ends_at: f64, now: f64) -> String {
    match progress::of_instants(seconds(starts_at), seconds(ends_at), seconds(now)) {
        progress::Progress::Upcoming => "UPCOMING",
        progress::Progress::Ongoing => "ONGOING",
        progress::Progress::Past => "PAST",
    }
    .to_owned()
}

/// 한국 시간의 날짜로 센 남은 날 수. 같은 날이면 0, 지났으면 음수.
#[wasm_bindgen(js_name = daysUntil)]
pub fn days_until(now: f64, target: f64) -> f64 {
    dday::days_until(seconds(now), seconds(target), KST_OFFSET_SECONDS) as f64
}

/// D-day 글자. 당일은 `D-DAY`, 남았으면 `D-3`, 지났으면 `undefined`.
#[wasm_bindgen(js_name = ddayLabel)]
pub fn dday_label(now: f64, target: f64) -> Option<String> {
    dday::label(dday::days_until(
        seconds(now),
        seconds(target),
        KST_OFFSET_SECONDS,
    ))
}

/// 반복 규칙으로 일정이 열리는 날짜(`YYYY-MM-DD`). 쉬는 날에 걸린 날짜는 빠진다.
///
/// - `interval`: `WEEKLY` · `BIWEEKLY`
/// - `weekdays`: 월요일을 0으로 센 요일 번호
/// - `days_off`: 쉬는 날의 시작과 끝을 번갈아 적은 날짜(`[from1, to1, from2, to2]`)
///
/// 값이 틀리면 오류 이름을 던진다: `INVALID_INTERVAL` · `INVALID_WEEKDAY` · `INVALID_DATE` ·
/// `NO_WEEKDAYS` · `END_BEFORE_START` · `TOO_MANY_SESSIONS`.
#[wasm_bindgen(js_name = repeatDates)]
pub fn repeat_dates(
    interval: &str,
    weekdays: Vec<u8>,
    starts_on: &str,
    ends_on: &str,
    days_off: Vec<String>,
) -> Result<Vec<String>, JsError> {
    repeat_dates_inner(interval, &weekdays, starts_on, ends_on, &days_off).map_err(JsError::new)
}

/// 핸들을 저장할 모양(앞뒤 공백 없음, 소문자)으로 바꾼다. 형식이 틀리면 오류 이름을 던진다:
/// `LENGTH` · `CHARACTER` · `DOT`. 예약어와 사용 중인지는 서버가 본다.
#[wasm_bindgen(js_name = normalizeHandle)]
pub fn normalize_handle(input: &str) -> Result<String, JsError> {
    normalize_handle_inner(input).map_err(JsError::new)
}

fn repeat_dates_inner(
    interval: &str,
    weekdays: &[u8],
    starts_on: &str,
    ends_on: &str,
    days_off: &[String],
) -> Result<Vec<String>, &'static str> {
    const WEEKDAYS: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];
    let date = |text: &str| Date::parse_iso(text).ok_or("INVALID_DATE");
    let rule = recurrence::Rule {
        interval: match interval {
            "WEEKLY" => recurrence::Interval::Weekly,
            "BIWEEKLY" => recurrence::Interval::Biweekly,
            _ => return Err("INVALID_INTERVAL"),
        },
        weekdays: weekdays
            .iter()
            .map(|&index| {
                WEEKDAYS
                    .get(usize::from(index))
                    .copied()
                    .ok_or("INVALID_WEEKDAY")
            })
            .collect::<Result<_, _>>()?,
        starts_on: date(starts_on)?,
        ends_on: date(ends_on)?,
    };
    if !days_off.len().is_multiple_of(2) {
        return Err("INVALID_DATE");
    }
    let days_off = days_off
        .chunks(2)
        .map(|pair| {
            Ok(recurrence::DayOff {
                from: date(&pair[0])?,
                to: date(&pair[1])?,
            })
        })
        .collect::<Result<Vec<_>, &'static str>>()?;
    let dates = rule.dates(&days_off).map_err(|error| match error {
        recurrence::RuleError::NoWeekdays => "NO_WEEKDAYS",
        recurrence::RuleError::EndBeforeStart => "END_BEFORE_START",
        recurrence::RuleError::TooManySessions => "TOO_MANY_SESSIONS",
    })?;
    Ok(dates.into_iter().map(Date::to_iso).collect())
}

fn normalize_handle_inner(input: &str) -> Result<String, &'static str> {
    handle::normalize(input).map_err(|error| match error {
        handle::HandleError::Length => "LENGTH",
        handle::HandleError::Character => "CHARACTER",
        handle::HandleError::Dot => "DOT",
    })
}

/// 자바스크립트의 숫자(초)를 정수 초로. 소수점 아래는 버린다.
fn seconds(value: f64) -> i64 {
    value.floor() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_dates_from_text() {
        let dates = repeat_dates_inner(
            "WEEKLY",
            &[2],
            "2026-12-02",
            "2026-12-31",
            &["2026-12-28".to_owned(), "2027-01-01".to_owned()],
        );
        assert_eq!(
            dates.unwrap(),
            ["2026-12-02", "2026-12-09", "2026-12-16", "2026-12-23"]
        );
    }

    #[test]
    fn repeat_dates_reports_what_is_wrong() {
        let run = |interval, weekdays: &[u8], from, to, off: &[String]| {
            repeat_dates_inner(interval, weekdays, from, to, off)
        };
        assert_eq!(
            run("MONTHLY", &[2], "2026-12-02", "2026-12-31", &[]),
            Err("INVALID_INTERVAL")
        );
        assert_eq!(
            run("WEEKLY", &[7], "2026-12-02", "2026-12-31", &[]),
            Err("INVALID_WEEKDAY")
        );
        assert_eq!(
            run("WEEKLY", &[2], "2026-02-30", "2026-12-31", &[]),
            Err("INVALID_DATE")
        );
        assert_eq!(
            run(
                "WEEKLY",
                &[2],
                "2026-12-02",
                "2026-12-31",
                &["2026-12-28".to_owned()]
            ),
            Err("INVALID_DATE")
        );
        assert_eq!(
            run("WEEKLY", &[], "2026-12-02", "2026-12-31", &[]),
            Err("NO_WEEKDAYS")
        );
    }

    #[test]
    fn handle_errors_have_names() {
        assert_eq!(normalize_handle_inner(" Doyun ").as_deref(), Ok("doyun"));
        assert_eq!(normalize_handle_inner("ab"), Err("LENGTH"));
        assert_eq!(normalize_handle_inner("@doyun"), Err("CHARACTER"));
        assert_eq!(normalize_handle_inner("do..yun"), Err("DOT"));
    }
}
