//! `dearby-core`를 Swift(iOS)와 Kotlin(Android)에서 부르는 연결. UniFFI가 이 파일의 선언에서 두 언어의 코드를 만든다.
//!
//! 여기에는 규칙을 두지 않는다. 값을 코어의 모양으로 바꿔 넘기고 결과를 돌려주기만 한다.

use std::fmt;

use dearby_core::{
    dday, exchange, handle, progress, recruitment, recurrence, schedule_line, KST_OFFSET_SECONDS,
};

uniffi::setup_scaffolding!();

/// 달력의 하루. Swift의 기본 날짜 타입과 이름이 겹치지 않게 `CalendarDate`라고 부른다.
/// 월과 일을 `Int32`(Swift) · `Int`(Kotlin)로 받는다. 있을 수 없는 날짜는 받는 함수가 가린다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct CalendarDate {
    pub year: i32,
    pub month: i32,
    pub day: i32,
}

/// 24시간제 벽시계 시각(서울).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ClockTime {
    pub hour: i32,
    pub minute: i32,
}

/// 서버가 주는 날짜와 시각(서울). 시각은 모르면 비운다: 마감이면 23:59, 시작이면 00:00으로 본다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Moment {
    pub date: CalendarDate,
    pub time: Option<ClockTime>,
}

/// 일정 줄의 종류. 색이나 아이콘을 가를 때 쓴다(글자는 `label`에 있다).
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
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

/// 목록 행의 일정 줄. 화면은 `label`(굵게) · `value` · `remaining`(강조)을 차례로 놓는다. 글자를 고쳐 쓰지 않는다.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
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
    /// 남은 분. 24시간 이하로 남았을 때만 있다.
    pub minutes_left: Option<i64>,
}

/// 날짜 소제목.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DayHeading {
    /// `11월 19일`. 올해가 아니면 `2027년 1월 8일`.
    pub day: String,
    /// `목요일`
    pub weekday: String,
    /// 둘을 이은 글: `11월 19일 목요일`
    pub text: String,
}

/// 요일. 한 주는 월요일에 시작한다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// 모집 구분: 모집 예정 · 모집 중 · 모집 마감.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RecruitmentStatus {
    Upcoming,
    Open,
    Closed,
}

/// 모집 구분을 계산하는 데 드는 값. 시각은 1970-01-01T00:00:00Z부터의 초다.
#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct Recruitment {
    /// 모집 시작. 비우면 공개하는 즉시 모집을 시작한다.
    pub opens_at: Option<i64>,
    /// 모집 마감. 비우면 활동이 시작할 때 마감한다.
    pub closes_at: Option<i64>,
    /// 활동의 시작.
    pub starts_at: i64,
    /// 정원. 비우면 제한이 없다.
    pub capacity: Option<u32>,
    /// 확정된 신청 수.
    pub confirmed: u32,
}

/// 진행 구분: 진행 예정 · 진행 중 · 지난 항목.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Progress {
    Upcoming,
    Ongoing,
    Past,
}

/// 반복 주기: 매주 · 격주.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RepeatInterval {
    Weekly,
    Biweekly,
}

/// 쉬는 날. 하루면 시작과 끝이 같다.
#[derive(Clone, Copy, Debug, uniffi::Record)]
pub struct DayOff {
    pub from: CalendarDate,
    pub to: CalendarDate,
}

/// 반복 규칙에서 날짜를 정하는 부분.
#[derive(Clone, Debug, uniffi::Record)]
pub struct RepeatRule {
    pub interval: RepeatInterval,
    pub weekdays: Vec<Weekday>,
    pub starts_on: CalendarDate,
    pub ends_on: CalendarDate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Error)]
pub enum RepeatError {
    /// 있을 수 없는 날짜(예: 2월 30일)를 넘겼다.
    InvalidDate,
    /// 요일을 하나도 고르지 않았다.
    NoWeekdays,
    /// 반복 기간의 끝이 시작보다 앞이다.
    EndBeforeStart,
    /// 일정이 200개를 넘는다.
    TooManySessions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Error)]
pub enum HandleError {
    /// 3자보다 짧거나 20자보다 길다.
    Length,
    /// 영문 소문자, 숫자, 마침표, 밑줄이 아닌 글자가 있다.
    Character,
    /// 마침표가 처음이나 끝에 있거나 이어져 있다.
    Dot,
}

impl fmt::Display for RepeatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for RepeatError {}

impl fmt::Display for HandleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for HandleError {}

/// 지금의 모집 구분.
#[uniffi::export]
pub fn recruitment_status(recruitment: Recruitment, now: i64) -> RecruitmentStatus {
    let status = recruitment::Recruitment {
        opens_at: recruitment.opens_at,
        closes_at: recruitment.closes_at,
        starts_at: recruitment.starts_at,
        capacity: recruitment.capacity,
        confirmed: recruitment.confirmed,
    }
    .status(now);
    match status {
        recruitment::RecruitmentStatus::Upcoming => RecruitmentStatus::Upcoming,
        recruitment::RecruitmentStatus::Open => RecruitmentStatus::Open,
        recruitment::RecruitmentStatus::Closed => RecruitmentStatus::Closed,
    }
}

fn status_to_core(status: RecruitmentStatus) -> recruitment::RecruitmentStatus {
    match status {
        RecruitmentStatus::Upcoming => recruitment::RecruitmentStatus::Upcoming,
        RecruitmentStatus::Open => recruitment::RecruitmentStatus::Open,
        RecruitmentStatus::Closed => recruitment::RecruitmentStatus::Closed,
    }
}

/// 바깥 `Option`은 값이 틀렸는지(없으면 틀림), 안쪽은 넘긴 값이 비었는지다.
fn moment_to_core(moment: Option<Moment>) -> Option<Option<dearby_core::Moment>> {
    let Some(moment) = moment else {
        return Some(None);
    };
    let time = match moment.time {
        Some(time) => Some(dearby_core::ClockTime::new(
            u8::try_from(time.hour).ok()?,
            u8::try_from(time.minute).ok()?,
        )?),
        None => None,
    };
    Some(Some(dearby_core::Moment {
        date: date_to_core(moment.date).ok()?,
        time,
    }))
}

fn optional_date_to_core(date: Option<CalendarDate>) -> Option<Option<dearby_core::Date>> {
    match date {
        Some(date) => Some(Some(date_to_core(date).ok()?)),
        None => Some(None),
    }
}

fn line_from_core(line: schedule_line::ScheduleLine) -> ScheduleLine {
    ScheduleLine {
        kind: match line.kind {
            schedule_line::LineKind::Closing => LineKind::Closing,
            schedule_line::LineKind::Open => LineKind::Open,
            schedule_line::LineKind::Opening => LineKind::Opening,
            schedule_line::LineKind::Upcoming => LineKind::Upcoming,
            schedule_line::LineKind::Ended => LineKind::Ended,
            schedule_line::LineKind::Closed => LineKind::Closed,
        },
        label: line.label,
        value: line.value,
        remaining: line.remaining,
        spoken: line.spoken,
        minutes_left: line.minutes_left,
    }
}

/// 시작 · 종료 일시가 있는 것(이벤트, 일정)의 진행 구분.
#[uniffi::export]
pub fn progress_of(starts_at: i64, ends_at: i64, now: i64) -> Progress {
    match progress::of_instants(starts_at, ends_at, now) {
        progress::Progress::Upcoming => Progress::Upcoming,
        progress::Progress::Ongoing => Progress::Ongoing,
        progress::Progress::Past => Progress::Past,
    }
}

/// 한국 시간의 날짜로 센 남은 날 수. 같은 날이면 0, 지났으면 음수.
#[uniffi::export]
pub fn days_until(now: i64, target: i64) -> i64 {
    dday::days_until(now, target, KST_OFFSET_SECONDS)
}

/// D-day 글자. 당일은 `D-DAY`, 남았으면 `D-3`, 지났으면 없다.
#[uniffi::export]
pub fn dday_label(now: i64, target: i64) -> Option<String> {
    dday::label(days_until(now, target))
}

/// 반복 규칙으로 일정이 열리는 날짜. 쉬는 날에 걸린 날짜는 빠진다.
#[uniffi::export]
pub fn repeat_dates(
    rule: RepeatRule,
    days_off: Vec<DayOff>,
) -> Result<Vec<CalendarDate>, RepeatError> {
    let core_rule = recurrence::Rule {
        interval: match rule.interval {
            RepeatInterval::Weekly => recurrence::Interval::Weekly,
            RepeatInterval::Biweekly => recurrence::Interval::Biweekly,
        },
        weekdays: rule.weekdays.into_iter().map(weekday_to_core).collect(),
        starts_on: date_to_core(rule.starts_on)?,
        ends_on: date_to_core(rule.ends_on)?,
    };
    let days_off = days_off
        .into_iter()
        .map(|off| {
            Ok(recurrence::DayOff {
                from: date_to_core(off.from)?,
                to: date_to_core(off.to)?,
            })
        })
        .collect::<Result<Vec<_>, RepeatError>>()?;
    let dates = core_rule.dates(&days_off).map_err(|error| match error {
        recurrence::RuleError::NoWeekdays => RepeatError::NoWeekdays,
        recurrence::RuleError::EndBeforeStart => RepeatError::EndBeforeStart,
        recurrence::RuleError::TooManySessions => RepeatError::TooManySessions,
    })?;
    Ok(dates
        .into_iter()
        .map(|date| CalendarDate {
            year: date.year,
            month: i32::from(date.month),
            day: i32::from(date.day),
        })
        .collect())
}

/// D-day 글자. 24시간 넘게 남으면 서울 달력의 날 수 `D-6`, 이하면 `4시간 19분 후`(분이 0이면 `4시간 후`),
/// 1시간 미만이면 `35분 후`, 그 분이 됐으면 `0분 후`, 지났으면 없다.
#[uniffi::export]
pub fn countdown_text(now: i64, target: i64) -> Option<String> {
    dday::countdown(now, target, KST_OFFSET_SECONDS).map(dday::Countdown::text)
}

/// 발견 · 검색 결과처럼 날짜 소제목이 없는 목록의 일정 줄: `모집 마감` + `D-8`,
/// `모집 시작` + `12월 1일 (화)` + `D-15`. `status`는 서버가 준 모집 구분, `period_end`는 활동 기간의 끝 날짜다.
/// 줄을 두지 않을 때와 있을 수 없는 날짜 · 시각을 넘겼을 때는 없다.
#[uniffi::export]
pub fn discover_line(
    status: RecruitmentStatus,
    from: Option<Moment>,
    to: Option<Moment>,
    period_end: Option<CalendarDate>,
    now: i64,
) -> Option<ScheduleLine> {
    schedule_line::discover_line(
        status_to_core(status),
        moment_to_core(from)?,
        moment_to_core(to)?,
        optional_date_to_core(period_end)?,
        now,
    )
    .map(line_from_core)
}

/// 홈 · 전체 목록처럼 날짜 소제목 아래에 놓이는 행의 일정 줄: `모집` + `17:00 마감` · `00:00 시작`.
/// 줄을 두지 않을 때와 있을 수 없는 날짜 · 시각을 넘겼을 때는 없다.
#[uniffi::export]
pub fn feed_line(
    status: RecruitmentStatus,
    from: Option<Moment>,
    to: Option<Moment>,
    period_end: Option<CalendarDate>,
    now: i64,
) -> Option<ScheduleLine> {
    schedule_line::feed_line(
        status_to_core(status),
        moment_to_core(from)?,
        moment_to_core(to)?,
        optional_date_to_core(period_end)?,
        now,
    )
    .map(line_from_core)
}

/// 날짜 소제목 `11월 19일 목요일`. 올해(`now`의 서울 날짜의 해)가 아니면 앞에 해를 붙인다. 있을 수 없는 날짜면 없다.
#[uniffi::export]
pub fn day_heading(day: CalendarDate, now: i64) -> Option<DayHeading> {
    let heading = schedule_line::day_heading(date_to_core(day).ok()?, now);
    Some(DayHeading {
        day: heading.day,
        weekday: heading.weekday,
        text: heading.text,
    })
}

/// 줄 안에 쓰는 날짜 `12월 1일 (화)`. 올해가 아니면 `2027년 1월 5일 (화)`. 있을 수 없는 날짜면 없다.
#[uniffi::export]
pub fn date_text(day: CalendarDate, now: i64) -> Option<String> {
    Some(schedule_line::date_text(date_to_core(day).ok()?, now))
}

/// 명함 교환 QR에 넣는 주소 `https://<웹 주소>/x#<코드>`.
#[uniffi::export]
pub fn exchange_url(web_origin: String, code: String) -> String {
    exchange::url(&web_origin, &code)
}

/// 찍은 글에서 교환 코드를 꺼낸다. 이 앱의 웹 주소(`web_origin`)와 호스트가 같은 `/x#<코드>` 주소일 때만이다.
#[uniffi::export]
pub fn exchange_code_from_url(scanned: String, web_origin: String) -> Option<String> {
    exchange::code_from_url(&scanned, &web_origin).map(str::to_owned)
}

/// 핸들이 저장할 모양(3~20자, 영문 소문자 · 숫자 · 밑줄 · 마침표)인지. 입력을 고치지 않고 본다.
#[uniffi::export]
pub fn is_handle_format(handle: String) -> bool {
    handle::is_valid(&handle)
}

/// 핸들 칸 아래에 적는 형식 안내 한 줄.
#[uniffi::export]
pub fn handle_hint() -> String {
    handle::HINT.to_owned()
}

/// 핸들을 저장할 모양(앞뒤 공백 없음, 소문자)으로 바꾼다. 형식이 틀리면 오류다. 예약어와 사용 중인지는 서버가 본다.
#[uniffi::export]
pub fn normalize_handle(input: String) -> Result<String, HandleError> {
    handle::normalize(&input).map_err(|error| match error {
        handle::HandleError::Length => HandleError::Length,
        handle::HandleError::Character => HandleError::Character,
        handle::HandleError::Dot => HandleError::Dot,
    })
}

fn date_to_core(date: CalendarDate) -> Result<dearby_core::Date, RepeatError> {
    let part = |value: i32| u8::try_from(value).map_err(|_| RepeatError::InvalidDate);
    dearby_core::Date::new(date.year, part(date.month)?, part(date.day)?)
        .ok_or(RepeatError::InvalidDate)
}

fn weekday_to_core(weekday: Weekday) -> dearby_core::Weekday {
    match weekday {
        Weekday::Mon => dearby_core::Weekday::Mon,
        Weekday::Tue => dearby_core::Weekday::Tue,
        Weekday::Wed => dearby_core::Weekday::Wed,
        Weekday::Thu => dearby_core::Weekday::Thu,
        Weekday::Fri => dearby_core::Weekday::Fri,
        Weekday::Sat => dearby_core::Weekday::Sat,
        Weekday::Sun => dearby_core::Weekday::Sun,
    }
}
