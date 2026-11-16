//! `dearby-core`를 웹(TypeScript)에서 부르는 연결. 자바스크립트에 맞춰 시각은 초(숫자),
//! 날짜는 `YYYY-MM-DD` 글자, 구분은 글자로 주고받는다.
//!
//! 여기에는 규칙을 두지 않는다. 값을 코어의 모양으로 바꿔 넘기고 결과를 돌려주기만 한다.

use dearby_core::{
    dday, exchange, handle, progress, recruitment, recurrence, schedule_line, ClockTime, Date,
    Moment, Weekday, KST_OFFSET_SECONDS,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &'static str = r#"
/** 서버가 주는 날짜(`YYYY-MM-DD`)와 시각(`HH:mm`). 서울 기준이고 시각은 모르면 null이다. */
export type Moment = { date: string; time?: string | null };
/** 서버가 주는 모집 구분. */
export type RecruitmentStatus = 'UPCOMING' | 'OPEN' | 'CLOSED';
/** 일정 줄의 종류. 색이나 아이콘을 가를 때 쓴다(글자는 `label`에 있다). */
export type LineKind = 'CLOSING' | 'OPEN' | 'OPENING' | 'UPCOMING' | 'ENDED' | 'CLOSED';
/** 목록 행의 일정 줄. `label`(굵게) · `value` · `remaining`(강조)을 차례로 놓는다. 글자를 고쳐 쓰지 않는다. */
export type ScheduleLine = {
  kind: LineKind;
  /** `모집 마감` · `모집 중` · `모집 시작` · `모집 예정` · `모집` · `활동 종료` */
  label: string;
  /** 발견 목록은 시작 날짜(`12월 1일 (화)`), 홈 목록은 시각(`17:00 마감`) */
  value?: string;
  /** `D-8` · `4시간 19분 후` · `35분 후`. 발견 목록에만 있다 */
  remaining?: string;
  /** 화면 읽기에 넘기는 한 줄: `모집 마감, 마감까지 8일` */
  spoken: string;
  /** 남은 분. 24시간 이하로 남았을 때만 있다 */
  minutesLeft?: number;
};
/** 날짜 소제목: `day`(`11월 19일`) + `weekday`(`목요일`), `text`는 둘을 이은 글 */
export type DayHeading = { day: string; weekday: string; text: string };
"#;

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

/// D-day 글자. 24시간 넘게 남으면 서울 달력의 날 수 `D-6`, 이하면 `4시간 19분 후`(분이 0이면 `4시간 후`),
/// 1시간 미만이면 `35분 후`, 그 분이 됐으면 `0분 후`, 지났으면 `undefined`.
#[wasm_bindgen(js_name = countdownText)]
pub fn countdown_text(now: f64, target: f64) -> Option<String> {
    dday::countdown(seconds(now), seconds(target), KST_OFFSET_SECONDS).map(dday::Countdown::text)
}

/// 발견 · 검색 결과처럼 날짜 소제목이 없는 목록의 일정 줄: `모집 마감` + `D-8`,
/// `모집 시작` + `12월 1일 (화)` + `D-15`. `period_end`는 활동 기간의 끝 날짜(`YYYY-MM-DD`), `now`는 초다.
/// 줄을 두지 않을 때와 읽을 수 없는 값을 넘겼을 때는 `undefined`.
#[wasm_bindgen(js_name = discoverLine, unchecked_return_type = "ScheduleLine | undefined")]
pub fn discover_line(
    #[wasm_bindgen(unchecked_param_type = "RecruitmentStatus")] status: &str,
    #[wasm_bindgen(unchecked_param_type = "Moment | null | undefined")] from: JsValue,
    #[wasm_bindgen(unchecked_param_type = "Moment | null | undefined")] to: JsValue,
    period_end: Option<String>,
    now: f64,
) -> JsValue {
    let line = line_inner(
        schedule_line::discover_line,
        status,
        moment_from_js(&from),
        moment_from_js(&to),
        period_end.as_deref(),
        now,
    );
    line_to_js(line)
}

/// 홈 · 전체 목록처럼 날짜 소제목 아래에 놓이는 행의 일정 줄: `모집` + `17:00 마감` · `00:00 시작`.
/// 줄을 두지 않을 때와 읽을 수 없는 값을 넘겼을 때는 `undefined`.
#[wasm_bindgen(js_name = feedLine, unchecked_return_type = "ScheduleLine | undefined")]
pub fn feed_line(
    #[wasm_bindgen(unchecked_param_type = "RecruitmentStatus")] status: &str,
    #[wasm_bindgen(unchecked_param_type = "Moment | null | undefined")] from: JsValue,
    #[wasm_bindgen(unchecked_param_type = "Moment | null | undefined")] to: JsValue,
    period_end: Option<String>,
    now: f64,
) -> JsValue {
    let line = line_inner(
        schedule_line::feed_line,
        status,
        moment_from_js(&from),
        moment_from_js(&to),
        period_end.as_deref(),
        now,
    );
    line_to_js(line)
}

/// 날짜 소제목 `11월 19일 목요일`. 올해(`now`의 서울 날짜의 해)가 아니면 앞에 해를 붙인다.
/// 읽을 수 없는 날짜면 `undefined`.
#[wasm_bindgen(js_name = dayHeading, unchecked_return_type = "DayHeading | undefined")]
pub fn day_heading(day: &str, now: f64) -> JsValue {
    let Some(day) = Date::parse_iso(day) else {
        return JsValue::UNDEFINED;
    };
    let heading = schedule_line::day_heading(day, seconds(now));
    let object = js_sys::Object::new();
    set(&object, "day", &heading.day.into());
    set(&object, "weekday", &heading.weekday.into());
    set(&object, "text", &heading.text.into());
    object.into()
}

/// 줄 안에 쓰는 날짜 `12월 1일 (화)`. 올해가 아니면 `2027년 1월 5일 (화)`. 읽을 수 없는 날짜면 `undefined`.
#[wasm_bindgen(js_name = dateText)]
pub fn date_text(day: &str, now: f64) -> Option<String> {
    Some(schedule_line::date_text(
        Date::parse_iso(day)?,
        seconds(now),
    ))
}

/// 명함 교환 QR에 넣는 주소 `https://<웹 주소>/x#<코드>`.
#[wasm_bindgen(js_name = exchangeUrl)]
pub fn exchange_url(web_origin: &str, code: &str) -> String {
    exchange::url(web_origin, code)
}

/// 찍은 글에서 교환 코드를 꺼낸다. `web_origin`과 호스트가 같은 `/x#<코드>` 주소일 때만이다.
#[wasm_bindgen(js_name = exchangeCodeFromUrl)]
pub fn exchange_code_from_url(scanned: &str, web_origin: &str) -> Option<String> {
    exchange::code_from_url(scanned, web_origin).map(str::to_owned)
}

/// 주소의 조각(`location.hash`)에서 교환 코드를 읽는다. 코드 모양이 아니면 `undefined`.
#[wasm_bindgen(js_name = exchangeCodeFromFragment)]
pub fn exchange_code_from_fragment(fragment: &str) -> Option<String> {
    exchange::code_from_fragment(fragment).map(str::to_owned)
}

/// 핸들이 저장할 모양(3~20자, 영문 소문자 · 숫자 · 밑줄 · 마침표)인지. 입력을 고치지 않고 본다.
#[wasm_bindgen(js_name = isHandleFormat)]
pub fn is_handle_format(handle: &str) -> bool {
    handle::is_valid(handle)
}

/// 핸들 칸 아래에 적는 형식 안내 한 줄.
#[wasm_bindgen(js_name = handleHint)]
pub fn handle_hint() -> String {
    handle::HINT.to_owned()
}

/// 핸들을 저장할 모양(앞뒤 공백 없음, 소문자)으로 바꾼다. 형식이 틀리면 오류 이름을 던진다:
/// `LENGTH` · `CHARACTER` · `DOT`. 예약어와 사용 중인지는 서버가 본다.
#[wasm_bindgen(js_name = normalizeHandle)]
pub fn normalize_handle(input: &str) -> Result<String, JsError> {
    normalize_handle_inner(input).map_err(JsError::new)
}

type LineRule = fn(
    recruitment::RecruitmentStatus,
    Option<Moment>,
    Option<Moment>,
    Option<Date>,
    i64,
) -> Option<schedule_line::ScheduleLine>;

/// 자바스크립트에서 읽은 날짜와 시각. `Err`는 읽을 수 없는 값이다.
type MomentText = Result<Option<(String, Option<String>)>, ()>;

fn line_inner(
    rule: LineRule,
    status: &str,
    from: MomentText,
    to: MomentText,
    period_end: Option<&str>,
    now: f64,
) -> Option<schedule_line::ScheduleLine> {
    let status = match status {
        "UPCOMING" => recruitment::RecruitmentStatus::Upcoming,
        "OPEN" => recruitment::RecruitmentStatus::Open,
        "CLOSED" => recruitment::RecruitmentStatus::Closed,
        _ => return None,
    };
    let moment = |text: MomentText| -> Option<Option<Moment>> {
        let Some((date, time)) = text.ok()? else {
            return Some(None);
        };
        let time = match time {
            Some(time) => Some(ClockTime::parse(&time)?),
            None => None,
        };
        Some(Some(Moment {
            date: Date::parse_iso(&date)?,
            time,
        }))
    };
    let period_end = match period_end {
        Some(text) => Some(Date::parse_iso(text)?),
        None => None,
    };
    rule(status, moment(from)?, moment(to)?, period_end, seconds(now))
}

/// `{ date, time }`을 읽는다. `null` · `undefined`는 빈 값이고, `time`도 `null` · `undefined`면 모르는 시각이다.
fn moment_from_js(value: &JsValue) -> MomentText {
    if value.is_null() || value.is_undefined() {
        return Ok(None);
    }
    let field = |name: &str| js_sys::Reflect::get(value, &name.into()).map_err(|_| ());
    let date = field("date")?.as_string().ok_or(())?;
    let time = field("time")?;
    if time.is_null() || time.is_undefined() {
        return Ok(Some((date, None)));
    }
    Ok(Some((date, Some(time.as_string().ok_or(())?))))
}

fn line_to_js(line: Option<schedule_line::ScheduleLine>) -> JsValue {
    let Some(line) = line else {
        return JsValue::UNDEFINED;
    };
    let object = js_sys::Object::new();
    set(&object, "kind", &line_kind(line.kind).into());
    set(&object, "label", &line.label.into());
    if let Some(value) = line.value {
        set(&object, "value", &value.into());
    }
    if let Some(remaining) = line.remaining {
        set(&object, "remaining", &remaining.into());
    }
    set(&object, "spoken", &line.spoken.into());
    if let Some(minutes) = line.minutes_left {
        set(&object, "minutesLeft", &(minutes as f64).into());
    }
    object.into()
}

fn line_kind(kind: schedule_line::LineKind) -> &'static str {
    match kind {
        schedule_line::LineKind::Closing => "CLOSING",
        schedule_line::LineKind::Open => "OPEN",
        schedule_line::LineKind::Opening => "OPENING",
        schedule_line::LineKind::Upcoming => "UPCOMING",
        schedule_line::LineKind::Ended => "ENDED",
        schedule_line::LineKind::Closed => "CLOSED",
    }
}

fn set(object: &js_sys::Object, key: &str, value: &JsValue) {
    // 방금 만든 평범한 객체라 실패하지 않는다
    let _ = js_sys::Reflect::set(object, &key.into(), value);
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
    fn lines_from_text() {
        // 서울의 2026-11-16 12:41
        let now = 1_794_800_460.0;
        let moment = |date: &str, time: Option<&str>| -> MomentText {
            Ok(Some((date.to_owned(), time.map(str::to_owned))))
        };
        let line = line_inner(
            schedule_line::discover_line,
            "OPEN",
            Ok(None),
            moment("2026-11-16", Some("17:00")),
            None,
            now,
        )
        .unwrap();
        assert_eq!(line_kind(line.kind), "CLOSING");
        assert_eq!(line.remaining.as_deref(), Some("4시간 19분 후"));
        let feed = |status, to: MomentText, end| {
            line_inner(schedule_line::feed_line, status, Ok(None), to, end, now)
        };
        let line = feed("OPEN", moment("2026-11-19", None), None).unwrap();
        assert_eq!(line.value.as_deref(), Some("23:59 마감"));
        let ended = feed("CLOSED", Ok(None), Some("2026-11-15")).unwrap();
        assert_eq!(line_kind(ended.kind), "ENDED");
        // 읽을 수 없는 값은 줄이 없다
        assert_eq!(feed("open", moment("2026-11-19", None), None), None);
        assert_eq!(feed("OPEN", moment("2026-11-31", None), None), None);
        assert_eq!(
            feed("OPEN", moment("2026-11-19", Some("25:00")), None),
            None
        );
        assert_eq!(feed("OPEN", Err(()), None), None);
        assert_eq!(feed("OPEN", moment("2026-11-19", None), Some("soon")), None);
    }

    #[test]
    fn handle_errors_have_names() {
        assert_eq!(normalize_handle_inner(" Doyun ").as_deref(), Ok("doyun"));
        assert_eq!(normalize_handle_inner("ab"), Err("LENGTH"));
        assert_eq!(normalize_handle_inner("@doyun"), Err("CHARACTER"));
        assert_eq!(normalize_handle_inner("do..yun"), Err("DOT"));
    }
}
