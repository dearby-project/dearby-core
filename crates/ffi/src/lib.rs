//! `dearby-core`를 Swift(iOS)와 Kotlin(Android)에서 부르는 연결. UniFFI가 이 파일의 선언에서 두 언어의 코드를 만든다.
//!
//! 여기에는 규칙을 두지 않는다. 값을 코어의 모양으로 바꿔 넘기고 결과를 돌려주기만 한다.

use std::fmt;

use dearby_core::{dday, handle, progress, recruitment, recurrence, KST_OFFSET_SECONDS};

uniffi::setup_scaffolding!();

/// 달력의 하루. Swift의 기본 날짜 타입과 이름이 겹치지 않게 `CalendarDate`라고 부른다.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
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
            month: date.month,
            day: date.day,
        })
        .collect())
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
    dearby_core::Date::new(date.year, date.month, date.day).ok_or(RepeatError::InvalidDate)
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
